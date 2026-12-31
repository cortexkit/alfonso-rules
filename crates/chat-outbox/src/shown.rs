//! What a page shows of a message. A page needs no rule of its own to draw it.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::causes::Causes;
use crate::events::Millis;
use crate::lists::Awaits;
use crate::names::{Address, ComputerId, FileId, MessageId, To};

/// A message as a page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its id.
    pub id: MessageId,
    /// The id under which the person has sent it. It stays when "Send again" or the way of its files gives the message
    /// another one, so the page can tell that it's the same message.
    pub first_id: MessageId,
    /// Whom it's for.
    pub to: To,
    /// The chat that has it or may have it, for a message that was [`Taken`](State::Taken) or has [`Stopped`](State::Stopped)
    /// after that. Only this one can be asked for it by its id: that another computer has never seen it proves nothing. `None`
    /// while it's on its way, and for one that surely never left.
    pub went_to: Option<Address>,
    /// The chat that has refused it, for a message that has [`Stopped`](State::Stopped) because of that. What is missing, such as a
    /// program, is missing on this computer, also when the Fonso lives on another one by now. `None` when nobody has refused it,
    /// and for one that was refused before this was kept.
    pub refused_by: Option<Address>,
    /// The words. They can always be copied.
    pub text: Arc<str>,
    /// Its files, in their order.
    pub files: Vec<FileId>,
    /// When it was written, in Unix milliseconds.
    pub written: Millis,
    /// How it stands.
    pub state: State,
    /// It has left, and no answer has said what became of it. This also holds in the first seconds, for the try that is under
    /// way. **Whoever deletes the message now can't say that the person's words have never arrived**, for example when this
    /// phone was removed from the account. When this is `false` and the message isn't [`Taken`](State::Taken), nobody has it.
    pub has_left_unanswered: bool,
    /// It still waits at its computer, and the person has asked for it back. It's not known yet whether that has worked, and
    /// until then nothing else is offered. **Say only that it's being taken back.** It can go on after a start of the app.
    pub taking_back: Option<TakingBack>,
    /// What the person can do about it now.
    pub offers: Offers,
}

/// How a message stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's on its way, or has waited for less than six seconds.
    OnItsWay,
    /// It waits. It stays like this while the app tries again by itself.
    Waiting {
        /// What for.
        what: WaitsFor,
        /// Since when, in Unix milliseconds.
        since: Millis,
        /// An earlier try may have arrived. The computer recognizes the next one, so the Fonso gets the message once.
        may_have_arrived: bool,
        /// What the computer has said for it with the last try.
        causes: Option<Causes>,
        /// The published pool reset for this message, in Unix milliseconds. It is not a retry time.
        account_reset_at_ms: Option<Millis>,
    },
    /// The computer has it. The page takes the message away when the chat shows it.
    Taken {
        /// What the computer itself says that the message waits for there.
        awaits: Option<Awaits>,
    },
    /// It doesn't go by itself any more.
    Stopped {
        /// Why.
        why: Why,
        /// The computer's code for it, for the details. It's no text for a person.
        code: Option<String>,
        /// Since when, in Unix milliseconds.
        since: Millis,
        /// What the computer has said for it.
        causes: Option<Causes>,
        /// The published pool reset for this message, in Unix milliseconds. It is not a retry time.
        account_reset_at_ms: Option<Millis>,
    },
}

impl State {
    /// The published pool reset for this message, not when it will be retried.
    pub fn account_reset_at_ms(&self) -> Option<Millis> {
        match self {
            Self::Waiting {
                account_reset_at_ms,
                may_have_arrived: false,
                ..
            } => *account_reset_at_ms,
            Self::Stopped {
                why,
                account_reset_at_ms,
                ..
            } if *why != Why::MayHaveArrived => *account_reset_at_ms,
            Self::Taken { awaits } => awaits.as_ref()?.account_reset_at_ms,
            Self::OnItsWay | Self::Waiting { .. } | Self::Stopped { .. } => None,
        }
    }
}

/// What a message waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// A session with this computer.
    Computer(ComputerId),
    /// The service on this computer. The computer itself is there.
    Service(ComputerId),
    /// This computer is being brought back from a backup, which can take hours, and takes messages when that's done.
    Restore(ComputerId),
    /// The answer of this computer was lost, and it's asked again.
    Answer(ComputerId),
    /// The app has to find out where the Fonso is.
    Place,
    /// The end of the Fonso's move.
    Move,
    /// The Fonso lives on this computer now, and the message was written for another one. The app has to agree. It's
    /// only asked for when the app said so at its start.
    Agreement(ComputerId),
    /// The computer has refused it for now.
    Refusal {
        /// Why.
        by: ForNow,
        /// When it goes again, if the computer has named a time. In Unix milliseconds.
        next: Option<Millis>,
        /// Until when the app goes on trying, in Unix milliseconds. `None` when that isn't sure, because a try may
        /// have arrived, and when it goes on until the [reason](ForNow) is over.
        until: Option<Millis>,
    },
    /// Its files are on their way to the computer. How far they are is known to whoever brings them.
    Files,
    /// This device can't write at the moment, so the message can't leave.
    Storage,
}

/// Why a computer has refused a message for now.
///
/// Mostly the app tries for ten minutes. Some reasons last until somebody does something, which can take hours, and ten
/// minutes of tries never help there: a locked vault, a chat that comes back from the backup, and most of what
/// [pauses](PausedBy) a reply. For those the app goes on until it's over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForNow {
    /// The Fonso's account is at its limit.
    AccountLimit,
    /// No account could be chosen just now.
    NoAccountNow,
    /// The Fonso's account is busy with other answers.
    AccountBusy,
    /// Spending could not be checked before the message was taken.
    SpendCheck,
    /// Something is wrong with the list of models.
    ModelList(ModelList),
    /// The computer's Credential Vault is locked or still starting, and without its key the chat can't be opened.
    VaultNotOpen,
    /// The chat isn't back from the backup yet on this computer.
    Restoring {
        /// What it waits for.
        reason: NotBack,
        /// The folder that it worked in where the backup is from, when the computer names it. For
        /// [`NotBack::NeedsFolder`].
        path: Option<String>,
    },
    /// The Fonso's last reply is paused, and as long as it is, the chat takes no message. Another model or account of the
    /// Fonso changes nothing about it: a paused reply keeps its own.
    ReplyPaused(PausedBy),
    /// Something on the computer is starting or busy.
    Busy,
}

impl ForNow {
    /// What to say when the outbox gives up after one of these refusals.
    pub(crate) fn stopped(self, until: Option<Millis>) -> Why {
        match self {
            Self::SpendCheck => Why::SpendCheckUnavailable,
            by => Why::Refused { by, until },
        }
    }

    /// Whether the app goes on trying until it's over, without counting the ten minutes. **This is the only place that says
    /// it.**
    pub(crate) fn has_no_end(&self) -> bool {
        match self {
            Self::VaultNotOpen | Self::Restoring { .. } => true,
            Self::ReplyPaused(by) => matches!(
                by,
                PausedBy::SignIn
                    | PausedBy::AccountLimit
                    | PausedBy::SpendLimit
                    | PausedBy::SpendCheck
                    | PausedBy::HeldTool
            ),
            Self::AccountLimit
            | Self::NoAccountNow
            | Self::AccountBusy
            | Self::SpendCheck
            | Self::ModelList(_)
            | Self::Busy => false,
        }
    }

    /// Whether it's about the accounts of the Fonso's model, so that it can be over as soon as the Fonso has another one.
    pub(crate) fn is_about_an_account(&self) -> bool {
        matches!(
            self,
            Self::AccountLimit | Self::NoAccountNow | Self::AccountBusy
        )
    }
}

/// What a chat waits for that isn't back from the backup yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotBack {
    /// It's being brought back, or waits for its turn. Also when the computer names no reason, or one that this version
    /// doesn't know.
    Underway,
    /// The person has to choose its folder on this computer.
    NeedsFolder,
    /// The computer that the backup is from still uses it.
    StillUsed,
    /// It couldn't be brought back yet, and the computer keeps trying.
    Failing,
    /// It can be read here, but nobody on this computer answers for its account.
    NeedsOwner,
}

impl NotBack {
    pub(crate) fn of(reason: Option<&str>) -> Self {
        match reason {
            Some("needs_folder") => Self::NeedsFolder,
            Some("still_used") => Self::StillUsed,
            Some("failing") => Self::Failing,
            Some("needs_owner") => Self::NeedsOwner,
            _ => Self::Underway,
        }
    }
}

/// What a paused reply waits for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PausedBy {
    /// The person has to sign in to the model's provider, or to replace a key that it has refused. The computer gives the same cause for both, so
    /// words for it have to be true for both.
    SignIn,
    /// The account that it runs on is at its limit.
    AccountLimit,
    /// A spending limit holds it.
    SpendLimit,
    /// It waits for the runner to be able to check spending.
    SpendCheck,
    /// A tool waits for the person's yes.
    HeldTool,
    /// The program that runs the Fonso restarts.
    Restart,
    /// The computer's word for a cause that this version doesn't know, or none.
    Other(Option<String>),
}

impl PausedBy {
    pub(crate) fn of(cause: Option<String>) -> Self {
        match cause.as_deref() {
            Some("auth_required") => Self::SignIn,
            Some("account_limit") => Self::AccountLimit,
            Some("spend_limit") => Self::SpendLimit,
            Some("spend_check") => Self::SpendCheck,
            Some("tool_held") => Self::HeldTool,
            Some("restart") => Self::Restart,
            _ => Self::Other(cause),
        }
    }
}

/// What is wrong with the list of models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelList {
    /// It isn't trusted any more.
    Withdrawn,
    /// It can't be checked at the moment.
    Unchecked,
    /// It has been replaced by another one.
    Replaced,
    /// The computer names a cause that this version doesn't know.
    Other,
}

/// Why a message has stopped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// It may have arrived. It isn't sent again, not even by the person, unless its computer says that it has never seen it.
    MayHaveArrived,
    /// It was refused for now, for ten minutes or at its turn in the chat, or until a time that is too far away.
    Refused {
        /// Why.
        by: ForNow,
        /// The time that the computer has named, if it's still to come. In Unix milliseconds.
        until: Option<Millis>,
    },
    /// The person has taken it back with [`Event::Edit`](crate::Event::Edit) while it waited at its computer. It surely never
    /// reaches the Fonso, and its words and files are still here.
    ///
    /// **Whoever draws the chat gives the same `Edit` once more, by itself:** as soon as the first one is answered with
    /// [`Answer::Done`](crate::Answer::Done), and also when a chat is opened that has a message like this. Only that puts the
    /// words into the field. Minutes can lie between the two, and in them the field belongs to what the person writes by then:
    /// words that came there unasked would be overwritten by the next letter.
    TakenBack,
    /// It couldn't leave for seven days.
    TooLong,
    /// The Fonso is out of reach, or its new address didn't become known in time. Or a chat with a fixed address isn't
    /// there any more.
    Moved,
    /// Its computer isn't paired any more.
    NotPaired,
    /// The chat isn't running.
    ChatNotRunning,
    /// The Fonso is paused.
    Paused,
    /// No account may be used for this Fonso.
    NoAccount,
    /// An earlier spending check does not cover this key or cost. A new message id starts a new check.
    SpendingPlacementChanged,
    /// Spending could not be checked, so the message was not delivered.
    SpendCheckUnavailable,
    /// The person has answered no to the card about its cost. The limit may have room. Sending again asks with a new card.
    CostDeclined,
    /// The Fonso's program isn't on this computer, or the only copy of it doesn't run. The computer has recorded nothing, so the
    /// same message goes through once the program is installed.
    NoProgram {
        /// The program by the computer's name for it, for example `claude-code`. Without it, it's the one that the chat runs on.
        harness: Option<String>,
        /// There is a copy, and it's known not to work.
        is_broken: bool,
    },
    /// The program is switched off in the computer's settings. Turning it back on, not installing it, makes retry possible.
    ProgramSwitchedOff {
        /// The computer's name for the program, if it named one.
        harness: Option<String>,
    },
    /// The folder that the chat works in isn't there any more. The computer has recorded nothing, so the same message goes through
    /// once the folder is back.
    NoFolder {
        /// The folder, when the refusal names it. A message that the computer had kept for a while comes back without it.
        path: Option<String>,
    },
    /// The chat isn't back from the backup on this computer, and trying again by itself doesn't help. The computer has recorded
    /// nothing, so the same message goes through once that is settled.
    NotRestored {
        /// What the chat waits for. Mostly [`NotBack::NeedsOwner`].
        reason: NotBack,
        /// The folder that it worked in where the backup is from, when the computer names it.
        path: Option<String>,
    },
    /// The messages of the chat are missing on this computer, and the backup doesn't hold them. That never changes by itself.
    NotBackedUp,
    /// The Fonso was moving to another computer or another program for as long as its computer had kept the message. It surely
    /// never reached the Fonso.
    WasMoving,
    /// The model that the Fonso is set to can't answer any more. The person can choose another one, and then send the message
    /// again.
    ModelGone {
        /// What has become of it.
        end: ModelEnd,
        /// The provider's id, when the computer has named the model whole. The Fonso can be set to another one by now.
        provider: Option<String>,
        /// The model's own id. It's there exactly when the provider's is.
        model: Option<String>,
    },
    /// It surely never reached the Fonso. This is the computer's word for the reason, for example `runner_unavailable`.
    /// New words can come at any time.
    NotDelivered(Option<String>),
    /// The Fonso's program has refused it for good. This is the computer's word for the cause.
    HostRefused(Option<String>),
    /// The Fonso is archived.
    Archived,
    /// The chat ends and takes nothing any more.
    Released {
        /// When it's deleted, in Unix milliseconds.
        deleted_at: Option<Millis>,
    },
    /// This device may not send this to this Fonso or room.
    NotAllowed,
    /// The Fonso's runner has refused it for good.
    RunnerRefused,
    /// A part of CortexKit has to check each message before the Fonso gets it, and couldn't. It surely never reached the Fonso.
    /// The computer doesn't say which part it is or why, so don't say that it has stopped.
    NotChecked,
    /// The computer can't take these words.
    Invalid,
    /// It's too large.
    TooLarge,
    /// Its JSON request was too long for the computer.
    RequestTooLong(crate::RequestTooLong),
    /// Another message has gone under this id.
    IdConflict,
    /// It was refused because of its files.
    Files,
    /// One of its files can't go, or all of them together can't.
    File(FileTrouble),
    /// The room has ended.
    RoomEnded,
    /// The person isn't in the room any more.
    NotInRoom,
    /// The computer has refused it with a code that this version doesn't know.
    Unknown,
}

/// Why the model of a Fonso can't answer any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelEnd {
    /// No key or sign-in is left that it could run on.
    NotSignedIn,
    /// The model itself is gone, for example because its provider has retired it.
    Unknown,
}

impl ModelEnd {
    /// What the code of a runner says about the model. `None` for every other code.
    pub(crate) fn of(code: &str) -> Option<Self> {
        match code {
            "provider_not_signed_in" => Some(Self::NotSignedIn),
            "model_unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// Why a message has stopped because of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileTrouble {
    /// The computer takes no file of this size.
    TooLarge {
        /// The largest that it takes, in bytes.
        limit: Option<u64>,
    },
    /// The computer has too little space.
    NoSpace,
    /// The Fonso's model can't take a file of this type, and the chat has no project to put it in.
    NotTaken,
    /// It arrived with other bytes, again and again.
    Damaged,
    /// The computer didn't have the finished uploads any more when the message came, again and again.
    Lost,
    /// The computer's owner has to allow it first that files are written into the project's folder.
    NotPermitted,
    /// The chat's project has another folder now.
    FolderChanged,
    /// The computer doesn't write into the project's folder, because the folder isn't safe.
    FolderUnsafe,
    /// It can't be read on this device any more.
    NotOnThisDevice,
    /// The message has more files than the chat takes.
    TooMany,
    /// The files are too large together.
    TooLargeTogether {
        /// How much they may have together, in bytes.
        limit: Option<u64>,
    },
}

/// What the person wants with a message that they take back from its computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakingBack {
    /// Its words and files, by [`Event::Edit`](crate::Event::Edit).
    Edit,
    /// That it ends, by [`Event::Delete`](crate::Event::Delete).
    Delete,
}

/// What the person can do about a message now. A command that isn't offered is answered with
/// [`Answer::NotNow`](crate::Answer::NotNow).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// [`Event::TryNow`](crate::Event::TryNow). Behind another message it tries that one.
    pub try_now: bool,
    /// [`Event::SendAgain`](crate::Event::SendAgain).
    pub send_again: bool,
    /// [`Event::Edit`](crate::Event::Edit).
    pub edit: bool,
    /// [`Event::Delete`](crate::Event::Delete).
    pub delete: bool,
    /// [`Event::Agree`](crate::Event::Agree).
    pub agree: bool,
}
