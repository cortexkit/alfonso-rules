//! What the page has for a card whose yes is a signature.
//!
//! What such a card says and what is signed come finished from `phone-signed`. Here is what the person can choose on it, and
//! why there's no yes when there's none. All of it is codes: the sentences are the screen's.

use std::sync::Arc;

use phone_signed::{Choice, Facts, NothingOn, OnlyNo, Timing};
use service_answers::VaultCode;

use crate::authors::NoDoes;
use crate::changes::ChangeRow;
use crate::page::{CardText, Comparison, DryRun, Fact, Labeled, Source};
use crate::vault::LeftOut;

/// What a card says and offers whose yes is a signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    /// What is signed, as facts. The screen makes its sentences from them. `None` if they can't be read.
    pub facts: Option<Arc<Facts>>,
    /// Why the card can only be declined, whatever the person or the device does.
    pub only_no: Vec<OnlyNo>,
    /// On the card of an automation, what it says about itself. **Nobody has signed it.** It's drawn apart from all else, under
    /// "What it says about itself", and never as a reason for a yes.
    pub says_itself: Option<Arc<SaysItself>>,
    /// The changes on a card of changed settings, in the order in which they are drawn and in the computer's words. **Nobody has signed the
    /// words.** Empty for every other card.
    pub changes: Arc<[ChangeRow]>,
    /// What the no does on such a card. On every other card it's nothing to go by.
    pub no_does: NoDoes,
    /// The requests of a Fonso, each with its switch. They stand in the order of
    /// [`SecretUse::requests`](phone_signed::SecretUse::requests), one for each. Empty for every other card.
    pub things: Vec<Switch>,
    /// How long it can be allowed, the narrowest first. With one, there's nothing to choose. Empty if the things switched on
    /// share none.
    pub lengths: Vec<Choice>,
    /// The id of the one that is chosen.
    pub length: Option<String>,
    /// The button for the yes. It's there while the request is open, and stands still while the device signs or the answer is
    /// on its way.
    pub yes: Option<Yes>,
    /// Why there's no such button. Of several reasons it's the one that the person can do least about. `None`, too, where
    /// [`Page::key_note`](crate::Page::key_note) says that the computer takes no answer from this phone.
    pub no_yes: Option<NoYes>,
    /// The vault that a yes goes to first. `None` if it goes only to the card, or if there's only the no.
    pub vault: Option<VaultPlace>,
}

/// What an automation says about itself. It's data and unsigned, like every [`CardText`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaysItself {
    /// A short title.
    pub title: Option<CardText>,
    /// What it does.
    pub explanation: Option<Labeled>,
    /// The author's account of what is new. It isn't here beside a [`comparison`](Self::comparison), which says the same more exactly.
    pub changes: Option<Labeled>,
    /// What is odd about it, each in a sentence of the service.
    pub warnings: Vec<CardText>,
    /// "What changed": the version that the person has allowed, beside this one.
    pub comparison: Option<Comparison>,
    /// "What it can do".
    pub capabilities: Vec<Fact>,
    /// What it would show or send.
    pub preview: Option<Labeled>,
    /// Its program.
    pub source: Option<Source>,
    /// What a trial has shown.
    pub dry_run: Option<DryRun>,
    /// The card's facts. They aren't the signed ones.
    pub facts: Vec<Fact>,
}

/// The switch of one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    /// Names it in [`Event::Switch`](crate::Event::Switch) and in a yes. `None` if the card gives it no id. Then it can't be
    /// switched on.
    pub id: Option<String>,
    /// It's on.
    pub is_on: bool,
    /// A box or a switch belongs beside it. There's none with only one request, on a card that can only be declined, and once the
    /// answer is on its way: an empty box would say that a yes to it could still follow.
    pub can_change: bool,
    /// Why it stays off for good.
    pub stays_off: Option<StaysOff>,
    /// The vault has allowed the others and not this one. "Left out. The computer won't allow this one."
    pub left_out: Option<VaultCode>,
}

/// Why a request can't be switched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaysOff {
    /// Something in it can't be allowed on this device.
    CannotBeAllowed(OnlyNo),
    /// Its own time is over, by the clock of the vault's computer.
    Over,
}

/// The button for the yes. Its words come from the length and from what is switched on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Yes {
    /// What it allows and how.
    pub choice: Choice,
    /// The ids of the requests that it's for, in the card's order. Empty where nothing can be switched.
    pub things: Vec<String>,
    /// The first of two taps was made. The button says "Tap again to allow". It takes two if
    /// [`Choice::reaches_far`](phone_signed::Choice::reaches_far).
    pub is_armed: bool,
}

/// Why no yes is offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoYes {
    /// The reasons are in [`Signed::only_no`].
    OnlyNo,
    /// What the automation's author has written, its source, its changes or what a trial of it did can't be read. It isn't signed, but
    /// it stands nowhere else, and the person should have seen it. Title, prompt and facts never lead here.
    WordsNotReadable,
    /// The caller hasn't given the computer's name, so nobody could see where a yes would count.
    NoComputerName,
    /// The vault has refused it for a reason that another try doesn't change.
    VaultRefused(VaultCode),
    /// Its own time is over, by the clock of the vault's computer, although the card still waits.
    RequestOver,
    /// "Update CortexKit on studio to approve this here." Several things on the card need a signature, and its computer says that
    /// one signature for all of them isn't taken there yet. The sentence names the computer that has the card, see
    /// [`Page::place`](crate::Page::place). After an update the yes comes by itself with the next reading.
    ComputerTooOld,
    /// Its computer hasn't been asked yet since the page was opened. If the app has ended while a yes was with the vault,
    /// nobody knows of that yes any more but this computer. It's also so when the only card that is there came with the reply to
    /// an answer: that one doesn't say whether the computer takes one signature for several things.
    NotReadYet,
    /// This phone can't sign for it, or not yet.
    NotHere(NotHere),
    /// Nothing is switched on, or what is on shares no length.
    NothingOn(NothingOn),
}

/// Why this device can't sign for a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotHere {
    /// "Setting this device up to approve on studio…"
    Preparing,
    /// "To approve this, set up a screen lock on this device."
    NoScreenLock,
    /// "To approve this, add a fingerprint or your face." See [`NoCheck::NoFinger`](crate::NoCheck::NoFinger).
    NoFinger,
    /// "This device can't approve this." See [`NoCheck::NoSensor`](crate::NoCheck::NoSensor).
    NoSensor,
    /// "This phone isn't set up to approve permissions on studio yet. You can still decline." It names the computer that has
    /// the card.
    NotAccepted,
    /// The same, but it's the computer whose vault it is that doesn't know the device's key, and that's another one than the
    /// card's. The sentence names that one: [`VaultPlace::name`].
    NotAcceptedAtTheVault,
    /// "Phone access is off for the vault on studio."
    VaultTakesNoPhones,
    /// "This phone can't approve for this vault. Use a computer."
    VaultRefusesThisPhone,
    /// "Confirm this device on home first." Somebody has to do it at the vault's computer, in its window or with a command.
    VaultWantsAWord {
        /// This phone's fingerprint, for the command.
        phone: String,
    },
    /// This phone isn't paired with the computer whose vault it is. "Answer on a computer."
    VaultIsElsewhere,
    /// "home can't be reached."
    VaultIsAway,
}

/// The vault that a yes goes to first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultPlace {
    /// Its id. `None` if it doesn't know it. Then it's the one of the card's computer.
    pub id: Option<String>,
    /// This phone's own name for its computer. `None` if the two aren't paired.
    pub name: Option<String>,
}

/// What just happened to a yes that is a signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignedLine {
    /// Something has changed while the device signed. "The request changed. Nothing was sent."
    ChangedMeanwhile,
    /// "The signature didn't work. Nothing was sent."
    WrongSignature,
    /// "This can't be approved on this device."
    CannotBeWritten,
    /// It can't be signed at this time, by this clock.
    Time(Timing),
    /// The computer has filed the change of settings once more, because it couldn't check the last approval. "The approval
    /// couldn't be verified. Nothing was changed." It's also so when it doesn't know the key that a choice on an ordinary card was
    /// signed with. Then the card still waits as it was.
    NotVerified,
    /// "Couldn't set this up on studio. Try again." The finger was given so that a tap is enough from now on, and the computer hasn't taken
    /// the device's second key, or that key couldn't sign. Nothing was allowed. The next yes takes a finger again.
    TapNotSetUp,
    /// The vault has allowed nothing, or not all that an automation needs.
    VaultNotAllowed {
        /// The requests that it would have allowed.
        granted: Vec<String>,
        /// The others. For an automation they are what is missing.
        refused: Vec<LeftOut>,
    },
    /// The vault has refused the yes as a whole. Nothing was allowed.
    VaultRefused(VaultCode),
    /// "The vault couldn't be reached in time. Nothing was allowed."
    VaultNotReached,
}
