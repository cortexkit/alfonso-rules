//! The state machine: takes an event, gives it to the open card, and keeps what outlives a page.

use std::collections::{BTreeMap, BTreeSet};

use crate::events::{Action, AnswerId, AppProof, Event, Millis, Now};
use crate::open::{OpenCard, Sent};
use crate::page::Page;
use crate::reply;
use crate::served::PageReading;
use crate::signing::{Handed, SignsFor};
use crate::turn::Turn;
use crate::vault::{Known, VaultNews, VaultStage};
use crate::yes::Leaves;

/// The page of one approval. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Approval {
    turn: Turn,
    open: Option<OpenCard>,
    /// The answers without an end. They outlive their page: when it's opened again, it has to know that one is on its way.
    sent: Vec<Sent>,
    /// What was handed over for a vault, and nobody has said yet whether it was written down. With the card's computer and id.
    handed: Vec<(AnswerId, String, String)>,
    /// How the yeses stand that went to a vault.
    vaults: Known,
    /// The app isn't in front.
    is_in_back: bool,
    /// The cards whose computer hasn't taken a yes by the second key, each with its computer. They stay with the first one, also when
    /// their page is opened again.
    take_no_tap: BTreeSet<(String, String)>,
    /// What each computer thinks of this app. It's said when it becomes known, which is mostly before a card is opened.
    proofs: BTreeMap<String, AppProof>,
}

impl Approval {
    /// Begins without an open page. One of these is enough for the whole life of the app, and there mustn't be more: its
    /// numbers and versions are what keeps an old tap from a new page.
    pub fn new(now: Now) -> Self {
        Self {
            turn: Turn::new(now),
            open: None,
            sent: Vec::new(),
            handed: Vec::new(),
            vaults: Known::default(),
            is_in_back: false,
            take_no_tap: BTreeSet::new(),
            proofs: BTreeMap::new(),
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        let turn = &mut self.turn;
        turn.now = Now {
            steady: turn.now.steady.max(now.steady),
            real: now.real,
        };
        turn.count = turn.count.wrapping_add(1);
        turn.is_tick = matches!(event, Event::Tick);
        if let Some(open) = &mut self.open {
            open.is_due(turn);
        }
        self.take(event);
        loop {
            self.turn.wake = None;
            if let Some(open) = &mut self.open {
                open.is_due(&mut self.turn);
            }
            // The page never goes back to a card that it has left, so this ends.
            if !self.goes_over() {
                break;
            }
        }
        if let Some(open) = &mut self.open {
            open.finish(&mut self.turn);
        }
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for.
    /// Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What the page shows now. `None` if none is open.
    pub fn page(&self) -> Option<Page> {
        self.open.as_ref().map(OpenCard::page)
    }

    /// What the page shows now, together with the ordinary card it was read from.
    pub fn reading(&self) -> Option<PageReading<'_>> {
        self.open.as_ref().map(OpenCard::reading)
    }

    /// Whether an answer that still waits for its computer may leave now. To be asked right before its bytes go, beside `until`.
    ///
    /// The computer takes an answer by its option's id. So an answer to words that have changed meanwhile would count for the new ones, which
    /// nobody has read. After a "no", say [`Answered::NotSent`](crate::Answered::NotSent). An ordinary answer whose page is closed goes on.
    /// A sealed one leaves only from the page on which it was typed.
    pub fn may_leave(&self, number: AnswerId) -> bool {
        let Some(sent) = self.sent.iter().find(|sent| sent.number == number) else {
            return false;
        };
        match &self.open {
            Some(open) if open.computer == sent.computer && open.id == sent.id => {
                open.may_leave(sent)
            }
            _ => sent.sealed_reading.is_none(),
        }
    }

    /// Which card the page is about, and which filing of it: its id and its round.
    ///
    /// It's the one of the last [`Event::Open`], or the newer one that has taken over since. See the top of the crate.
    pub fn open_card(&self) -> Option<(&str, u64)> {
        let open = self.open.as_ref()?;
        let round = open.held.as_ref().map_or(0, |held| held.card.round);
        Some((&open.id, round))
    }

    /// Whether the open card still has what the last [`Event::Signing`] has said.
    ///
    /// The page forgets it whenever nothing on it could be signed for a moment: another card was opened that wasn't there yet, or a card has
    /// ended and the computer asks the same once more. If all of that happens before the caller looks again,
    /// [`signs_for`](Self::signs_for) says the same as before. The event is needed once more all the same.
    pub fn knows_who_signs(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.signing.is_some())
    }

    /// For which computer and vault the page needs to know whether this device may sign. `None` if the open card isn't one that
    /// it could sign. Every call of [`handle`](Self::handle) can change it, and the answer is [`Event::Signing`].
    pub fn signs_for(&self) -> Option<SignsFor> {
        self.open.as_ref()?.signs_for()
    }

    /// Whether something on the open card would take only a tap if its computer knew the device's second key. Then it's worth having one:
    /// the device can make it before the person presses. It's a fact of the card, whether or not there is such a key already.
    pub fn could_take_a_tap(&self) -> bool {
        self.open.as_ref().is_some_and(OpenCard::could_take_a_tap)
    }

    /// What stands in the open card and isn't known to this version: the names of members, options' groups and the like,
    /// for the record of the app. A value is never among them, except a word that was expected to be one of a few.
    pub fn unknown(&self) -> &[String] {
        let held = self.open.as_ref().and_then(|open| open.held.as_ref());
        held.map_or(&[], |held| &held.card.unknown)
    }

    fn take(&mut self, event: Event) {
        let turn = &mut self.turn;
        match event {
            Event::Open(opening) => {
                let last = self.open.take();
                let signing = last.and_then(|mut open| {
                    open.end_prompt(turn);
                    open.signing
                });
                let unfinished = unfinished(&self.sent, &opening.computer, &opening.id);
                let known = self.vaults.of(&opening.computer, &opening.id).cloned();
                let proof = self.proofs.get(&opening.computer).copied();
                let mut open = OpenCard::new(opening, unfinished, turn);
                open.app_proof = proof.unwrap_or(AppProof::NotKnown);
                open.is_in_back = self.is_in_back;
                open.takes_no_tap = has_refused(&self.take_no_tap, &open);
                if let Some(news) = known {
                    open.vault_says(news.round, news.stage, turn);
                }
                if let Some(signing) = signing {
                    // For the same question the caller sees no change, so it doesn't send another `Event::Signing`.
                    open.may_sign(signing, turn);
                }
                self.open = Some(open);
                return;
            }
            Event::Close => {
                if let Some(mut open) = self.open.take() {
                    open.end_prompt(turn);
                }
                return;
            }
            Event::Vault(news) => return self.vault_says(news),
            Event::InFront(is_in_front) => {
                self.is_in_back = !is_in_front;
                if let Some(open) = &mut self.open {
                    open.is_in_back = self.is_in_back;
                    if !is_in_front {
                        open.clear_field(turn);
                    }
                    // The second key signs only what is on the screen, and it may have waited for that.
                    open.second_key_goes_on(turn);
                }
                return;
            }
            Event::AppProof { computer, proof } => {
                if let Some(open) = &mut self.open {
                    open.proof_from(&computer, proof, turn);
                }
                self.proofs.insert(computer, proof);
                return;
            }
            Event::Handed(number, end) => return self.was_handed(number, end),
            Event::Answered(number, end) => {
                // The first end counts. One that comes again finds nothing.
                let Some(place) = self.sent.iter().position(|sent| sent.number == number) else {
                    return;
                };
                let sent = self.sent.remove(place);
                if sent.is_tapped && reply::refuses_a_tap(&end) {
                    let card = (sent.computer.clone(), sent.id.clone());
                    self.take_no_tap.insert(card);
                }
                if let Some(open) = &mut self.open
                    && open.computer == sent.computer
                    && open.id == sent.id
                {
                    open.takes_no_tap |= has_refused(&self.take_no_tap, open);
                    if let Some(repeat) = open.repeat_field(&sent, &end, turn) {
                        self.sent.push(repeat);
                    } else {
                        open.answered(&sent, end, turn);
                    }
                }
                return;
            }
            _ => {}
        }
        let Some(open) = &mut self.open else {
            return;
        };
        match event {
            Event::Tap(tap) => self.sent.extend(open.tap(&tap, turn)),
            Event::Folded => open.forget_the_first_tap(),
            Event::FieldChanged { version, bytes } => open.field_changed(version, bytes),
            Event::Send(tap) => {
                open.submit(&tap, turn);
            }
            Event::Sealed { version, sealed } => {
                self.sent.extend(open.sealed(version, sealed, turn))
            }
            Event::Allow(allow) => open.allow(&allow, turn),
            Event::Switch { version, thing, on } => open.switch(version, &thing, on, turn),
            Event::Length { version, length } => open.choose(version, &length, turn),
            Event::Signing(signing) => open.may_sign(signing, turn),
            Event::Signed(id, end, at) => match open.signed(id, end, at, turn) {
                Some(Leaves::ToTheCard(sent)) => self.sent.push(sent),
                Some(Leaves::ToTheVault(number)) => {
                    self.handed
                        .push((number, open.computer.clone(), open.id.clone()));
                    // The page can be closed and opened again before the chain has said its first word.
                    self.vaults.takes(&VaultNews {
                        computer: open.computer.clone(),
                        id: open.id.clone(),
                        round: open.held.as_ref().map_or(0, |held| held.card.round),
                        stage: VaultStage::Asking,
                    });
                }
                None => {}
            },
            Event::Introduced(id, end) => open.second_key_is(id, end, turn),
            Event::Checked(number, end, at) => {
                self.sent.extend(open.checked(number, end, at, turn));
            }
            Event::Pick {
                version,
                section,
                thing,
                on,
            } => open.pick(version, &section, &thing, on, turn),
            Event::Worktrees { version, on } => open.tick(version, on, turn),
            Event::Listed(listed) => open.listed(&listed, turn),
            Event::Came(came) => open.came(&came, turn),
            Event::Read(number, end) => open.was_read(number, end, turn),
            Event::LookAgain => open.look_again(turn),
            Event::TextCame(number, end) => open.text_came(number, end, turn),
            Event::TextWasRead(number) => open.text_was_read(number),
            Event::RowsWereRead(number) => open.rows_were_read(number),
            Event::ConnectionEnded => open.connection_ended(),
            Event::Names(names) => open.is_named(names, turn),
            Event::Tick
            | Event::Open(_)
            | Event::Close
            | Event::Answered(..)
            | Event::Vault(_)
            | Event::InFront(_)
            | Event::AppProof { .. }
            | Event::Handed(..) => {}
        }
    }

    /// Goes over to the card that stands for the open one, if that's due.
    fn goes_over(&mut self) -> bool {
        let to = self.open.as_ref().and_then(OpenCard::leads_to);
        let to = to.map(|(id, came)| (id.to_owned(), came.clone()));
        let Some((to, mut last)) = to.and_then(|to| Some((to, self.open.take()?))) else {
            return false;
        };
        let turn = &mut self.turn;
        last.end_prompt(turn);
        let signing = last.signing.take();
        let unfinished = unfinished(&self.sent, &last.computer, &to.0);
        let mut open = last.goes_over(to, unfinished, turn);
        open.is_in_back = self.is_in_back;
        open.takes_no_tap = has_refused(&self.take_no_tap, &open);
        if let Some(signing) = signing {
            // The question is the same as for the last card, so the caller sees no change and doesn't answer it anew.
            open.may_sign(signing, turn);
        }
        self.open = Some(open);
        true
    }

    fn vault_says(&mut self, news: VaultNews) {
        if self.vaults.takes(&news)
            && let Some(open) = &mut self.open
            && open.computer == news.computer
            && open.id == news.id
        {
            open.vault_says(news.round, news.stage, &mut self.turn);
        }
    }

    /// The command of a yes for a vault has ended.
    fn was_handed(&mut self, number: AnswerId, end: Handed) {
        let Some(place) = self.handed.iter().position(|handed| handed.0 == number) else {
            return;
        };
        let (_, computer, id) = self.handed.remove(place);
        let round = self
            .vaults
            .of(&computer, &id)
            .map_or(0, |known| known.round);
        match end {
            // The chain says the rest.
            Handed::Kept => {}
            Handed::NotSent => {
                self.vaults.forget(&computer, &id);
                if let Some(open) = &mut self.open
                    && open.computer == computer
                    && open.id == id
                {
                    open.was_not_handed(&mut self.turn);
                }
            }
            Handed::NotKnown => self.vault_says(VaultNews {
                computer,
                id,
                round,
                stage: VaultStage::MayBeAllowed,
            }),
        }
    }
}

fn has_refused(refused: &BTreeSet<(String, String)>, open: &OpenCard) -> bool {
    refused.contains(&(open.computer.clone(), open.id.clone()))
}

/// The answer to this card that is still on its way.
fn unfinished(sent: &[Sent], computer: &str, id: &str) -> Option<Sent> {
    let mut sent = sent.iter();
    sent.find(|sent| sent.computer == computer && sent.id == id)
        .cloned()
}
