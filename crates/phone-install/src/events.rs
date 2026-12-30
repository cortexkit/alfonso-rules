//! What goes in and what comes out.

use std::fmt;

use phone_approval::phone_signed::Place;
use phone_approval::{RowsId, SignEnd, SigningHere};

use crate::page::{ChoicesVersion, Version};
use crate::review::PackageKind;
use crate::texts::Text;

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// One moment on the clocks used for waits, review dates and saved requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It can be wrong, and it can jump.
    pub real: Millis,
    /// The clock for the age of saved requests.
    pub lasting: Millis,
}

/// How old an answer is, and what is known about its computer's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Age {
    /// The moment on the steady clock when the question was *sent*. So the way through the network never makes a review look valid
    /// for longer than it is.
    pub asked: Millis,
    /// By how much the computer's clock is ahead of the phone's time of day, if anything has said it.
    pub clock_ahead: Option<Millis>,
}

/// A question, from [`Action::Ask`] to its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// A request to install, from [`Action::Apply`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApplyId(pub(crate) u64);

/// A signature, from [`Action::Sign`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignId(pub(crate) u64);

/// A text of its own page, from [`Action::ShowText`] as long as the page names it. The number means nothing: a screen only compares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextId(pub u64);

/// What the person tapped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The computer that makes the review. For an approval it's the one that needs it, and else one that answers now.
    pub computer: String,
    /// What to do.
    pub what: What,
    /// The sort of the package.
    pub kind: PackageKind,
    /// Its name.
    pub name: String,
    /// The version that was on the screen. For a skill from GitHub it's the commit.
    pub version: String,
    /// Only for a skill from GitHub: the SHA-256 of what is there at that commit, as the computer has offered it.
    pub content: Option<String>,
    /// The title that was on the screen. It's only shown, and nothing is found by it.
    pub title: Option<String>,
}

/// What the person wants to do with a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// Install it on all computers.
    Add,
    /// Put another version in the place of the one that is installed, on all computers.
    Update {
        /// The version that was on the screen as installed. If the review is about another one, there's no yes to it.
        from: Option<String>,
    },
    /// Let this one computer run it.
    ApproveHere,
}

impl Asked {
    /// Whether a request for the one is in the way of the other. What is installed is the same for all computers, but each needs an
    /// approval of its own.
    pub(crate) fn is_about_the_same(&self, other: &Self) -> bool {
        let are_approvals = self.what == What::ApproveHere && other.what == What::ApproveHere;
        self.kind == other.kind
            && self.name == other.name
            && (!are_approvals || self.computer == other.computer)
    }
}

/// The person's yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Yes {
    /// The version of the page that was on the screen.
    pub version: Version,
    /// The version of what was chosen on it.
    pub choices: ChoicesVersion,
    /// The number of the review that was on the screen.
    pub review: String,
    /// Its digest.
    pub digest: String,
    /// A new random name for this request, such as a UUID. The computer does one request only once, however often it hears of it.
    /// When the same request goes once more, this one isn't used.
    pub key: String,
}

/// Something that has happened.
///
/// What comes for a page, a number or a version that is over changes nothing, so the caller needn't sort it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The person taps "Review installation…" or the like. A sheet that was open is closed.
    Open(Asked),
    /// The person closes the sheet. A request that is under way goes on.
    Close,
    /// The person says yes.
    Yes(Yes),
    /// The person chooses a thing, or takes it back.
    Choose {
        /// The version of the page on which it was done.
        version: Version,
        /// The key of the list.
        list: String,
        /// The id of the thing.
        choice: String,
        /// Whether it's chosen now.
        on: bool,
    },
    /// The person allows more access for one automation, or takes it back.
    TickAccess {
        /// The version of the page on which it was done.
        version: Version,
        /// The flow's package.
        package: String,
        /// Whether the box is ticked now.
        on: bool,
    },
    /// The last one of these rows was on the screen, on the page or on a sheet of their own, see [`Page::rows`](crate::Page::rows).
    RowsWereRead(RowsId),
    /// The person taps "Try again" where the page couldn't read what the ticks allow. Another tick does it, too, and so does the
    /// computer when it's there again.
    ReadTicksAgain,
    /// The person taps the button that asks once more: "Try again", "Check again" or "Check status", whichever stands there. **It
    /// never installs anything.** After [`State::NeverArrived`](crate::State::NeverArrived) it brings the review back, and only a
    /// new yes sends the request again.
    CheckAgain,

    /// The person wants to read the program of a flow.
    OpenSource {
        /// The version of the page on which it was tapped.
        version: Version,
        /// The flow's package.
        package: String,
    },
    /// The person wants to compare the files of an update.
    OpenFiles {
        /// The version of the page on which it was tapped.
        version: Version,
        /// The package.
        package: String,
    },
    /// The person wants another try at a text that didn't come.
    ReadAgain,
    /// The person goes back from a text to the review.
    CloseText,

    /// A question has ended. **Every [`Action::Ask`] needs exactly one end,** at the latest after its time.
    Answered(AskId, Reply, Age),
    /// The record of this request is on the storage, and what belongs sealed beside it, too.
    Kept(String),
    /// The record of this request couldn't be written.
    NotKept(String),
    /// What was kept sealed for this request, after an [`Action::FindSigned`]. `None` if it isn't there or its seal is broken. Then the
    /// request never goes once more, but the computer is still asked what became of it.
    FoundSigned(String, Option<RecordText>),
    /// A request has ended. **Every [`Action::Apply`] needs exactly one end,** also when the sheet was closed meanwhile.
    Ended(ApplyId, Ended),

    /// The end of a signature. **Every [`Action::Sign`] needs one,** unless an [`Action::EndSign`] has come for it. One that comes all the
    /// same changes nothing.
    Signed(SignId, SignEnd),
    /// With what this phone signs at this computer, or why it can't, and its own names for everything that a permission can name. To be
    /// said before the first sheet is opened and whenever it changes. Before that the page says that this phone is being set up.
    Signing {
        /// The computer.
        computer: String,
        /// The phone's own names.
        place: Box<Place>,
        /// Whether it can sign.
        signing: SigningHere,
    },
    /// The paired computers and their names, all of them. To be said before the first sheet is opened and whenever it changes. A
    /// request to a computer that isn't among them is given up.
    Computers(Vec<ComputerName>),
    /// Whether there's a session with this computer. Without a word there is none. To be said for each new session, also when the
    /// one before ended without a word: the computer can be a newer version by then.
    Connected(String, bool),
    /// What a computer has installed, as its list says it now.
    Installed(Installed),

    /// Nothing but the time. To be sent when [`Install::wake_at`](crate::Install::wake_at) has come, and only when no other event
    /// waits: it ends the wait for an answer.
    Tick,
}

/// The end of a question.
#[derive(Clone, PartialEq, Eq)]
pub enum Reply {
    /// The computer has answered. The whole body.
    Answered(Vec<u8>),
    /// The computer has refused.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON.
        detail: Option<Vec<u8>>,
    },
    /// No answer came, or there's no session.
    NoAnswer,
}

/// The end of a request.
#[derive(Clone, PartialEq, Eq)]
pub enum Ended {
    /// The computer has answered. The whole body.
    Answered(Vec<u8>),
    /// The computer has refused.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON. For a review that has changed it's the new one.
        detail: Option<Vec<u8>>,
    },
    /// Its answer was lost, and the computer has said afterwards that it's done.
    Done,
    /// It surely wasn't sent.
    NotSent,
    /// Nor was this one: this phone couldn't write it down.
    NotStored,
    /// Nobody knows.
    NotKnown,
}

/// Without the body, which can hold names.
impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => write!(f, "Answered({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::NoAnswer => f.write_str("NoAnswer"),
        }
    }
}

/// Without the body, which can hold names.
impl fmt::Debug for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => write!(f, "Answered({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::Done => f.write_str("Done"),
            Self::NotSent => f.write_str("NotSent"),
            Self::NotStored => f.write_str("NotStored"),
            Self::NotKnown => f.write_str("NotKnown"),
        }
    }
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// Its id.
    pub id: String,
    /// What the person calls it. Two can have the same name.
    pub name: String,
}

/// The packages of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// The computer.
    pub computer: String,
    /// The moment on the steady clock when the list was asked for. A list from before an installation says nothing about it.
    pub asked: Millis,
    /// Its packages.
    pub packages: Vec<InstalledPackage>,
}

/// One version of a package on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledPackage {
    /// Its sort.
    pub kind: PackageKind,
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// It's the version that is chosen for all computers. The one before can still be there beside it.
    pub is_selected: bool,
    /// How it stands on this computer.
    pub state: Here,
}

/// How a package stands on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Here {
    /// "Ready to use."
    Ready,
    /// "Not ready yet." It waits for these modules.
    Waiting {
        /// What they are called.
        modules: Vec<String>,
    },
    /// Somebody has to approve it for this computer.
    NeedsApproval,
    /// It can't run there.
    NotAvailable,
    /// The computer hasn't said it, or not since the installation.
    NotKnown,
    /// There's no session with the computer.
    Offline,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Ask a computer something. Answered with [`Event::Answered`]. It changes nothing there, so it can be sent again after a lost
    /// connection as long as the time lasts.
    Ask {
        /// Its number.
        id: AskId,
        /// The call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// Have the person sign exactly these bytes, with ECDSA on P-256 and SHA-256. Answered with [`Event::Signed`]. The page behind
    /// Android's prompt stays as it is, and nothing is written or sent before the signature is there.
    Sign {
        /// Its number.
        id: SignId,
        /// The bytes. They stand for a permission as soon as they are signed, so they belong into no record.
        bytes: SignedBytes,
    },
    /// Nobody waits for this signature any more, and Android's prompt has to go. Its end isn't needed.
    EndSign(SignId),
    /// Write this record under this name, and answer with [`Event::Kept`] or [`Event::NotKept`]. Nothing of the request goes out
    /// before that. The records that are there at the start go to [`Install::start`](crate::Install::start).
    Keep {
        /// The name: the `request_key` of the request.
        key: String,
        /// What to write.
        record: RecordText,
        /// What to write beside it under the same name, **in a place that only this phone can open:** the signed permissions, if the
        /// request has any. They are as good as the permissions themselves.
        signed: Option<RecordText>,
    },
    /// Bring back what was kept sealed under this name. Answered with [`Event::FoundSigned`], as soon as the place can be opened. It comes
    /// only at a start.
    FindSigned(String),
    /// Delete the record of this name, and what was kept sealed beside it.
    Forget(String),
    /// Send the request. **This is the only place from which an installation leaves,** and it leaves once for each yes. Answered with
    /// [`Event::Ended`].
    Apply {
        /// Its number.
        id: ApplyId,
        /// The call.
        call: Call,
        /// It may begin only before this moment on the steady clock. If the computer isn't there by then, the end is
        /// [`Ended::NotSent`].
        until: Millis,
    },
    /// Hand this text to the screen. The page names its number as long as it's to be shown.
    ShowText(Box<Text>),
}

/// What the person is to sign.
#[derive(Clone, PartialEq, Eq)]
pub struct SignedBytes(pub Vec<u8>);

/// Only the size.
impl fmt::Debug for SignedBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SignedBytes({} bytes)", self.0.len())
    }
}

/// What stands in the record of a request.
#[derive(Clone, PartialEq, Eq)]
pub struct RecordText(pub String);

/// Without the text, which says what the person has chosen and can hold their signature.
impl fmt::Debug for RecordText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RecordText({} bytes)", self.0.len())
    }
}

/// A call of a service.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// The computer.
    pub computer: String,
    /// The service.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// Without the parameters, which say what the person has chosen.
impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            computer,
            operation,
            params,
            ..
        } = self;
        write!(f, "Call({operation} at {computer}, {} bytes)", params.len())
    }
}
