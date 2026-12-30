//! The state machine: takes an event, gives it to the open card, and keeps what outlives a page.

use std::collections::{BTreeMap, BTreeSet};

use approval_standing::Standing;

use crate::card::Card;
use crate::events::{Action, AnswerId, AppProof, Event, Millis, Now};
use crate::open::{OpenCard, Sent, TransferSend};
use crate::page::Page;
use crate::reply;
use crate::served::PageReading;
use crate::signing::{Handed, SignsFor};
use crate::turn::Turn;
use crate::vault::{Known, VaultNews, VaultStage};
use crate::yes::Leaves;
use crate::{Draws, TransferAttempt, TransferRestoreError};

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
    /// How this phone's key stands at each computer, as far as it was said.
    standings: BTreeMap<String, Standing>,
}

impl Approval {
    /// Begins without an open page. One of these is enough for the whole life of the app, and there mustn't be more: its
    /// numbers and versions are what keeps an old tap from a new page.
    /// A host that may have stored transfer attempts must use [`Self::with_transfer_attempts`] instead.
    pub fn new(now: Now) -> Self {
        Self::with_draws(now, Draws::default())
    }

    /// Begins with the optional parts of the page that the host draws. A host that may have stored transfer attempts must use
    /// [`Self::with_transfer_attempts_and_draws`] instead.
    pub fn with_draws(now: Now, draws: Draws) -> Self {
        Self {
            turn: Turn::new(now, draws),
            open: None,
            sent: Vec::new(),
            handed: Vec::new(),
            vaults: Known::default(),
            is_in_back: false,
            take_no_tap: BTreeSet::new(),
            proofs: BTreeMap::new(),
            standings: BTreeMap::new(),
        }
    }

    /// Constructs the controller for a host that may have durable transfer data. If the complete log is unavailable or invalid,
    /// no controller is returned. The host must not dispatch answers with a replacement controller.
    pub fn with_transfer_attempts(
        now: Now,
        initial: Result<Vec<TransferAttempt>, TransferRestoreError>,
    ) -> Result<Self, TransferRestoreError> {
        Self::with_transfer_attempts_and_draws(now, initial, Draws::default())
    }

    /// Restores the complete transfer log and sets the optional parts of the page that the host draws. The same dispatch rules as
    /// [`Self::with_transfer_attempts`] apply.
    pub fn with_transfer_attempts_and_draws(
        now: Now,
        initial: Result<Vec<TransferAttempt>, TransferRestoreError>,
        draws: Draws,
    ) -> Result<Self, TransferRestoreError> {
        let mut approval = Self::with_draws(now, draws);
        approval.turn.transfers.restore(initial?)?;
        Ok(approval)
    }

    /// Initializes a low-level controller once, applying every marker or none. It ends a conflicting prompt immediately and
    /// requests a fresh get; a get still ending can leave that request queued. On failure a host with a durable log stops
    /// dispatch and discards this controller.
    #[must_use = "dispatch the cancellation and read on successful initialization"]
    pub fn restore_transfer_attempts(
        &mut self,
        markers: impl IntoIterator<Item = TransferAttempt>,
    ) -> Result<Vec<Action>, TransferRestoreError> {
        self.turn.transfers.restore(markers)?;
        for sent in &mut self.sent {
            sent.dispatch_blocked |= self.turn.transfers.on(&sent.computer, &sent.id).is_some();
        }
        if let Some(open) = &mut self.open {
            open.transfer_restored(&mut self.turn);
            open.is_due(&mut self.turn);
            open.finish(&mut self.turn);
        }
        Ok(std::mem::take(&mut self.turn.actions))
    }

    /// The marker to persist before dispatching this numbered signed transfer.
    pub fn transfer_attempt(&self, number: AnswerId) -> Option<&TransferAttempt> {
        self.turn.transfers.numbered(number)
    }

    /// The exact unresolved markers, including restored ones and those whose pages have closed.
    pub fn transfer_attempts(&self) -> impl Iterator<Item = &TransferAttempt> {
        self.turn.transfers.unresolved()
    }

    /// Removes and returns settlement notices. Draining a notice says nothing about whether the host successfully removed
    /// the exact corresponding marker from durable storage.
    pub fn take_settled_transfer_attempts(&mut self) -> Vec<TransferAttempt> {
        self.turn.transfers.settled()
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
        let now = self.turn.now.steady;
        self.turn
            .wake
            .into_iter()
            .chain(self.sent.iter().filter_map(|sent| {
                let Some(TransferSend::Decline(Some(digest))) = &sent.transfer else {
                    return None;
                };
                self.turn
                    .transfers
                    .deadline(&sent.computer, &sent.id, digest, now)
                    .filter(|at| *at > now)
            }))
            .min()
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
        if sent.dispatch_blocked {
            return false;
        }
        let locked = self.turn.transfers.on(&sent.computer, &sent.id);
        if sent.transfer == Some(TransferSend::Allow) {
            return locked.is_some()
                && self
                    .open
                    .as_ref()
                    .is_some_and(|open| open.transfer.queued_yes == Some(number));
        }
        if locked.is_some() {
            return false;
        }
        if let Some(TransferSend::Decline(Some(digest))) = &sent.transfer {
            let now = self.turn.now.steady;
            if self
                .turn
                .transfers
                .deadline(&sent.computer, &sent.id, digest, now)
                .is_some_and(|at| at <= now)
            {
                return false;
            }
        }
        match &self.open {
            Some(open) if open.computer == sent.computer && open.id == sent.id => {
                (!open.transfer_rules() || sent.transfer.is_some()) && open.may_leave(sent)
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

    /// On which computer the page needs to know how this phone's approval key stands. `None` unless the open card is a change of settings that
    /// waits: no other card says anything about it. The answer is [`Event::Standing`], and
    /// [`Front::Settings`](approval_standing::Front::Settings) is what `approval-standing` asks for it with.
    pub fn needs_standing(&self) -> Option<&str> {
        let open = self.open.as_ref().filter(|open| open.settings_wait())?;
        Some(&open.computer)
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
                let same = last.as_ref().is_some_and(|last| {
                    last.computer == opening.computer
                        && last.id == opening.id
                        && last.names.computers.this_vault == opening.names.computers.this_vault
                });
                let was_transfer = last.as_ref().is_some_and(OpenCard::transfer_rules);
                let signing = last.and_then(|mut open| {
                    open.end_prompt(turn);
                    open.signing
                });
                let unfinished = unfinished(&self.sent, &opening.computer, &opening.id);
                let known = self.vaults.of(&opening.computer, &opening.id).cloned();
                let proof = self.proofs.get(&opening.computer).copied();
                let mut open = OpenCard::new(opening, unfinished, turn);
                open.app_proof = proof.unwrap_or(AppProof::NotKnown);
                open.standing = (self.standings.get(&open.computer).copied()).unwrap_or_default();
                open.is_in_back = self.is_in_back;
                open.takes_no_tap = has_refused(&self.take_no_tap, &open);
                if let Some(news) = known {
                    open.vault_says(news.round, news.stage, turn);
                }
                if let Some(signing) = signing
                    && (!was_transfer && !open.transfer_rules()
                        || was_transfer && open.transfer_rules() && same)
                {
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
                        if open.transfer_rules() {
                            open.end_prompt(turn);
                            open.transfer.queued_yes = None;
                        }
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
            Event::Standing { computer, standing } => {
                if let Some(open) = &mut self.open {
                    open.key_stands(&computer, standing, turn);
                }
                if standing == Standing::NotListed {
                    // They were tapped before anybody knew it, and they may still wait for the computer. None of them would count.
                    let sent = self.sent.iter_mut();
                    for sent in sent.filter(|it| it.is_for_settings && it.computer == computer) {
                        sent.dispatch_blocked = true;
                    }
                }
                self.standings.insert(computer, standing);
                return;
            }
            Event::Handed(number, end) => return self.was_handed(number, end),
            Event::Answered(number, end) => {
                // The first end counts. One that comes again finds nothing.
                let Some(place) = self.sent.iter().position(|sent| sent.number == number) else {
                    return;
                };
                let sent = self.sent.remove(place);
                if sent.transfer == Some(TransferSend::Allow) {
                    let open = self
                        .open
                        .as_mut()
                        .filter(|open| open.computer == sent.computer && open.id == sent.id);
                    let terminal = match &end {
                        crate::Answered::Answered(bytes, age) => match reply::answered(bytes) {
                            reply::Meaning::Recorded { card, .. } => {
                                let unnamed = phone_signed::Place::default();
                                let place =
                                    open.as_ref().map_or(&unnamed, |open| &open.names.computers);
                                Card::read_transfer(&card, place).map(|card| (card, *age))
                            }
                            _ => None,
                        },
                        _ => None,
                    };
                    let not_sent = matches!(end, crate::Answered::NotSent);
                    let result = turn.transfers.ended(
                        number,
                        not_sent,
                        terminal.as_ref().map(|(card, _)| card),
                    );
                    if let Some(open) = open {
                        let terminal = terminal
                            .zip(result)
                            .map(|((card, age), result)| (card, age, result));
                        open.transfer_allow_answered(not_sent, terminal, turn);
                    }
                    return;
                }
                if sent.is_tapped && reply::refuses_a_tap(&end) {
                    let card = (sent.computer.clone(), sent.id.clone());
                    self.take_no_tap.insert(card);
                }
                if let Some(open) = &mut self.open
                    && open.computer == sent.computer
                    && open.id == sent.id
                {
                    if sent.transfer.is_some() {
                        open.transfer_answered(&sent, end, turn);
                        return;
                    }
                    if open.transfer_rules() {
                        return;
                    }
                    open.takes_no_tap |= has_refused(&self.take_no_tap, open);
                    if let Some(repeat) = open.repeat_field(&sent, &end, turn) {
                        self.sent.push(repeat);
                    } else {
                        open.answered(&sent, end, turn);
                    }
                }
                return;
            }
            Event::ConnectionEnded => {
                turn.transfers.disconnect();
                if let Some(open) = &mut self.open {
                    if open.transfer_rules() {
                        open.transfer_disconnected(turn);
                    } else {
                        open.transfer_supersede();
                    }
                    open.connection_ended();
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
            Event::ChooseFolder { version, option } => open.choose_folder(version, &option, turn),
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
            Event::Read(number, end) => {
                self.sent.extend(open.was_read(number, end, turn));
                self.sent.retain(|sent| {
                    sent.transfer != Some(TransferSend::Allow)
                        || turn.transfers.numbered(sent.number).is_some()
                });
            }
            Event::LookAgain => open.look_again(turn),
            Event::TextCame(number, end) => open.text_came(number, end, turn),
            Event::TextWasRead(number) => open.text_was_read(number),
            Event::RowsWereRead(number) => open.rows_were_read(number),
            Event::ConnectionEnded => {}
            Event::Names(names) => open.is_named(names, turn),
            Event::Tick
            | Event::Open(_)
            | Event::Close
            | Event::Answered(..)
            | Event::Vault(_)
            | Event::InFront(_)
            | Event::AppProof { .. }
            | Event::Standing { .. }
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
