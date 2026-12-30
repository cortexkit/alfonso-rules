//! What became of a tap on "Revoke", and how long that is remembered.
//!
//! The rule stands by itself because another page has it, too: `phone-secrets` ends the permissions on saved keys, whose lists
//! have rows of their own.

use service_answers::Why;

use crate::rows::{NotRevoked, TheirWords};

/// What became of a revoke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapState {
    /// It's on its way.
    Sending,
    /// The computer has done it.
    Revoked {
        /// What it stops with it is still coming to its end.
        stopping: bool,
        /// The reason that it gave beside that.
        why: Option<Why>,
    },
    /// The computer has taken it and will do it later.
    Pending {
        /// What it said about that.
        message: Option<TheirWords>,
        /// The reason why it can't do it now.
        why: Option<Why>,
    },
    /// Nobody knows whether it has arrived.
    NotKnown,
    /// It surely never arrived.
    NotReached,
    /// The computer has refused it, with the reason that it gave.
    NotRevoked(NotRevoked, Option<Why>),
}

/// How the permission of a tap stands on a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnList {
    /// It isn't there, and that is proven.
    Gone,
    /// The list says nothing about it.
    NotRead,
    /// It's there, and the row says itself that it's being removed.
    SaysItself,
    /// Something else stands under its name now.
    Another,
    /// It's there, and a revoke of it can still wait to be done.
    Waits,
    /// It's there like any other.
    Allowed,
}

impl TapState {
    /// Whether this is still worth remembering when a list has come. If not, only the list counts.
    ///
    /// `is_later` says whether the list was asked for after the tap had ended. One from before knows nothing of it.
    pub fn outlives(&self, row: OnList, is_later: bool) -> bool {
        match (self, row) {
            (Self::Sending, _) => true,
            (_, OnList::Gone) => false,
            (state, OnList::NotRead) => *state != Self::NotReached,
            // The person reads it until they try again or leave.
            (Self::NotRevoked(..), row) => row != OnList::SaysItself,
            (_, OnList::SaysItself | OnList::Another) | (Self::NotReached, _) => false,
            _ if !is_later => true,
            (Self::Pending { .. }, row) => row == OnList::Waits,
            // It was given again meanwhile, or the revoke didn't get through. Either way it's allowed now.
            _ => false,
        }
    }
}
