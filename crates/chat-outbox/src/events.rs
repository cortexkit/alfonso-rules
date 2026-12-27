//! What goes in and what comes out.

use std::sync::Arc;

use crate::files::{FileOrder, FilesSay};
use crate::lists::{ChatShows, RoomShows};
use crate::names::{Address, ComputerId, Door, FileId, FonsoId, Letter, MessageId, To};
use crate::record::Record;

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the device sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It can jump. It carries the waits over an end of the app.
    pub real: Millis,
}

/// A request, from [`Action::Send`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub(crate) u64);

/// A write, from [`Action::Write`] to [`Event::Stored`] or [`Event::NotStored`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WriteId(pub(crate) u64);

/// Something that has happened.
///
/// An event with the number of something that is over changes nothing. Each of the person's commands is answered with
/// exactly one [`Action::Reply`], unless the app ends before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The person has sent a message. The same command may come again after a crash: the id is known for as long as the
    /// message is here and for 48 hours after, and then nothing happens twice.
    Send(Letter),
    /// The person has sent the same thing to several at once, as one letter for each of them.
    ///
    /// **All of them are taken over or none.** Those that are new begin in one [`Write`], and when it fails, none of them is
    /// there. When one of them can't be taken at all, every one is answered with the reason for that one. Each letter gets
    /// its own answer to [`Command::Send`], and from then on it's a message like any other.
    SendTogether(Vec<Letter>),
    /// The person doesn't want to wait for the next try.
    TryNow(MessageId),
    /// The person wants a stopped message to go again. It goes to the end of its line.
    SendAgain {
        /// The message.
        id: MessageId,
        /// A new id, never used before. It's taken only when the computer keeps a final answer under the old one.
        /// [`Answer::Done`] says which id the message has now.
        new_id: MessageId,
    },
    /// The person wants the words back in the field. The message ends.
    ///
    /// **One that is [`Taken`](crate::State::Taken) and still waits has to be taken back from its computer first.** That can
    /// last, and [`Message::taking_back`](crate::Message::taking_back) says so meanwhile. In the end it's answered with
    /// [`Answer::Done`], [`Answer::HasArrived`] or [`Answer::NotTakenBack`]. After `Done` the message has
    /// [stopped](crate::State::Stopped), mostly as [`TakenBack`](crate::Why::TakenBack), and the same command once more puts
    /// its words into the field.
    Edit(MessageId),
    /// The person doesn't want the message any more. One that still waits at its computer is taken back first, as with
    /// [`Edit`](Self::Edit), and after [`Answer::Done`] it's gone.
    Delete(MessageId),
    /// The person wants the words of a message that **another device** has sent and that this chat lists as
    /// [refused](crate::Shows::Refused): to edit them, or to send them again as a message of this device.
    ///
    /// The words are on the storage before the computer is asked to let go of the entry, and only when it has done so anything
    /// comes of them. **Until then nothing is sent and nothing comes into the field.** Meanwhile it's a message here like one that
    /// is being taken back, and [`Message::taking_back`](crate::Message::taking_back) says for what.
    ///
    /// Give it only for an entry that has all of its words. It's answered with [`Answer::Done`], [`Answer::HasArrived`] or
    /// [`Answer::NotTakenBack`]; after the last two the outbox doesn't have it any more, and the entry stands there as before.
    TakeOver {
        /// The message, by the id of its entry. **Without files:** they are on the other device.
        letter: Letter,
        /// The chat that lists it.
        chat: Address,
        /// To send it again, a new id that was never used before. The answer is one to [`Command::SendAgain`], and it names the id
        /// that the message has now.
        ///
        /// `None` to edit it. The answer is one to [`Command::Edit`], and it goes on as after that for a message that waited: see
        /// [`Edit`](Self::Edit).
        new_id: Option<MessageId>,
    },
    /// The person has agreed that the message goes to the computer named by
    /// [`WaitsFor::Agreement`](crate::WaitsFor::Agreement).
    Agree(MessageId),

    /// A request has ended.
    Ended(RequestId, Outcome),
    /// The write is on the storage, whole.
    Stored(WriteId),
    /// The write has failed, and nothing of it is on the storage.
    NotStored(WriteId),

    /// What has become of a [`FileOrder::Bring`].
    Files {
        /// The message.
        id: MessageId,
        /// The chat of that order. An answer to an older order changes nothing.
        to: Address,
        /// What has become of it.
        says: FilesSay,
    },

    /// Where a Fonso is now. To be said for each of [`Outbox::fonsos`](crate::Outbox::fonsos), and again when it
    /// changes. Say [`Place::Unknown`] only after hearing from the computers, not while still waiting for the first news.
    Fonso(FonsoId, Place),
    /// What the Fonso would answer with next: its model, with its provider, and the account if that is known. In whatever words,
    /// as they are only compared. To be said when somebody hears it from the computer, also if it's the same as before.
    ///
    /// When a message waits because of the accounts of one model, and the Fonso has another one by now, the message tries once,
    /// whatever time the computer has named.
    AnswersWith {
        /// The Fonso.
        fonso: FonsoId,
        /// Its model.
        model: String,
    },
    /// The person has opened the app, or has come back to it. What waits until somebody does something, such as opening a
    /// Credential Vault, tries at once.
    Opened,
    /// Whether a computer can be reached. [`Standing::Here`] is to be said for each new session, also when there was one
    /// before. A computer that was never mentioned counts as [`Standing::Away`].
    Computer(ComputerId, Standing),
    /// This session's chat service wakes sleeping Fonsos and accepts a queued message's age.
    /// An end of the session forgets this fact.
    WakesSleeping(ComputerId, bool),
    /// What the list of a chat says of messages.
    ChatShows(ChatShows),
    /// What an answer of a computer shows of a room.
    RoomShows(RoomShows),
    /// Whether messages that wait in this chat can be taken back: the `sender.takeBack` of the chat's own entry. To be said when
    /// it changes, and once for each time that the list's watch is opened, also if it's the same as before. Until somebody says
    /// it, they can't. When the computer answers that it can't do it after all, nothing is offered until it's said once more.
    ///
    /// For a message to a Fonso it counts only as long as that one lives there.
    ChatTakesBack {
        /// The chat.
        chat: Address,
        /// Whether they can.
        is_offered: bool,
    },

    /// Nothing but the time. To be sent when [`Outbox::wake_at`](crate::Outbox::wake_at) has come, and only when no
    /// other event waits. Android can stop the app for a while, and then an answer and the end of the wait for it come
    /// together. So only a `Tick` stops a message because its time is over.
    Tick,
}

/// Where a Fonso is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// It lives here.
    At(Address),
    /// A computer says that it's moving to another computer or another harness. Its messages wait as long as that lasts.
    Moving,
    /// It lives on a computer that this device isn't paired with. Its messages stop at once.
    OutOfReach,
    /// A computer has said that it rests in an archive. Nothing reaches it there, so its messages stop at once.
    Archived,
    /// The computers have been heard from, but the app doesn't know where it is.
    Unknown,
}

/// How the app stands with a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// There is a session.
    Here,
    /// It's paired, but there's no session.
    Away,
    /// It isn't paired any more.
    NotPaired,
}

/// How a request has ended. The client library knows exactly which of them it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran, and this is the service's answer: the whole body, or only what is in its `result`.
    Answered(String),
    /// The service, or the computer in its place, has refused it.
    Refused {
        /// The code of the refusal.
        code: String,
        /// Its `detail` as JSON, if it has one.
        detail: Option<String>,
    },
    /// It surely didn't run.
    DidNotRun(NotRun),
    /// Nobody knows.
    Unknown,
    /// It has run, and the answer is longer than this device takes. Under the same id it would come again, and be as long.
    LeftOut,
}

/// Why a request surely didn't run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotRun {
    /// The computer couldn't be reached, or the connection was gone before the request.
    NoConnection,
    /// The computer or the service on it is starting, busy, or being updated.
    NotReady,
    /// The computer is being brought back from a backup, and the service on it is held until that's done. Only when the computer
    /// says so itself: a service that isn't there for any other reason is [`NotReady`](NotRun::NotReady).
    Restoring,
    /// The request is larger than the library or the computer takes. The next one would be, too.
    TooLarge,
    /// The computer doesn't offer this to this device.
    NotOffered,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Store this. It comes before anything else.
    Write(Write),
    /// Send this change to the computer, once, with a deadline of 30 seconds, and answer with [`Event::Ended`]. It's a message,
    /// a post, or that a message is wanted back.
    ///
    /// Whatever has to be stored before it is stored: the outbox gives a request only after [`Event::Stored`].
    Send(Request),
    /// The answer to a command of the person.
    Reply {
        /// The message that the command named.
        id: MessageId,
        /// What the person wanted.
        command: Command,
        /// What became of it.
        answer: Answer,
    },
    /// Something about the files of a message. It never comes for a message without files.
    Files(FileOrder),
    /// [`Outbox::message`](crate::Outbox::message) has something else to say about this message, or nothing any more.
    Changed(MessageId),
    /// A computer says that this Fonso isn't where the app's list has it. Read the list again.
    PlaceIsOld(FonsoId),
    /// What was kept under this id can't be read. It stays where it is, because it holds somebody's words, until
    /// [`Event::Delete`] names it.
    Unreadable(MessageId),
    /// A computer has refused something with a code that this version doesn't know. For the log.
    UnknownCode {
        /// The message.
        id: MessageId,
        /// The service that was asked.
        service: &'static str,
        /// The operation.
        operation: &'static str,
        /// The code.
        code: String,
    },
    /// A computer has refused something that this crate and its caller should never have asked for. For the log. The
    /// message goes on, or says itself why not.
    OurMistake {
        /// The message.
        id: MessageId,
        /// The service that was asked.
        service: &'static str,
        /// The operation.
        operation: &'static str,
        /// The code.
        code: String,
    },
}

/// A command of the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// [`Event::Send`].
    Send,
    /// [`Event::TryNow`].
    TryNow,
    /// [`Event::SendAgain`].
    SendAgain,
    /// [`Event::Edit`].
    Edit,
    /// [`Event::Delete`].
    Delete,
    /// [`Event::Agree`].
    Agree,
}

/// What became of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It's done, and what it changed is on the storage. The message has this id now.
    ///
    /// After [`Command::Edit`] of a message that waited at its computer, it has only [stopped](crate::State::Stopped) and still
    /// has its words, see [`Event::Edit`].
    ///
    /// Only [`Command::Agree`] is answered without waiting for the storage. If the app ends at once, it's asked again.
    Done(MessageId),
    /// It couldn't be written, so nothing has changed. After [`Command::Send`] the words are still in the field.
    NotStored,
    /// It isn't offered just now, for example because the message has just left.
    NotNow,
    /// There's no such message any more. It has arrived, or an earlier command has ended it.
    Gone,
    /// To [`Command::Edit`] and [`Command::Delete`] of a message that waited at its computer, and to [`Event::TakeOver`]: it's too
    /// late, the Fonso has it.
    HasArrived,
    /// The same, but the message goes on waiting, as far as anybody knows. The person can try again when it's offered.
    NotTakenBack,
    /// The id isn't one that the services take. See [`MessageId`].
    BadId,
    /// Another message has this id. Nothing was taken over, and the words are still in the field.
    IdInUse,
    /// A room takes no files. Nothing was taken over, and the words and the files are still in the field.
    NoFilesHere,
}

/// One write: all its changes together, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// Its number, for [`Event::Stored`] or [`Event::NotStored`].
    pub number: WriteId,
    /// What it changes. No message is in it twice.
    pub changes: Vec<Change>,
}

/// One change of a [`Write`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The first record of a message.
    ///
    /// The draft with these words ends **in the same transaction**. Otherwise an end of the app in between leaves the
    /// words twice or not at all. In the same transaction, too, exactly these files change from the draft to the message. If
    /// one of them isn't there, the write has failed.
    ///
    /// When the message takes the place of another one, there's no draft, and its files change from the other message to this
    /// one.
    Begin {
        /// The message.
        id: MessageId,
        /// What is kept of it.
        record: Record,
        /// Its files, in their order.
        files: Vec<FileId>,
        /// The message that it takes the place of.
        from: Option<MessageId>,
    },
    /// A new record in the place of the last one.
    Keep {
        /// The message.
        id: MessageId,
        /// What is kept of it.
        record: Record,
    },
    /// A new record in the place of the last one, and only the id is left in it. The words aren't needed any more.
    ///
    /// The files of the message go **in the same transaction**, and their bytes after it.
    Bare {
        /// The message.
        id: MessageId,
        /// What is kept of it.
        record: Record,
    },
    /// A new record in the place of the last one, and the words go back to the field.
    ///
    /// The draft with these words and with the files of the message begins **in the same transaction**, for the same reason.
    HandBack {
        /// The message.
        id: MessageId,
        /// What is kept of it.
        record: Record,
        /// Whom it was for. What the person has chosen for a post beside its words goes back to the field with them.
        to: To,
        /// Its words.
        text: Arc<str>,
    },
    /// Nothing is kept of this message any more, and nothing of its files.
    Forget {
        /// The message.
        id: MessageId,
    },
}

impl Change {
    /// The message that is changed.
    pub fn id(&self) -> &MessageId {
        match self {
            Self::Begin { id, .. }
            | Self::Keep { id, .. }
            | Self::Bare { id, .. }
            | Self::HandBack { id, .. }
            | Self::Forget { id } => id,
        }
    }
}

/// A request to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// Its number, for [`Event::Ended`].
    pub number: RequestId,
    /// The computer it goes to.
    pub computer: ComputerId,
    /// The chat or the room there. What goes through one door must not overtake each other.
    pub door: Door,
    /// The service on that computer.
    pub service: &'static str,
    /// The service's operation.
    pub operation: &'static str,
    /// The parameters as JSON.
    pub params: String,
    /// The message ID only on its first try. It isn't part of the call to the computer.
    pub first_try: Option<MessageId>,
}

/// One record as the app finds it when it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The id under which it was stored.
    pub id: MessageId,
    /// Its bytes, whatever they are.
    pub record: Record,
}
