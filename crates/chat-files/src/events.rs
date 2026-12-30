//! What goes in and what comes out.

use std::fmt;

use chat_outbox::{
    Address, ComputerId, FileId, FileOrder, FileTrouble, FilesSay, MessageId, Outcome, Standing,
    Wanted,
};
use upload_pieces::Piece;

use crate::fits::Limits;

/// Whoever the files belong to: a message, or something else that a person sends with files.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(String);

impl OwnerId {
    /// Takes the name as it is. It has to be another one for everything that has files.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for OwnerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<MessageId> for OwnerId {
    fn from(id: MessageId) -> Self {
        Self(id.as_str().to_owned())
    }
}

/// A call to a computer, from [`Action::Call`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// A write, from [`Action::Write`] to [`Event::Stored`] or [`Event::NotStored`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WriteId(pub(crate) u64);

/// A file in the app's folder.
#[derive(Clone, PartialEq, Eq)]
pub struct File {
    /// Its id. It stays the same when a photo is made smaller. Each owner has a file of its own, also when several have the
    /// same bytes.
    pub id: FileId,
    /// Its name in the app's folder. Two owners can name the same one, for example when a person sends one photo to several
    /// Fonsos: each brings it to its own computer.
    pub stored_as: String,
    /// The name that the person knows and that the Fonso gets.
    pub name: String,
    /// Its type, for example `image/jpeg`.
    pub mime: String,
    /// Its bytes.
    pub size: u64,
    /// The SHA-256 of its bytes: 64 hex digits.
    pub sha256: String,
    /// The longest side of a photo in pixels.
    pub long_side: Option<u64>,
}

/// Without the name, which can be private.
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "File({}, {}, {} bytes)",
            self.id, self.stored_as, self.size
        )
    }
}

/// Something that has happened.
///
/// An event about something that is over changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// These files belong together, in this order. It has to be said once for each owner, before anything else about it.
    /// For a message that is when the outbox wants its beginning stored
    /// ([`Change::Begin`](chat_outbox::Change::Begin) without another message that it takes the place of), and not when
    /// the person sends it: the same command can come twice, and by then the files may be those of another message.
    Has {
        /// The owner.
        owner: OwnerId,
        /// Its files.
        files: Vec<File>,
    },
    /// The files have to come to this chat now. The answer is one [`Action::Say`]. A later `Bring` takes the place of this
    /// one.
    Bring {
        /// The owner.
        owner: OwnerId,
        /// Where to and how.
        wanted: Wanted,
    },
    /// These photos have to come to the questions of this computer now, for an answer or a question back. The answer is one
    /// [`Action::PhotosSay`]. A later one takes the place of this one.
    ///
    /// **It can be asked for once more after the photos were there,** because an answer to another question can use up the same
    /// bytes first. Then the computer is asked about each of them, and what it doesn't have any more is brought anew.
    BringPhotos {
        /// The owner.
        owner: OwnerId,
        /// The computer.
        computer: ComputerId,
        /// Exactly these, in this order.
        photos: Vec<FileId>,
    },
    /// The owner waits for something else, and nobody waits for the files. What is there of them stays.
    Rest(OwnerId),
    /// The files belong to another owner now.
    Renamed {
        /// The owner until now.
        old: OwnerId,
        /// The owner from now on.
        new: OwnerId,
    },
    /// The files aren't needed any more, or somebody will give them once more with another [`Has`](Self::Has).
    Free {
        /// The owner.
        owner: OwnerId,
        /// Somebody on the computer may still use the finished uploads, so they stay as they are.
        may_be_used: bool,
    },

    /// This call leaves just now. The time that a piece needs is counted from here. Without this it's counted from
    /// [`Action::Call`], and a piece that has waited behind other calls would look slow.
    Leaves(CallId),
    /// A call has ended.
    Ended(CallId, Outcome),
    /// The call didn't leave, because the bytes of its piece can't be read: the file is gone, or shorter than it was.
    NotReadable(CallId),
    /// The answer to [`Action::MakeSmaller`].
    Smaller {
        /// The photo.
        file: FileId,
        /// The new one, with the same id and another name in the folder. `None` when it can't be made smaller, and then it
        /// goes as it is.
        made: Option<File>,
    },
    /// The write is on the storage, whole.
    Stored(WriteId),
    /// The write has failed, and nothing of it is on the storage.
    NotStored(WriteId),
    /// Whether a computer can be reached. [`Standing::Here`] is to be said for each new session, also when there was one
    /// before. A computer that was never mentioned counts as [`Standing::Away`].
    Computer(ComputerId, Standing),
    /// The session with this computer carries no more bytes of a file for a chat in one call. It counts until the next
    /// [`Computer`](Self::Computer) and has to be said again after it: a computer that was updated may take less.
    Carries {
        /// The computer.
        computer: ComputerId,
        /// The most bytes of a piece.
        max_bytes: u64,
    },
    /// How photos for questions go in the session with this computer. It counts until the next [`Computer`](Self::Computer) and
    /// has to be said after it: a photo waits for this word for a while, because its first call depends on it.
    CarriesPhotos {
        /// The computer.
        computer: ComputerId,
        /// The most bytes of a piece that goes as it is. `None` when the computer takes them only as a text in the JSON.
        max_bytes: Option<u64>,
    },
    /// What this chat takes in one message, whenever a computer says so. Files that were good when the person tapped "send"
    /// can be too many by now, because the Fonso has got another model. Then the owner hears it before anything goes.
    Takes {
        /// The chat.
        chat: Address,
        /// What it takes.
        limits: Limits,
    },
    /// Nothing but the time. To be sent when [`Files::wake_at`](crate::Files::wake_at) has come, and only when no other
    /// event waits.
    Tick,
}

/// What the outbox says about the files of a message.
impl From<FileOrder> for Event {
    fn from(order: FileOrder) -> Self {
        match order {
            FileOrder::Bring { id, wanted } => Self::Bring {
                owner: id.into(),
                wanted,
            },
            FileOrder::Rest { id } => Self::Rest(id.into()),
            FileOrder::Renamed { old, new } => Self::Renamed {
                old: old.into(),
                new: new.into(),
            },
            FileOrder::Free { id, may_be_used } => Self::Free {
                owner: id.into(),
                may_be_used,
            },
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Store this, whole or not at all, and answer with [`Event::Stored`] or [`Event::NotStored`]. A line that isn't there
    /// any more is left out.
    Write(Write),
    /// Send this to the computer, once, with a deadline of 30 seconds, and answer with [`Event::Ended`]. Everything else
    /// for this computer goes first.
    Call(Call),
    /// The computer takes only smaller photos. Make one of this file **under another name in the folder**, and answer with
    /// [`Event::Smaller`]. The old one stays until the line names the new one, so an end of the app in between harms
    /// nothing.
    MakeSmaller {
        /// The photo.
        file: File,
        /// At most so many bytes.
        max_bytes: Option<u64>,
        /// Its longest side has at most so many pixels.
        max_side: Option<u64>,
    },
    /// The answer to an [`Event::Bring`]. For a message, the outbox gets it as
    /// [`Event::Files`](chat_outbox::Event::Files).
    Say {
        /// The owner.
        owner: OwnerId,
        /// The chat of that order.
        to: Address,
        /// What has become of it.
        says: FilesSay,
    },
    /// The answer to an [`Event::BringPhotos`].
    PhotosSay {
        /// The owner.
        owner: OwnerId,
        /// The computer of that order.
        computer: ComputerId,
        /// What has become of them.
        says: PhotosSay,
    },
    /// [`Files::progress`](crate::Files::progress) has something else to say about this owner, or nothing any more.
    Progress(OwnerId),
}

/// What becomes of the photos of an answer or a question back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotosSay {
    /// All of them are there, with these ids in their order. No two are the same.
    There(Vec<String>),
    /// One of them can't be brought. The others are good, and what is there of them stays.
    Stopped {
        /// This one.
        photo: FileId,
        /// Why.
        why: FileTrouble,
        /// The computer's code for it, for the details.
        code: Option<String>,
    },
    /// The computer has refused an operation for a reason that isn't about one photo.
    Refused {
        /// The operation.
        operation: &'static str,
        /// The computer's answer.
        outcome: Outcome,
    },
}

/// One write: all its changes together, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// Its number, for [`Event::Stored`] or [`Event::NotStored`].
    pub number: WriteId,
    /// What it changes. No file is in it twice.
    pub changes: Vec<Change>,
}

/// One change of the line of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// What is known of its upload.
    Upload {
        /// The file.
        file: FileId,
        /// What is kept of it.
        record: Record,
    },
    /// Another file has taken its place, in the same line. The bytes of the old one go after the write, unless another owner
    /// has a file with the same bytes.
    Replaced {
        /// The new one, under the same id.
        file: File,
        /// What is kept of its upload.
        record: Record,
    },
}

/// What is kept of the upload of a file, in this crate's own form.
#[derive(Clone, PartialEq, Eq)]
pub struct Record(pub(crate) Vec<u8>);

/// Without the bytes, which no log needs.
impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Record")
    }
}

impl Record {
    /// Takes over what was kept, whatever it is.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A call to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// Its number, for [`Event::Ended`].
    pub number: CallId,
    /// The computer it goes to.
    pub computer: ComputerId,
    /// The service on that computer.
    pub service: &'static str,
    /// The service's operation.
    pub operation: &'static str,
    /// The parameters as JSON.
    pub params: String,
    /// The bytes that go along with it.
    pub piece: Option<Piece>,
}

/// A file as the app finds it when it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// Whom it belongs to.
    pub owner: OwnerId,
    /// The file.
    pub file: File,
    /// What was kept of its upload.
    pub record: Option<Record>,
}

/// How far the files of an owner are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// The one that is on its way, counted from one.
    pub number: usize,
    /// So many are there altogether.
    pub of: usize,
    /// How much of all their bytes the computer has, from 0 to 100.
    pub percent: u8,
}
