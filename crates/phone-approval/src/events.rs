//! What goes in and what comes out.

use std::fmt;

use approval_standing::Standing;
use phone_signed::Place as Computers;
use service_answers::Json;

use crate::lasting::RowsId;
use crate::page::{CardText, ChoicesVersion, NoCheck, Place, Version, Who};
use crate::signing::{
    Allow, Handed, Introduce, Introduced, Sign, SignByTap, SignEnd, SignId, Signing, ToTheVault,
};
use crate::text::{OpenedText, TextEnd, TextId};
use crate::vault::VaultNews;

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It can be wrong, and it can jump.
    pub real: Millis,
}

/// A reading of the card, from [`Action::Read`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadId(pub(crate) u64);

/// A check of the person, from [`Action::Check`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckId(pub(crate) u64);

impl CheckId {
    /// Any number, for the tests of those who only carry it.
    #[doc(hidden)]
    pub fn for_tests(number: u64) -> Self {
        Self(number)
    }
}

/// An answer, from [`Action::Answer`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnswerId(pub(crate) u64);

/// Something that has happened.
///
/// What comes for a page, a number or a version that is over changes nothing, so the caller needn't sort it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The person or an alert opens a card. One that was open is closed.
    Open(Opening),
    /// The person closes the page. An answer that is on its way goes on.
    Close,

    /// The person taps an option.
    Tap(Tap),
    /// The person selects a folder without answering the card.
    ChooseFolder {
        /// The version on which this folder was shown.
        version: Version,
        /// The offered id for the folder.
        option: String,
    },
    /// The options that allow much more were folded away. The first of two taps on one of them is forgotten, so that nobody finds it half
    /// pressed when they unfold it again.
    Folded,
    /// What size the editor holds now, in UTF-8 bytes, without its value.
    FieldChanged {
        /// The version shown on the field, not the page version.
        version: Version,
        /// How many UTF-8 bytes the value would take.
        bytes: usize,
    },
    /// The person submits the field. A dangerous option is armed separately with [`Event::Tap`].
    Send(Tap),
    /// The reply to a sealing request. Nothing about the value itself enters the page.
    Sealed {
        /// The editor named by the request.
        version: Version,
        /// The sealed value, or `None` when it could not be sealed.
        sealed: Option<crate::Sealed>,
    },
    /// The person chooses a thing, or takes it back.
    Pick {
        /// The version of the page on which it was done.
        version: Version,
        /// The section's key.
        section: String,
        /// The thing's id.
        thing: String,
        /// Whether it's to be chosen. A row that is chosen, by itself or [through](crate::Mark::Through) the thing that it lies in,
        /// is taken out by a tap; every other one is chosen, also one of which only a part is.
        on: bool,
    },

    /// The person taps the yes of a card whose yes is a signature.
    Allow(Allow),
    /// The person switches one of several requests on or off.
    Switch {
        /// The version of the page on which it was done.
        version: Version,
        /// The request's id.
        thing: String,
        /// Whether it's on now.
        on: bool,
    },
    /// The person chooses how long.
    Length {
        /// The version of the page on which it was done.
        version: Version,
        /// The id of the [`Choice`](phone_signed::Choice).
        length: String,
    },

    /// The person ticks the box "Also in this project's other worktrees", or takes the tick back.
    Worktrees {
        /// The version of the page on which it was done.
        version: Version,
        /// Whether it's ticked now.
        on: bool,
    },

    /// The list of a computer's approvals as it is now, whole. To be said whenever it has changed.
    Listed(Listed),
    /// One card came by itself. To be said for every notice of `consent.watch_pending` that is about a card, **also one
    /// that has ended:** only such a notice says later what became of a thing that was allowed.
    Came(Came),
    /// A reading has ended.
    Read(ReadId, Reading),
    /// The computer is there again, the app is in front again, or the person wants another try. A card that couldn't be read
    /// is read again, and so is one that waits for several signed things: when its computer is updated, no notice comes.
    /// Otherwise it does nothing.
    LookAgain,
    /// An opening of the card's text has ended. **Every [`Action::OpenText`] needs one end.**
    TextCame(TextId, TextEnd),
    /// The end of this text was on the screen. Until it's said, no yes can be tapped.
    TextWasRead(TextId),
    /// The last one of these rows was on the screen, on the page or on a sheet of their own. Until it's said, the yes that signs them can't
    /// be tapped. See [`Rows`](crate::Rows).
    RowsWereRead(RowsId),
    /// Whether the app is in front. In the back no text stays, and none is opened. Without a word it is in front. A system
    /// prompt over the app, such as the check of the person, doesn't count as going to the back.
    InFront(bool),
    /// The connection to the open card's computer has ended. The text goes with it.
    ConnectionEnded,
    /// The names of the open page's computer and of its Fonso.
    Names(Names),
    /// What this computer currently says of the app's proof. It's kept for every computer, so it can be said before a card is opened, and
    /// one word is enough until it changes.
    AppProof {
        /// Identifies the computer, not its display name.
        computer: String,
        /// What it knows about the official app.
        proof: AppProof,
    },
    /// Whether approvals with this phone's key count on this computer. To be said for what
    /// [`Approval::needs_standing`](crate::Approval::needs_standing) names, and whenever it changes, also when it isn't known any more. Only
    /// the page of changed settings shows it, see [`Page::key_note`](crate::Page::key_note). It's kept for every computer, so one word is
    /// enough until it changes. Without this event every page is as it was before there was one.
    Standing {
        /// Identifies the computer, not its display name.
        computer: String,
        /// How the key stands there, as [`PhoneKey::view`](approval_standing::PhoneKey::view) says it.
        standing: Standing,
    },

    /// Whether this device may sign for the open card, and with what. To be said for what
    /// [`Approval::signs_for`](crate::Approval::signs_for) names, whenever that or the answer changes. Until then the page
    /// says "Preparing".
    Signing(Signing),
    /// The device's prompt for a signature has ended. **Every [`Action::Sign`] needs an end** as long as it isn't ended by
    /// [`Action::EndSign`].
    ///
    /// The moment is the one at which the device has checked the person for it, on the steady clock, for the same reason as with
    /// [`Event::Checked`]: an app that is stopped right after it hands the signature over much later, when somebody else may have the
    /// device. Where the check and the signature are two steps, it's the moment of the check. For the second key, which asks nobody, it's
    /// that of the signature.
    Signed(SignId, SignEnd, Millis),
    /// What has come of an [`Action::Introduce`]. If it isn't said within ten seconds, the page doesn't wait for it any longer. An
    /// [`Event::Signing`] never says it: this names the very yes that waits.
    Introduced(SignId, Introduced),
    /// The command that an [`Action::ToTheVault`] has become has ended. **Each needs exactly one end,** also when the page was
    /// closed meanwhile.
    Handed(AnswerId, Handed),
    /// How a yes stands with the vault. To be said for every state of the chain, also when the page of its card isn't open.
    /// The states that the chain has from before the app's start are said before the first card is opened, or right after
    /// that: until then the page doesn't know that there's a doubt, and offers the no.
    Vault(VaultNews),

    /// The device's check has ended. **Every [`Action::Check`] needs an end** as long as it isn't ended by
    /// [`Action::EndCheck`]: it goes at the person's pace, so nothing here ends the wait for it.
    ///
    /// The moment is that at which the device has said it, on the steady clock. The event can come much later: the device may stop
    /// the whole app right after the check, and whoever has the device by then hasn't been checked.
    Checked(CheckId, Checked, Millis),
    /// An answer has ended. **Every [`Action::Answer`] needs exactly one end,** also when the page was closed meanwhile,
    /// and also one that comes late.
    Answered(AnswerId, Answered),

    /// Nothing but the time. To be sent when [`Approval::wake_at`](crate::Approval::wake_at) has come, and only when no other
    /// event waits: it ends the wait for an answer.
    Tick,
}

/// Whether the computer accepts this app as the official one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppProof {
    /// The computer has accepted the current session's proof.
    Proven,
    /// The computer has said there is no valid proof.
    NotProven,
    /// The computer hasn't said whether the app can prove it, or doesn't support the question.
    #[default]
    NotKnown,
}

/// A card to be opened.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// Which computer has it. The ids of cards are counted by each computer for itself, so an id alone names nothing.
    pub computer: String,
    /// The card's id.
    pub id: String,
    /// The card, if the list has it. The page then opens at once.
    pub card: Option<Came>,
    /// The names, as far as they are known.
    pub names: Names,
    /// This phone's fingerprint, by which the computer names it in an answered card. Without it no older answer counts as
    /// "you".
    pub own_device: Option<String>,
}

/// The names that stand beside a card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// The computer's name. It's always shown, so it has to be there from the beginning.
    pub computer: String,
    /// The paired computers, by the ids that their vaults have.
    pub vaults: Vec<VaultName>,
    /// The paired computers, by the ids that signed permissions name, which of them has the card, and this device's own names for all
    /// Fonsos. Those are for every card, also for one that nobody signs.
    pub computers: Computers,
}

/// What this device calls the computer of a vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultName {
    /// `fed-computer:` and the first 32 hex digits of the SHA-256 of the computer's public key.
    pub id: String,
    /// The computer's name.
    pub name: String,
}

/// A tap on an option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tap {
    /// The version of the page that was on the screen.
    pub version: Version,
    /// The version of the choices that was on the screen.
    pub choices: ChoicesVersion,
    /// The option's id.
    pub option: String,
}

/// A card, with what is needed to put it in order and to tell its time.
#[derive(Clone, PartialEq)]
pub struct Came {
    /// Which computer it's from.
    pub computer: String,
    /// The card, byte for byte as it came.
    pub card: Json,
    /// How old it is.
    pub age: Age,
}

/// How old something from a computer is, and what is known about that computer's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Age {
    /// The moment on the steady clock when the request for it was *sent*. For a notice of a watch, the moment it arrived.
    ///
    /// What was asked for later is never replaced by what was asked for earlier. And the time a reply needs on its way never
    /// makes a card look longer valid than it is.
    pub asked: Millis,
    /// By how much the right time is ahead of the device's time of day, if anything has said it, for example the answers of
    /// the account service. It's only used for a card without a time of its own.
    pub clock_ahead: Option<Millis>,
}

/// A computer's approvals.
#[derive(Clone, PartialEq)]
pub struct Listed {
    /// Which computer it is.
    pub computer: String,
    /// The cards that wait, also those that couldn't be read. An open card that isn't among them is read once.
    pub cards: Vec<Json>,
    /// How old the list is: the moment when its last whole reading was asked for, or when its last notice came.
    pub age: Age,
}

/// The end of a reading.
#[derive(Clone, PartialEq, Eq)]
pub enum Reading {
    /// The computer has answered. The whole body.
    Answered(Vec<u8>, Age),
    /// The computer has refused it, with this code.
    Refused(String, Age),
    /// No answer came, or the computer isn't there.
    Failed,
}

/// The end of a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// It's the person.
    Verified,
    /// The person has cancelled it, or it was closed.
    Cancelled,
    /// It can't be done on this device.
    NotPossible(NoCheck),
}

/// The end of an answer.
#[derive(Clone, PartialEq)]
pub enum Answered {
    /// The computer has answered. The whole body, which can still be a no. The age counts from the sending.
    Answered(Vec<u8>, Age),
    /// The computer has refused the call itself. It's the same to the page as an answer that says no with the same code.
    Refused {
        /// The code.
        code: String,
        /// The message that came with it. It's never shown. For some codes it holds what the no is about.
        message: String,
    },
    /// It surely wasn't sent.
    NotSent,
    /// Nobody knows whether it has arrived. With the card if it could be read *afterwards*.
    NotKnown(Option<Came>),
}

impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Came")
            .field("computer", &self.computer)
            .field("card_bytes", &self.card.get().len())
            .field("age", &self.age)
            .finish()
    }
}

impl fmt::Debug for Listed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sizes: Vec<_> = self.cards.iter().map(|card| card.get().len()).collect();
        f.debug_struct("Listed")
            .field("computer", &self.computer)
            .field("card_bytes", &sizes)
            .field("age", &self.age)
            .finish()
    }
}

impl fmt::Debug for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(bytes, age) => f
                .debug_struct("Reading::Answered")
                .field("reply_bytes", &bytes.len())
                .field("age", age)
                .finish(),
            Self::Refused(code, age) => f
                .debug_struct("Reading::Refused")
                .field("code_bytes", &code.len())
                .field("age", age)
                .finish(),
            Self::Failed => f.write_str("Reading::Failed"),
        }
    }
}

impl fmt::Debug for Answered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(bytes, age) => f
                .debug_struct("Answered::Answered")
                .field("reply_bytes", &bytes.len())
                .field("age", age)
                .finish(),
            Self::Refused { code, message } => f
                .debug_struct("Answered::Refused")
                .field("code_bytes", &code.len())
                .field("message_bytes", &message.len())
                .finish(),
            Self::NotSent => f.write_str("Answered::NotSent"),
            Self::NotKnown(card) => f.debug_tuple("Answered::NotKnown").field(card).finish(),
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Seal the editor's value before any check or send.
    Seal(crate::ToSeal),
    /// Read the card with this call, or what the ticks on it allow. Answered with [`Event::Read`]. Two can be under way at once.
    Read(ReadId, Call),
    /// Open the text that belongs to the card. Answered with [`Event::TextCame`]. **What comes back is never written down.** An
    /// earlier opening isn't waited for any more.
    OpenText(TextId, Call),
    /// Hand this text to the screen. The page names its number as long as it's to be shown.
    ShowText(Box<OpenedText>),
    /// Ask the device to check the person. Answered with [`Event::Checked`]. The device's prompt takes the app out of the
    /// front, and yet its sessions have to stay.
    Check(Check),
    /// Close the device’s prompt. What it was asked for is over.
    EndCheck(CheckId),
    /// Have these bytes signed with the approval key, for which the device asks whether it's the person. Answered with
    /// [`Event::Signed`]. A yes takes one of them, whatever the card asks for, and as with a check the sessions have to stay.
    Sign(Box<Sign>),
    /// Have this signed with the second key, which asks nobody. Answered with [`Event::Signed`]. **It's only ever one permission, and
    /// its card is on the screen.**
    SignByTap(Box<SignByTap>),
    /// The first key has just introduced the second one. Write this down, bring it to the open card's computer, and say with
    /// [`Event::Introduced`] what has come of it. Meanwhile the sessions have to stay as during a check. It stays true when the yes ends
    /// before that.
    Introduce(Box<Introduce>),
    /// Close the device’s prompt for a signature. What was to be signed isn't wanted any more. It can also name one of the second key, or one
    /// that waits for its [`Event::Introduced`].
    EndSign(SignId),
    /// Hand a signed yes to the chain that brings it to a vault and then to its card. Answered with [`Event::Handed`], and
    /// from then on [`Event::Vault`] says how it stands. Given once and never again by itself.
    ToTheVault(Box<ToTheVault>),
    /// Something for the app's record. It holds no word of the card.
    Note(Note),
    /// Send an answer. **A yes leaves this crate only here and in [`ToTheVault`](Self::ToTheVault).** Only a sealed-input
    /// answer can be repeated after a doubt, with the original sealed bytes.
    Answer {
        /// Its number.
        number: AnswerId,
        /// The call.
        call: Call,
        /// It may begin only before this moment on the steady clock. If the computer isn't there by then, the end is
        /// [`Answered::NotSent`].
        until: Millis,
        /// A sealed field is carried in memory only, even when the answer has a waiting marker on storage.
        sealed: bool,
        /// Whether the device checked the person for this sealed answer.
        sealed_after_check: bool,
    },
}

/// Something that shouldn't happen with a genuine computer and a sound phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// What would be signed doesn't fit into its form.
    CannotBeWritten,
    /// A signature isn't one of these bytes by this key.
    WrongSignature(phone_signed::NoAnswer),
}

/// A call of a service on the card's computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// Which computer it's for.
    pub computer: String,
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
}

/// Answer parameters can carry a permission. Other calls can also contain signing material or a text challenge.
impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let secrets = [
            "signature_b64url",
            "statement_b64url",
            "envelope_b64url",
            "previewChallenge",
            "\"inputs\":",
        ];
        let is_secret = self.operation == "consent.answer"
            || secrets.iter().any(|name| self.params.contains(name));
        let params: &dyn fmt::Debug = if is_secret { &"secret" } else { &self.params };
        f.debug_struct("Call")
            .field("computer", &self.computer)
            .field("service", &self.service)
            .field("operation", &self.operation)
            .field("params", params)
            .finish()
    }
}

/// What the device’s check is for, with the words that stand on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// Its number.
    pub number: CheckId,
    /// The card's question. Empty on a readable media card: the app writes the check's own words from `Media` facts then.
    pub question: CardText,
    /// Who asks.
    pub who: Who,
    /// Where it counts.
    pub place: Place,
    /// What stands on the option that was tapped. Empty on a readable media card, like its
    /// [`Offer::label`](crate::Offer::label).
    pub option: CardText,
    /// What the yes is about, for the title.
    pub about: CheckAbout,
}

/// What a yes behind a check is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckAbout {
    /// The card's [`question`](Check::question).
    TheCard,
    /// Programs that may always run from now on. "Always let these programs run outside the sandbox in this project?" The card's question is about
    /// one command, and would say too little here.
    Programs {
        /// "Always let these programs run outside the sandbox in this project and its other worktrees?"
        with_worktrees: bool,
    },
}
