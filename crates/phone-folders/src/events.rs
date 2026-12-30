//! What goes in, and what has to be done.

use std::fmt;

use phone_merge::ComputerKey;

use crate::page::{Kind, RowKey, SheetId};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// The session with it. `None` while it doesn't answer.
    pub session: Option<Session>,
}

/// A session with a computer, and what the computer offers in it. Each is offered by itself: an older computer has the list and
/// can't be asked for an approval that names the registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    /// Which session it is. A new one gets another number.
    pub number: u64,
    /// The computer offers `enumerate`.
    pub lists: bool,
    /// The computer offers `approve_root_confirmed`.
    pub approves_projects: bool,
    /// The computer offers `approve_workspace_root_confirmed`.
    pub approves_workspaces: bool,
}

/// Something that has happened. One about a page, a sheet, a reading or an approval that is over changes nothing, so the caller
/// needn't sort them out.
#[derive(Clone, Debug)]
pub enum Event<'a> {
    /// All paired computers. To be sent at the start, and whenever a computer or its session changes.
    Computers(Vec<Computer>),
    /// The page of this computer is opened. There is one at a time.
    Open(ComputerKey),
    /// Read the list anew: the app has come to the front with the page, or the person has tapped "Try again".
    Look,
    /// The page is closed.
    Close,
    /// The person has tapped "Approve…" on this row. A sheet opens.
    Press(RowKey),
    /// The person has said yes on this sheet.
    Approve(SheetId),
    /// The person has closed the sheet.
    Dismiss,
    /// How a reading has ended. **Each [`Order::Ask`] gets exactly one,** also when nothing has come.
    Heard(AskId, Came<'a>),
    /// How an approval has ended. **Each [`Order::Approve`] gets exactly one.**
    Ended(CallId, End<'a>),
}

/// How a reading has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The refusal code and the optional list in `error.detail.causes`.
    Refused(&'a str, Option<&'a crate::Causes>),
    /// There was no answer.
    NoAnswer,
}

/// How an approval has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The refusal code and the optional list in `error.detail.causes`.
    Refused(&'a str, Option<&'a crate::Causes>),
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// Without the answer, which holds names and paths.
impl fmt::Debug for Came<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused(code, _) => write!(to, "Refused({code})"),
            Self::NoAnswer => to.write_str("NoAnswer"),
        }
    }
}

/// Without the answer, which holds a path.
impl fmt::Debug for End<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused(code, _) => write!(to, "Refused({code})"),
            Self::NotSent => to.write_str("NotSent"),
            Self::NotKnown => to.write_str("NotKnown"),
        }
    }
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which approval an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask this computer `enumerate` with `{}`, and bring the answer back in [`Event::Heard`].
    Ask {
        /// For [`Event::Heard`].
        id: AskId,
        /// The computer.
        computer: ComputerKey,
    },
    /// Make this change once, and never again by itself. It can come right after an [`Event::Ended`], too. The computer asks the person for a check on this phone first, which takes
    /// up to five minutes. Bring the end back in [`Event::Ended`].
    Approve(Call),
}

/// An approval to be sent.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// For [`Event::Ended`].
    pub id: CallId,
    /// The computer that has the folder.
    pub computer: ComputerKey,
    /// Whose folder it is.
    pub kind: Kind,
    /// The parameters, as JSON. They name the folder as it was on the sheet, and the number of its registration there.
    pub params: String,
}

impl Call {
    /// The operation of the service `entorhinal`.
    pub fn operation(&self) -> &'static str {
        match self.kind {
            Kind::Project => "approve_root_confirmed",
            Kind::Workspace => "approve_workspace_root_confirmed",
        }
    }
}

/// Without the parameters, which hold a path.
impl fmt::Debug for Call {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Call({:?}, {})", self.id, self.operation())
    }
}
