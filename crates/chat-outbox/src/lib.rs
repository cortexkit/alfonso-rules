//! Messages to a Fonso and posts in a room that must arrive, and only once.
//!
//! A person writes something in the underground, puts the phone away, and the system ends the app. The message still has
//! to arrive, although answers get lost, computers are off for days, and the Fonso may live on another computer by then.
//!
//! [`Outbox`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what
//! came back and the time, and says what to store, what to send and what the page shows. Its caller owns the rest. It
//! knows nothing of the system it runs on, so every app can use it.
//!
//! # How it's used
//!
//! At its start the app gives everything that is stored to [`Outbox::start`]. From then on it calls [`Outbox::handle`]
//! with each [`Event`] and the time, and does the [`Action`]s in their order. It waits for the next event at most until
//! [`Outbox::wake_at`], and then sends [`Event::Tick`]. When the system has stopped the app for a while, everything that
//! waits is handled first and the `Tick` last.
//!
//! ```
//! use chat_outbox::{
//!     Action, Address, ComputerId, Event, FonsoId, Found, Letter, MessageId, Mode, Now, Outbox,
//!     Outcome, Place, Standing, State, To,
//! };
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let found = Found { kept: Vec::new(), follow: true };
//! let (mut outbox, actions) = Outbox::start(found, now);
//! assert!(actions.is_empty());
//!
//! // The app says where the Fonso is, and that there's a session with this computer.
//! let (mila, studio) = (FonsoId::new("mila"), ComputerId::new("studio"));
//! let chat = Address {
//!     computer: studio.clone(),
//!     harness: "opencode2".to_owned(),
//!     session: "ses_1".to_owned(),
//! };
//! outbox.handle(Event::Fonso(mila.clone(), Place::At(chat)), now);
//! outbox.handle(Event::Computer(studio, Standing::Here), now);
//!
//! // The person sends something. First it has to be stored.
//! let letter = Letter {
//!     id: MessageId::new("0b7c4a52-3f0e-4c1c-9a57-2f1d5e0f7a11"),
//!     to: To::Fonso { fonso: mila, mode: Some(Mode::Steer) },
//!     text: "Is the release ready?".into(),
//!     files: Vec::new(),
//!     written: now.real,
//! };
//! let id = letter.id.clone();
//! let actions = outbox.handle(Event::Send(letter), now);
//! let [Action::Write(write)] = &actions[..] else {
//!     panic!("nothing but the write");
//! };
//!
//! // Only when that is done, there is a request.
//! let actions = outbox.handle(Event::Stored(write.number), now);
//! let request = actions.iter().find_map(|action| match action {
//!     Action::Send(request) => Some(request),
//!     _ => None,
//! });
//! let request = request.expect("the message leaves");
//! assert_eq!(request.operation, "session.enqueue_user_message");
//!
//! let answer = Outcome::Answered(r#"{"ok":true}"#.to_owned());
//! outbox.handle(Event::Ended(request.number, answer), now);
//! let message = outbox.message(&id).expect("the words stay until the chat shows them");
//! assert_eq!(message.state, State::Taken { awaits: None });
//! ```
//!
//! # The rules in short
//!
//! - **On the storage first.** Before a message's first byte leaves, its record says that it may have left, and where to.
//!   A request comes out only after [`Event::Stored`], so nothing outside can get this wrong.
//! - **Several at once, or none.** What the person sends to several with one tap is one write: see
//!   [`Event::SendTogether`].
//! - **One id for ever.** The computer recognizes a repeat by the id, so a message with an unknown fate goes again under
//!   the same id, with the same words and mode, to the same computer. A new id is taken only when the computer keeps a
//!   final answer under the old one.
//! - **One unknown try can't be unsaid by a later one.** Only a receipt or what the chat's list says of the message settles
//!   it.
//! - **In order within a [`Line`],** one at a time. Lines never wait for each other. A message that has stopped leaves its
//!   line. One that may have arrived at an old address holds up only what goes there, too.
//! - **A message is for a Fonso, not for a computer.** The address is taken right before a try. Whatever surely hasn't
//!   left goes along when the Fonso moves.
//! - **A confirmed move has no deadline of its own.** Only the unsent message's ordinary week still counts. A move
//!   refusal or an unknown address after a move starts a shared 30-minute wait, unless a computer says the move is
//!   still going on. After a restart a move deadline applies only when the app has fresh news of the Fonso's place.
//! - **Taken isn't the end.** The chat can still say that a message never arrived. The words stay until the chat has them.
//! - **With exactly its files, or not at all.** A message with files waits for them as the first in its line. When the
//!   computer doesn't have an upload any more, the files come anew and the message keeps its id. When the computer refuses
//!   them as a part of the message, they go into the project, the text names them, and it's a message with a new id. The new id
//!   is on the storage before anything leaves under it, and a message that may have arrived never gets one. So an app that is
//!   ended at any moment knows every id under which its words can be in a chat.
//! - **A computer that is being brought back from a backup** takes nothing for hours, and says so. A message waits for that as
//!   for any service that isn't there, only the reason that it shows is another one: [`WaitsFor::Restore`].
//! - **Refused is not over.** A refusal that passes is tried again for ten minutes. One that lasts until somebody does
//!   something is tried for as long as the message has: see [`ForNow`].
//! - **Nothing waits without a moment at which it ends.** `limits` has every span.
//!
//! # The states, and what leads out of each
//!
//! | State | On | Back, or an end |
//! |---|---|---|
//! | [`OnItsWay`](State::OnItsWay), [`Waiting`](State::Waiting): the same, but the second shows after six seconds | the computer has it, or its list says that it waits: `Taken`; the Fonso has it, or it was taken back on another device: gone | a final refusal, ten minutes of refusals, 30 minutes waiting for a move without confirmation, seven days without having left, 47 hours in doubt, a doubt from before the clock was set back, a Fonso out of reach or in the archive, a computer that isn't paired any more: `Stopped`; "Edit", "Delete": gone |
//! | [`Taken`](State::Taken) | the Fonso has it; it was taken back on another device; the computer has never seen it; 30 days: gone | the list says that it never arrived, or that nobody knows; its Fonso has moved, and the new place has never seen it; its computer has let go of it for "Edit": `Stopped`; the same for "Delete": gone |
//! | [`Stopped`](State::Stopped) | "Send again": `OnItsWay`, at the end of the line | "Edit", "Delete": gone; the list says that it waits after all: `Taken`; the Fonso has it: gone; its computer has let go of it after "Edit": `TakenBack` |
//! | gone | the bare id stays for 48 hours, and for 60 days when the chat can list the message as undelivered | |
//!
//! [`Why`] a message has stopped decides what is offered:
//!
//! | | "Send again" | "Edit" | "Delete" |
//! |---|---|---|---|
//! | [`MayHaveArrived`](Why::MayHaveArrived), until the computer says that it has [never seen](Shows::NeverSeen) it | no | no | yes |
//! | `MayHaveArrived` with the code `outcome_unknown`: the runner itself doesn't know, so nothing changes it but its arrival | no | no | yes |
//! | `Refused`, `NoAccount`, `NoFolder`, `NotRestored`, `WasMoving` or `NotDelivered` by the chat's list or a `terminal` answer | with a new id, for an account after its pause | yes | yes |
//! | `NotChecked` | only after a direct final refusal with no earlier uncertainty, under the same id | yes | yes |
//! | `SpendingPlacementChanged`, `CostDeclined` | with a new id | yes | yes |
//! | `ModelGone` | with a new id: the computer has refused it for good. The page also leads to the list of models | yes | yes |
//! | `NotDelivered`, because the computer has never seen it | under the same id | yes | yes |
//! | `SpendCheckUnavailable` | with a new id if the chat kept the refusal, otherwise under the same id | yes | yes |
//! | `Refused`, `NoAccount`, `NoProgram`, `ProgramSwitchedOff`, `NoFolder`, `NotRestored`, `TooLong`, `NotPaired`, `ChatNotRunning`, `Paused`, `Moved` | under the same id | yes | yes |
//! | [`File`](Why::File): too little space, damaged, lost, or the project's folder isn't allowed | under the same id | yes | yes |
//! | [`TakenBack`](Why::TakenBack) | with a new id | yes, and the page gives it by itself | yes |
//! | `Moved` for a chat with a fixed address, and all others | no | yes | yes |
//!
//! When the Fonso is out of reach, `Moved` is immediate, or `MayHaveArrived` if a try may have arrived. `Moved` for
//! that reason offers "Send again" only once a paired address is known. Nothing goes out automatically after stopping.
//!
//! # Taking back what waits at its computer
//!
//! While the Fonso works, a message that is `Taken` can wait for its turn for a long time, and the person can still edit or
//! delete it: when the chat's list says that it waits, the chat [gives messages back](Event::ChatTakesBack), and its computer is
//! there. Only that computer can say whether it has worked, so there's a time in which nobody knows.
//! [`Message::taking_back`] says so, the wish is on the storage, and it goes on after an end of the app. The commands are answered
//! at the end of it:
//!
//! | What has become of it | "Edit" | "Delete" | Answered with |
//! |---|---|---|---|
//! | the computer has let go of it, or its entry was withdrawn | `Stopped`, as [`TakenBack`](Why::TakenBack) | gone | [`Done`](Answer::Done) |
//! | it was refused meanwhile, or the computer has never seen it | `Stopped`, for that reason | gone | `Done` |
//! | the Fonso has it | gone when the list says so | the same | [`HasArrived`](Answer::HasArrived) |
//! | nobody knows whether it ran | `Stopped`, as `MayHaveArrived` | gone | [`NotTakenBack`](Answer::NotTakenBack), or `Done` for "Delete" |
//! | it surely waits on; or no call has run for 30 seconds; or nobody can say it for 47 hours | `Taken`, as before | the same | `NotTakenBack` |
//!
//! **After "Edit" the words aren't in the field yet.** The page gives the same command once more, by itself, and that one hands
//! them back: see [`Why::TakenBack`]. After an end of the app nobody waits for an answer any more, and only the state is another
//! one.
//!
//! # A refused message of another device
//!
//! Its entry stands in the chat on all devices, and the person can edit it here or send it again.
//!
//! **To edit it,** the entry has to go first, and then its words may be nowhere else. So [`Event::TakeOver`] stores the words
//! together with the wish, asks the computer to take the entry back, and does the rest only after that:
//!
//! | What has become of the entry | What comes of it |
//! |---|---|
//! | it's gone: by the answer, or because the list has withdrawn it or has never had it | `Stopped`, as [`TakenBack`](Why::TakenBack), and from there on like a message of this device |
//! | it surely stands there as before; no call has run for 30 seconds; the Fonso has it after all; nobody knows whether it ran | the outbox lets go of it, and the entry stays |
//! | nobody can say it for 47 hours | the words stay here without being shown. If the list says later that the entry was withdrawn, they come as `TakenBack`; if it still stands there, they go |
//!
//! Earlier versions of the app also took an entry back to send its words again. What they have left on the storage counts as
//! the last line of the table, but no time ends it: the withdrawal may have run, and then these are the only words.
//!
//! **To send it again,** the entry stays where it is. The computer replaces it, and has its words and files. So
//! [`Event::RetryListed`] stores only the two ids, asks the computer with [`RETRY_UNSENT`], and repeats exactly this request
//! until it's settled, also after an end of the app. Nothing of it is ever a [`Message`] here:
//!
//! | What has become of the request | What stays here |
//! |---|---|
//! | the computer has taken the new message; or it says for sure that the refusal was replaced or isn't the current one | the old id alone, for 48 hours, and both ids are [read again](Action::ReadRetry) |
//! | it was surely refused for another reason, or it surely never ran and isn't offered any more | nothing, and the entry stands there as before |
//! | nobody knows | the two ids, and no other message overtakes the request in this chat |
//!
//! While its computer isn't paired, no message can be sent again. The words can always be copied from
//! [`Message::text`].
//!
//! # What each write is for
//!
//! | Write | For |
//! |---|---|
//! | [`Begin`](Change::Begin) | from here on the words can't get lost. If the message can go at once, the same write says that it may have left |
//! | [`TakeIn`](Change::TakeIn) | the words and files from another store belong to the outbox. No draft ends |
//! | [`Keep`](Change::Keep) before a try | "it may have left", and through which door. A start counts it as unknown |
//! | `Keep` after a try | it's taken, it has stopped, it was refused and until when, or it surely hasn't left after all |
//! | `Keep` after a command | "Send again", or only the id is left. Or that a computer is asked for a message, and later what has become of that |
//! | `Keep` after somebody has set the clock | the times on the records are right again |
//! | [`Bare`](Change::Bare) | the words and the files aren't needed any more |
//! | [`HandBack`](Change::HandBack) | the words are in the field again, and only there |
//! | [`Forget`](Change::Forget) | the time of a bare id or the 30 days of a taken message are over |
//!
//! With a connection, a message the person sends costs one write before it goes and one after. A message taken in from
//! another store is written first as it stood there. That its words aren't needed any more waits up to five minutes for
//! another write to join. A repeat in doubt costs none, because the record says already that it may have left.
//! A try that surely didn't run costs two, and with a session such a message is
//! tried every five seconds for a minute, and then every half minute.
//!
//! # What the caller has to do
//!
//! - **Store each [`Write`] whole or not at all, in the order given,** and answer each with [`Event::Stored`] or
//!   [`Event::NotStored`]. A write that was reported as failed must not appear after a start. The draft in the field ends
//!   and begins in the same transactions, see [`Change`].
//! - **Send each [`Request`] once,** and say how it ended. A request that never ends counts as unknown after five minutes.
//! - **Say where the Fonsos are:** each of [`Outbox::fonsos`], whenever that changes, and once more after
//!   [`Action::PlaceIsOld`]. After a start, say nothing before it's known.
//! - **Say which chats give messages back,** with [`Event::ChatTakesBack`].
//! - **Give "Edit" once more** for a message that has stopped as [`TakenBack`](Why::TakenBack): after the first one is answered with
//!   [`Answer::Done`], and when its chat is opened.
//! - **Say with each new session that a computer is there,** and when it isn't any more. And say when the person
//!   [opens the app](Event::Opened).
//! - **Say what a Fonso answers with,** with [`Event::AnswersWith`], whenever its computer says it.
//! - **Hand on what chats and rooms show,** from the computer and not from the device's own storage. [`Shows::read`] and
//!   [`WaitingPosts::read`] read it as the services write it.
//! - **Ask a chat for what its list doesn't show.** A message that [went to](Message::went_to) this chat and has no entry in a
//!   list that is up to date at its end: read it by its id. See [`ChatShows`].
//! - **Take a refused message back.** Its entry stays in the chat on all devices. So when a message goes from the outbox or
//!   gets another id, and the list has an entry for the old one that was refused or that nobody knows about, the caller owes
//!   the chat a `session.chat_take_back` with the old id. If the chat doesn't list it, that changes nothing.
//! - **Tell a room that a refused post is settled.** The room lists a post that it has refused until somebody dismisses
//!   it. So when "Edit", "Delete" or "Send again" for a stopped post is answered with [`Answer::Done`], the caller owes
//!   the room a `rooms.dismiss_rejected` with the post's old id. If the room doesn't list it, that changes nothing.
//! - **Bring the files.** [`FileOrder`] says when, for which chat and how, and [`Event::Files`] says what has become of it.
//!   The crate `phone-files` does that. Without files, neither ever comes.
//! - **Don't take back the entry of a message that was only [taken over](Event::TakeOver) in vain.** It goes from the outbox while it
//!   still says [what was wanted](Message::taking_back), and no other message has its [`first_id`](Message::first_id). The person
//!   hasn't settled it, and it's in no one of [`Outbox::settled_ids`].
//! - **Look at [`Outbox::left_to_send`] when the app leaves the front.**
//! - **Have the words.** This crate has reasons, and the app has the sentences.
//!
//! # Messages of another device
//!
//! A chat also lists what the person has sent from another device and what still waits there. The outbox knows nothing of these, and it can't
//! edit them, because it has neither their words nor their files. The person can still delete one: [`Others`] asks for it until it's surely
//! gone or surely stays. An app has one for each chat that is open.
//!
//! # Messages of another store
//!
//! An app that had an outbox of its own before calls [`bring`] once, before [`Outbox::start`], on the first start of the
//! version with this one. It makes records of the messages that are still in the old store: what waited goes on waiting,
//! what may have arrived goes again under its id for as long as the computer recognizes it, and what had stopped is as it
//! was. [`bring`] has the table and the order of the steps, in which no message is lost and none goes twice.
//! A message that the app finds while the outbox is running belongs in [`Event::TakeIn`]. Keep the other copy until the
//! outbox answers with [`Answer::Done`].
//!
//! # The way through the crate
//!
//! `names`, `events`, `lists` and `shown` are what goes in and out. `answer` is the table of what the services say, and
//! `request` what they are asked. `files` is what a message knows of its files. `message` is one message, `record` its
//! bytes, `refused` its ten minutes. `brought` makes records of what another store has kept. `machine` takes an event.
//! `commands`, `tries` and `seen` apply it: what the person does, what becomes of a try, and what a chat shows. `settle`
//! then looks at what is due, and `storing` at what is written and when. `wishes` takes back what waits at its computer, and
//! `others` the same for what another device has sent.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod answer;
mod brought;
mod causes;
mod commands;
mod events;
mod files;
mod limits;
mod lists;
mod machine;
mod message;
mod names;
mod others;
mod record;
mod refused;
mod request;
mod retry;
mod seen;
mod settle;
mod shown;
mod storing;
mod tries;
mod turn;
mod wishes;

pub use answer::TookBack;
pub use brought::{Brought, SendAgain, Turned, Was, bring};
pub use causes::Causes;
pub use events::{
    Action, Answer, Change, Command, Event, Kept, Millis, NotRun, Now, Outcome, Place, Request,
    RequestId, Standing, Write, WriteId,
};
pub use files::{FileOrder, FilesSay, Part, Wanted};
pub use lists::{
    Awaits, ChatShows, PostState, ROOMS_HUB, RoomShows, Shows, Unsent, WaitingPost, WaitingPosts,
    WithoutEnd,
};
pub use machine::{Found, LeftToSend, Outbox};
pub use names::{
    Address, ComputerId, Door, FileId, FonsoId, Letter, Line, MessageId, Mode, Room, To,
};
pub use others::{Others, Stays, TakeBack};
pub use record::Record;
pub use request::{
    ENQUEUE, LEGACY_REQUEST_BYTES, RETRY_UNSENT, RequestTooLong, RetryModel, default_request_bytes,
    json_text_bytes, message_body_bytes, request_body_bytes,
};
pub use shown::{
    FileTrouble, ForNow, Message, ModelEnd, ModelList, NotBack, Offers, PausedBy, State,
    TakingBack, WaitsFor, Why,
};
