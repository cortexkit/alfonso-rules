//! The rules of one open card.

use std::collections::BTreeMap;

use approval_standing::{Note as KeyNote, Standing};
use service_answers::{ApprovalState, Json};

use crate::calls::{self, Beside};
use crate::card::{self, Card, Newer, Sibling};
use crate::events::{
    Action, Age, AnswerId, Answered, Call, Came, Check, CheckAbout, CheckId, Checked, Listed,
    Millis, Names, Opening, ReadId, Reading, Tap,
};
use crate::hidden::is_blank;
use crate::lasting::{Lasting, RowsId, Signature};
use crate::limits::{
    ARMED, FOR_THE_NEWER, LOOK_AGAIN, NEW, NO_END, READING, SENDING, VERIFIED, is_recent,
};
use crate::newer::NewerCards;
use crate::offer::{is_for_programs, offers};
use crate::own::Own;
use crate::page::{
    By, ChoicesVersion, End, Field, FieldState, Gone, Kind, Line, Offer, OnlyDecline, State,
    Version,
};
use crate::picks::Chosen;
use crate::raw::Object;
use crate::reply::{self, Meaning};
use crate::seal::{Definition, Sealed};
use crate::signed::SignedLine;
use crate::signing::{Ceremony, Signing};
use crate::text::{Marker, Opened, Text, TextEnd, TextId, ToRead};
use crate::time;
use crate::turn::Turn;
use crate::vault::VaultStage;
use crate::yes::SignedFace;

mod transfer_open;
use transfer_open::{TransferPage, TransferRead};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TransferSend {
    Allow,
    Decline(Option<String>),
}

/// An answer that has gone out and has no end yet, or had one while its page was open.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sent {
    pub number: AnswerId,
    pub computer: String,
    pub id: String,
    /// The filing of the card that it's for.
    pub round: u64,
    pub option: String,
    /// An ordinary yes, rather than a decline.
    allows: bool,
    /// What was chosen, if there was something to choose.
    pub selections: Option<BTreeMap<String, Vec<String>>>,
    /// Whether programs were allowed in the project's other worktrees, too.
    pub with_worktrees: bool,
    /// What it was an answer to: all that the card says, and the option.
    pub to: Option<Box<(std::sync::Arc<crate::What>, crate::card::Choice)>>,
    /// The person has confirmed with the screen lock that it's them.
    pub is_verified: bool,
    /// It carries the signature of a choice on an ordinary card.
    pub is_signed: bool,
    /// That signature is one of the second key.
    pub is_tapped: bool,
    /// The original call may have arrived even when this repeat didn't leave.
    pub is_repeat: bool,
    /// What was on the page for a sealed answer waiting to leave.
    pub sealed_reading: Option<u64>,
    pub transfer: Option<TransferSend>,
    /// It's an answer to a change of settings.
    pub is_for_settings: bool,
    pub dispatch_blocked: bool,
}

impl Sent {
    /// Whether this card says to the person what the one said that was answered here.
    fn is_to(&self, card: &Card) -> bool {
        self.to.as_ref().is_none_or(|to| {
            let (what, choice) = to.as_ref();
            what.says_the_same(&card.terms.what)
                && (card.option(&self.option)).is_some_and(|it| {
                    // Pending answers bind the exact folder. Once settled, the chosen label can stand without the picker data.
                    it.says_the_same(choice)
                        && (it.folder == choice.folder || !card.is_pending() && it.folder.is_none())
                })
        })
    }
}

/// The card as it was read last.
#[derive(Debug)]
pub(crate) struct Held {
    pub card: Card,
    /// When it was asked for.
    pub asked: Millis,
    pub end: End,
    pub continue_until: Option<Millis>,
    /// Until when the page says that a report is still to come. The computer sends nothing new when this is over.
    pub awaits_report_until: Option<Millis>,
}

#[derive(Debug)]
pub(crate) enum Stage {
    /// The card is read before anything can be tapped.
    Looking(Why),
    Open,
    Checking {
        check: CheckId,
        option: String,
        sealed: Option<Sealed>,
    },
    Sending {
        answer: AnswerId,
        option: String,
        until: Millis,
        /// Nobody has said for too long what became of it. It may still go out, so nothing can be tapped until its end is
        /// there or the card has ended.
        is_overdue: bool,
    },
    /// The phone signs.
    Signing(Box<Ceremony>),
    /// The computer has withdrawn this change of settings, and the card that stands for it may come right behind. Until then the
    /// card held is still the one that waited, so that the page stands as it was.
    GivingWay {
        until: Millis,
        /// The card as it ended. It's held when nothing has come.
        end: Box<(Card, Age)>,
        /// The page had its buttons.
        had_buttons: bool,
    },
    /// A yes is with the vault, or the vault has had the last word. Until its end is there, no end of the card counts: only
    /// the vault can say whether something was allowed.
    AtTheVault(VaultStage),
    /// The end has come, by this device's reckoning.
    Over,
    Unreadable,
    Gone(Gone, Millis),
    /// The card held says how.
    Settled,
    /// The card held is of a kind that has a page of its own. This is the last stage: whatever comes of the card, that page has to hear it.
    HasItsOwnPage,
}

/// Why a card is read before it can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// It isn't there yet.
    NotThereYet,
    /// The computer has said something from which the card must be another one, or none.
    Doubtful,
    /// Nobody knows whether an answer has arrived.
    NotKnown,
}

#[derive(Debug)]
struct Armed {
    option: String,
    until: Millis,
}

/// A reading under way.
#[derive(Debug)]
struct Underway {
    number: ReadId,
    /// The event at which it began.
    begun: u64,
    until: Millis,
    transfer: TransferRead,
}

struct ListedRow(String);

impl std::fmt::Debug for ListedRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListedRow")
            .field("card_bytes", &self.0.len())
            .finish()
    }
}

/// What can be read and tapped. As long as it's equal, the page's version stays.
#[derive(Debug, PartialEq)]
struct Face {
    state: State,
    /// See [`OpenCard::reading_number`].
    reading: u64,
    offers: Vec<Offer>,
    text: Option<ToRead>,
    signed: Option<SignedFace>,
    key_note: Option<KeyNote>,
}

#[derive(Debug)]
struct RepeatField {
    number: AnswerId,
    call: Call,
    reading: u64,
    until: Millis,
    verified: Option<Millis>,
}

#[derive(Debug)]
struct Sealing {
    bytes: usize,
    offer: Offer,
}

#[derive(Debug)]
pub(crate) struct OpenCard {
    pub folder_choice: Option<crate::FolderChoice>,
    pub computer: String,
    pub id: String,
    pub names: Names,
    pub app_proof: crate::AppProof,
    /// How this phone's key stands at the card's computer.
    pub standing: Standing,
    /// A refusal can arrive before the list or a read reflects the stricter setting.
    presence_required_in: Option<u64>,
    pub own_device: Option<String>,
    pub held: Option<Held>,
    /// Goes up when the card held says something else than the one before.
    reading_number: u64,
    pub chosen: Chosen,
    /// The box "Also in this project's other worktrees" is ticked.
    pub has_worktrees: bool,
    /// How it stands with the text that has to be read first. Without a card that has one, it's `Wanted`.
    text: Text,
    field_state: FieldState,
    field_version: Version,
    field_bytes: usize,
    field_cleared: bool,
    sealing: Option<Sealing>,
    repeat_field: Option<RepeatField>,
    pub is_in_back: bool,
    /// The computer hasn't taken a tap for this card, or the device hasn't signed one in time. From then on the first key signs here,
    /// whatever the card says. Otherwise somebody could tap in vain again and again.
    pub takes_no_tap: bool,
    /// What can be signed on an ordinary card, and how it stands with it.
    pub lasting: Lasting,
    /// What the person has chosen on a card whose yes is a signature. It's there whenever the card held is one.
    pub own: Option<Own>,
    /// Whether this device may sign for this card.
    pub signing: Option<Signing>,
    /// The clock of the computer that checks the signature, for what the page shows. It follows the exact one only when the
    /// two differ by more than the network's doing.
    pub shown_clock: Option<Millis>,
    /// The vault has refused a yes for a reason that another try doesn't change.
    pub vault_refused: Option<service_answers::VaultCode>,
    /// The computer has answered for the card since the page was opened.
    pub is_read: bool,
    /// Whether the card's computer takes one signature for several things, as the last reading of the card said it. `None` until
    /// one has. The card inside a reply doesn't say it, and what is known stays.
    pub takes_a_list: Option<bool>,
    pub stage: Stage,
    pub transfer: TransferPage,
    armed: Option<Armed>,
    pub line: Option<Line>,

    reading: Option<Underway>,
    /// The event since which a reading is needed that begins at it or later.
    wanted: Option<u64>,
    /// The computer doesn't let this device read the card. The page says so until something from it can be read.
    pub is_refused: bool,
    /// The last reading came to nothing. The next one waits for [`Event::LookAgain`](crate::Event::LookAgain).
    pub has_failed: bool,
    look_again_at: Option<Millis>,
    /// While an answer was on its way, something has come from which the card held isn't right any more.
    is_spoiled: bool,
    /// The card has changed at a moment when nobody could be told.
    change_line: Option<Line>,
    /// See [`time::end`].
    disproved: Option<i64>,

    /// The card in the last list, byte for byte. The list is told anew whenever *any* card has changed, and an old row in it
    /// is no news.
    listed: Option<ListedRow>,
    /// When the first list without the card was asked for. A list with it begins anew.
    missing_since: Option<Millis>,
    siblings: Vec<Sibling>,
    newer: NewerCards,
    /// The newer card because of which an answered one was read once more.
    read_because_of: Option<String>,
    /// Something of this card has stood on the page, or of one that it stands for.
    was_shown: bool,

    /// The last answer sent from here.
    sent: Option<Sent>,
    /// The computer has said that this very answer was the one that it recorded.
    is_ours: bool,

    pub version: Version,
    pub choices: ChoicesVersion,
    /// When the version began.
    since: Millis,
    face: Option<Face>,
    chosen_shown: (Chosen, bool, u64),
}

impl OpenCard {
    pub fn new(opening: Opening, unfinished: Option<Sent>, turn: &mut Turn) -> Self {
        let stage = match &unfinished {
            Some(sent) if sent.transfer == Some(TransferSend::Allow) => {
                match turn.transfers.guard_at(&opening.computer, &opening.id) {
                    Some(until) => Stage::Sending {
                        answer: sent.number,
                        option: sent.option.clone(),
                        until,
                        is_overdue: false,
                    },
                    None => Stage::Looking(Why::NotKnown),
                }
            }
            // The page was closed while it was on its way. Until its end is there, nothing else goes out.
            Some(sent) => Stage::Sending {
                answer: sent.number,
                option: sent.option.clone(),
                until: turn.after(NO_END),
                is_overdue: false,
            },
            None => Stage::Looking(Why::NotThereYet),
        };
        let transfer = TransferPage::new(
            turn.transfers.initialized(),
            turn.transfers.on(&opening.computer, &opening.id).cloned(),
        );
        let mut open = Self {
            folder_choice: None,
            computer: opening.computer,
            id: opening.id,
            names: opening.names,
            app_proof: crate::AppProof::NotKnown,
            standing: Standing::NotKnown,
            presence_required_in: None,
            own_device: opening.own_device,
            held: None,
            reading_number: 0,
            chosen: Chosen::default(),
            has_worktrees: false,
            text: Text::Wanted,
            field_state: FieldState::Empty,
            field_version: Version(0),
            field_bytes: 0,
            field_cleared: false,
            sealing: None,
            repeat_field: None,
            is_in_back: false,
            takes_no_tap: false,
            lasting: Lasting::default(),
            own: None,
            signing: None,
            shown_clock: None,
            vault_refused: None,
            is_read: false,
            takes_a_list: None,
            stage,
            transfer,
            armed: None,
            line: None,
            reading: None,
            wanted: None,
            is_refused: false,
            has_failed: false,
            look_again_at: None,
            is_spoiled: false,
            change_line: None,
            disproved: None,
            listed: None,
            missing_since: None,
            siblings: Vec::new(),
            newer: NewerCards::default(),
            read_because_of: None,
            was_shown: false,
            sent: unfinished.map(|mut sent| {
                // A new opening can learn the end of an old send, but can't let its sealed bytes leave again.
                sent.sealed_reading = None;
                sent
            }),
            is_ours: false,
            version: Version(turn.number()),
            choices: ChoicesVersion(turn.number()),
            since: turn.now.steady,
            face: None,
            chosen_shown: (Chosen::default(), false, 0),
        };
        if let Some(came) = opening.card {
            open.came(&came, turn);
        }
        open.want(turn);
        open
    }

    // ---- The card that stands for this one ----

    /// The newer card that the page has to go over to, if one is there. That it names this one is proof enough: only a card that
    /// was withdrawn is ever named.
    ///
    /// An answer that is out comes first, whatever names its card. If it has counted, the page stays with it, unless the computer
    /// says something else since, see [`finish`](Self::finish).
    pub fn leads_to(&self) -> Option<(&str, &Came)> {
        if self.transfer_rules() {
            return None;
        }
        let stays = match &self.stage {
            Stage::Sending { .. } | Stage::AtTheVault(_) => true,
            Stage::Settled => self.is_answered(),
            _ => false,
        };
        self.named_by().filter(|_| !stays)
    }

    fn named_by(&self) -> Option<(&str, &Came)> {
        let is_another_kind =
            (self.held.as_ref()).is_some_and(|held| held.card.terms.what.kind != Kind::Settings);
        self.newer.newest(&self.id).filter(|_| !is_another_kind)
    }

    fn is_answered(&self) -> bool {
        (self.held.as_ref()).is_some_and(|held| held.card.state == ApprovalState::Answered)
    }

    /// The page of the card that this one leads to, in place of this one. For the person it's the same page, so everything that was
    /// begun here has to be ended by now.
    pub fn goes_over(
        self,
        (id, came): (String, Came),
        unfinished: Option<Sent>,
        turn: &mut Turn,
    ) -> Self {
        let opening = Opening {
            computer: self.computer,
            id: id.clone(),
            card: Some(came),
            names: self.names,
            own_device: self.own_device,
        };
        let mut open = Self::new(opening, unfinished, turn);
        open.app_proof = self.app_proof;
        open.standing = self.standing;
        open.newer = self.newer;
        open.newer.go_over(self.id, &id);
        open.siblings = self.siblings;
        open.siblings.retain(|other| other.id != id);
        open.was_shown = self.was_shown;
        // Without it, somebody who comes from an old alert would read of a change that they haven't seen. And of a card that has
        // ended there's nothing to look at again.
        if self.was_shown && matches!(open.stage, Stage::Open) {
            open.line = Some(Line::Replaced);
        }
        open
    }

    // ---- What the person does ----

    /// Whether the person can have seen what this version shows.
    pub fn was_seen(&self, version: Version, turn: &Turn) -> bool {
        // The time alone can have opened the page again just now, before this very tap is looked at. The finger was then on a
        // page that said something else, for example that the device signs.
        let was_open =
            (self.face.as_ref()).is_some_and(|face| matches!(face.state, State::Open { .. }));
        matches!(self.stage, Stage::Open)
            && was_open
            && self.sealing.is_none()
            && self.version == version
            && turn.now.steady >= self.since.saturating_add(NEW)
    }

    pub fn pick(&mut self, version: Version, section: &str, thing: &str, on: bool, turn: &Turn) {
        if !self.was_seen(version, turn) {
            return;
        }
        if let Some(held) = &self.held
            && self
                .chosen
                .set(&held.card.terms.sections, section, thing, on)
        {
            self.lasting.is_ticked(turn.now.steady);
            self.armed = None;
            self.line = None;
        }
    }

    /// The group can replace ordinary buttons only when it represents every one of its options as offered here.
    pub fn shown_folders(&self, offers: &[Offer]) -> Option<&crate::FolderChoice> {
        let group = self.folder_choice.as_ref()?;
        group
            .offered
            .iter()
            .all(|folder| {
                offers
                    .iter()
                    .any(|offer| offer.id == folder.id && offer.signs.is_none())
            })
            .then_some(group)
    }

    pub fn choose_folder(&mut self, version: Version, option: &str, turn: &mut Turn) {
        if self.version != version || !matches!(self.state(), State::Open { .. } | State::Away) {
            return;
        }
        let Some(chosen) = self
            .shown_folders(&self.offers())
            .and_then(|group| {
                group
                    .offered
                    .iter()
                    .find(|folder| folder.id == option && **folder != group.chosen)
            })
            .cloned()
        else {
            return;
        };
        if let Some(group) = &mut self.folder_choice {
            group.chosen = chosen;
            self.choices = ChoicesVersion(turn.number());
            self.armed = None;
        }
    }

    /// The box for the project's other worktrees. The first of two taps was made on the page without this, so it's forgotten.
    pub fn tick(&mut self, version: Version, on: bool, turn: &Turn) {
        let is_offered = |held: &Held| {
            let always = held.card.terms.always.as_ref();
            always.is_some_and(|always| always.worktrees.is_some() && always.why_not().is_none())
        };
        if self.was_seen(version, turn)
            && self.has_worktrees != on
            && self.held.as_ref().is_some_and(is_offered)
        {
            self.has_worktrees = on;
            self.armed = None;
            self.line = None;
        }
    }

    /// What this option says about the project's other worktrees. `None` if it's no matter of that option or card.
    fn worktrees_for(&self, option: &str) -> Option<bool> {
        let card = &self.held.as_ref()?.card;
        let is_it = is_for_programs(card, card.option(option)?);
        card.terms
            .always
            .as_ref()
            .filter(|_| is_it)?
            .worktrees
            .as_ref()?;
        Some(self.has_worktrees)
    }

    pub fn tap(&mut self, tap: &Tap, turn: &mut Turn) -> Option<Sent> {
        let offer = self.tapped(tap, turn)?;
        if offer.allows && self.field().is_some() {
            // The final tap for a field has to carry the value, not just its size.
            return None;
        }
        if offer.signs.is_some() {
            return self.signs_a_choice(&offer, turn);
        }
        if offer.needs_check {
            self.check(offer, None, turn);
            return None;
        }
        self.send(&offer, None, None, turn)
    }

    fn tapped(&mut self, tap: &Tap, turn: &Turn) -> Option<Offer> {
        let is_as_chosen = self.choices == tap.choices || self.is_no_beside_ticks(&tap.option);
        if !self.was_seen(tap.version, turn) || !is_as_chosen {
            return None;
        }
        let offer = self.offer(&tap.option)?;
        if self.folder_choice.is_some()
            && self.shown_folders(&self.offers()).is_some_and(|group| {
                offer.id != group.chosen.id
                    && group.offered.iter().any(|folder| folder.id == offer.id)
            })
        {
            return None;
        }
        if !self.choice_was_seen(&offer, turn) {
            return None;
        }
        let was_armed = self.armed.take().is_some();
        self.line = None;
        if offer.takes_two_taps && !(was_armed && offer.is_armed) {
            self.arm(offer.id, turn);
            return None;
        }
        Some(offer)
    }

    fn field(&self) -> Option<&Definition> {
        if self.transfer_rules() {
            return None;
        }
        let card = &self.held.as_ref()?.card;
        (card.is_pending() && self.only_decline(card).is_none())
            .then_some(card.terms.field.as_ref())
            .flatten()
    }

    pub fn field_shown(&self) -> Option<Field> {
        let field = self.field()?;
        matches!(
            self.stage,
            Stage::Open | Stage::Checking { .. } | Stage::Sending { .. }
        )
        .then(|| {
            let requester = self
                .held
                .as_ref()
                .and_then(|held| held.card.requester_name.as_deref());
            field.shown(
                self.field_version,
                self.field_state,
                self.field_cleared,
                requester,
            )
        })
    }

    pub fn field_changed(&mut self, version: Version, bytes: usize) {
        if version == self.field_version
            && !self.is_in_back
            && matches!(self.stage, Stage::Open)
            && self.sealing.is_none()
            && let Some(field) = self.field()
        {
            self.field_state = field.state(bytes);
            self.field_bytes = bytes;
            self.field_cleared = false;
            if self.field_state != FieldState::Ready {
                self.armed = None;
            }
        }
    }

    pub fn clear_field(&mut self, turn: &mut Turn) {
        self.field_version = Version(turn.number());
        self.field_cleared |= self.field_state != FieldState::Empty;
        self.field_state = FieldState::Empty;
        self.field_bytes = 0;
        self.sealing = None;
    }

    pub fn submit(&mut self, tap: &Tap, turn: &mut Turn) -> Option<()> {
        if self.is_in_back || self.field().is_none() {
            return None;
        }
        let offer = self.tapped(tap, turn)?;
        if !offer.allows || offer.signs.is_some() {
            return None;
        }
        let round = self.held.as_ref()?.card.round;
        let what = self.field()?.request(&self.id, round, self.field_version)?;
        self.sealing = Some(Sealing {
            bytes: self.field_bytes,
            offer,
        });
        turn.act(Action::Seal(what));
        Some(())
    }

    pub fn sealed(
        &mut self,
        version: Version,
        sealed: Option<Sealed>,
        turn: &mut Turn,
    ) -> Option<Sent> {
        if version != self.field_version {
            return None;
        }
        let Sealing { bytes, offer } = self.sealing.take()?;
        let still_offered = self.offer(&offer.id);
        self.clear_field(turn);
        if !matches!(self.stage, Stage::Open) || self.field().is_none() {
            return None;
        }
        let mut current = still_offered?;
        current.needs_check |= offer.needs_check;
        let Some(sealed) = sealed.filter(|sealed| sealed.fits(bytes)) else {
            self.line = Some(Line::NotSent);
            return None;
        };
        if current.needs_check {
            self.check(current, Some(sealed), turn);
            None
        } else {
            self.send_with_field(&current, None, None, Some(sealed), turn)
        }
    }

    /// The offer for this option, if it can be tapped.
    pub fn offer(&self, option: &str) -> Option<Offer> {
        self.offers()
            .into_iter()
            .find(|offer| offer.id == option && offer.is_ready)
    }

    pub fn offers(&self) -> Vec<Offer> {
        self.offers_with(true)
    }

    /// `with_ticks` is false for what in them belongs to the card alone, and not to what is ticked just now.
    fn offers_with(&self, with_ticks: bool) -> Vec<Offer> {
        if self.transfer_rules() && !self.transfer_declines() || self.key_is_not_listed() {
            return Vec::new();
        }
        let armed = self.armed.as_ref().map(|armed| armed.option.as_str());
        let card = (self.held.iter()).map(|held| &held.card);
        let mut offers: Vec<Offer> = card
            .filter(|card| card.is_pending())
            .flat_map(|card| {
                let mut offers = offers(card, self.only_decline(card), &self.chosen, armed);
                for offer in &mut offers {
                    self.adds_what_it_signs(card, offer, with_ticks);
                    offer.needs_check |= offer.allows && self.presence_required_for(card);
                }
                offers
            })
            .collect();
        // While an answer is on its way, they only stand there.
        let is_open = !matches!(self.stage, Stage::Sending { .. });
        if is_open && self.to_read().is_some() && !self.text.allows_a_yes() {
            if matches!(self.text, Text::Failed { .. }) {
                offers.retain(|offer| !offer.allows);
            }
            for offer in offers.iter_mut().filter(|offer| offer.allows) {
                offer.is_ready = false;
                // The text comes first, and the page has a sentence of its own for it.
                offer.waits_for_the_end = false;
            }
        }
        if matches!(self.stage, Stage::Open)
            && self.field().is_some()
            && self.field_state != FieldState::Ready
        {
            for offer in offers.iter_mut().filter(|offer| offer.allows) {
                offer.is_ready = false;
            }
        }
        offers
    }

    // ---- The text to read first ----

    /// The text that belongs to the card, as long as an answer can still come of it.
    fn to_read(&self) -> Option<&Marker> {
        if self.transfer_rules() {
            return None;
        }
        let card = &self.held.as_ref()?.card;
        let is_there = card.is_pending()
            && matches!(
                self.stage,
                Stage::Looking(_)
                    | Stage::Open
                    | Stage::Checking { .. }
                    | Stage::Signing(_)
                    | Stage::Sending { .. }
            );
        card.terms.to_read.as_ref().filter(|_| is_there)
    }

    pub fn to_read_shown(&self) -> Option<ToRead> {
        self.to_read().map(|marker| ToRead {
            label: marker.shown_label(),
            is: self.text.shown(),
        })
    }

    /// Whatever was read of it doesn't count any more, and neither does the first of two taps that followed.
    fn forget_the_text(&mut self) {
        if !matches!(self.text, Text::Wanted) {
            self.text = Text::Wanted;
            self.armed = None;
        }
    }

    pub fn text_came(&mut self, number: TextId, end: TextEnd, turn: &mut Turn) {
        if !matches!(&self.text, Text::Opening { number: its, .. } if *its == number) {
            return;
        }
        let Some(marker) = self.to_read() else {
            return;
        };
        self.text = match Opened::read(number, end, marker) {
            Opened::Text(text, challenge) => {
                turn.act(Action::ShowText(Box::new(text)));
                Text::Here {
                    number,
                    challenge: Some(challenge),
                    was_read: false,
                }
            }
            Opened::Refused(code) => {
                if reply::is_about_the_card(&code) {
                    self.want(turn);
                }
                Text::Failed {
                    can_try_again: code != "elicitation_operator_required",
                }
            }
            Opened::Unfit => Text::Failed {
                can_try_again: true,
            },
        };
    }

    /// The screen says that the end of this text was on it.
    pub fn text_was_read(&mut self, text: TextId) {
        if let Text::Here {
            number, was_read, ..
        } = &mut self.text
            && *number == text
        {
            *was_read = true;
        }
    }

    /// The text is here only as long as its computer is: without the connection, nobody can say whether the card still waits.
    ///
    /// Not during a check or a signature: the challenge belongs to the device and not to the connection, and the yes may still go out with the next
    /// one, as any other.
    pub fn connection_ended(&mut self) {
        if !matches!(self.stage, Stage::Checking { .. } | Stage::Signing(_)) {
            self.forget_the_text();
        }
    }

    /// Opens the text when somebody can read it, and drops it when nobody is there or it's of no use any more.
    fn text_goes_on(&mut self, turn: &mut Turn) {
        // the device’s prompt for the check stands before the app, and right after it the yes needs the challenge.
        let is_away =
            self.is_in_back && !matches!(self.stage, Stage::Checking { .. } | Stage::Signing(_));
        if self.to_read().is_none() || is_away {
            return self.forget_the_text();
        }
        if !matches!(self.stage, Stage::Open) {
            return;
        }
        if let Text::Here {
            challenge: None, ..
        } = self.text
        {
            // A yes went out with it and has allowed nothing. What the computer has now may be another text.
            self.forget_the_text();
        }
        if matches!(self.text, Text::Wanted) {
            let number = TextId(turn.number());
            let until = turn.after(READING);
            let call = calls::open_text(&self.computer, &self.id, turn.draws);
            turn.act(Action::OpenText(number, call));
            turn.has_come(until);
            self.text = Text::Opening { number, until };
        }
    }

    /// Why there's no yes to this card, if there is none.
    pub fn only_decline(&self, card: &Card) -> Option<OnlyDecline> {
        if self.app_proof == crate::AppProof::NotProven
            && card.terms.what.kind == Kind::SandboxEscape
        {
            return Some(OnlyDecline::AppNotProven);
        }
        // Without the computer's name the page can't say where a yes would count.
        let is_nameless = is_blank(&self.names.computer);
        (card.terms.only_decline).or(is_nameless.then_some(OnlyDecline::NoComputerName))
    }

    pub fn proof_from(&mut self, computer: &str, proof: crate::AppProof, turn: &mut Turn) {
        if self.computer != computer || self.app_proof == proof {
            return;
        }
        self.app_proof = proof;
        if proof == crate::AppProof::NotProven
            && self
                .held
                .as_ref()
                .is_some_and(|held| held.card.terms.what.kind == Kind::SandboxEscape)
        {
            self.armed = None;
            self.end_prompt(turn);
        }
    }

    /// Its computer has said how this phone's key stands there.
    pub fn key_stands(&mut self, computer: &str, standing: Standing, turn: &mut Turn) {
        if self.computer != computer || self.standing == standing {
            return;
        }
        let last = self.key_note();
        self.standing = standing;
        if self.key_is_not_listed() {
            // What was begun would come to nothing, and the page says why.
            self.end_prompt(turn);
            self.line = self.line.take().filter(is_about_the_request);
        }
        if self.key_note() != last {
            // The first of two taps was made on a page that said something else.
            self.armed = None;
        }
    }

    pub fn presence_required_for(&self, card: &Card) -> bool {
        self.presence_required_in == Some(card.round)
    }

    // ---- The check ----

    fn check(&mut self, offer: Offer, sealed: Option<Sealed>, turn: &mut Turn) {
        let Some(question) = self.question() else {
            return;
        };
        let is_for_programs = (self.held.as_ref())
            .and_then(|held| Some(is_for_programs(&held.card, held.card.option(&offer.id)?)))
            .unwrap_or(false);
        let about = if is_for_programs {
            CheckAbout::Programs {
                with_worktrees: self.worktrees_for(&offer.id).unwrap_or(false),
            }
        } else {
            CheckAbout::TheCard
        };
        let number = CheckId(turn.number());
        turn.act(Action::Check(Check {
            number,
            question,
            who: self.who(),
            place: self.place(),
            option: offer.label,
            about,
        }));
        self.stage = Stage::Checking {
            check: number,
            option: offer.id,
            sealed,
        };
    }

    /// Closes the device’s prompt, because what it was opened for isn't there any more. Signatures that were given already are
    /// thrown away.
    pub fn end_prompt(&mut self, turn: &mut Turn) {
        match &self.stage {
            Stage::Checking { check, .. } => turn.act(Action::EndCheck(*check)),
            Stage::Signing(ceremony) => {
                if !matches!(ceremony.step, crate::signing::Step::TransferRecheck { .. }) {
                    turn.act(Action::EndSign(ceremony.sign));
                }
                self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
            }
            _ => return,
        }
        self.stage = Stage::Open;
    }

    /// Notes the first of two taps on this option or length.
    pub fn arm(&mut self, option: String, turn: &Turn) {
        self.armed = Some(Armed {
            option,
            until: turn.after(ARMED),
        });
    }

    /// Forgets the first of two taps, and says whether there was one on this.
    pub fn disarm(&mut self, option: &str) -> bool {
        (self.armed.take()).is_some_and(|armed| armed.option == option)
    }

    pub fn forget_the_first_tap(&mut self) {
        self.armed = None;
    }

    pub fn is_armed(&self, option: &str) -> bool {
        (self.armed.as_ref()).is_some_and(|armed| armed.option == option)
    }

    /// the device’s check has ended, at this moment.
    pub fn checked(
        &mut self,
        number: CheckId,
        end: Checked,
        at: Millis,
        turn: &mut Turn,
    ) -> Option<Sent> {
        let Stage::Checking { check, option, .. } = &self.stage else {
            return None;
        };
        if *check != number {
            return None;
        }
        // A changed card would have ended the check. So this is still the option that the person tapped.
        let offer = self.offer(option);
        let Stage::Checking { sealed, .. } = std::mem::replace(&mut self.stage, Stage::Open) else {
            return None;
        };
        if sealed.is_some() {
            self.clear_field(turn);
        }
        self.line = match end {
            Checked::Verified if is_recent(at, turn.now.steady) => {
                return self.send_with_field(
                    &offer.filter(|offer| offer.allows)?,
                    Some(at),
                    None,
                    sealed,
                    turn,
                );
            }
            // The person's word is too old by now, and they can give it again.
            Checked::Verified | Checked::Cancelled => Some(Line::NothingApproved),
            Checked::NotPossible(why) => Some(Line::NoCheck(why)),
        };
        None
    }

    // ---- The answer ----

    /// Sends an answer to an ordinary card, or the no to one whose yes is a signature. `verified` is the moment at which the device
    /// has checked the person for it. `signature` is the one that a choice takes, and without it such a choice doesn't go out.
    pub fn send(
        &mut self,
        offer: &Offer,
        verified: Option<Millis>,
        signature: Option<Signature>,
        turn: &mut Turn,
    ) -> Option<Sent> {
        self.send_with_field(offer, verified, signature, None, turn)
    }

    fn send_with_field(
        &mut self,
        offer: &Offer,
        verified: Option<Millis>,
        signature: Option<Signature>,
        sealed: Option<Sealed>,
        turn: &mut Turn,
    ) -> Option<Sent> {
        if offer.pale.is_some() || offer.signs.is_some() != signature.is_some() {
            return None;
        }
        let has_text = self.to_read().is_some();
        let held = self.held.as_ref()?;
        if let Some(signed) = &held.card.signed {
            // Without a signature only the no can go out.
            let members = signed.card.decline().filter(|_| !offer.allows)?;
            let call = calls::signed_answer(&self.computer, members, turn.draws);
            if let Some(transfer) = held.card.transfer() {
                let digest = transfer.statement_sha256.clone();
                let until = turn.now.steady.checked_add(SENDING)?;
                let until = self
                    .transfer
                    .expiry
                    .map_or(until, |expiry| expiry.min(until));
                turn.now.steady.checked_add(NO_END)?;
                let mut sent =
                    self.answer_until((call, false), &offer.id, None, None, until, turn)?;
                sent.transfer = Some(TransferSend::Decline(digest));
                self.sent = Some(sent.clone());
                return Some(sent);
            }
            let end = held.end;
            return self.goes_out(call, &offer.id, None, None, end, turn);
        }
        let option = held.card.option(&offer.id)?;
        if (offer.allows && held.card.terms.field.is_some()) != sealed.is_some() {
            return None;
        }
        if offer.needs_check && verified.is_none() {
            return None;
        }
        let terms = &held.card.terms;
        let selections = (offer.allows && !terms.sections.is_empty())
            .then(|| self.chosen.selections(&terms.sections));
        let asks = held.card.asks_for_presence(option)
            || (offer.allows && self.presence_required_for(&held.card));
        let end = held.end;
        let is_signed = signature.is_some();
        let is_tapped = signature.as_ref().is_some_and(|its| its.is_tapped);
        // The computer checks the signature in place of the device's word.
        let is_verified = verified.is_some() && asks && !is_signed;
        let picks = selections.clone().zip(terms.digest.clone());
        let worktrees = self.worktrees_for(&offer.id);
        let challenge = match offer.allows && has_text {
            // Without it the text wasn't read to its end, and there's no yes.
            true => Some(self.text.take_challenge()?),
            false => None,
        };
        let beside = Beside {
            picks,
            is_verified,
            worktrees,
            challenge,
            signature: signature.map(|its| its.members),
            sealed: sealed
                .zip(terms.field.as_ref())
                .map(|(sealed, field)| (held.card.round, field.id.clone(), sealed)),
        };
        let has_input = beside.sealed.is_some();
        let call = calls::answer(&self.computer, &self.id, &offer.id, beside, turn.draws);
        let repeat = has_input.then(|| call.clone());
        let mut sent = self.goes_out_with(
            (call, has_input),
            &offer.id,
            selections,
            verified,
            end,
            turn,
        )?;
        sent.allows = offer.allows;
        sent.is_verified = verified.is_some();
        sent.is_signed = is_signed;
        sent.is_tapped = is_tapped;
        sent.with_worktrees = worktrees.unwrap_or(false);
        self.sent = Some(sent.clone());
        if let Some(call) = repeat {
            let until = self.answer_deadline(verified, end, turn);
            self.repeat_field = Some(RepeatField {
                number: sent.number,
                call,
                reading: self.reading_number,
                until,
                verified,
            });
        }
        Some(sent)
    }

    /// The one place from which an answer goes to the card's computer. `verified` is the moment at which the device has checked
    /// the person, for this answer or for its signature. Such an answer waits only shortly for the computer, and none waits
    /// longer than until `end`.
    pub fn goes_out(
        &mut self,
        call: Call,
        option: &str,
        selections: Option<BTreeMap<String, Vec<String>>>,
        verified: Option<Millis>,
        end: End,
        turn: &mut Turn,
    ) -> Option<Sent> {
        self.goes_out_with((call, false), option, selections, verified, end, turn)
    }

    fn answer_deadline(&self, verified: Option<Millis>, end: End, turn: &Turn) -> Millis {
        let mut until = match verified {
            Some(at) => at.saturating_add(VERIFIED).min(turn.after(VERIFIED)),
            None => turn.after(SENDING),
        };
        if let End::At(end) = end {
            until = until.min(end);
        }
        until
    }

    fn goes_out_with(
        &mut self,
        (call, sealed): (Call, bool),
        option: &str,
        selections: Option<BTreeMap<String, Vec<String>>>,
        verified: Option<Millis>,
        end: End,
        turn: &mut Turn,
    ) -> Option<Sent> {
        let until = self.answer_deadline(verified, end, turn);
        self.answer_until((call, sealed), option, selections, verified, until, turn)
    }

    fn answer_until(
        &mut self,
        (call, sealed): (Call, bool),
        option: &str,
        selections: Option<BTreeMap<String, Vec<String>>>,
        verified: Option<Millis>,
        until: Millis,
        turn: &mut Turn,
    ) -> Option<Sent> {
        if until <= turn.now.steady {
            return None;
        }
        if !sealed && self.field().is_some() {
            self.clear_field(turn);
        }
        let number = AnswerId(turn.number());
        turn.act(Action::Answer {
            number,
            call,
            until,
            sealed,
            sealed_after_check: sealed && verified.is_some(),
        });
        self.stage = Stage::Sending {
            answer: number,
            option: option.to_owned(),
            until: turn.after(NO_END),
            is_overdue: false,
        };
        let sent = Sent {
            number,
            computer: self.computer.clone(),
            id: self.id.clone(),
            round: self.held.as_ref()?.card.round,
            option: option.to_owned(),
            allows: false,
            selections,
            with_worktrees: false,
            to: (self.held.as_ref()).and_then(|held| {
                let choice = held.card.option(option)?;
                Some(Box::new((held.card.terms.what.clone(), choice.clone())))
            }),
            is_verified: verified.is_some(),
            is_signed: false,
            is_tapped: false,
            is_repeat: false,
            sealed_reading: sealed.then_some(self.reading_number),
            transfer: None,
            is_for_settings: self.held.as_ref()?.card.terms.what.kind == Kind::Settings,
            dispatch_blocked: false,
        };
        self.sent = Some(sent.clone());
        Some(sent)
    }

    /// Whether the card still asks what `sent` answers, as far as this page knows.
    pub fn may_leave(&self, sent: &Sent) -> bool {
        if self.is_spoiled {
            return false;
        }
        if sent.sealed_reading.is_some() {
            // A page that was opened anew has none here, so what was typed on the last one stays where it is.
            let own = self.sent.as_ref().and_then(|own| own.sealed_reading);
            return self.is_sending(sent)
                && own == Some(self.reading_number)
                && self.field().is_some();
        }
        // A page that was opened anew may not have read its card yet.
        self.held.as_ref().is_none_or(|held| {
            held.card.is_pending() && held.card.round == sent.round && sent.is_to(&held.card)
        })
    }

    pub fn repeat_field(&mut self, sent: &Sent, end: &Answered, turn: &mut Turn) -> Option<Sent> {
        let repeat = self
            .repeat_field
            .take_if(|repeat| repeat.number == sent.number)?;
        if !matches!(end, Answered::NotKnown(None))
            || !self.may_leave(sent)
            || self.reading_number != repeat.reading
        {
            return None;
        }
        let end = self.held.as_ref()?.end;
        let until = self
            .answer_deadline(repeat.verified, end, turn)
            .min(repeat.until);
        let mut next = self.answer_until(
            (repeat.call, true),
            &sent.option,
            sent.selections.clone(),
            repeat.verified,
            until,
            turn,
        )?;
        next.is_repeat = true;
        next.allows = sent.allows;
        self.sent = Some(next.clone());
        Some(next)
    }

    /// The end of an answer that was sent for this card.
    pub fn answered(&mut self, sent: &Sent, end: Answered, turn: &mut Turn) {
        let (meaning, age) = match end {
            Answered::Answered(bytes, age) => (reply::answered(&bytes), age),
            Answered::Refused { code, message } => {
                let age = Age {
                    asked: turn.now.steady,
                    clock_ahead: None,
                };
                (reply::refused(&code, None, reply::section(&message)), age)
            }
            Answered::NotSent => {
                self.lasting.forgets_the_signature();
                if sent.is_repeat {
                    self.doubt(sent, turn);
                } else {
                    self.reopen(sent, Line::NotSent, turn);
                }
                return;
            }
            Answered::NotKnown(came) => {
                let card = came.filter(|came| came.computer == self.computer);
                match card.and_then(|came| Some((self.read(&came.card)?, came.age))) {
                    // A copy from before the round that was answered says nothing of the answer.
                    Some((card, _)) if card.round < sent.round => self.doubt(sent, turn),
                    // It was asked for before a list came without the card. That the card still waits, it can't say any more.
                    Some((card, age))
                        if card.is_pending()
                            && (self.missing_since).is_some_and(|since| age.asked < since) =>
                    {
                        self.doubt(sent, turn);
                    }
                    Some((card, age)) => {
                        self.hold(card, age, turn);
                        self.reopen(sent, Line::NotAnswered, turn);
                    }
                    None => self.doubt(sent, turn),
                }
                return;
            }
        };
        // Only after these two it may have arrived, or the computer wants the same once more.
        if !matches!(meaning, Meaning::NotKnown | Meaning::Nothing) {
            self.lasting.forgets_the_signature();
        }
        match meaning {
            Meaning::Recorded { card, is_new } => match self.read_in_a_reply(&card) {
                Some(card) if !card.is_pending() => {
                    // An answer to an earlier round can still come when the next one is on the page already.
                    let is_last = (self.sent.as_ref()).is_some_and(|it| it.number == sent.number);
                    self.is_ours |= is_new
                        && is_last
                        && card.answer.choice.as_deref() == Some(sent.option.as_str());
                    self.hold(card, age, turn);
                }
                _ => self.doubt(sent, turn),
            },
            Meaning::Conflict(card) => match card.and_then(|card| self.read_in_a_reply(&card)) {
                Some(card) if !card.is_pending() => self.hold(card, age, turn),
                _ => self.doubt(sent, turn),
            },
            Meaning::Changed(card) => {
                let line = match self.to_read() {
                    Some(_) => Line::TextChanged,
                    None => Line::Changed,
                };
                self.refused(sent, card, age, line, turn);
            }
            Meaning::NoPresence(card) => {
                // The computer says the same when nobody has checked who it is and when the device can't prove that it runs
                // the genuine app. After a check it can only be the device, and another try would end the same way.
                let line = if sent.is_tapped {
                    Line::NothingApproved
                } else if sent.is_signed {
                    Line::Signed(SignedLine::NotVerified)
                } else if sent.is_verified {
                    not_accepted(sent)
                } else if sent.allows && self.is_sending(sent) {
                    self.presence_required_in = Some(sent.round);
                    Line::ConfirmationNowNeeded
                } else {
                    Line::NothingApproved
                };
                self.refused(sent, card, age, line, turn);
            }
            Meaning::NotOffered(card) => {
                // It's the same code when something about the signature isn't right, and then the option is still there.
                let is_the_tap = sent.is_tapped && self.takes_no_tap;
                let line = match is_the_tap {
                    true => Line::NothingApproved,
                    false => Line::NotOffered,
                };
                self.refused(sent, card, age, line, turn);
            }
            Meaning::ReadAgain(card) => self.refused(sent, card, age, Line::NotAnswered, turn),
            Meaning::WrongChoices { section, card } => {
                let line = section.filter(|key| self.has_section(key));
                let line = line.map_or(Line::NotAnswered, |section| Line::WrongChoices { section });
                self.refused(sent, card, age, line, turn);
            }
            Meaning::FonsoDecides => self.gone(sent, Gone::FonsoDecides, turn),
            Meaning::NotThere => self.gone(sent, Gone::NotThere, turn),
            Meaning::PhoneNotAccepted => self.reopen(sent, Line::PhoneNotAccepted, turn),
            Meaning::YesNotAccepted => self.reopen(sent, not_accepted(sent), turn),
            Meaning::Nothing => self.reopen(sent, Line::NotAnswered, turn),
            Meaning::Over => {
                if self.is_sending(sent) {
                    self.stage = Stage::Over;
                    self.want(turn);
                }
            }
            Meaning::NotKnown => self.doubt(sent, turn),
        }
    }

    fn is_sending(&self, sent: &Sent) -> bool {
        matches!(&self.stage, Stage::Sending { answer, .. } if *answer == sent.number)
    }

    pub fn has_section(&self, key: &str) -> bool {
        (self.held.iter()).any(|held| {
            let mut sections = held.card.terms.sections.iter();
            sections.any(|section| section.key == key)
        })
    }

    /// The options come back, if the card hasn't ended meanwhile.
    fn reopen(&mut self, sent: &Sent, line: Line, turn: &Turn) {
        if !self.is_sending(sent) {
            return;
        }
        if self.held.is_some() && !self.is_spoiled {
            self.open_with(Some(line));
            return;
        }
        self.stage = Stage::Looking(if self.held.is_some() {
            Why::Doubtful
        } else {
            // The page was opened while the answer was on its way.
            Why::NotThereYet
        });
        self.line = Some(line);
        self.want(turn);
    }

    /// The options come back, with what has happened. That the card is another one is more important than that an answer
    /// didn't arrive, and less than why the computer didn't take it.
    pub fn open_with(&mut self, line: Option<Line>) {
        self.stage = Stage::Open;
        let line = line.filter(|line| !self.key_is_not_listed() || is_about_the_request(line));
        let change = self.change_line.take();
        let gives_way = matches!(
            line,
            None | Some(Line::Changed | Line::NotSent | Line::NotAnswered)
        );
        self.line = if change.is_some() && gives_way {
            change
        } else {
            line
        };
    }

    /// The computer has recorded nothing and has said why. If it hasn't sent the card along, it's read before anything can
    /// be tapped, because the one on the page was just refused.
    fn refused(&mut self, sent: &Sent, card: Option<Json>, age: Age, line: Line, turn: &mut Turn) {
        match card.and_then(|card| self.read_in_a_reply(&card)) {
            Some(card) => {
                self.hold(card, age, turn);
                self.reopen(sent, line, turn);
                if self.has_no_yes_before_a_reading() {
                    // A reading may have failed before. The computer is there now, since it has just answered.
                    self.want(turn);
                }
            }
            None if self.is_sending(sent) => {
                self.stage = Stage::Looking(Why::Doubtful);
                self.line = Some(line);
                self.want(turn);
            }
            None => {}
        }
    }

    fn doubt(&mut self, sent: &Sent, turn: &mut Turn) {
        if self.is_sending(sent) {
            self.stage = Stage::Looking(Why::NotKnown);
            self.want(turn);
        }
    }

    fn gone(&mut self, sent: &Sent, why: Gone, turn: &Turn) {
        if self.is_sending(sent) {
            self.stage = Stage::Gone(why, turn.now.steady);
        }
    }

    // ---- What comes from the computer ----

    /// Reads a card that has to be this one.
    fn read(&self, raw: &Json) -> Option<Card> {
        Card::read(raw, &self.names.computers).filter(|card| card.id == self.id)
    }

    /// The same for a card inside the reply to an answer. That one never says what its computer takes, and a missing word would
    /// look like that of an old computer.
    pub fn read_in_a_reply(&self, raw: &Json) -> Option<Card> {
        let mut card = self.read(raw)?;
        card.says_nothing_of_a_list();
        Some(card)
    }

    pub fn came(&mut self, came: &Came, turn: &mut Turn) {
        if came.computer != self.computer || card::id_of(&came.card).as_ref() != Some(&self.id) {
            if !self.transfer_rules()
                && came.computer == self.computer
                && let Some(newer) = Object::read(&came.card).and_then(|card| Newer::read(&card))
            {
                self.newer.hears(newer, came.clone());
            }
            return;
        }
        if self.transfer_rules() || phone_signed::is_recovery_transfer(&came.card) {
            self.transfer_notice(self.read(&came.card), came.age, turn);
            return;
        }
        match self.read(&came.card) {
            Some(card) => {
                self.hold(card, came.age, turn);
                self.ticks_may_mean_another_key(turn);
            }
            None => self.unreadable(came.age, turn),
        }
    }

    pub fn listed(&mut self, listed: &Listed, turn: &mut Turn) {
        if listed.computer != self.computer {
            return;
        }
        let mut row = None;
        self.siblings.clear();
        for raw in &listed.cards {
            let Some(card) = Object::read(raw) else {
                continue;
            };
            if card::id_in(&card).as_ref() == Some(&self.id) {
                row = Some(raw);
                continue;
            }
            if self.transfer_rules() {
                continue;
            }
            self.siblings.extend(Sibling::read(&card));
            if let Some(newer) = Newer::read(&card) {
                let came = Came {
                    computer: listed.computer.clone(),
                    card: raw.clone(),
                    age: listed.age,
                };
                self.newer.hears(newer, came);
            }
        }
        if let Some(raw) = row {
            self.missing_since = None;
            if self.listed.as_ref().map(|row| row.0.as_str()) != Some(raw.get()) {
                self.listed = Some(ListedRow(raw.get().to_owned()));
                let came = Came {
                    computer: listed.computer.clone(),
                    card: raw.clone(),
                    age: listed.age,
                };
                self.came(&came, turn);
            }
            return;
        }
        self.listed = None;
        if self.transfer_rules() {
            self.transfer_missing_from_list(listed.age, turn);
            return;
        }
        let is_news = (self.held.as_ref()).is_none_or(|held| listed.age.asked >= held.asked);
        // A reading that is on its way began before this list. That the card still waits, it can't say any more. Only the first list
        // without the card counts here: with a slow connection, no reading would ever be new enough otherwise.
        if is_news
            && self.missing_since.is_none()
            && self.reading.is_some()
            && matches!(self.stage, Stage::Looking(_))
        {
            self.want(turn);
        }
        if is_news {
            self.missing_since.get_or_insert(listed.age.asked);
        }
        if is_news && matches!(self.stage, Stage::Sending { .. } | Stage::AtTheVault(_)) {
            self.is_spoiled = true;
        }
        // It has most likely ended, and only the card says how. Until it's read, nothing can be tapped.
        if is_news
            && matches!(
                self.stage,
                Stage::Open | Stage::Checking { .. } | Stage::Signing(_)
            )
        {
            self.end_prompt(turn);
            self.stage = Stage::Looking(Why::Doubtful);
            self.want(turn);
        }
    }

    /// Takes a card over, if nothing newer is known.
    pub fn hold(&mut self, card: Card, age: Age, turn: &mut Turn) {
        // Nothing is from later than now. If it said so, no reading could ever be newer.
        let age = Age {
            asked: age.asked.min(turn.now.steady),
            ..age
        };
        let is_older = (self.held.as_ref()).is_some_and(|held| age.asked < held.asked);
        if self.transfer_rules() || card.transfer().is_some() {
            self.transfer_notice(Some(card), age, turn);
            return;
        }
        if card.terms.what.kind.own_page().is_some() {
            return self.is_shown_elsewhere(card, age, turn);
        }
        // The settings are filed again under the same id when the last approval of them came to nothing. That's another
        // request, and it needs an answer of its own. It's the only thing that opens a page again whose card has ended.
        let mut is_new_round = false;
        if card.terms.what.kind == Kind::Settings
            && let Some(known) = self.round()
        {
            if card.round < known {
                return;
            }
            is_new_round = card.round > known;
        }
        let gives_way = matches!(self.stage, Stage::GivingWay { .. });
        let was_signing = matches!(self.stage, Stage::Signing(_));
        if is_new_round {
            self.end_prompt(turn);
            // Whatever was sent was for the last round.
            self.sent = None;
            self.is_ours = false;
        } else if gives_way && card.is_pending() {
            // An old reading. The card has ended.
            return;
        } else if (self.held.as_ref()).is_some_and(|held| !held.card.is_pending()) {
            // An end is an end. Only what became of it can still come.
            let is_news = (self.held.as_ref())
                .is_some_and(|held| held.card.answer.execution.is_none() || !is_older);
            if card.is_pending() || !is_news {
                return;
            }
        } else if card.is_pending() && is_older {
            return;
        }
        self.is_refused = false;
        let has_ended = (self.held.as_ref()).is_some_and(|held| !held.card.is_pending());
        if card.state == ApprovalState::Withdrawn
            && card.terms.what.kind == Kind::Settings
            && (!has_ended || is_new_round)
        {
            match &mut self.stage {
                Stage::GivingWay { end, .. } => **end = (card, age),
                _ => self.gives_way(card, age, turn),
            }
            return;
        }
        self.takes_over(card, age, is_new_round, was_signing, turn);
    }

    /// The change of settings that was open was withdrawn. The newer one mostly comes right behind it, so nothing is said yet.
    fn gives_way(&mut self, card: Card, age: Age, turn: &mut Turn) {
        let had_buttons = self.held.is_some()
            && matches!(
                self.stage,
                Stage::Open
                    | Stage::Signing(_)
                    | Stage::Sending {
                        is_overdue: false,
                        ..
                    }
            );
        self.end_prompt(turn);
        self.armed = None;
        self.line = None;
        self.stage = Stage::GivingWay {
            until: turn.after(FOR_THE_NEWER),
            end: Box::new((card, age)),
            had_buttons,
        };
    }

    /// The card has a page of its own, whatever has become of it. This one is over with that: nothing more is read, and nobody taps here.
    fn is_shown_elsewhere(&mut self, card: Card, age: Age, turn: &mut Turn) {
        if matches!(self.stage, Stage::HasItsOwnPage) {
            return;
        }
        self.end_prompt(turn);
        (self.armed, self.line) = (None, None);
        (self.wanted, self.look_again_at) = (None, None);
        self.held = Some(Held {
            card,
            asked: age.asked,
            end: End::Never,
            continue_until: None,
            awaits_report_until: None,
        });
        self.stage = Stage::HasItsOwnPage;
    }

    /// Holds this card in place of the last one, and says what that means for the page.
    fn takes_over(
        &mut self,
        card: Card,
        age: Age,
        is_new_round: bool,
        was_signing: bool,
        turn: &mut Turn,
    ) {
        let served = card.times.served;
        let mut end = time::end(card.times.expires, served, self.disproved, age, turn.now);
        let mut continue_until = time::waits_until(card.times.block_until, served, age, turn.now);
        let mut awaits_report_until =
            time::waits_until(card.times.awaits_execution_until, served, age, turn.now);
        let mut has_changed = false;
        let mut is_told = true;
        let mut change = Line::Changed;
        let is_first = self.held.is_none();
        if let Some(held) = &self.held {
            has_changed = !held.card.is_same(&card);
            if has_changed
                && card.is_pending()
                && held.card.is_same_beside_picks(&card)
                && let Some(lost) = self
                    .chosen
                    .gone(&held.card.terms.sections, &card.terms.sections)
            {
                change = lost;
            }
            // The new text of a card about a sign-in simply takes the place of the old one.
            is_told = !(held.card.changes_in_place() && card.changes_in_place());
            if let (End::At(shown), End::At(new)) = (held.end, end)
                && held.card.times.expires == card.times.expires
            {
                end = End::At(time::settled(shown, new));
            }
            if let (Some(shown), Some(new)) = (held.continue_until, continue_until) {
                continue_until = Some(time::settled(shown, new));
            }
            if let (Some(shown), Some(new)) = (held.awaits_report_until, awaits_report_until) {
                awaits_report_until = Some(time::settled(shown, new));
            }
        }
        if card.is_pending() {
            self.chosen = self.chosen.carried(&card.terms.sections);
        }
        // Once the card has caught up with the refusal, its own setting can be trusted to change again.
        if card.require_presence || is_new_round {
            self.presence_required_in = None;
        }
        let is_pending = card.is_pending();
        // The line below the field says who can open what is typed there. It was typed for the one who stood there.
        let is_for_another = (self.held.as_ref())
            .is_some_and(|held| held.card.requester_name != card.requester_name);
        if has_changed || is_for_another || !is_pending {
            self.clear_field(turn);
            self.repeat_field = None;
        }
        if has_changed || self.held.is_none() {
            self.reading_number = self.reading_number.wrapping_add(1);
            self.vault_refused = None;
            // It was ticked for other programs or other folders.
            self.has_worktrees = false;
            self.lasting.starts_over();
            self.forget_the_text();
        }
        if let Some(word) = card.takes_a_list() {
            self.takes_a_list = Some(word);
        }
        self.own = card.signed.as_ref().map(|signed| match self.own.take() {
            Some(own) if !has_changed => own.carried(&signed.card),
            _ => Own::new(&signed.card, turn.now.steady),
        });
        self.folder_choice = turn
            .draws
            .folder_choice
            .then(|| crate::FolderChoice::for_card(&card, self.folder_choice.as_ref()))
            .flatten();
        self.held = Some(Held {
            card,
            asked: age.asked,
            end,
            continue_until,
            awaits_report_until,
        });
        if !is_pending {
            if self.vault_has_the_word() {
                return;
            }
            self.end_prompt(turn);
            self.armed = None;
            self.line = None;
            self.stage = Stage::Settled;
            return;
        }
        self.is_spoiled = false;
        if is_new_round {
            self.armed = None;
            self.change_line = None;
            if !was_signing {
                self.line = Some(if self.is_unverified() {
                    Line::Signed(SignedLine::NotVerified)
                } else {
                    Line::Changed
                });
            }
            self.stage = Stage::Open;
            return;
        }
        // Somebody who said yes on another device, or before the app was started, has to learn why the same is asked again.
        if is_first && self.is_unverified() {
            self.line = Some(Line::Signed(SignedLine::NotVerified));
        }
        // The same card can lose its yes, too, when its computer doesn't take one signature for several things any more.
        let has_lost_its_yes =
            self.own.is_some() && !self.offers_a_yes() || self.has_lost_the_choice();
        if has_changed || has_lost_its_yes {
            self.armed = None;
            self.end_prompt(turn);
        }
        if has_changed && is_told {
            if matches!(self.stage, Stage::Open | Stage::Over) {
                if !was_signing {
                    self.line = Some(change);
                }
            } else {
                self.change_line = Some(change);
            }
        }
        let opens = match &self.stage {
            Stage::Looking(why) => *why == Why::NotThereYet,
            Stage::Unreadable => true,
            Stage::Gone(_, since) => age.asked >= *since,
            // The end can move later. Then it isn't over.
            Stage::Over => !matches!(end, End::At(at) if at <= turn.now.steady),
            _ => false,
        };
        if opens {
            let line = self.line.take();
            self.open_with(line);
        }
    }

    /// The computer has sent something for this card that can't be read. What stands on the page may be wrong then, so
    /// nothing can be tapped any more.
    fn unreadable(&mut self, age: Age, turn: &mut Turn) {
        if (self.held.as_ref()).is_some_and(|held| age.asked < held.asked) {
            return;
        }
        match self.stage {
            Stage::Looking(Why::NotKnown) => self.has_failed = true,
            Stage::Settled | Stage::GivingWay { .. } | Stage::HasItsOwnPage => {}
            Stage::Sending { .. } | Stage::AtTheVault(_) => self.is_spoiled = true,
            _ => {
                self.end_prompt(turn);
                self.armed = None;
                self.stage = Stage::Unreadable;
            }
        }
    }

    // ---- Reading ----

    /// The card has to be read, beginning now or later. A reading that is under way began too early.
    pub fn want(&mut self, turn: &Turn) {
        if !self.transfer_rules() && matches!(self.stage, Stage::HasItsOwnPage) {
            return;
        }
        self.wanted = Some(turn.count);
        self.has_failed = false;
        self.look_again_at = None;
    }

    pub fn look_again(&mut self, turn: &Turn) {
        if self.transfer_rules() {
            self.want(turn);
            return;
        }
        let has_no_text = matches!(self.text, Text::Failed { .. });
        if has_no_text {
            self.forget_the_text();
        }
        self.asks_for_the_ticks_again(turn);
        if self.has_failed || has_no_text || self.is_read_at_each_look() {
            self.want(turn);
        }
    }

    pub fn was_read(&mut self, number: ReadId, end: Reading, turn: &mut Turn) -> Option<Sent> {
        if self.lasting.has_asked(number) {
            self.ticks_were_read(end, turn);
            return None;
        }
        let reading = self.reading.take_if(|reading| reading.number == number)?;
        let (raw, end) = match end {
            Reading::Answered(bytes, age) => {
                let raw = reply::body(&bytes);
                // A refusal is one also when it's handed in as the whole body.
                let end = match raw.as_ref().and_then(reply::refusal) {
                    Some(code) => Reading::Refused(code, age),
                    None => Reading::Answered(bytes, age),
                };
                (raw, end)
            }
            end => (None, end),
        };
        let first_transfer = raw.as_ref().is_some_and(|raw| {
            card::id_of(raw).as_ref() == Some(&self.id) && phone_signed::is_recovery_transfer(raw)
        });
        if self.transfer_rules() || first_transfer {
            if first_transfer
                && !self.transfer_rules()
                && self.wanted.is_some_and(|since| reading.begun >= since)
            {
                self.wanted = None;
            }
            return self.transfer_read(reading.transfer, raw, end, turn);
        }
        // One that began before the doubt says nothing about it.
        let is_enough = self.wanted.is_none_or(|since| reading.begun >= since);
        match end {
            Reading::Failed => self.has_failed = is_enough,
            Reading::Refused(code, age) if reply::is_not_there(&code) => {
                self.not_there(age, is_enough, turn);
            }
            Reading::Refused(code, _) => {
                self.has_failed = is_enough;
                self.is_refused = is_enough && reply::is_about_the_phone(&code);
            }
            Reading::Answered(_, age) => {
                let is_ours = (raw.as_ref().and_then(card::id_of)).is_some_and(|id| id == self.id);
                match raw.and_then(|raw| self.read(&raw)) {
                    Some(card) => {
                        self.is_read = true;
                        let has_clock = card.times.served.is_some();
                        let is_pending = card.is_pending();
                        self.hold(card, age, turn);
                        if is_enough {
                            self.wanted = None;
                            if is_pending {
                                self.still_waits(has_clock, turn);
                            }
                        }
                    }
                    // A reply about something else is no reply.
                    None if !is_ours => self.has_failed = is_enough,
                    None => {
                        if is_enough {
                            self.wanted = None;
                        }
                        self.unreadable(age, turn);
                    }
                }
            }
        }
        None
    }

    /// The computer has just said that the card still waits.
    fn still_waits(&mut self, has_clock: bool, turn: &mut Turn) {
        match self.stage {
            Stage::Looking(Why::NotKnown) => self.open_with(Some(Line::NotAnswered)),
            Stage::Looking(_) | Stage::Unreadable => {
                let line = self.line.take();
                self.open_with(line);
            }
            // The answer can still arrive, so that the card waits now settles nothing. It can be read again.
            Stage::Sending {
                is_overdue: true, ..
            } => self.has_failed = true,
            Stage::Over if has_clock => {
                // By its own clock it's over in this moment, so it will say so soon.
                self.look_again_at = Some(turn.after(LOOK_AGAIN));
            }
            Stage::Over => {
                // The phone's clock is wrong, and the computer's word counts. The options come back without a time.
                if let Some(held) = &mut self.held {
                    self.disproved = held.card.times.expires;
                    held.end = End::NotKnown;
                }
                self.stage = Stage::Open;
            }
            _ => {}
        }
    }

    fn not_there(&mut self, age: Age, is_enough: bool, turn: &mut Turn) {
        if !is_enough || (self.held.as_ref()).is_some_and(|held| age.asked < held.asked) {
            return;
        }
        match self.stage {
            // It says nothing about the answer.
            Stage::Looking(Why::NotKnown) | Stage::Sending { .. } => self.has_failed = true,
            Stage::Settled
            | Stage::Gone(..)
            | Stage::GivingWay { .. }
            | Stage::HasItsOwnPage
            | Stage::AtTheVault(_) => {}
            _ => {
                self.end_prompt(turn);
                self.armed = None;
                self.line = None;
                self.stage = Stage::Gone(Gone::NotThere, age.asked);
            }
        }
        self.wanted = None;
    }

    // ---- The time ----

    /// Applies what the clock alone has changed. It comes before every event, so that nobody can tap an option whose time is
    /// over, and once more after it.
    pub fn is_due(&mut self, turn: &mut Turn) {
        if self.transfer_rules() {
            self.transfer_time(turn);
            self.requests_are_due(turn);
            if self.transfer.lock.is_some() {
                if let Some(until) = turn.transfers.guard_at(&self.computer, &self.id)
                    && turn.is_overdue(until)
                {
                    turn.transfers.guarded(&self.computer, &self.id);
                    self.stage = Stage::Looking(Why::NotKnown);
                    self.transfer_signer_changed(turn);
                }
            } else if let Stage::Sending {
                until,
                is_overdue: is_overdue @ false,
                ..
            } = &mut self.stage
                && turn.is_overdue(*until)
            {
                *is_overdue = true;
                self.transfer_supersede();
                self.want(turn);
            }
            if let Some(read) = self.reading.take_if(|read| turn.is_overdue(read.until)) {
                self.transfer_read(read.transfer, None, Reading::Failed, turn);
            }
            return;
        }
        if let Some(held) = &mut self.held
            && held
                .continue_until
                .is_some_and(|until| turn.has_come(until))
        {
            held.continue_until = None;
        }
        if let Some(held) = &mut self.held
            && held
                .awaits_report_until
                .is_some_and(|until| turn.has_come(until))
        {
            held.awaits_report_until = None;
        }
        if self
            .armed
            .as_ref()
            .is_some_and(|armed| turn.has_come(armed.until))
        {
            self.armed = None;
        }
        self.requests_are_due(turn);
        if let Stage::GivingWay { until, .. } = &self.stage
            && turn.is_overdue(*until)
            && let Stage::GivingWay { end, .. } = std::mem::replace(&mut self.stage, Stage::Settled)
        {
            let (card, age) = *end;
            self.takes_over(card, age, false, false, turn);
        }
        if matches!(
            self.stage,
            Stage::Open | Stage::Checking { .. } | Stage::Signing(_)
        ) && let Some(End::At(end)) = self.held.as_ref().map(|held| held.end)
            && turn.has_come(end)
        {
            self.end_prompt(turn);
            self.armed = None;
            self.stage = Stage::Over;
            self.want(turn);
        }
        if self.look_again_at.is_some_and(|at| turn.has_come(at)) {
            self.want(turn);
        }
        if let Stage::Sending {
            until,
            is_overdue: is_overdue @ false,
            ..
        } = &mut self.stage
            && turn.is_overdue(*until)
        {
            *is_overdue = true;
            self.want(turn);
        }
        if let Text::Opening { until, .. } = self.text
            && turn.is_overdue(until)
        {
            self.text = Text::Failed {
                can_try_again: true,
            };
        }
        self.ticks_are_due(turn);
        if (self.reading.as_ref()).is_some_and(|reading| turn.is_overdue(reading.until)) {
            self.reading = None;
            self.has_failed = true;
        }
    }

    /// Begins a reading if one is needed, and gives the page a new version if something on it is new.
    pub fn finish(&mut self, turn: &mut Turn) {
        if self.field_version == Version(0) && self.field().is_some() {
            self.field_version = Version(turn.number());
        }
        if self.field_shown().is_none() && (self.field_bytes != 0 || self.sealing.is_some()) {
            self.clear_field(turn);
        }
        self.was_shown |= self.held.is_some();
        if !self.transfer_rules() {
            self.asks_whether_it_still_counts(turn);
            if self.wanted.is_none() && self.has_no_yes_before_a_reading() {
                self.want(turn);
            }
        }
        if self.wanted.is_some()
            && self.reading.is_none()
            && (!self.has_failed || self.transfer_rules())
        {
            let number = ReadId(turn.number());
            let until = turn.after(READING);
            turn.act(Action::Read(
                number,
                calls::read(&self.computer, &self.id, turn.draws),
            ));
            self.reading = Some(Underway {
                number,
                begun: turn.count,
                until,
                transfer: self.transfer_read_binding(turn),
            });
            if self.transfer_rules() {
                self.wanted = None;
            }
            turn.has_come(until);
        }
        self.text_goes_on(turn);
        self.signing_fits();
        if !self.transfer_rules() {
            self.ticks_go_on(turn);
        }
        self.choices_were_shown(turn);
        let mut offers = self.offers_with(false);
        for offer in &mut offers {
            // That changes with the choices, which are the person's own doing and have a version of their own.
            offer.is_ready = true;
            // The person can switch the check on and off for all cards while one is open. What a yes means stays the same, so a tap
            // counts as if nothing had happened, and whether the device asks is looked up when it comes.
            offer.needs_check = false;
            offer.then_a_tap_is_enough = false;
        }
        let face = Face {
            state: self.state(),
            reading: self.reading_number,
            offers,
            text: self.to_read_shown(),
            signed: self.signed_face(),
            key_note: self.key_note(),
        };
        if self.face.as_ref() != Some(&face) {
            let is_first = self.face.is_none();
            self.face = Some(face);
            self.since = turn.now.steady;
            if !is_first {
                self.version = Version(turn.number());
            }
        }
        self.yes_was_shown(turn);
        let shown = &self.chosen_shown;
        if (&self.chosen, self.has_worktrees, self.lasting.reading) != (&shown.0, shown.1, shown.2)
        {
            self.chosen_shown = (
                self.chosen.clone(),
                self.has_worktrees,
                self.lasting.reading,
            );
            self.choices = ChoicesVersion(turn.number());
        }
    }

    /// The page says that the card was answered, and yet a newer one stands for it. Then the approval must have come to nothing, and
    /// the card was withdrawn later without a word of it here. So the computer is asked once, and its word counts.
    fn asks_whether_it_still_counts(&mut self, turn: &Turn) {
        if !matches!(self.stage, Stage::Settled) || !self.is_answered() {
            return;
        }
        let newer = self.named_by().map(|(id, _)| id.to_owned());
        if newer.is_some() && newer != self.read_because_of {
            self.read_because_of = newer;
            self.want(turn);
        }
    }

    /// The round on the page, or else that of an answer which was on its way when the page was opened.
    fn round(&self) -> Option<u64> {
        if let Stage::GivingWay { end, .. } = &self.stage {
            return Some(end.0.round);
        }
        let held = self.held.as_ref().map(|held| held.card.round);
        held.or_else(|| self.sent.as_ref().map(|sent| sent.round))
    }

    /// Something has come from which the card held isn't right any more. It's told once.
    pub fn was_spoiled(&mut self) -> bool {
        std::mem::take(&mut self.is_spoiled)
    }

    /// The names have changed. The facts of a signed card have those of computers in them.
    pub fn is_named(&mut self, names: Names, turn: &mut Turn) {
        if self.transfer_rules() {
            let vault_changed = self.names.computers.this_vault != names.computers.this_vault;
            let lost =
                (!is_blank(&self.names.computer) && is_blank(&names.computer)) || vault_changed;
            self.names = names;
            if lost {
                let had_signer = self.transfer_signer_context().is_some();
                self.signing = None;
                if had_signer || vault_changed {
                    self.transfer_signer_changed(turn);
                } else {
                    self.transfer_invalidate(turn);
                }
                if vault_changed
                    && let Some(card) = self
                        .held
                        .as_ref()
                        .and_then(|held| self.read(held.card.raw()?))
                    && let Some(held) = &mut self.held
                {
                    if let Some(signed) = &card.signed {
                        self.own = Some(Own::new(&signed.card, turn.now.steady));
                    }
                    held.card = card;
                }
            }
            return;
        }
        let is_same = self.names.computers == names.computers;
        self.names = names;
        if is_blank(&self.names.computer) {
            // The computer isn't paired any more. There's no yes on the page now, so nobody may be asked for the finger for one.
            self.end_prompt(turn);
        }
        let held = self.held.as_ref().filter(|_| !is_same);
        let raw = held.and_then(|held| held.card.raw().cloned());
        let Some(card) = raw.and_then(|raw| self.read(&raw)) else {
            return;
        };
        let Some(held) = &mut self.held else {
            return;
        };
        let has_changed = !held.card.is_same(&card);
        if let (Some(own), Some(signed)) = (self.own.take(), &card.signed) {
            self.own = Some(own.carried(&signed.card));
        }
        held.card = card;
        if has_changed {
            // What stands on the page is another text now, so nothing that was made for the last one may leave.
            self.reading_number = self.reading_number.wrapping_add(1);
            self.armed = None;
            self.end_prompt(turn);
        }
        let last = self.lasting.reading;
        self.ticks_are_named_anew();
        if self.lasting.reading != last {
            self.armed = None;
            self.end_prompt(turn);
        }
    }

    pub fn reading_number(&self) -> u64 {
        self.reading_number
    }

    /// The screen says that the last one of these rows was on it.
    pub fn rows_were_read(&mut self, rows: RowsId) {
        self.lasting.rows_were_read(rows);
    }

    // ---- How it ended ----

    /// Who has ended the card. "This phone" is said only when the computer says it, because another device can have chosen
    /// the same option.
    pub fn ended_by(&self, card: &Card) -> By {
        if let Stage::AtTheVault(VaultStage::Allowed { .. }) = self.stage {
            // This phone's yes has counted at the vault, whatever the card says.
            return By::ThisPhone;
        }
        let answer = &card.answer;
        if answer.by.as_deref() == Some("head") {
            return By::Fonso;
        }
        if card.state != ApprovalState::Answered {
            return By::Nobody;
        }
        let is_ours =
            self.is_ours && self.sent.as_ref().map(|sent| &sent.option) == answer.choice.as_ref();
        // Our own answer, but with other choices or to other terms, isn't what the person did here.
        let has_other_choices = self.sent.as_ref().is_some_and(|sent| {
            Some(&sent.option) == answer.choice.as_ref()
                && (answer.selections.is_some() && sent.selections != answer.selections
                    || sent.with_worktrees != answer.with_worktrees
                    || !sent.is_to(card))
        });
        match (&answer.device, &self.own_device) {
            (Some(device), Some(own)) if device == own && !has_other_choices => By::ThisPhone,
            (Some(device), Some(own)) if device != own => By::AnotherDevice,
            _ if answer.surface.is_some() => By::AnotherDevice,
            // Permission cards never name a device. But when the computer has said that our call was the one that it
            // recorded, it was this device.
            _ if is_ours && !has_other_choices => By::ThisPhone,
            _ => By::Somebody,
        }
    }

    /// The card that has taken the place of this one, if the asker has withdrawn it for that.
    pub fn replaced_by(&self, card: &Card) -> Option<String> {
        if card.state != ApprovalState::Withdrawn {
            return None;
        }
        let key = card.dedup_key.as_ref()?;
        (self.siblings.iter())
            .filter(|other| {
                other.key == *key
                    && other.requester == card.requester_label
                    && other.created >= card.times.created
                    && !self.newer.has(&other.id)
            })
            .max_by_key(|other| other.created)
            .map(|other| other.id.clone())
    }
}

/// The device lacks what a yes needs. Nobody has refused its no then, unless this was one.
fn not_accepted(sent: &Sent) -> Line {
    match sent.allows {
        true => Line::YesNotAccepted,
        false => Line::PhoneNotAccepted,
    }
}

/// Whether this says something about the request or the device, and not about a try to answer it, which could be made again.
fn is_about_the_request(line: &Line) -> bool {
    matches!(
        line,
        Line::Changed
            | Line::ChoicesGone { .. }
            | Line::Replaced
            | Line::PhoneNotAccepted
            | Line::YesNotAccepted
            | Line::Signed(SignedLine::NotVerified)
    )
}
