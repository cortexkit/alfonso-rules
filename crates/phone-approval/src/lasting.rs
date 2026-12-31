//! Choices on an ordinary card that allow something for good, on several computers: "Always allow emails to anna@example.com".
//!
//! Such a yes is a signature, like that of the cards in `yes`. What it signs stands behind the option, and behind the ticks of a
//! section such as "Which Fonsos may use it?". The first comes with the card. The second only the computer can say, so it's asked
//! after each tick.
//!
//! - **The words that are pressed come from the bytes that this press signs.** The option's own label isn't among them.
//! - **The yes belongs to the ticks that its rows were read for.** From a tick to the answer for it, no yes can be tapped.
//! - **Whatever ticks allow was on the screen to its end before a yes counts,** however few rows it is. They stand below the ticks, and the
//!   buttons at the foot of the screen: on a small phone, or with large letters, somebody could press without ever having seen them. The
//!   option's own permission needs no such rule, because its words are the button itself and lie under the finger. But when something is
//!   ticked beside it, the same yes signs that, too, and then the rows of the ticks have to be read for it as well.
//! - **An option that has a permission behind it is never answered without its signature.** If this device can't sign, the option
//!   stands there pale, and the others can be tapped.
//!
//! # Which key signs
//!
//! The first key asks for the person each time. The second one asks nobody, and signs only a single everyday permission that the computer
//! lets pass with a tap, while its card is on the screen. Everything else is signed by the first one, which is always right.
//!
//! As long as there's no second key, the finger that is given for the first such permission doesn't sign the permission but the
//! statement that introduces the second key, and then that one signs. So one finger gives one yes, and it's the last one of its kind.
//! If the computer doesn't take the key, nothing was allowed, and the next yes takes a finger again.
//!
//! The person can change on the computer whether a tap is enough, also while a card is open. The word for it behind an option comes with
//! the card. **The one behind the ticks doesn't:** the computer only says that the card has changed, and the card itself is the same. So the
//! ticks are asked for once more, and until the answer is there, the first key signs. What they allow stays on the page meanwhile.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use phone_signed::{
    CantSign, Choice as Length, ChoiceGrant, Clock, Facts, Introduction, Lasts, MAX_THINGS, OnlyNo,
    Permission, PermissionLine, PublicKey, Reach, SectionGrant, SignsAs, TimeState, ToSign,
    choice_timing, section_grants, sign_by_tap, sign_choice,
};
use serde_json::{Map, Value};
use service_answers::Json;

use crate::calls;
use crate::card::{Card, Choice, Effect};
use crate::events::{Action, Age, Millis, Note, ReadId, Reading};
use crate::limits::{BY_TAP, INTRODUCED, NEW, READING, ROWS_ON_THE_CARD, SIGNING, TICKED};
use crate::open::{OpenCard, Sent, Stage};
use crate::page::{CardText, Line, Offer};
use crate::raw::Object;
use crate::reply::{self, Meaning};
use crate::signed::{NotHere, SignedLine};
use crate::signing::{
    Ceremony, Introduce, Introduced, SecondKey, Sign, SignByTap, SignId, SignWords, SignsFor, Step,
};
use crate::turn::Turn;
use crate::yes::Leaves;

/// What a yes with one option signs, all with one signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signs {
    /// What stands behind the option itself. **Its words are what stands on the option:** the sentences of
    /// [`ForGood::lines`], and small below them the names of [`Permission::computers`], never "all". `None` if only the ticks have
    /// something, and then the option keeps its label.
    pub choice: Option<Arc<ForGood>>,
    /// The rows that have to be read to their end before this yes counts. `None` if there's nothing to read but the words on the option
    /// itself.
    pub rows: Option<Rows>,
}

/// One permission that a yes gives for good, as the page shows it. All of it was read from the bytes that are signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForGood {
    /// The section whose ticks it's for. `None` if it stands behind the option itself.
    pub section: Option<String>,
    /// One sentence for each row, in the order of [`Permission::rows`]. They name neither the computers nor how long it lasts.
    pub lines: Vec<PermissionLine>,
    /// The same as facts, with its computers.
    pub permission: Permission,
    /// How long it lasts.
    pub lasts: Lasts,
}

impl ForGood {
    /// What the page shows of a permission. `section` is the one whose ticks it's for.
    pub fn new(section: Option<&str>, grant: &ChoiceGrant) -> Self {
        Self {
            section: section.map(str::to_owned),
            lines: grant.lines().to_vec(),
            permission: grant.permission().clone(),
            lasts: grant.lasts(),
        }
    }
}

/// The rows that a yes signs. **As long as their last one wasn't on the screen, the yes can't be tapped,** and a no always can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    /// Their number. When the words are others, it's another one, and nobody has read that yet.
    pub id: RowsId,
    /// They are too many for the page. So the button opens a sheet with all of them, those of the option included, and the yes stands at
    /// its end. Otherwise they stand on the page, below the ticks: those of [`TicksAllow::These`].
    pub on_a_sheet: bool,
    /// Their last one has been on the screen. Whoever draws them says it with [`Event::RowsWereRead`](crate::Event::RowsWereRead), also when
    /// all of them were in sight at once.
    pub was_read: bool,
}

/// Names the words of some [`Rows`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowsId(pub u64);

/// Whether so many rows have to be read before a yes counts, and then whether they stand on a sheet of their own. `own` are those of the
/// option itself, which are its words.
fn have_to_be_read(own: usize, ticked: usize) -> Option<bool> {
    let on_a_sheet = own.saturating_add(ticked) > ROWS_ON_THE_CARD;
    (on_a_sheet || ticked > 0).then_some(on_a_sheet)
}

/// Why an option stands there pale. **It's never answered in another way,** also not for this computer alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pale {
    /// What it would sign can't be read, or isn't what it should be. The screen says "This version can't read it." and means this
    /// version of the app. The [`Offer::label`] is then the card's own word, and this option can never be tapped.
    CannotBeSigned(OnlyNo),
    /// "Update CortexKit on studio to approve this here." It would sign several things, and the computer of the card takes no signature
    /// for more than one.
    ComputerTooOld,
    /// Whether that computer takes one, only a reading of the card says, and it's under way.
    NotReadYet,
    /// This phone can't sign for the card's computer, or not yet. **It's only about that one:** another computer of the
    /// permission that doesn't know the device's key says so by itself, on the Permissions page.
    NotHere(NotHere),
}

/// What the ticks allow for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TicksAllow {
    /// The computer is asked, or will be in a moment. No yes can be tapped until its answer is there.
    Reading,
    /// These permissions, each with its section, its rows and its computers. Never empty.
    These(Arc<[ForGood]>),
    /// "Couldn't read what this allows. Try again." The latter is [`Event::LookAgain`](crate::Event::LookAgain), and another tick
    /// does it, too.
    NotRead,
    /// The computer has said something that this device can't sign. No yes can be tapped with these ticks.
    CannotBeSigned(OnlyNo),
}

/// What is chosen in each section.
type Selections = BTreeMap<String, Vec<String>>;

/// What stands behind the ticks.
#[derive(Debug, Default)]
pub(crate) struct Ticks {
    /// The ticks that all of this is about. `None` if none of them can have something behind it.
    of: Option<Selections>,
    is: Behind,
    /// When the person has ticked last.
    ticked: Option<Millis>,
    /// Whether the answer still says for sure which key is enough.
    word: Word,
}

/// How it stands with the word in the answer for the ticks that says which key is enough.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Word {
    #[default]
    Right,
    /// It can be another one by now, and the computer is asked as soon as the page is open.
    IsDue,
    Asked {
        number: ReadId,
        /// It counts as failed then.
        until: Millis,
    },
    /// The computer hasn't said it again.
    NotKnown,
}

#[derive(Debug, Default, PartialEq)]
enum Behind {
    #[default]
    Nothing,
    /// The computer is asked at this moment.
    Waits(Millis),
    Asked {
        number: ReadId,
        /// It counts as failed then.
        until: Millis,
    },
    Here {
        /// The answer. Names of computers come from this device, too, and those can change.
        reply: Json,
        grants: Vec<SectionGrant>,
        /// These permissions as the page shows them, without the bytes to sign.
        shown: Arc<[ForGood]>,
    },
    CannotBeSigned(OnlyNo),
    Failed,
}

impl Ticks {
    fn shown(&self) -> Option<TicksAllow> {
        match &self.is {
            Behind::Nothing => None,
            Behind::Waits(_) | Behind::Asked { .. } => Some(TicksAllow::Reading),
            Behind::Here { shown, .. } => {
                (!shown.is_empty()).then(|| TicksAllow::These(shown.clone()))
            }
            Behind::CannotBeSigned(why) => Some(TicksAllow::CannotBeSigned(*why)),
            Behind::Failed => Some(TicksAllow::NotRead),
        }
    }

    /// What they sign. `None` as long as nobody knows it.
    fn grants(&self) -> Option<&[SectionGrant]> {
        match &self.is {
            Behind::Nothing => Some(&[]),
            Behind::Here { grants, .. } => Some(grants),
            _ => None,
        }
    }
}

/// The rows of a yes and what they were for.
#[derive(Debug)]
pub(crate) struct RowsOf {
    option: String,
    /// The reading of the card, and that of the ticks.
    of: (u64, u64),
    rows: Rows,
}

/// What a yes on an ordinary card was made for.
#[derive(Debug)]
pub(crate) struct Tapped {
    option: String,
    selections: Option<Selections>,
    grants: Vec<ChoiceGrant>,
    /// The key that signs what is allowed, if it's the second one.
    by_tap: Option<PublicKey>,
}

/// The members of a signature in an answer.
pub(crate) struct Signature {
    pub members: Map<String, Value>,
    /// The second key has signed.
    pub is_tapped: bool,
}

/// Which key a yes takes.
enum Takes {
    /// The first one.
    TheFirst,
    /// The finger introduces this one, and then it signs.
    Introduces(PublicKey, Introduction),
    /// This one, without a finger.
    TheSecond(PublicKey),
}

/// A signature of which nobody knows whether it has arrived.
///
/// The computer takes the same one again, and another one for the same yes is a conflict. So if the person says the same yes once
/// more, this one goes out again, and nobody is asked for the finger a second time.
pub(crate) struct Given {
    /// The option that was tapped, and what was chosen in the sections beside it. Both have to be the same again: two options of
    /// one card can need the same bytes to be signed, those for the Fonsos ticked in a section, and still allow different things.
    option: String,
    selections: Option<Selections>,
    bytes: Vec<u8>,
    key: PublicKey,
    members: Map<String, Value>,
}

/// Without the signature.
impl fmt::Debug for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Given(..)")
    }
}

/// All that an open ordinary card has beside others when something on it can be signed.
#[derive(Debug, Default)]
pub(crate) struct Lasting {
    ticks: Ticks,
    /// Goes up whenever what the ticks allow is another on the page.
    pub reading: u64,
    to_read: Vec<RowsOf>,
    /// Since when each yes can be tapped.
    ready: BTreeMap<String, Millis>,
    given: Option<Given>,
}

impl Lasting {
    /// Forgets what belongs to a card that is another one now.
    pub fn starts_over(&mut self) {
        *self = Self {
            reading: self.reading.wrapping_add(u64::from(self.shown().is_some())),
            ..Self::default()
        };
    }

    pub fn is_ticked(&mut self, now: Millis) {
        self.ticks.ticked = Some(now);
    }

    pub fn has_asked(&self, reading: ReadId) -> bool {
        matches!(self.ticks.is, Behind::Asked { number, .. } if number == reading)
            || self.has_asked_for_the_word(reading)
    }

    fn has_asked_for_the_word(&self, reading: ReadId) -> bool {
        matches!(self.ticks.word, Word::Asked { number, .. } if number == reading)
    }

    pub fn shown(&self) -> Option<TicksAllow> {
        self.ticks.shown()
    }

    pub fn has_failed(&self) -> bool {
        self.ticks.is == Behind::Failed
    }

    pub fn forgets_the_signature(&mut self) {
        self.given = None;
    }

    pub fn rows_were_read(&mut self, id: RowsId) {
        for its in &mut self.to_read {
            its.rows.was_read |= its.rows.id == id;
        }
    }

    fn becomes(&mut self, is: Behind) {
        let last = self.ticks.shown();
        self.ticks.is = is;
        self.ticks.word = Word::Right;
        if self.ticks.shown() != last {
            self.reading = self.reading.wrapping_add(1);
            // The buttons are about something else now.
            self.ready.clear();
        }
    }
}

impl OpenCard {
    fn ordinary(&self) -> Option<&Card> {
        let card = &self.held.as_ref()?.card;
        (card.grants.is_some() && card.is_pending()).then_some(card)
    }

    /// For whom a signature on an ordinary card would be, if something on it can be signed.
    pub fn signs_choices_for(&self) -> Option<SignsFor> {
        let card = self.ordinary()?;
        let mut options = card.terms.options.iter();
        let mut sections = card.terms.sections.iter();
        let can = self.only_decline(card).is_none()
            && (options.any(|option| matches!(option.grant, Some(Ok(_))))
                || sections.any(|section| section.signs_grants));
        can.then(|| SignsFor {
            computer: self.computer.clone(),
            vault: None,
            card_checks_too: false,
            names_the_pairing: false,
        })
    }

    // ---- What stands behind the ticks ----

    /// Whether a tick on this card can allow something for good.
    fn ticks_can_sign(&self) -> bool {
        self.ordinary()
            .is_some_and(|card| card.terms.sections.iter().any(|its| its.signs_grants))
    }

    /// The ticks to ask for. The computer takes them as it takes those of an answer, so not while too few or too many are.
    fn ticks_to_ask_for(&self) -> Option<Selections> {
        let card = self.ordinary()?;
        if self.only_decline(card).is_some() {
            return None;
        }
        let sections = &card.terms.sections;
        let mut signing = sections.iter().filter(|section| section.signs_grants);
        let is_ticked = signing.any(|section| !self.chosen.of(section).is_empty());
        let fits = sections.iter().all(|section| self.chosen.fits(section));
        (is_ticked && fits).then(|| self.chosen.selections(sections))
    }

    /// Asks what the ticks allow, when that's due.
    pub fn ticks_go_on(&mut self, turn: &mut Turn) {
        let of = self.ticks_to_ask_for();
        if of != self.lasting.ticks.of {
            let is = match &of {
                Some(_) => {
                    let ticked = self.lasting.ticks.ticked;
                    // Without a tick of the person, the card itself has ticked something in advance.
                    let at = ticked.map_or(turn.now.steady, |at| at.saturating_add(TICKED));
                    Behind::Waits(at)
                }
                None => Behind::Nothing,
            };
            self.lasting.ticks.of = of;
            self.lasting.becomes(is);
        }
        let is_open = matches!(self.stage, Stage::Open);
        if let Behind::Waits(at) = self.lasting.ticks.is
            && is_open
            && turn.has_come(at)
            && let Some((number, until)) = self.asks_for_the_ticks(turn)
        {
            self.lasting.becomes(Behind::Asked { number, until });
        }
        if self.lasting.ticks.word == Word::IsDue
            && is_open
            && let Some((number, until)) = self.asks_for_the_ticks(turn)
        {
            self.lasting.ticks.word = Word::Asked { number, until };
        }
    }

    fn asks_for_the_ticks(&mut self, turn: &mut Turn) -> Option<(ReadId, Millis)> {
        let digest = self
            .ordinary()
            .and_then(|card| card.terms.digest.as_deref());
        let (selections, digest) = self.lasting.ticks.of.as_ref().zip(digest)?;
        let call = calls::picked_grants(&self.computer, &self.id, selections, digest, turn.draws);
        let number = ReadId(turn.number());
        let until = turn.after(READING);
        turn.act(Action::Read(number, call));
        turn.has_come(until);
        Some((number, until))
    }

    /// The computer has said something new about this card. That can be that another key is enough now, and for what stands behind the ticks
    /// the card itself doesn't show it.
    pub fn ticks_may_mean_another_key(&mut self, turn: &Turn) {
        let ticks = &mut self.lasting.ticks;
        match &ticks.is {
            Behind::Here { grants, .. } if !grants.is_empty() => ticks.word = Word::IsDue,
            // The answer that is on its way can be from before the change.
            Behind::Asked { .. } => ticks.is = Behind::Waits(turn.now.steady),
            _ => {}
        }
    }

    /// Ends the wait for an answer that doesn't come.
    pub fn ticks_are_due(&mut self, turn: &mut Turn) {
        if let Behind::Asked { until, .. } = self.lasting.ticks.is
            && turn.is_overdue(until)
        {
            self.lasting.becomes(Behind::Failed);
        }
        if let Word::Asked { until, .. } = self.lasting.ticks.word
            && turn.is_overdue(until)
        {
            self.lasting.ticks.word = Word::NotKnown;
        }
    }

    /// The person wants another try, or the computer is there again.
    pub fn asks_for_the_ticks_again(&mut self, turn: &Turn) {
        if self.lasting.has_failed() {
            self.lasting.becomes(Behind::Waits(turn.now.steady));
        }
        if self.lasting.ticks.word == Word::NotKnown {
            self.lasting.ticks.word = Word::IsDue;
        }
    }

    /// The answer for the ticks on the page. One for earlier ticks doesn't come here.
    pub fn ticks_were_read(&mut self, end: Reading, turn: &mut Turn) {
        let (bytes, age) = match end {
            Reading::Answered(bytes, age) => (bytes, age),
            Reading::Refused(code, age) => {
                return self.ticks_were_refused(reply::refused(&code, None, None), age, turn);
            }
            Reading::Failed => return self.ticks_were_not_read(),
        };
        // A refusal has the form of a refused answer.
        let is_refusal = |raw: &Json| {
            let is_no = Object::read(raw).is_some_and(|its| its.glance("ok") == Some(false));
            is_no || reply::refusal(raw).is_some()
        };
        match reply::body(&bytes) {
            Some(raw) if is_refusal(&raw) => {
                self.ticks_were_refused(reply::answered(&bytes), age, turn);
            }
            Some(raw) => self.ticks_mean(raw),
            None => self.ticks_were_not_read(),
        }
    }

    /// There's no answer. If it was only about the word for the key, what the ticks allow is known all the same, and the first key signs it.
    fn ticks_were_not_read(&mut self) {
        match self.lasting.ticks.word {
            Word::Asked { .. } => self.lasting.ticks.word = Word::NotKnown,
            _ => self.lasting.becomes(Behind::Failed),
        }
    }

    /// Reads what the computer has said about the ticks.
    fn ticks_mean(&mut self, reply: Json) {
        let card = (self.ordinary()).and_then(|card| Some(&card.grants.as_ref()?.raw));
        let Some((card, of)) = card.zip(self.lasting.ticks.of.as_ref()) else {
            return;
        };
        let read = section_grants(&reply, card, of, &self.names.computers);
        self.lasting.becomes(match read {
            Ok(grants) => Behind::Here {
                reply,
                shown: (grants.iter())
                    .map(|its| ForGood::new(Some(&its.section), &its.grant))
                    .collect(),
                grants,
            },
            Err(why) => Behind::CannotBeSigned(why),
        });
    }

    /// The names of the computers have changed, and those are among the words that are pressed.
    pub fn ticks_are_named_anew(&mut self) {
        if let Behind::Here { reply, .. } = &self.lasting.ticks.is {
            let reply = reply.clone();
            let word = self.lasting.ticks.word;
            self.ticks_mean(reply);
            // It's still the same answer.
            self.lasting.ticks.word = word;
        }
    }

    /// The computer doesn't say what the ticks allow. Nothing was asked of it but that, so nothing was answered either.
    fn ticks_were_refused(&mut self, meaning: Meaning, age: Age, turn: &mut Turn) {
        let is_about_the_card = matches!(
            meaning,
            Meaning::Changed(_)
                | Meaning::WrongChoices { .. }
                | Meaning::Conflict(_)
                | Meaning::ReadAgain(_)
                | Meaning::Over
                | Meaning::NotThere
                | Meaning::FonsoDecides
        );
        if !is_about_the_card {
            return self.ticks_were_not_read();
        }
        self.lasting.becomes(Behind::Failed);
        let card = match meaning {
            Meaning::Changed(card) => {
                self.line = Some(Line::Changed);
                card
            }
            Meaning::WrongChoices { section, card } => {
                self.line = section
                    .filter(|key| self.has_section(key))
                    .map(|section| Line::WrongChoices { section });
                card
            }
            Meaning::Conflict(card) | Meaning::ReadAgain(card) => card,
            _ => None,
        };
        if let Some(card) = card.and_then(|card| self.read_in_a_reply(&card)) {
            self.hold(card, age, turn);
        }
        self.want(turn);
    }

    // ---- What a yes signs ----

    /// Everything that a yes with this option signs. `None` if that can't be read, or not yet.
    fn grants_behind(&self, option: &str) -> Option<Vec<ChoiceGrant>> {
        let own = match &self.ordinary()?.option(option)?.grant {
            Some(grant) => Some(grant.as_ref().ok()?.as_ref()),
            None => None,
        };
        let ticked = self.lasting.ticks.grants()?.iter().map(|its| &its.grant);
        Some(own.into_iter().chain(ticked).cloned().collect())
    }

    /// Adds to a yes what it signs, and why it can't be given now. `with_ticks` is false for what of it belongs to the card alone.
    pub fn adds_what_it_signs(&self, card: &Card, offer: &mut Offer, with_ticks: bool) {
        if card.grants.is_none() || !offer.allows {
            return;
        }
        let own = match card.option(&offer.id).and_then(|its| its.grant.as_ref()) {
            Some(Ok(grant)) => Some(grant.clone()),
            Some(Err(why)) => {
                offer.pale = Some(Pale::CannotBeSigned(*why));
                offer.is_ready = false;
                return;
            }
            None => None,
        };
        if own.is_some() {
            offer.label = CardText::as_written(String::new());
            // It isn't signed either, and could say something else.
            offer.detail = None;
        }
        let ticked = match self.lasting.ticks.grants().filter(|_| with_ticks) {
            Some(grants) => grants,
            None => {
                offer.is_ready &= !with_ticks;
                &[]
            }
        };
        let all: Vec<&ChoiceGrant> = (own.iter().map(|own| &**own))
            .chain(ticked.iter().map(|its| &its.grant))
            .collect();
        if all.is_empty() {
            return;
        }
        let count = |its: &ChoiceGrant| its.permission().rows.len();
        let own_rows = own.as_ref().map_or(0, |own| count(own));
        let needed = have_to_be_read(own_rows, ticked.iter().map(|its| count(&its.grant)).sum());
        let mut to_read = self.lasting.to_read.iter();
        let rows = to_read.find(|its| needed.is_some() && with_ticks && its.option == offer.id);
        let rows = rows.map(|its| its.rows);
        let takes = (card.option(&offer.id)).map(|option| self.takes(card, option, &all));
        offer.needs_check = !matches!(takes, Some(Takes::TheSecond(_)));
        offer.then_a_tap_is_enough = matches!(takes, Some(Takes::Introduces(..)));
        offer.pale = self.why_pale(&all);
        offer.is_ready &= offer.pale.is_none();
        let is_unread = needed.is_some() && !rows.is_some_and(|rows| rows.was_read);
        offer.waits_for_the_end = with_ticks && is_unread && offer.is_ready;
        offer.is_ready &= !is_unread;
        let choice = card.option(&offer.id).and_then(|its| its.for_good.clone());
        offer.signs = Some(Signs { choice, rows });
    }

    /// Whether a tap would be enough for a yes that signs just this.
    fn is_enough_by_tap(&self, card: &Card, option: &Choice, all: &[&ChoiceGrant]) -> bool {
        // Several things take the first key, whatever each of them says, and so does whoever asks for the check.
        matches!(all, [only] if only.takes_a_tap())
            && !self.takes_no_tap
            && !card.asks_for_presence(option)
            && !self.presence_required_for(card)
    }

    fn takes(&self, card: &Card, option: &Choice, all: &[&ChoiceGrant]) -> Takes {
        let Some(signing) = &self.signing else {
            return Takes::TheFirst;
        };
        let is_sure = self.lasting.ticks.word == Word::Right;
        if !is_sure || !self.is_enough_by_tap(card, option, all) {
            return Takes::TheFirst;
        }
        match (&signing.second, self.signer()) {
            (SecondKey::Known(key), Ok(_)) => Takes::TheSecond(key.clone()),
            (SecondKey::New(key), Ok(signer)) => match Introduction::new(&signer.key, key) {
                Some(introduction) => Takes::Introduces(key.clone(), introduction),
                None => Takes::TheFirst,
            },
            _ => Takes::TheFirst,
        }
    }

    /// See [`Approval::could_take_a_tap`](crate::Approval::could_take_a_tap).
    pub fn could_take_a_tap(&self) -> bool {
        let Some(card) = self.ordinary() else {
            return false;
        };
        self.only_decline(card).is_none()
            && card.terms.options.iter().any(|option| {
                let grants = self.grants_behind(&option.id).unwrap_or_default();
                let all: Vec<&ChoiceGrant> = grants.iter().collect();
                option.effect == Effect::Grant && self.is_enough_by_tap(card, option, &all)
            })
    }

    fn why_pale(&self, all: &[&ChoiceGrant]) -> Option<Pale> {
        let fleet = |its: &&ChoiceGrant| {
            let records = &its.permission().records;
            records.first().map(|record| record.fleet.clone())
        };
        if all.len() > MAX_THINGS {
            return Some(Pale::CannotBeSigned(OnlyNo::TooManyThings(all.len())));
        }
        if let Some((first, rest)) = all.split_first()
            && rest.iter().any(|its| fleet(its) != fleet(first))
        {
            return Some(Pale::CannotBeSigned(OnlyNo::Contradiction("records")));
        }
        if all.len() > 1 {
            match self.takes_a_list {
                Some(true) => {}
                Some(false) => return Some(Pale::ComputerTooOld),
                None => return Some(Pale::NotReadYet),
            }
        }
        self.signer().err().map(Pale::NotHere)
    }

    /// Whether a yes on this card needs one signature for several things. Then it's read whenever the person comes back.
    pub fn choices_sign_a_list(&self) -> bool {
        let Some(card) = self.ordinary() else {
            return false;
        };
        let mut options = card.terms.options.iter();
        options.any(|option| {
            option.effect == Effect::Grant
                && (self.grants_behind(&option.id)).is_some_and(|grants| grants.len() > 1)
        })
    }

    /// Whether a yes waits for the word whether the computer takes one signature for several things.
    pub fn choices_wait_for_a_reading(&self) -> bool {
        self.ordinary().is_some()
            && (self.offers().iter()).any(|offer| offer.pale == Some(Pale::NotReadYet))
    }

    /// Gives the rows of each yes a number, and remembers since when each yes can be tapped.
    pub fn choices_were_shown(&mut self, turn: &mut Turn) {
        if self.ordinary().is_none() {
            return;
        }
        let of = (self.reading_number(), self.lasting.reading);
        self.lasting.to_read.retain(|its| its.of == of);
        for offer in self.offers().into_iter().filter(|offer| offer.allows) {
            let is_known = (self.lasting.to_read.iter()).any(|its| its.option == offer.id);
            let Some(grants) = self.grants_behind(&offer.id).filter(|_| !is_known) else {
                continue;
            };
            let count = |its: &ChoiceGrant| its.permission().rows.len();
            let all = grants.iter().map(count).fold(0, usize::saturating_add);
            let ticked = self.lasting.ticks.grants().unwrap_or_default().iter();
            let ticked = ticked
                .map(|its| count(&its.grant))
                .fold(0, usize::saturating_add);
            let Some(on_a_sheet) = have_to_be_read(all.saturating_sub(ticked), ticked) else {
                continue;
            };
            // What stands below the ticks is the same for each option, so it's read once for all of them.
            let mut others = self.lasting.to_read.iter().map(|its| its.rows);
            let same = others.find(|rows| !on_a_sheet && !rows.on_a_sheet);
            let rows = same.unwrap_or_else(|| Rows {
                id: RowsId(turn.number()),
                on_a_sheet,
                was_read: false,
            });
            let option = offer.id;
            self.lasting.to_read.push(RowsOf { option, of, rows });
        }
        let offers = self.offers().into_iter();
        let ready: Vec<String> = offers
            .filter(|offer| offer.allows && offer.is_ready)
            .map(|offer| offer.id)
            .collect();
        self.lasting.ready.retain(|id, _| ready.contains(id));
        for id in ready {
            self.lasting.ready.entry(id).or_insert(turn.now.steady);
        }
    }

    /// Whether the person can have seen that this yes can be tapped, and what it signs.
    pub fn choice_was_seen(&self, offer: &Offer, turn: &Turn) -> bool {
        self.ordinary().is_none()
            || !offer.allows
            || (self.lasting.ready.get(&offer.id))
                .is_some_and(|since| turn.now.steady >= since.saturating_add(NEW))
    }

    /// The no doesn't say what is ticked. So what comes for the ticks just now is no reason to overhear it.
    pub fn is_no_beside_ticks(&self, option: &str) -> bool {
        self.ticks_can_sign()
            && self
                .offers()
                .iter()
                .any(|its| its.id == option && !its.allows)
    }

    // ---- From the tap to the answer ----

    /// The tap on a yes that takes a signature. If it was given already and nobody knows whether it has arrived, the same goes
    /// out again.
    pub fn signs_a_choice(&mut self, offer: &Offer, turn: &mut Turn) -> Option<Sent> {
        let grants = self.grants_behind(&offer.id)?;
        let all: Vec<&ChoiceGrant> = grants.iter().collect();
        if let Some(given) = self.given_before(offer, &all, turn) {
            return self.send(offer, Some(turn.now.steady), Some(given), turn);
        }
        let card = self.ordinary()?;
        let takes = match self.takes(card, card.option(&offer.id)?, &all) {
            // The page can't have been seen, so it wasn't a tap on what this would sign.
            Takes::TheSecond(_) if self.is_in_back => Takes::TheFirst,
            takes => takes,
        };
        self.begins_with(offer, grants, takes, turn);
        None
    }

    /// The signature that was given before for just this yes, if nobody knows what has become of it.
    fn given_before(&self, offer: &Offer, all: &[&ChoiceGrant], turn: &Turn) -> Option<Signature> {
        let given = self.lasting.given.as_ref()?;
        let is_tapped = given.key != self.signer().ok()?.key;
        let second = self.signing.as_ref().map(|signing| &signing.second);
        if is_tapped && second != Some(&SecondKey::Known(given.key.clone())) {
            return None;
        }
        let by = SignsAs {
            key: given.key.fingerprint(),
            pairing: None,
            session: None,
        };
        // Only to compare them. Nothing is signed with these bytes.
        let to_sign = sign_choice(all, by, self.checks_at(turn)).ok()?;
        let is_it = given.option == offer.id
            && given.selections == self.selections()
            && given.bytes == to_sign.bytes();
        is_it.then(|| Signature {
            members: given.members.clone(),
            is_tapped,
        })
    }

    /// Makes the bytes of this yes for the key that signs it, and asks for the signature that comes first.
    fn begins_with(
        &mut self,
        offer: &Offer,
        grants: Vec<ChoiceGrant>,
        takes: Takes,
        turn: &mut Turn,
    ) {
        let now = self.checks_at(turn);
        let Ok(signer) = self.signer().cloned() else {
            return;
        };
        let all: Vec<&ChoiceGrant> = grants.iter().collect();
        let to_sign = match (&takes, all.as_slice()) {
            (Takes::TheSecond(key) | Takes::Introduces(key, _), [only]) => {
                sign_by_tap(only, key, now)
            }
            _ => sign_choice(&all, signer.signs_as(), now),
        };
        let to_sign = match to_sign {
            Ok(to_sign) => to_sign,
            Err(why) => return self.could_not_sign(why, now.by, turn),
        };
        let Some(own) = (self.ordinary()).and_then(|card| card.option(&offer.id)) else {
            return;
        };
        let mut lasts = all.iter().map(|its| its.lasts());
        let first = lasts.next();
        let choice = Length {
            id: offer.id.clone(),
            lasts: first.filter(|first| lasts.all(|its| its == *first)),
            workers: None,
            reach: Reach::ListedComputers,
            reaches_far: offer.takes_two_taps,
            grant_id: (own.grant.as_ref())
                .and_then(|own| own.as_ref().ok()?.permission().records.first())
                .map(|record| record.grant_id.clone()),
        };
        let facts = match all.as_slice() {
            [only] => Facts::Permission(only.permission().clone()),
            all => Facts::Permissions(all.iter().map(|its| its.permission().clone()).collect()),
        };
        let id = SignId(turn.number());
        let words = SignWords {
            facts: Some(Arc::new(facts)),
            who: Some(self.who()),
            place: self.place(),
            vault: None,
            choice: choice.clone(),
        };
        let (step, by_tap) = match takes {
            Takes::TheFirst => (Step::Finger, None),
            Takes::Introduces(key, introduction) => (Step::Introducing(introduction), Some(key)),
            Takes::TheSecond(key) => (
                Step::ByTap {
                    has_a_finger: false,
                },
                Some(key),
            ),
        };
        let until = match (&step, &by_tap) {
            (Step::ByTap { .. }, Some(key)) => {
                asks_the_second_key(id, key, &to_sign, turn);
                turn.after(BY_TAP)
            }
            _ => {
                let bytes = match &step {
                    Step::Introducing(introduction) => introduction.bytes(),
                    _ => to_sign.bytes(),
                };
                turn.act(Action::Sign(Box::new(Sign {
                    id,
                    words,
                    bytes: bytes.to_vec(),
                })));
                turn.after(SIGNING)
            }
        };
        self.stage = Stage::Signing(Box::new(Ceremony {
            sign: id,
            to_sign,
            signer,
            choice,
            things: Vec::new(),
            option: Some(Tapped {
                option: offer.id.clone(),
                selections: self.selections(),
                grants,
                by_tap,
            }),
            tapped: turn.now.steady,
            made_at_ms: now.ms,
            until,
            step,
        }));
    }

    // ---- The second key ----

    /// The finger was given, and the first key has introduced the second one. Nothing is allowed yet.
    pub fn waits_for_the_second_key(
        &mut self,
        mut ceremony: Box<Ceremony>,
        signature: Vec<u8>,
        turn: &mut Turn,
    ) {
        let key = (ceremony.option.as_ref()).and_then(|tapped| tapped.by_tap.clone());
        let (Step::Introducing(introduction), Some(key)) = (&ceremony.step, key) else {
            return;
        };
        turn.act(Action::Introduce(Box::new(Introduce {
            id: ceremony.sign,
            key,
            statement: introduction.bytes().to_vec(),
            signature,
        })));
        ceremony.step = Step::Waiting { is_taken: false };
        ceremony.until = turn.after(INTRODUCED);
        self.stage = Stage::Signing(ceremony);
    }

    /// The computer has taken the second key, or it hasn't.
    pub fn second_key_is(&mut self, id: SignId, end: Introduced, turn: &mut Turn) {
        let Stage::Signing(ceremony) = &mut self.stage else {
            return;
        };
        let Step::Waiting { is_taken } = &mut ceremony.step else {
            return;
        };
        if ceremony.sign != id {
            return;
        }
        match end {
            Introduced::Taken => {
                *is_taken = true;
                self.second_key_goes_on(turn);
            }
            Introduced::NotTaken => {
                self.stage = Stage::Open;
                self.line = Some(Line::Signed(SignedLine::TapNotSetUp));
            }
        }
    }

    /// Lets the second key sign what the finger was given for, if the computer has it and the page is on the screen.
    pub fn second_key_goes_on(&mut self, turn: &mut Turn) {
        let is_due = matches!(
            &self.stage,
            Stage::Signing(ceremony) if matches!(ceremony.step, Step::Waiting { is_taken: true })
        );
        if !is_due || self.is_in_back {
            return;
        }
        let Stage::Signing(mut ceremony) = std::mem::replace(&mut self.stage, Stage::Open) else {
            return;
        };
        let its = (ceremony.option.as_ref()).and_then(|tapped| {
            self.as_it_was_tapped(&ceremony, tapped, turn)?;
            tapped.by_tap.clone()
        });
        let Some(key) = its else {
            self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
            return;
        };
        let id = SignId(turn.number());
        asks_the_second_key(id, &key, &ceremony.to_sign, turn);
        ceremony.sign = id;
        ceremony.step = Step::ByTap { has_a_finger: true };
        ceremony.until = turn.after(BY_TAP);
        self.stage = Stage::Signing(ceremony);
    }

    /// the device couldn't sign with the second key. If nobody has given a finger for this yes, the same press asks for one now.
    pub fn second_key_failed(&mut self, ceremony: &Ceremony, turn: &mut Turn) {
        if matches!(ceremony.step, Step::ByTap { has_a_finger: true }) {
            self.line = Some(Line::Signed(SignedLine::TapNotSetUp));
            return;
        }
        let offer = (ceremony.option.as_ref())
            .and_then(|tapped| self.as_it_was_tapped(ceremony, tapped, turn));
        match offer.and_then(|offer| Some((self.grants_behind(&offer.id)?, offer))) {
            Some((grants, offer)) => self.begins_with(&offer, grants, Takes::TheFirst, turn),
            None => self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile)),
        }
    }

    fn selections(&self) -> Option<Selections> {
        let sections = &self.ordinary()?.terms.sections;
        (!sections.is_empty()).then(|| self.chosen.selections(sections))
    }

    /// The yes that is being signed, if it can still be given just as it was tapped.
    fn as_it_was_tapped(&self, ceremony: &Ceremony, tapped: &Tapped, turn: &Turn) -> Option<Offer> {
        let grants = self.grants_behind(&tapped.option)?;
        let all: Vec<&ChoiceGrant> = grants.iter().collect();
        let is_it = grants == tapped.grants
            && self.selections() == tapped.selections
            && self.signer().ok() == Some(&ceremony.signer)
            && choice_timing(&all, self.checks_at(turn)).state == TimeState::Open;
        let card = self.ordinary()?;
        // The person can have changed on the computer whether a tap is enough, and that alone makes no other card.
        let still_by_tap = tapped.by_tap.is_none()
            || self.is_enough_by_tap(card, card.option(&tapped.option)?, &all);
        self.offer(&tapped.option).filter(|_| is_it && still_by_tap)
    }

    /// Whether the yes that is being signed isn't offered any more, although the card is the same.
    pub fn has_lost_the_choice(&self) -> bool {
        match &self.stage {
            Stage::Signing(ceremony) => (ceremony.option.as_ref())
                .is_some_and(|tapped| self.offer(&tapped.option).is_none()),
            _ => false,
        }
    }

    /// The signature for a choice is there. It leaves once, with the very ticks that it was made for.
    pub fn choice_leaves(
        &mut self,
        ceremony: &Ceremony,
        tapped: &Tapped,
        signature: &[u8],
        verified: Millis,
        turn: &mut Turn,
    ) -> Option<Leaves> {
        let Some(offer) = self.as_it_was_tapped(ceremony, tapped, turn) else {
            self.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
            return None;
        };
        let is_tapped = tapped.by_tap.is_some();
        let key = tapped.by_tap.as_ref().unwrap_or(&ceremony.signer.key);
        match ceremony.to_sign.answer(signature, key) {
            Ok(members) => {
                self.lasting.given = Some(Given {
                    option: tapped.option.clone(),
                    selections: tapped.selections.clone(),
                    bytes: ceremony.to_sign.bytes().to_vec(),
                    key: key.clone(),
                    members: members.clone(),
                });
                let signature = Signature { members, is_tapped };
                let sent = self.send(&offer, Some(verified), Some(signature), turn);
                sent.map(Leaves::ToTheCard)
            }
            Err(wrong) => {
                self.is_a_wrong_signature(wrong, turn);
                None
            }
        }
    }

    /// Notes why nothing could be signed.
    pub fn could_not_sign(&mut self, why: CantSign, by: Clock, turn: &mut Turn) {
        use phone_signed::Timing;
        match why {
            CantSign::Form => {
                self.line = Some(Line::Signed(SignedLine::CannotBeWritten));
                turn.act(Action::Note(Note::CannotBeWritten));
            }
            CantSign::Time(state) => {
                self.line = Some(Line::Signed(SignedLine::Time(Timing { state, by })));
            }
            // Each of these is looked at before the yes can be tapped.
            CantSign::NotOffered | CantSign::NoSession | CantSign::NoPairing => {}
        }
    }
}

fn asks_the_second_key(id: SignId, key: &PublicKey, to_sign: &ToSign, turn: &mut Turn) {
    turn.act(Action::SignByTap(Box::new(SignByTap {
        id,
        key: key.clone(),
        bytes: to_sign.bytes().to_vec(),
    })));
}
