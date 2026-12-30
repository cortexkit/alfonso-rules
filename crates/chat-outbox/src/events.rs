//! What goes in and what comes out.

use std::sync::Arc;

use crate::brought::Brought;
use crate::files::{FileOrder, FilesSay};
use crate::lists::{ChatShows, RoomShows, Unsent};
use crate::names::{Address, ComputerId, Door, FileId, FonsoId, Letter, MessageId, To};
use crate::record::Record;
use crate::request::RetryModel;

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
    /// A message from another store, as in [`bring`](crate::bring), while the outbox is running.
    ///
    /// Give the message, wait for [`Answer::Done`] to [`Command::TakeIn`], then delete the other copy. Keep it after
    /// [`Answer::NotStored`] or if the app ends before it hears `Done`, and give it again. A known id is not taken in twice
    /// while the outbox still remembers it. If its id is on an unreadable record, the message comes in stopped under
    /// another id, and `Done` names that id.
    ///
    /// Only give [`Was::NeverLeft`](crate::Was::NeverLeft) once the other sender is surely done with this message: the
    /// outbox sends it.
    TakeIn(Brought),
    /// The person doesn't want to wait for the next try.
    TryNow(MessageId),
    /// The person wants a stopped message to go again. A chat's terminal account-limit refusal requires a fresh
    /// [`RetryOffer`](Self::RetryOffer) and uses the guarded retry operation rather than ordinary enqueue.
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
    /// The person wants to **edit** a message that **another device** has sent and that this chat lists as
    /// [refused](crate::Shows::Refused). To send it again as it is, give [`RetryListed`](Self::RetryListed) instead.
    ///
    /// The words are on the storage before the computer is asked to let go of the entry, and only when it has done so anything
    /// comes of them. **Until then nothing comes into the field.** Meanwhile it's a message here like one that is being taken
    /// back, and [`Message::taking_back`](crate::Message::taking_back) says so.
    ///
    /// Give it only for an entry that has all of its words and no files. The answer is one to [`Command::Edit`]:
    /// [`Answer::Done`], [`Answer::HasArrived`] or [`Answer::NotTakenBack`]. After `Done` it goes on as in
    /// [`Edit`](Self::Edit) for a message that waited. After the last two the outbox doesn't have it any more, and the entry
    /// stands there as before.
    TakeOver {
        /// The message, by the id of its entry. **Without files:** they are on the other device.
        letter: Letter,
        /// The chat that lists it.
        chat: Address,
    },
    /// The person wants to send a message again that **another device** has sent and that this chat lists as
    /// [refused](crate::Shows::Refused). The computer itself finds the original with its files. So nothing of it is given
    /// here, the entry isn't taken back, and it stays on the page as it is until the chat shows something else.
    ///
    /// Give it only for the person's own entry, read from the chat's current watch, that is `refused` and whose content is
    /// `unsent`. **Never for one that is [`Unknown`](crate::Shows::Unknown) or still waits.** That the entry has a time at which it was accepted
    /// proves nothing, and only the computer can say whether the runner took it. Whatever the refusal, it needs a fresh
    /// [`RetryOffer`](Self::RetryOffer) for this chat. A message that the outbox itself has goes again with
    /// [`SendAgain`](Self::SendAgain).
    ///
    /// When [`ChatShows`](Self::ChatShows) says before the first request that this chat doesn't have the entry with this refusal any
    /// more, nothing is sent. Once a request may have left, only its answer counts.
    ///
    /// The outbox keeps only the two ids, the chat and the refusal. It never lists this as a [`Message`](crate::Message),
    /// but [`Outbox::is_unsure`](crate::Outbox::is_unsure) knows the old id. The same command once more joins the attempt that is under
    /// way, and another new id for the same message gets [`Answer::NotNow`].
    ///
    /// The answer is one to [`Command::SendAgain`] under the old id:
    ///
    /// - [`Answer::Done`] with the new id: the computer has said that it took the message.
    /// - [`Answer::RetryIncomplete`]: the computer doesn't have the whole original any more. The entry stays.
    /// - [`Answer::NotNow`]: it isn't possible at the moment, and the entry stays.
    /// - [`Answer::NotTakenBack`]: the refusal was replaced or withdrawn by somebody else, or isn't the current one any more.
    /// - [`Answer::Gone`]: this device has already settled this id.
    /// - [`Answer::NotStored`], [`Answer::BadId`] or [`Answer::IdInUse`]: nothing was begun.
    ///
    /// After `Done` and `NotTakenBack`, [`Action::ReadRetry`] follows. While nobody knows what became of the request, there's
    /// no answer.
    RetryListed {
        /// Whom the message was for.
        to: To,
        /// The chat that lists it.
        chat: Address,
        /// The id of its entry.
        id: MessageId,
        /// A new id, never used before. Every repeat of the request has the same one.
        new_id: MessageId,
        /// The refusal, read from this very entry.
        refusal: Unsent,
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
    /// What this exact chat's fresh watch and the current operation inventory allow. Give `Some` only for an
    /// explicit `sender.retry_unsent: true`, an available operation, and a selection expressed as provider and model
    /// ids with the selected variant and service tier if present (not their display labels). False or absent is not
    /// permission. Clear it on loss of the watch, change of address, or loss of the operation. Every
    /// [`Computer`](Self::Computer) event for this computer forgets it, including another [`Standing::Here`].
    RetryOffer {
        /// The chat whose current sender was observed.
        chat: Address,
        /// The exact model selection, or `None` to clear the offer. This never starts a send or changes a frozen retry.
        model: Option<RetryModel>,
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
    /// Immediately before it leaves, check [`crate::Outbox::may_dispatch`] with the current time, even if the outbox has not
    /// handled any event since issuing the request.
    Send(Request),
    /// After a stored acceptance or a definitive lost claim, fresh-read both exact ids from this chat
    /// (`session.chat_read` with `ids`) and feed the result back through [`Event::ChatShows`]. A chat read is not proof
    /// that this device's retry was accepted.
    ReadRetry {
        /// The original chat, not its Fonso's current address if it moved.
        chat: Address,
        /// The refused entry.
        previous_id: MessageId,
        /// The proposed replacement.
        new_id: MessageId,
    },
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
    /// What the chat shows about this message changed, or the message disappeared.
    /// Read [`Outbox::is_unsure`](crate::Outbox::is_unsure) at sign-out: that flag alone doesn't redraw a chat.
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
    /// [`Event::TakeIn`].
    TakeIn,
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
    /// A withdrawal couldn't be confirmed. Or a guarded retry surely came too late, because another message has already
    /// replaced the refused one, or its refusal isn't the current one any more. The words of this device's own message stay
    /// local. This answer does not authorize withdrawing the original entry or retrying under another id.
    NotTakenBack,
    /// The computer doesn't have the whole original any more, such as one of its files. Nothing was
    /// sent and nothing was withdrawn, so the entry stands there as before. It's only said when no earlier request of this
    /// attempt can have been accepted.
    RetryIncomplete,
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
    /// The first record of a message from another store. No draft ends.
    ///
    /// Put exactly these files under this message in the same transaction. If a file is missing, the whole write has
    /// failed. The other store keeps its copy until [`Answer::Done`] to [`Command::TakeIn`].
    TakeIn {
        /// The message's id here.
        id: MessageId,
        /// The id under which the app has brought it. It's another one when that one was in use here. The files and
        /// everything else that the app has for the message belong to this one.
        brought: MessageId,
        /// What is kept of it.
        record: Record,
        /// Its files, in their order.
        files: Vec<FileId>,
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
            | Self::TakeIn { id, .. }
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
