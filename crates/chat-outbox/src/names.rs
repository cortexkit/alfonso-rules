//! Who and what a message is for.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::events::Millis;

macro_rules! name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Takes the name as it is.
            pub fn new(name: impl Into<String>) -> Self {
                Self(name.into())
            }

            /// The name as text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name! {
    /// A message or a post. It's the id of the person's command, the key of the record and the id under which the
    /// computer recognizes a repeat, all in one.
    ///
    /// The services take 1 to 64 letters, digits, `-` and `_`. A new UUID for each message fits.
    MessageId
}

name! {
    /// A paired computer.
    ComputerId
}

name! {
    /// A Fonso, wherever it lives.
    FonsoId
}

name! {
    /// A file that goes with a message, as the app has named it. It stays the same when a photo is made smaller.
    FileId
}

/// The services take no longer one.
const LONGEST_ID: usize = 64;

impl MessageId {
    /// Whether the services take it.
    pub(crate) fn is_good(&self) -> bool {
        let is_good = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
        (1..=LONGEST_ID).contains(&self.0.len()) && self.0.bytes().all(is_good)
    }

    /// The next id for the same message, when it goes on under another one by itself. It's made of this one, so it's the
    /// same again when the app has ended in between.
    pub(crate) fn next(&self) -> Self {
        let numbered = self.0.rsplit_once("-p").and_then(|(id, number)| {
            let is_number = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
            let number = number.parse::<u32>().ok().filter(|_| is_number)?;
            Some((id, number))
        });
        let (id, number) = numbered.unwrap_or((&self.0, 0));
        let ending = format!("-p{}", number.checked_add(1).unwrap_or(1));
        let id: String = id.chars().take(LONGEST_ID - ending.len()).collect();
        Self(id + &ending)
    }
}

/// Where a chat is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Address {
    /// The computer.
    pub computer: ComputerId,
    /// The harness, which is the program that runs the Fonso, as the computer names it. For example `opencode2`.
    pub harness: String,
    /// The session, as the computer names it.
    pub session: String,
}

/// A room as one computer has it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Room {
    /// The computer through which the person reads and writes in it.
    pub computer: ComputerId,
    /// The room's id.
    pub room: String,
}

/// How a message joins what the Fonso is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// It joins the turn that is running, or starts one.
    Steer,
    /// It starts a turn after the one that is running.
    Queue,
}

/// Whom a message is for, and how it goes there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum To {
    /// A Fonso. The message goes wherever it lives.
    Fonso {
        /// The Fonso.
        fonso: FonsoId,
        /// `None` when the chat's facts don't name the mode the person wants. It never changes afterwards, because the
        /// service refuses a repeat with another one.
        mode: Option<Mode>,
    },
    /// A chat whose address never changes, such as a worker's. The chat of a Fonso is named by the Fonso.
    Chat {
        /// The chat.
        chat: Address,
        /// See [`To::Fonso`].
        mode: Option<Mode>,
    },
    /// A room.
    Room {
        /// The room.
        room: Room,
        /// The post wakes those whom it addresses at once, also at night.
        urgent: bool,
        /// The post of the room that it answers, by its number there. The number is the same on every computer that has the room.
        ///
        /// Nobody looks whether that post is still there. The person has answered it, and the answer says so whatever has become of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        answers: Option<u64>,
    },
}

/// What has an order of its own: messages in one line go one after the other, and lines never wait for each other.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Line {
    /// Everything for one Fonso.
    Fonso(FonsoId),
    /// Everything for one chat with a fixed address.
    Chat(Address),
    /// Everything for one room.
    Room(Room),
}

impl To {
    /// The line it stands in.
    pub fn line(&self) -> Line {
        match self {
            Self::Fonso { fonso, .. } => Line::Fonso(fonso.clone()),
            Self::Chat { chat, .. } => Line::Chat(chat.clone()),
            Self::Room { room, .. } => Line::Room(room.clone()),
        }
    }
}

/// What the person has sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    /// Its id, new for each message.
    pub id: MessageId,
    /// Whom it's for.
    pub to: To,
    /// The words.
    pub text: Arc<str>,
    /// The files that go with it, in their order. A room takes none.
    pub files: Vec<FileId>,
    /// When it was written, as the time of day in Unix milliseconds. It's only shown.
    pub written: Millis,
}

/// The one place that a try goes to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Door {
    /// A chat.
    Chat(Address),
    /// A room.
    Room(Room),
}

impl Door {
    /// The computer that has it.
    pub fn computer(&self) -> &ComputerId {
        match self {
            Self::Chat(chat) => &chat.computer,
            Self::Room(room) => &room.computer,
        }
    }
}
