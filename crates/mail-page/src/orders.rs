//! What the app does next.

use std::fmt;

use crate::{Private, wire::Operation};

/// Something to do now, in this order. No order waits for the answer to another one.
///
/// Each number comes once, and its answer brings it back. If an app has no answer after half a minute, the crate goes on as if it was lost. A
/// commit that lets the system check the person has five minutes.
#[derive(Clone, PartialEq, Eq)]
pub enum Do {
    /// Ask this computer once. **Never send one twice**, also not after the connection was lost: say [`Lost`](crate::Lost) instead. Then
    /// [`Event::Answer`](crate::Event::Answer).
    Ask {
        /// Return it with the answer.
        number: u64,
        /// The computer's key.
        computer: String,
        /// For which part it is, and what it asks for.
        operation: Operation,
        /// The whole body, `{"method":…,"params":…}`. It can have a person's address in it, so it isn't logged.
        body: String,
        /// The service will let this device check that it's the person, with `operator.confirm` on the same connection. Answer that with the
        /// approval key behind the screen lock. Without this, no such question belongs to the order.
        checks: bool,
    },
    /// Open a watch, and say [`Event::Changed`](crate::Event::Changed) as soon as it stands, for each of its signals, and when it ends.
    Watch {
        /// Return it with every signal.
        number: u64,
        /// The computer's key.
        computer: String,
        /// For which part it is, and what it asks for.
        operation: Operation,
        /// The whole body.
        body: String,
    },
    /// Close this watch. It can be gone already.
    Unwatch {
        /// That of its [`Do::Watch`].
        number: u64,
    },
    /// Store this in the place of what is stored for this Fonso. It has the addresses that the Fonso has, so the app seals it, as it does with the
    /// list of permissions.
    Keep(String),
    /// Delete what is stored for this Fonso. It can't be read any more.
    Forget,
    /// Open Gmail, in its app or in the browser, with the account of this address if that's possible.
    OpenGmail {
        /// An address that the Fonso has.
        address: Private,
    },
    /// Open Sign-ins & keys of a computer, at this sign-in, or where an account of Google can be connected.
    OpenSignIns {
        /// The computer's key.
        computer: String,
        /// The sign-in.
        credential: Option<Private>,
    },
    /// Show what counts: [`words::help`](crate::words::help).
    OpenHelp,
    /// Close Mail. A change that is under way goes on, so keep the [`Mail`](crate::Mail) and its timer.
    Close,
}

impl fmt::Debug for Do {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ask {
                number,
                computer,
                operation,
                checks,
                ..
            } => f
                .debug_struct("Ask")
                .field("number", number)
                .field("computer", computer)
                .field("operation", operation)
                .field("checks", checks)
                .finish_non_exhaustive(),
            Self::Watch {
                number,
                computer,
                operation,
                ..
            } => f
                .debug_struct("Watch")
                .field("number", number)
                .field("computer", computer)
                .field("operation", operation)
                .finish_non_exhaustive(),
            Self::Unwatch { number } => write!(f, "Unwatch({number})"),
            Self::Keep(text) => write!(f, "Keep({} bytes)", text.len()),
            Self::Forget => f.write_str("Forget"),
            Self::OpenGmail { .. } => f.write_str("OpenGmail"),
            Self::OpenSignIns { computer, .. } => write!(f, "OpenSignIns({computer:?})"),
            Self::OpenHelp => f.write_str("OpenHelp"),
            Self::Close => f.write_str("Close"),
        }
    }
}
