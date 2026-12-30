//! Names of things. Each kind has a type of its own, so that a room's id can't be passed where a Fonso's belongs.

use std::fmt;
use std::sync::Arc;

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        ///
        /// The text is shared, so a copy costs nothing worth counting.
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(Arc<str>);

        impl $name {
            /// The id as the computers write it.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                Self(text.into())
            }
        }

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self(text.into())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&*self.0, f)
            }
        }
    };
}

id!(
    /// A computer's public key. This is what a computer *is*: it stays when the computer gets another name, and one
    /// that was set up anew has a new key and is a new computer.
    ComputerKey
);
id!(
    /// What the place service calls a computer. It isn't a computer's identity: after a restore from a backup, two
    /// computers can have the same one.
    BoxId
);
id!(
    /// A Fonso's id, the same on every computer.
    FonsoId
);
id!(
    /// A room's id, the same on every computer that lists the room.
    RoomId
);
id!(
    /// A question's id. It stays the same when the question moves to another computer with its Fonso, so a half-written
    /// answer is kept under it.
    QuestionId
);
id!(
    /// An approval's id on **one** computer. Each computer counts its cards from 1, so it means nothing without the
    /// computer; see [`ApprovalKey`].
    ApprovalId
);
id!(
    /// A notice's id on **one** computer; see [`NoticeKey`].
    NoticeId
);

/// What an approval is known by: its computer and its id there. Two computers' `el_1` are two cards.
///
/// A notification names the computer that sent it, so a tap on it makes the key from these two parts. Never search the
/// list for the number alone: it may find the card of another computer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApprovalKey {
    /// The computer that asks, and the only one that can take the answer.
    pub computer: ComputerKey,
    /// The card's id on that computer.
    pub id: ApprovalId,
}

/// What a notice is known by: its computer and its id there, for the same reason as [`ApprovalKey`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NoticeKey {
    /// The computer that wrote the notice.
    pub computer: ComputerKey,
    /// The notice's id on that computer.
    pub id: NoticeId,
}
