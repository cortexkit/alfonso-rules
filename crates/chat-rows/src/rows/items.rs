//! What a chat holds, as the chat column draws it. Two things stand on the
//! page itself: what the person wrote and what the Alfonso wrote back, with
//! the cards the Alfonso sends the person. Everything else stands on one
//! quieter ground: the Alfonso's work (each tool call a row, its thinking
//! between the calls) and what reached the Alfonso or left it.
//!
//! These types hold words already chosen. Where the words come from (a
//! stored chat, a tool's own module) is `live.rs`'s business; how they are
//! folded under the chat's settings is `fold.rs`'s.

use std::sync::Arc;

pub use crate::sign::Sign;
use crate::{opens::Opens as ArrivalOpens, words::Body as ReadingBody};

use crate::chat_levels::Kind;

/// How a word or sign is coloured by what it means.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Muted,
    Plain,
    Danger,
    Warning,
    Success,
}

/// A few words with their tone: how a call ended, how an arrival stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub text: String,
    pub tone: Tone,
}

impl Note {
    pub fn new(text: impl Into<String>, tone: Tone) -> Note {
        Note {
            text: text.into(),
            tone,
        }
    }
}

/// How a call ended, at the end of its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trailing {
    /// Lines added and removed by a change to a file.
    Changes {
        added: u64,
        removed: u64,
    },
    /// Still running, for this long so far.
    Running {
        elapsed: Option<String>,
    },
    /// A command left running in the background.
    Background {
        elapsed: Option<String>,
    },
    Text(Note),
}

/// What a row says under its line, when its tool has more to say than a
/// line holds: the question an ask put to the person, a room post's words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub text: String,
    /// Set in the type an ask's question has on its own card.
    pub serif: bool,
    /// The answers an ask offered.
    pub chips: Vec<String>,
    pub note: Option<String>,
}

/// The last lines of a command's output, under its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Preview {
    /// What the box says before any output.
    Waiting(String),
    /// Each line and whether it is an error's.
    Lines(Vec<(String, bool)>),
}

/// What a call counts as when a stretch is folded into one line: "Read 3
/// files", "Ran 12 commands".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sum {
    /// Gathers calls of one kind.
    pub key: String,
    /// Picks the phrase for the count, independently of the row's title.
    pub did: super::tools::Did,
    /// Do not repeat this phrase or give it a count, even if several calls match.
    pub once: bool,
    /// Where a kind names things, the one this call touched, so the same
    /// file read twice counts once.
    pub thing: Option<String>,
}

impl Sum {
    /// What this kind of work says in a folded stretch for the given count.
    pub fn phrase(&self, count: usize, language: alfonso_chat_facts::Language) -> String {
        self.did.phrase(if self.once { 1 } else { count }, language)
    }
}

/// One tool call, as its row.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub id: String,
    /// Which of the settings' kinds the call is: a command, an edit, a
    /// read, a worker, housekeeping or another tool.
    pub group: Kind,
    pub icon: Sign,
    pub title: String,
    /// The quieter second part: a file's folder, an app's name.
    pub subtitle: String,
    /// The title is code: a command, a pattern.
    pub mono: bool,
    /// The title is a file's name, which is cut in its middle when it must
    /// be, so its ending stays.
    pub cut_middle: bool,
    pub failed: bool,
    /// Its result is marked to leave what the Alfonso keeps in mind.
    pub stamped: bool,
    /// Its result has left it.
    pub dropped: bool,
    /// The host stored the call but never sent it to the model, so it
    /// costs nothing there: its token column says so, and not "0 tok".
    pub not_sent: bool,
    pub trailing: Option<Trailing>,
    pub body: Option<Body>,
    pub preview: Option<Preview>,
    /// How long it took, in words.
    pub took: String,
    /// What its result costs in the Alfonso's context, in tokens.
    pub tokens: Option<crate::context::TokenCount>,
    /// When it began and ended, in epoch milliseconds; 0 when not known.
    pub at: i64,
    pub end: i64,
    pub sum: Option<Sum>,
    /// What the Alfonso is doing while this call runs, for the one line a
    /// chat at the Conversation level shows.
    pub doing: Option<Doing>,
    /// The call is a web search resumed after its spending was approved,
    /// whose input names no query: where its own stored record is looked
    /// up, so that its row can name the query that record names.
    pub resumed: Option<Arc<Resumed>>,
    /// The call's tool, key and view pin, from its stored part or, while
    /// the call runs, from the display stream's frame: where the view's
    /// `summary` and the call's records are looked up, so that a stretch's
    /// line can word the call as the shared chat library does
    /// ([`super::tools::summarised`]). None for a call with no key or pin.
    pub pinned: Option<Arc<Pinned>>,
}

impl Call {
    /// When it began, while it runs and that is known.
    pub fn running_since(&self) -> Option<i64> {
        let runs = matches!(self.trailing, Some(Trailing::Running { .. }));
        Some(self.at).filter(|at| runs && *at > 0)
    }
}

/// What the Alfonso is doing while a call runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doing {
    /// The call's key in its chat, by which the chat's facts name the call
    /// that runs now. None for a call that came without one.
    pub key: Option<String>,
    /// "Reading layout.rs", or a command's own description.
    pub words: String,
    /// The row has no words for this tool, so [`Self::words`] only name it:
    /// "Calling lookup". The tool's own view may say more.
    pub only_names: bool,
}

/// What the running call `key` is doing, as its own row in `items` words it,
/// without an ellipsis at the end. None while the chat holds no row of that
/// call, or one that only names the tool.
pub fn doing<'a>(items: &'a [Item], key: &str) -> Option<&'a str> {
    items
        .iter()
        .rev()
        .filter_map(|item| match item {
            Item::Work { entries, .. } => Some(entries.iter().rev()),
            _ => None,
        })
        .flatten()
        .find_map(|entry| match entry {
            Entry::Call(call) => call
                .doing
                .as_ref()
                .filter(|doing| doing.key.as_deref() == Some(key)),
            _ => None,
        })
        .filter(|doing| !doing.only_names)
        .map(|doing| doing.words.trim_end_matches('\u{2026}').trim_end())
}

/// A stored call as its view and records are found: by its tool's name, its
/// key in its chat and the pin of the view its runner named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pinned {
    pub tool: String,
    pub key: String,
    pub pin: String,
}

/// A resumed web search's place: the chat it is in, its key there and the
/// pin of its view. Only a record held for this exact chat, call and pin
/// names its query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumed {
    pub chat: crate::transcript::Key,
    pub call: String,
    pub pin: String,
}

/// What the Alfonso thought between two calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reasoning {
    pub id: String,
    pub text: String,
    /// Gone from the Alfonso's context, with what it cost there before
    /// when that is known.
    pub dropped: Option<crate::context::DroppedReasoning>,
}

/// A module's own line to the Alfonso that came with a call's result and
/// asks nothing of it: the time, how full its context is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    pub from: String,
    pub text: String,
    pub whole: Arc<str>,
    pub time: String,
    pub woke: Option<String>,
}

/// One entry of a block of work.
// Nearly every entry is a call, the largest of the three, so putting calls
// behind a pointer would add an allocation to each and save next to nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Call(Call),
    Reasoning(Reasoning),
    Notice(Notice),
}

impl Entry {
    pub fn id(&self) -> &str {
        match self {
            Entry::Call(call) => &call.id,
            Entry::Reasoning(reasoning) => &reasoning.id,
            Entry::Notice(notice) => &notice.id,
        }
    }
}

/// Who an arrival is from, or who a message is to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Party {
    /// An Alfonso, by its name and, when the fleet has it, its id.
    Alfonso { name: String, id: Option<String> },
    /// The recipient in a Delegated work transcript, named by its kind.
    Worker { kind: String },
    /// A room, a module, or another marked source of an arrival.
    Mark(Mark, Option<String>),
}

pub use crate::words::{Delivery, Mark};

/// One thing that reached the Alfonso or left it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub id: String,
    pub reading: Arc<ArrivalReading>,
    pub from: Party,
    /// The Alfonso a message between Alfonsos is to.
    pub to: Option<Party>,
    /// What it is about: the room's name, the work's title.
    pub subject: Option<String>,
    /// What its words start with, set heavier: who wrote a room's post.
    pub lead: Option<String>,
    pub text: String,
    pub time: String,
    pub urgent: bool,
    /// How a command ended.
    pub ended: Option<Note>,
    /// How it stands now.
    pub status: Option<Note>,
}

/// The destination and reading stay together as the list folds and clones rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArrivalReading {
    pub opens: ArrivalOpens,
    /// The words to read, independent of the card's two-line preview.
    pub body: Option<ReadingBody>,
    pub woke: Option<String>,
    /// What the full reading can name when the card's preview fills a gap.
    pub title: Option<String>,
}

/// Arrivals that came together, with one delivery time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrivals {
    pub id: String,
    pub delivery: Option<Delivery>,
    pub rows: Vec<Arrival>,
}

/// What a press on an ask's card opens: the ask, by its own id, and what the
/// card knows of how it ended, for the dialog to show until it has read the
/// ask whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opens {
    /// The ask's id, as the daemon module that keeps asks (prefrontal) names
    /// it. It comes from the record of the call that filed the ask, or from
    /// the answer that woke the Alfonso.
    pub ask: String,
    /// That module's word for how the ask ended: `answered`, `dismissed` or
    /// `expired`. An ask that still waits never uses it.
    pub outcome: String,
    /// The answer's text, where the person answered and it is known.
    pub answer: Option<String>,
    /// When it closed, in milliseconds, or 0 while that isn't known.
    pub closed_at: i64,
}

/// An ask the Alfonso filed, as its card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskCard {
    /// The card's place in the chat: the call or the answer it stands for.
    /// It is not the ask's id; see `opens`.
    pub id: String,
    /// What a press opens. None makes the card words only: before the
    /// call's record names the ask, when the call filed nothing, and when
    /// prefrontal no longer keeps the ask.
    pub opens: Option<Opens>,
    pub wake_words: Option<Arc<crate::words::Page>>,
    /// The Fonso that was asked instead of the person.
    pub recipient: Option<crate::ask_calls::Recipient>,
    pub question: String,
    /// The card stands in full once, where the newest thing about its ask
    /// happened. Where it was asked earlier it is one quiet line.
    pub stub: bool,
    /// How many questions it holds, in words, when more than one.
    pub count: Option<String>,
    /// Each answer, under its own question for a form.
    pub answers: Vec<(Option<String>, String)>,
    /// Whether it still waits on the person, when that is known. A card
    /// that is known to wait says so in the colour of what waits on the
    /// person; one known to be closed reads "Asked you" even unanswered.
    pub open: Option<bool>,
    /// How it stands, in words, when it has no answer, and that another Fonso
    /// answered.
    pub stands: String,
}

impl AskCard {
    /// Whom the Fonso asked, over the question.
    pub fn heading(&self, language: alfonso_chat_facts::Language) -> String {
        match &self.recipient {
            Some(fonso) => fonso.asked(language),
            None if !self.answers.is_empty() || self.open == Some(false) => {
                chat_words::text(&chat_words::rows::ask_past_person(language))
            }
            None => chat_words::text(&chat_words::rows::ask_present_person(language)),
        }
    }

    /// The line that a card is where the ask was answered further down.
    pub fn stub_line(&self, language: alfonso_chat_facts::Language) -> String {
        use chat_words::{Filling, Of, name, rows, text};
        let question = name(&self.question, Of::Other);
        text(&match &self.recipient {
            Some(fonso) => rows::ask_stub_fonso(
                language,
                question,
                fonso
                    .name
                    .as_deref()
                    .and_then(|name| Filling::name(name, Of::Fonso, None)),
            ),
            None => rows::ask_stub_person(language, question),
        })
    }
}

/// A voice call that ended, as its card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallCard {
    pub id: String,
    /// "Call · 6 min".
    pub title: String,
    /// When it began, and what a press does, or why a press does nothing.
    pub under: String,
    pub call: Arc<crate::call_record::CallRecord>,
    /// The messages the call sent the Alfonso, of those the chat holds.
    pub passed_on: Vec<PassedOn>,
}

impl CallCard {
    /// Whether a press opens what was said.
    pub fn opens(&self) -> bool {
        self.call.has_words()
    }

    /// Both lines, for a screen reader.
    pub fn label(&self) -> String {
        format!("{}. {}", self.title, self.under)
    }
}

/// A message that a voice call sent the Alfonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOn {
    /// The stored message's name, by which the chat goes to it.
    pub message: String,
    /// The person's words in it.
    pub words: String,
}

/// A pointer to an entry in an ask, not a copy of the entry in the chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskReplyCard {
    pub id: String,
    pub ask: Option<String>,
    pub place: ThreadPlace,
    /// The earlier card for this same ask, if the chat holds one that opens it.
    pub earlier: Option<(String, Opens)>,
}

/// The evidence for locating an append in a thread once it is drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadPlace {
    pub text: Option<String>,
    pub position: Option<usize>,
    pub at_ms: i64,
}

/// How a message of the person's stands while it is anything but delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sending {
    pub kind: SendingKind,
    pub text: String,
    /// Why it couldn't be sent, on a line of its own, where there is a
    /// reason to give.
    pub reason: Option<String>,
    pub actions: Vec<Action>,
    /// What a press on the status line itself does, where the message
    /// offers Try now or Send again: the same as that choice's button.
    pub press: Option<Does>,
    /// The status line's tooltip, where it can be pressed.
    pub tip: Option<String>,
}

/// One of the choices under a message that is not delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub label: String,
    /// What a press on it does. None in the design's sample chats, which
    /// show the choice and send nothing.
    pub does: Option<Does>,
}

/// What the person can do about a message of theirs that is not delivered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Sends it again: Try now for one that waits for Occipital, Send
    /// again for one that may not have arrived, both under its first id.
    TryAgain,
    /// Moves it into the turn it waits behind.
    SendNow,
    /// Ask the chat to release a waiting message, then return it to the draft.
    EditWaiting,
    /// Ask the chat to release a waiting message without changing the draft.
    DeleteWaiting,
    /// Opens the doctor without sending the message again.
    CallDoctor,
    /// Opens the question that installs the program the chat runs in.
    InstallProgram,
    /// Opens the settings that name the program the chat runs in.
    ProgramSettings,
    /// Opens the list of models, to choose another than the one that can't
    /// answer any more.
    ChooseModel,
    /// Takes its words back to the message box.
    Edit,
    /// Puts it away. Sends nothing.
    Delete,
    /// Puts it away, too; the name says the message may have been sent.
    Discard,
}

impl Does {
    /// Its name in the key of the control that does it.
    pub fn key(self) -> &'static str {
        match self {
            Does::TryAgain => "retry",
            Does::SendNow => "send-now",
            Does::EditWaiting => "edit-waiting",
            Does::DeleteWaiting => "delete-waiting",
            Does::CallDoctor => "call-doctor",
            Does::InstallProgram => "install-program",
            Does::ProgramSettings => "program-settings",
            Does::ChooseModel => "choose-model",
            Does::Edit => "edit",
            Does::Delete => "delete",
            Does::Discard => "discard",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendingKind {
    /// Not in the chat yet: it floats a little over the page.
    Floating,
    Unconfirmed,
    TemporaryRefusal,
    /// It wasn't sent, and what stopped it is over or being put right, so
    /// its line warns of nothing.
    Unsent,
    Failed,
}

/// The small line over a message that says what it is about, when that is
/// not the chat itself: words written in an ask's thread name the ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    pub label: String,
    /// It names an ask, which a press opens.
    pub asked: bool,
}

/// What the person wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub text: String,
    /// The Alfonso's words the person quoted, inside the message.
    pub quote: Option<String>,
    /// The modules that changed the message before the model got it, by their
    /// ids and in the order they did it. `text` is the changed text then.
    pub changed_by: Vec<String>,
    pub about: Option<About>,
    pub photos: usize,
    pub files: Vec<MessageFile>,
    pub sending: Option<Sending>,
    pub time: String,
}

/// A file the chat shows without retaining its upload bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageFile {
    pub name: String,
    pub mime: Option<String>,
    pub bytes: Option<u64>,
    pub picture: Option<FilePicture>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub stored_chat: Option<crate::transcript::Key>,
    pub sha256: Option<String>,
}

/// A thumbnail from the sending draft or from the stored chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePicture {
    Held(usize),
    Stored(String),
    /// A video waits for the stored thumbnail reply rather than a local
    /// picture. Beside its digest are its shown size and length when the
    /// chat's page gives them, so its tile is drawn at its final size before
    /// that reply comes.
    StoredVideo(String, Option<crate::media::VideoFacts>),
    /// The stored message id and file position, when the host gave no digest.
    SentPosition(String, usize),
}

/// What the Alfonso says to the person, as Markdown: through its `say` tool,
/// or, for an Alfonso that has none, as the reply that ends its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub id: String,
    pub markdown: String,
    /// Which display tags the sender used, and whether the reply is still arriving.
    pub rich: Option<(crate::transcript::RichUi, bool)>,
    /// The person's words it answers.
    pub quote: Option<String>,
    pub about: Option<About>,
    pub time: String,
}

impl Said {
    pub fn quote_text(&self) -> String {
        let (stamp, live) = self
            .rich
            .as_ref()
            .map_or((None, false), |(stamp, live)| (Some(stamp), *live));
        crate::reply_text::quote(&self.markdown, stamp, live)
    }
}

/// An input in a run's transcript that nobody typed in the chat: the
/// system's instructions to the model, or a module's prompt. It stands on
/// its own under the sender's name. Only the opening goes through layout;
/// the Step reader opens the full message by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub id: String,
    /// The id of the message it stands for, which the Step reader opens.
    pub message: String,
    pub from: PromptFrom,
    /// When it was sent, in local time; empty for the system's instructions.
    pub time: String,
    /// At most the first three lines and 280 characters of its text parts
    /// together ([`super::excerpt`]).
    pub excerpt: String,
    /// The message goes on past the excerpt, so its row offers the whole.
    pub more: bool,
    /// Every text part of the message in order, exactly as written, for
    /// copying it whole.
    pub whole: Arc<str>,
}

/// Who sent a [`Prompt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptFrom {
    /// The system's instructions to the model.
    System,
    /// A module, by its display name.
    Module(String),
}

/// A notice in the app's own words, including how a run stands or where its
/// model changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub tone: LineTone,
    /// The line's sign, when it is not its tone's own.
    pub icon: Option<Sign>,
    pub text: String,
    /// A cancellation duplicates the stop already shown under a partial reply.
    pub cancelled: bool,
    /// Countdown words change without changing this row's place or quote.
    pub countdown: bool,
    /// A second sentence of the app's own: why another model answered.
    pub more: Option<String>,
    pub actions: Vec<String>,
    pub said: Option<SaidBy>,
    /// On the note under a reply another model wrote: the model asked for
    /// and the one that answered, as the stored message names them. `text`
    /// says it with their stored ids; the line is drawn naming each from the
    /// catalog names the app holds then, so a name that arrives later
    /// rewords the note without making the chat again.
    pub models: Option<crate::transcript::ModelFallback>,
}

/// What the runner or the provider said about a run, which is not the app
/// speaking: it stays folded to a link until asked for, and is then quoted
/// apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaidBy {
    /// Who said it, as the link names them: "the runner", "the provider".
    pub from: String,
    pub text: String,
    pub open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineTone {
    Failed,
    Waiting,
    Stopped,
    Quiet,
    /// A model changed or another model answered instead.
    Model,
}

/// A change set the Alfonso sends: where and which, its totals, its first
/// files, and how many more there are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub id: String,
    /// A sent card keeps its whole record, including the address of its diff.
    pub media: Option<std::sync::Arc<crate::transcript::SayMedia>>,
    // The older chat scenes carry only the words drawn on the card.
    pub repo: String,
    /// Which change: "Commit 5d20c8a".
    pub change: String,
    pub added: u64,
    pub removed: u64,
    pub files: Vec<ChangedFile>,
    /// "and 4 more files", when the card doesn't list them all.
    pub more: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    /// How the file changed, as one letter: M, A, D.
    pub letter: String,
    pub path: String,
    pub added: u64,
    pub removed: u64,
}

/// A file, a picture or a link the Alfonso sends with its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub media: crate::transcript::SayMedia,
    pub note: Option<String>,
    /// The id of the message that sends it, by which a video's still is
    /// read. None in the design's sample chats (`sample.rs`), which read
    /// nothing.
    pub message: Option<String>,
    /// The stored chat it is read from, as for the person's files
    /// ([`MessageFile::stored_chat`]).
    pub stored_chat: Option<crate::transcript::Key>,
}

/// One thing in a chat, in the order it happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    User(User),
    /// What the Alfonso said to the person with its `say` tool. Where the
    /// chat's settings put its messages in bubbles, this is in one.
    Said(Said),
    /// The reply of an Alfonso with no `say` tool. It is words on the page
    /// whatever the settings.
    Reply(Said),
    /// What the Alfonso wrote that is addressed to nobody: its words
    /// between two calls.
    Commentary {
        id: String,
        text: String,
    },
    /// A run of calls, with the thinking between them and what came with
    /// their results.
    Work {
        id: String,
        entries: Vec<Entry>,
    },
    Arrivals(Arrivals),
    /// A message the Alfonso sent another Alfonso.
    Message(Arrival),
    Ask(AskCard),
    AskReply(AskReplyCard),
    CallCard(CallCard),
    Changes(Changes),
    Media {
        id: String,
        items: Vec<Sent>,
    },
    Line(Line),
    /// The system's instructions or a module's prompt, standing on its own
    /// in a run's transcript.
    Prompt(Prompt),
    /// A voice call's hand-off: the call module's message to the Alfonso,
    /// which carries what the person said on the call inside the module's
    /// own framing for the Alfonso. The chat shows one of its two forms in
    /// the message's place ([`super::fold::shown`]).
    HandOff {
        /// One quiet line with the person's words from the call, always an
        /// [`Item::Line`]. Its id is the hand-off's.
        line: Box<Item>,
        /// The message as the module sent it, made as any other module's
        /// message is.
        sent: Vec<Item>,
    },
    /// A heading over what follows. Only the design's sample chats have
    /// these: they name the case each part of a sample shows. No real chat
    /// holds one.
    Caption {
        id: String,
        text: String,
    },
}

impl Item {
    pub fn id(&self) -> &str {
        match self {
            Item::User(user) => &user.id,
            Item::Said(said) | Item::Reply(said) => &said.id,
            Item::Commentary { id, .. }
            | Item::Work { id, .. }
            | Item::Media { id, .. }
            | Item::Caption { id, .. } => id,
            Item::Changes(changes) => &changes.id,
            Item::Arrivals(arrivals) => &arrivals.id,
            Item::Message(arrival) => &arrival.id,
            Item::Ask(ask) => &ask.id,
            Item::AskReply(reply) => &reply.id,
            Item::CallCard(call) => &call.id,
            Item::Line(line) => &line.id,
            Item::Prompt(prompt) => &prompt.id,
            Item::HandOff { line, .. } => line.id(),
        }
    }
}
