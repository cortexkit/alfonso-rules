//! What an app hands in, and what it gets to do.

use std::fmt;

use serde_json::Value;

/// The service on the computer that is asked. The question of “Verify it's you” for a move comes from it, too.
pub const SERVICE: &str = "entorhinal";
/// The operation behind [`Order::ReadPlaces`]. It takes no parameters.
pub const PLACES: &str = "enumerate";
/// The operation behind [`Order::Preview`]. It changes nothing.
pub const PREVIEW: &str = "project.move_preview";
/// The operation behind [`Order::Send`].
pub const ASSIGN: &str = "assign_workspace";

/// The computer on which the project is.
#[derive(Clone, PartialEq, Eq)]
pub enum Computer {
    /// The app runs on it.
    This,
    /// Another one.
    Other {
        /// Its id, which the pieces of a sentence carry.
        id: String,
        /// What the person calls it. Empty if the app doesn't know.
        name: String,
    },
}

/// Without the name.
impl fmt::Debug for Computer {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::This => to.write_str("This"),
            Self::Other { id, .. } => write!(to, "Other({id})"),
        }
    }
}

/// Which operations the computer offers to this device. It can change at any time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// [`PREVIEW`].
    pub preview: bool,
    /// [`ASSIGN`].
    pub assign: bool,
}

/// How a request has ended.
#[derive(Clone, Copy)]
pub enum Came<'a> {
    /// The computer's answer, or its refusal, as it came: a refusal with its `code` and `message`, bare or under `error`.
    Said(&'a [u8]),
    /// The request certainly never left this device.
    NotSent,
    /// No answer came, and the request can have arrived. A timeout or a lost connection is this, whatever code the app has for it.
    Nothing,
}

/// Only how long it is: an answer has names in it.
impl fmt::Debug for Came<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Said(bytes) => write!(to, "Said({} bytes)", bytes.len()),
            Self::NotSent => to.write_str("NotSent"),
            Self::Nothing => to.write_str("Nothing"),
        }
    }
}

/// Names one request for a preview, so that only its own answer counts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PreviewId {
    pub(crate) number: u64,
    // An app that makes a new `Move` for each page begins again with the first number. With the workspace, an answer for an earlier page is
    // never taken for the one of another tap.
    pub(crate) workspace: String,
}

/// Names one sending, so that an answer never counts for another press.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SendId {
    pub(crate) key: String,
    /// The same press can go out again, after a lost answer and another press on “Try again”.
    pub(crate) attempt: u32,
}

/// The number of a sheet. Whenever something else stands on it, or something else can be pressed, it's another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SheetId(pub(crate) u64);

/// What the app has to do now. Each request goes out once, and its end comes back once.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Ask what a move would do: [`PREVIEW`] with these parameters. The end goes to [`Move::previewed`](crate::Move::previewed).
    Preview {
        /// To be given back with the answer.
        id: PreviewId,
        /// The parameters.
        params: Value,
    },
    /// Move the project: [`ASSIGN`] with exactly these parameters. The end goes to [`Move::ended`](crate::Move::ended). The computer asks
    /// the person for a check before it answers, and that can take minutes.
    Send {
        /// To be given back with the answer.
        id: SendId,
        /// The `requestKey`, which is in the parameters, too. After a lost answer and “Try again” it's the one of the first press.
        key: String,
        /// The parameters.
        params: Value,
    },
    /// Read the list of projects: [`PLACES`]. The answer goes to [`Move::set_places`](crate::Move::set_places).
    ReadPlaces,
}
