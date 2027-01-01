//! One entry of a chat as the thing its row shows.
//!
//! [`thing`] looks at one entry alone, at what the whole chat is set to
//! ([`Setting`]) and at the few answers the app has beside the chat
//! ([`Outside`]). The same entry always gives the same thing, whichever way
//! and in which order the chat arrived. What depends on other entries is in
//! [`super::making`].
//!
//! The members of an entry's `content` have the names they have on a stored
//! message and its parts. What is true of a whole step of a reply is in
//! `content.step`.
//!
//! An entry this version can't show is one quiet line and never a gap. Two kinds
//! are never drawn in a chat, so nothing stands in their place.

mod answer;
mod arrival;
mod call;
mod numbered;
mod say;

use std::sync::Arc;

use occipital_chat_list::{Entry, Kind, State};
use serde_json::{Map, Value};

use super::commands::Command;
use crate::ask_calls::Standing;
use crate::clock::{Zone, day_of, written_at};
use crate::context::MessageState;
use crate::model_names::{ModelName, Names};
use crate::rows::items::{
    self, Action, Item, Line, LineTone, MessageFile, Party, PassedOn, Reasoning, Said, SaidBy,
    Sending, SendingKind, User,
};
use crate::rows::steps::Thing;
use crate::rows::tools::AskTo;
use crate::transcript::{
    FOLDER_GONE, Key, Message, ModelFallback, ModelGone, NOT_CHECKED, Naming, Part, QueuedSend,
    Restoring, StepReply, VAULT_UNAVAILABLE, Whose, choose_model, computer_label, folder_gone,
    is_spending_unchecked, spend_check_unsent, step_reply, who_said,
};
use chat_words::{Language, Of, list, name, text};

/// What stands for an entry whose kind, state or reason is newer than this
/// version.
pub fn cant_show(language: Language) -> String {
    text(&list::unsupported_part(language))
}
/// What stands for a message or a part whose stored data is damaged.
fn cant_read(language: Language) -> String {
    text(&list::unreadable_part(language))
}

/// What the app knows beside the chat. An answer can change while the chat
/// stays as it is: the app then says so ([`super::making::Making::heard`]).
/// What a call did is on its entry, as its record (`content.record`) or, while
/// it runs, its start record (`content.start`).
pub trait Outside {
    /// A Fonso's name, by its id.
    fn name(&self, agent: &str) -> Option<String>;
    /// How the ask with this id stands.
    fn standing(&self, ask: &str) -> Standing;
    /// The call that filed this ask says that the ask has ended. What the app read
    /// of it before, while another Fonso had it, isn't how it stands any more.
    fn over(&self, _ask: &str) {}
    /// What Magic Context last said of a stored message.
    fn mark(&self, message: &str) -> Option<&MessageState>;
    /// The `summary` of the view with this pin, which the maker of a tool
    /// serves ([`crate::summed`]).
    fn summary(&self, pin: &str) -> Option<&Value>;
    /// What the app knows of a message of the person's that waits, was refused
    /// or may not have arrived, by its entry's name. None when this app neither
    /// sent it nor tried to delete it.
    fn sent(&self, _message: &str) -> Option<SentHere> {
        None
    }
    /// The name held for the model with this id
    /// ([`model_names::id`](crate::model_names::id)).
    fn model(&self, _id: &str) -> Option<ModelName> {
        None
    }
    /// What a sentence calls the computer that serves the chat
    /// ([`computer_within`](crate::transcript::computer_within)). None when the
    /// app can't say which one it is.
    fn computer(&self) -> Option<String> {
        None
    }
}

/// What an app knows of a message of the person's beside its entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SentHere {
    /// How it stands for the app that sent it, with what the person can do
    /// about it. It takes the place of the entry's own words, which are the same
    /// for everyone.
    pub standing: Option<Sending>,
    /// Its files as the app that sent it has them. The entry of a message that
    /// waits knows a picture only by its name.
    pub files: Vec<MessageFile>,
    /// Why the chat still has it, though the person deleted it here.
    pub not_deleted: Option<String>,
    /// A pending request must not race another press, even in a second window.
    pub withdrawal: Option<Withdrawal>,
}

/// What the app knows about a request to release this one waiting message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Withdrawal {
    Asking,
    Checking,
    Delivered,
    Unavailable,
    Unsupported,
    NotSaved,
    Removed,
    /// Send or Send now is still awaiting a reply, or the chat moved.
    Ineligible,
}

/// What a call's maker recorded of it once it had ended.
pub(super) fn record(entry: &Entry) -> Option<&Value> {
    entry
        .content
        .get("record")
        .filter(|record| record.is_object())
}

/// What a call's maker recorded of it when it began.
pub(super) fn start(entry: &Entry) -> Option<&Value> {
    entry.content.get("start").filter(|start| start.is_object())
}

/// What a whole chat is shown with. When any of it changes, every thing is
/// made again.
#[derive(Clone, Debug)]
pub struct Setting {
    /// The name of the Fonso whose chat it is.
    pub speaker: String,
    /// Whether a Fonso has this chat or it's a quick session, for the words that name neither.
    pub whose: Whose,
    /// Whose turn a message is said to wait for: the Fonso's, by name, or
    /// “the session” where no Fonso has one.
    pub waits_for: String,
    /// The person can edit or delete a refused message here.
    pub takes_back: bool,
    /// Unlike refused messages, waiting messages require the current chat's
    /// explicit offer. A change of runner can remove that offer.
    pub withdraws_waiting: bool,
    /// The live `session.chat_watch` reports `sender.retryUnsent: true` and this device
    /// can call `session.retry_unsent`. Set false on a saved or stale list.
    pub retries_unsent: bool,
    /// Whom a message to this chat's Fonso is to.
    pub addressee: Party,
    /// Whom the chat's asks go to.
    pub ask_to: AskTo,
    /// The person can answer here, so an ask is a card.
    pub ask_cards: bool,
    /// The chat can open the conversation behind a finished voice call.
    pub call_cards: bool,
    /// A call that waits for a command left in the background, or looks at it, is
    /// named after that command, by its description.
    pub names_commands: bool,
    /// The chat is a run's transcript, where what a module asks of the model
    /// stands as an entry of its own.
    pub prompts: bool,
    /// Where the chat's files are read from.
    pub chat: Option<Key>,
    pub zone: Zone,
    /// The language of every word the app writes in this chat.
    pub language: Language,
    /// Current Unix time in milliseconds. Refresh it on every pass, including
    /// those scheduled by `Passed::due`, so account countdowns advance.
    /// The times beside messages need a new date label only when the day changes.
    pub now: i64,
}

impl Setting {
    /// Whether everything looks the same under both.
    pub(super) fn is_same(&self, other: &Self) -> bool {
        let zone = |setting: &Self| matches!(setting.zone, Zone::Utc);
        self.speaker == other.speaker
            && self.whose == other.whose
            && self.waits_for == other.waits_for
            && self.takes_back == other.takes_back
            && self.withdraws_waiting == other.withdraws_waiting
            && self.retries_unsent == other.retries_unsent
            && self.addressee == other.addressee
            && self.ask_to == other.ask_to
            && self.ask_cards == other.ask_cards
            && self.call_cards == other.call_cards
            && self.names_commands == other.names_commands
            && self.prompts == other.prompts
            && self.chat == other.chat
            && zone(self) == zone(other)
            && self.language == other.language
            && day_of(self.now, self.zone) == day_of(other.now, other.zone)
    }

    /// The time beside a row. Empty for an entry without one.
    fn clock(&self, at: Option<i64>) -> String {
        at.map_or_else(String::new, |at| {
            written_at(at, self.now, self.zone, self.language)
        })
    }
}

/// What an entry became.
#[derive(Clone, Debug, Default)]
pub struct Made {
    /// The thing, and under it what is sent with it. Empty for an entry that
    /// has nothing to show yet, such as words of which none has come, and for one
    /// that a chat never draws.
    pub things: Vec<Thing>,
    /// How long its words are in all, in bytes, when the entry holds only the
    /// beginning of them.
    pub(super) whole: Option<u64>,
    pub(super) ties: Ties,
    pub(super) reset_wake: Option<i64>,
}

/// How an entry is tied to others, for the rules that look at more than one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Ties {
    pub ask: Option<Ask>,
    /// The person's message, by its stored name, whose words it quotes.
    pub quotes: Option<String>,
    /// These are the person's own words, stored under this name.
    pub wrote: Option<String>,
    /// It says something to the person in a stored message that another
    /// model answered than the one asked.
    pub stood_in: Option<(String, ModelFallback)>,
    /// It is a call's card, and these are the names of the entries it passed
    /// on, whether the list holds them or not.
    pub passed_on: Option<Vec<String>>,
    /// It holds words of the person's from a call, which that call's page
    /// repeats.
    pub from_a_call: Option<PassedOn>,
    /// The person stopped the Fonso here, so no model gets these words.
    pub stopped: bool,
    /// It is the call that began a command in the background.
    pub began: Option<Command>,
    /// It is a call about such a command, by the id of that command's task.
    pub about: Option<String>,
    /// The reply step this visible block belongs to, whether its model is known or not.
    pub reply: Option<Reply>,
    /// It is a call that goes on, and nothing but its tool is known yet.
    pub nameless: Option<Nameless>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Nameless {
    /// It may become a card, so nothing stands for it yet.
    pub hides: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Reply {
    pub step: Arc<str>,
    /// The catalog id of the recorded model, or of the requested model on a fallback.
    pub model: Option<Arc<str>>,
}

/// What an entry has to do with an ask.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ask {
    pub id: String,
    pub does: Does,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Does {
    /// The Fonso asked. Its thing is the ask's card.
    Asks,
    /// The Fonso added something to the ask. Its thing points to the card.
    Adds,
    /// The person answered. Its thing is the ask's card, too.
    Answers,
}

/// The key of an entry's row. A second attempt at a reply can put another
/// kind under the same id, and that is another row.
pub fn key(id: &str, kind: Kind) -> String {
    let kind = match kind {
        Kind::Person => "person",
        Kind::HandOff => "handOff",
        Kind::VoiceCall => "voiceCall",
        Kind::AskAnswer => "askAnswer",
        Kind::Arrival => "arrival",
        Kind::Say => "say",
        Kind::Passage => "passage",
        Kind::Thinking => "thinking",
        Kind::Call => "call",
        Kind::File => "file",
        Kind::Empty => "empty",
        Kind::Unreadable => "unreadable",
        Kind::Closing => "closing",
        Kind::Instructions => "instructions",
        Kind::Chat => "chat",
        _ => "other",
    };
    format!("{id}:{kind}")
}

/// The name of the entry whose row has this key ([`key`]). A key that names no
/// entry comes back as it is.
pub fn entry_of(key: &str) -> &str {
    match key.rsplit_once(':') {
        Some((id, kind)) if KINDS.contains(&kind) => id,
        _ => key,
    }
}

/// The last word of each [`key`].
const KINDS: [&str; 16] = [
    "person",
    "handOff",
    "voiceCall",
    "askAnswer",
    "arrival",
    "say",
    "passage",
    "thinking",
    "call",
    "file",
    "empty",
    "unreadable",
    "closing",
    "instructions",
    "chat",
    "other",
];

/// Makes the thing of one entry.
///
/// `words` are for a text that a screen shows only the beginning of so far
/// ([`super::pace`]): they stand in the place of all the entry holds, and
/// more of them are expected.
pub fn thing(entry: &Entry, words: Option<&str>, setting: &Setting, outside: &dyn Outside) -> Made {
    thing_with_clock(entry, words, setting, outside, None)
}

/// What the call that `entry` holds does, for the one line at the chat's end. None
/// when only its tool's name is known.
pub(super) fn doing(entry: &Entry, setting: &Setting, outside: &dyn Outside) -> Option<String> {
    let one = One {
        entry,
        words: None,
        setting,
        outside,
        key: String::new(),
        clock: None,
    };
    one.doing()
}

/// A live reply that still has the same timestamp can keep its clock label.
pub(super) fn thing_with_clock(
    entry: &Entry,
    words: Option<&str>,
    setting: &Setting,
    outside: &dyn Outside,
    clock: Option<&str>,
) -> Made {
    let one = One {
        entry,
        words,
        setting,
        outside,
        key: key(&entry.id, entry.kind),
        clock,
    };
    let mut made = match (entry.state, entry.kind) {
        // Neither is ever in a chat's list. Should one be, there is nothing
        // to say about it.
        (State::Withdrawn, _) | (_, Kind::Chat) => Made::default(),
        // A step that only closed its turn stands in the list for others who read
        // a chat.
        (_, Kind::Closing) => Made::default(),
        (_, Kind::Instructions) => one.instructions(),
        (State::Other, _) => one.unsupported(),
        (_, Kind::Person) => one.person(),
        // What a call handed over while it ran, and the call itself once it
        // had ended.
        (_, Kind::HandOff | Kind::VoiceCall) => one.hand_off(),
        (_, Kind::AskAnswer) => one.answer(),
        (_, Kind::Arrival) => one.arrival(),
        (_, Kind::Say) => one.say(),
        (_, Kind::Passage) => one.passage(),
        (_, Kind::Thinking) => one.thinking(),
        (_, Kind::Call) => one.call(),
        (_, Kind::File) => one.file_of_a_reply(),
        (_, Kind::Empty) => one.empty(),
        (_, Kind::Unreadable) => one.line(&cant_read(setting.language)),
        _ => one.call_card().unwrap_or_else(|| one.unsupported()),
    };
    made.whole = length_if_cut(entry);
    made.ties.stopped = entry.state == State::Stopped && !made.things.is_empty();
    if !made.things.is_empty() {
        made.ties.reply = one.reply();
    }
    made
}

/// How long an entry's text is when the list holds only its beginning.
fn length_if_cut(entry: &Entry) -> Option<u64> {
    let length = entry.content.get("length").and_then(Value::as_u64);
    let holds = entry.text().map_or(0, str::len) as u64;
    length.filter(|length| *length > holds)
}

/// Editing removes the original from the chat. A text prefix would lose the rest.
pub fn whole_words(entry: &Entry) -> Option<&str> {
    let words = entry.text().filter(|text| !text.trim().is_empty())?;
    length_if_cut(entry).is_none().then_some(words)
}

/// Can the computer be asked to retry the original message by id? A file
/// reference is enough to ask, not proof that the computer still has it.
/// A caller that reads a long message separately must also have its complete
/// text before offering the action. Never send that text. Check the live offer
/// again at dispatch.
pub fn can_retry_refusal(entry: &Entry, retries_unsent: bool) -> bool {
    retries_unsent
        && entry.kind == Kind::Person
        && entry.state == State::Refused
        && entry.content.get("state").and_then(Value::as_str) == Some("unsent")
        && ["reason", "runnerCode"]
            .iter()
            .all(|key| entry.content.get(*key).is_none_or(Value::is_string))
        && service_answers::allows_listed_retry(
            entry.content.get("reason").and_then(Value::as_str),
            entry.content.get("runnerCode").and_then(Value::as_str),
            entry.content.get("cause").and_then(Value::as_str),
        )
        && has_retry_content(entry)
}

fn has_retry_content(entry: &Entry) -> bool {
    let mut present = entry.text().is_some_and(|text| !text.trim().is_empty());
    let parts = match entry.content.get("parts") {
        None | Some(Value::Null) => return present,
        Some(Value::Array(parts)) => parts,
        _ => return false,
    };
    for part in parts {
        match part.get("type").and_then(Value::as_str) {
            Some("text") if part.get("text").is_some_and(Value::is_string) => {}
            Some("file")
                if part
                    .get("sha256")
                    .and_then(Value::as_str)
                    .is_some_and(|hash| {
                        hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
                    }) =>
            {
                present = true
            }
            _ => return false,
        }
    }
    present
}

/// An entry on its way to become a thing.
struct One<'a> {
    entry: &'a Entry,
    words: Option<&'a str>,
    setting: &'a Setting,
    outside: &'a dyn Outside,
    key: String,
    clock: Option<&'a str>,
}

impl From<Thing> for Made {
    fn from(thing: Thing) -> Self {
        Made {
            things: vec![thing],
            ..Made::default()
        }
    }
}

impl From<Item> for Made {
    fn from(item: Item) -> Self {
        Thing::Item(Arc::new(item)).into()
    }
}

impl From<items::Entry> for Made {
    fn from(entry: items::Entry) -> Self {
        Thing::Entry(Arc::new(entry)).into()
    }
}

/// A word of an entry's content. Empty when it isn't there.
fn word<'a>(content: &'a Map<String, Value>, name: &str) -> &'a str {
    content
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// A line in the app's own words.
pub(super) fn line(id: String, tone: LineTone, text: String) -> Line {
    Line {
        id,
        tone,
        icon: None,
        text,
        cancelled: false,
        countdown: false,
        more: None,
        actions: Vec::new(),
        said: None,
        models: None,
    }
}

impl One<'_> {
    fn content(&self) -> &Map<String, Value> {
        &self.entry.content
    }

    fn word(&self, name: &str) -> &str {
        word(self.content(), name)
    }

    /// The words that show of a text that appears word by word.
    fn text(&self) -> &str {
        self.words.unwrap_or_else(|| self.word("text"))
    }

    fn time(&self) -> String {
        self.clock
            .map_or_else(|| self.setting.clock(self.entry.at_ms), str::to_owned)
    }

    /// The stored message's name, or what the entry goes by without one.
    fn message(&self) -> &str {
        self.entry.message.as_deref().unwrap_or(&self.entry.id)
    }

    /// Members that say something of a whole stored message, read as they are
    /// on such a message: each by itself, so that one this version can't read
    /// hides none of the others.
    fn stored(&self, content: &Map<String, Value>, members: &[&str]) -> Option<Message> {
        let mut message = Map::from_iter([
            ("messageId".into(), self.message().into()),
            ("role".into(), "assistant".into()),
            ("parts".into(), Value::Array(Vec::new())),
        ]);
        let mut any = false;
        for name in members {
            if let Some(value) = content.get(*name) {
                message.insert((*name).into(), value.clone());
                any = true;
            }
        }
        any.then(|| serde_json::from_value(Value::Object(message)).ok())
            .flatten()
    }

    /// What is known of the step it belongs to.
    fn step(&self, members: &[&str]) -> Option<Message> {
        let step = self.content().get("step").and_then(Value::as_object)?;
        self.stored(step, members)
    }

    fn reply(&self) -> Option<Reply> {
        let step = self.content().get("step");
        match self.entry.kind {
            // A refused attempt can name the model but produce no blocks. Its
            // placeholder is not a reply and must not change the comparison.
            Kind::Thinking | Kind::Passage | Kind::Call | Kind::Say | Kind::File => {}
            Kind::Unreadable
                if step.is_some_and(Value::is_object) || self.word("role") == "assistant" => {}
            _ => return None,
        }
        let message = self
            .entry
            .message
            .as_deref()
            .filter(|name| !name.is_empty());
        let model = || {
            message?;
            let step = step?;
            let model = step.get("model")?;
            let word = |member| model.get(member)?.as_str().filter(|word| !word.is_empty());
            let id = crate::model_names::id(word("model")?, Some(word("provider")?));
            // Older Chat Views could record that a fallback happened without
            // recording a model on every step. Don't compare those steps.
            let requested = step.get("modelFallback").and_then(|_| {
                self.step(&["modelFallback"])?
                    .model_fallback
                    .map(|fallback| fallback.requested)
            });
            Some(requested.filter(|id| !id.is_empty()).unwrap_or(id).into())
        };
        Some(Reply {
            step: message.unwrap_or(&self.entry.id).into(),
            model: model(),
        })
    }

    /// The parts of the message, as it is stored.
    fn parts(&self) -> impl Iterator<Item = Part> {
        let parts = self.content().get("parts").and_then(Value::as_array);
        let parts = parts.into_iter().flatten();
        parts.filter_map(|part| serde_json::from_value(part.clone()).ok())
    }

    fn unsupported(&self) -> Made {
        self.line(&cant_show(self.setting.language))
    }

    fn line(&self, text: &str) -> Made {
        Item::Line(line(self.key.clone(), LineTone::Quiet, text.to_owned())).into()
    }

    fn person(&self) -> Made {
        let (quote, text) = crate::words::quoting(self.word("text"));
        let files = self.files();
        let (sending, reset_wake) = self
            .sending()
            .map(|(sending, wake)| (Some(sending), wake))
            .unwrap_or_default();
        if text.is_empty() && quote.is_none() && files.is_empty() && sending.is_none() {
            return self.unsupported();
        }
        let mut made = Made::from(Item::User(User {
            id: self.key.clone(),
            text,
            quote,
            changed_by: self.changed_by(),
            about: None,
            photos: 0,
            files,
            sending,
            time: self.time(),
        }));
        made.ties.wrote = Some(self.message().to_owned());
        made.reset_wake = reset_wake;
        made
    }

    /// The modules that changed the message. A name that isn't one says
    /// nothing to anybody, so it is left out.
    fn changed_by(&self) -> Vec<String> {
        let ids = self.content().get("changedBy").and_then(Value::as_array);
        let ids = ids.into_iter().flatten().filter_map(Value::as_str);
        let ids = ids.filter(|id| !id.trim().is_empty());
        ids.map(str::to_owned).collect()
    }

    /// The files the person sent. A picture without a digest is read by its
    /// place among them. While the message waits, the app that sent it draws its
    /// own copies: with the entry's, a picture would become its name and then a
    /// picture again.
    fn files(&self) -> Vec<MessageFile> {
        if matches!(
            self.entry.state,
            State::Waiting | State::Unknown | State::Refused
        ) {
            let here = self.outside.sent(&self.entry.id);
            let files = here.map(|here| here.files).unwrap_or_default();
            if !files.is_empty() {
                return files;
            }
        }
        let files = self
            .parts()
            .filter(|part| matches!(part, Part::File { .. }));
        let files = files.enumerate();
        files.filter_map(|(at, part)| self.file(at, part)).collect()
    }

    fn file(&self, at: usize, part: Part) -> Option<MessageFile> {
        use crate::rows::items::FilePicture;
        let Part::File {
            name,
            mime,
            bytes,
            sha256,
            width,
            height,
            video,
        } = part
        else {
            return None;
        };
        let is_image = mime
            .as_deref()
            .is_some_and(|mime| mime.starts_with("image/"));
        // Facts of a video say that it was read as one, whatever its type
        // or its name.
        let is_video = video.is_some()
            || crate::files::is_video(name.as_deref().unwrap_or_default(), mime.as_deref());
        let picture = match &sha256 {
            Some(digest) if is_image => Some(FilePicture::Stored(digest.clone())),
            None if is_image => {
                let message = self.entry.message.clone();
                message.map(|message| FilePicture::SentPosition(message, at))
            }
            Some(digest) if is_video => Some(FilePicture::StoredVideo(digest.clone(), video)),
            _ => None,
        };
        Some(MessageFile {
            name: name.unwrap_or_else(|| {
                crate::files::chat_file_name(mime.as_deref(), self.setting.language)
            }),
            mime,
            bytes,
            picture,
            width,
            height,
            stored_chat: self.setting.chat.clone(),
            sha256,
        })
    }

    /// How a message stands that the Fonso hasn't read. None for one it has.
    fn sending(&self) -> Option<(Sending, Option<i64>)> {
        let whose = &self.setting.waits_for;
        let language = self.setting.language;
        let say = |phrase: fn(Language) -> chat_words::Sentence| text(&phrase(language));
        let send = QueuedSend::of_entry(self.entry);
        let send = send.as_ref();
        let reset = send.and_then(QueuedSend::account_limit_reset);
        let mut reset_wake =
            reset.and_then(|reset| reset.next_wake(self.setting.now, self.setting.zone));
        let (kind, text, reason) = match self.entry.state {
            State::Waiting => {
                match send.and_then(|send| {
                    send.waits(
                        whose,
                        self.setting.now,
                        self.setting.zone,
                        self.setting.language,
                    )
                }) {
                    // It looks as it does for the app that still holds one itself.
                    Some(waits) if waits.reason.is_some() => {
                        (SendingKind::TemporaryRefusal, waits.line, waits.reason)
                    }
                    Some(waits) => (SendingKind::Floating, waits.line, None),
                    None if send.is_some_and(QueuedSend::held) => {
                        (SendingKind::Floating, say(list::send_sending), None)
                    }
                    None => {
                        let text = text(&list::send_queued(language, name(whose, Of::Fonso)));
                        (SendingKind::Floating, text, None)
                    }
                }
            }
            State::Unknown => (SendingKind::Unconfirmed, say(list::send_unconfirmed), None),
            State::Refused => {
                let spend_check = send.is_some_and(|send| {
                    let codes = [send.reason.as_deref(), send.runner_code.as_deref()];
                    codes.into_iter().any(is_spending_unchecked)
                });
                let (text, mut reason) = if spend_check {
                    (spend_check_unsent(self.setting.language), None)
                } else {
                    (
                        say(list::send_failed),
                        send.and_then(|send| {
                            let model_gone = send.model_gone();
                            model_gone.map_or_else(
                                || refusal(send, self.setting.language),
                                |gone| Some(self.model_gone(&gone)),
                            )
                        }),
                    )
                };
                if let Some(reason) = &mut reason
                    && let Some(sentence) = reset.and_then(|reset| {
                        reset.sentence(self.setting.now, self.setting.zone, language)
                    })
                {
                    reason.push(' ');
                    reason.push_str(&sentence);
                }
                (SendingKind::Failed, text, reason)
            }
            _ => return None,
        };
        let own = Sending {
            kind,
            text,
            reason,
            actions: Vec::new(),
            press: None,
            tip: None,
        };
        let here = self.outside.sent(&self.entry.id).unwrap_or_default();
        let is_sent_here = here.standing.is_some();
        if is_sent_here {
            reset_wake = None;
        }
        let mut sending = here.standing.unwrap_or(own);
        if self.entry.state == State::Waiting {
            use items::Does::{DeleteWaiting, EditWaiting};
            let note = match here.withdrawal {
                Some(Withdrawal::Ineligible) => return Some((sending, reset_wake)),
                Some(Withdrawal::Asking) => Some(say(list::withdraw_asking)),
                Some(Withdrawal::Checking) => Some(say(list::withdraw_checking)),
                Some(Withdrawal::Delivered) => Some(say(list::withdraw_delivered)),
                Some(Withdrawal::Removed) => Some(say(list::withdraw_removed)),
                Some(Withdrawal::Unsupported) => Some(say(list::withdraw_unsupported)),
                Some(Withdrawal::Unavailable) => Some(say(list::withdraw_unavailable)),
                Some(Withdrawal::NotSaved) => Some(say(list::withdraw_not_saved)),
                None => None,
            };
            if let Some(note) = note {
                sending.text = note;
                sending.reason = None;
                reset_wake = None;
            }
            if matches!(
                here.withdrawal,
                Some(
                    Withdrawal::Asking
                        | Withdrawal::Checking
                        | Withdrawal::Delivered
                        | Withdrawal::Removed
                )
            ) {
                sending.actions.clear();
                sending.press = None;
                sending.tip = None;
            } else if self.setting.withdraws_waiting
                && here.withdrawal != Some(Withdrawal::Unsupported)
            {
                // Only the sending device has the original files and the full
                // text. A device with just the entry can still delete it.
                if is_sent_here {
                    sending.actions.push(Action {
                        label: say(list::edit_message),
                        does: Some(EditWaiting),
                    });
                }
                sending.actions.push(Action {
                    label: say(list::delete_message),
                    does: Some(DeleteWaiting),
                });
            }
            return Some((sending, reset_wake));
        }
        // Whoever sent it, a message that was refused can be taken back from
        // here, so that its row doesn't stay for as long as the chat does.
        let is_over = self.entry.state == State::Refused || here.not_deleted.is_some();
        // A failed withdrawal may already have a replacement. Only Chat Views
        // can resend a file without a local copy, including a file with no text.
        let has_words = whole_words(self.entry).is_some();
        // Editing here would send the words alone and take the files away with
        // the original. They're only on the device that sent it.
        let has_files = self.entry.content.get("parts").is_some_and(|parts| {
            parts.as_array().is_none_or(|parts| {
                let is_text =
                    |part: &Value| part.get("type").and_then(Value::as_str) == Some("text");
                parts.iter().any(|part| !is_text(part))
            })
        });
        let refused = self.entry.state == State::Refused && here.not_deleted.is_none();
        let mut offer = |label: &str, does| {
            sending.actions.push(Action {
                label: label.into(),
                does: Some(does),
            });
        };
        let comes_back = self.setting.takes_back && !is_sent_here;
        if comes_back
            && refused
            && can_retry_refusal(self.entry, self.setting.retries_unsent)
            && length_if_cut(self.entry).is_none()
        {
            offer(&say(list::resend_message), items::Does::TryAgain);
        }
        // Another model can be picked for whoever sent it.
        let model_gone = send.is_some_and(|send| send.model_gone().is_some());
        if self.entry.state == State::Refused && !is_sent_here && model_gone {
            offer(
                &choose_model(self.setting.language),
                items::Does::ChooseModel,
            );
        }
        if comes_back && refused && has_words && !has_files {
            offer(&say(list::edit_message), items::Does::Edit);
        }
        if comes_back && is_over {
            offer(&say(list::delete_message), items::Does::Delete);
        }
        if let Some(why) = here.not_deleted {
            sending.kind = SendingKind::Failed;
            sending.text = chat_words::text(&list::not_deleted(language, name(&why, Of::Other)));
        }
        Some((sending, reset_wake))
    }

    /// Why no model answers a message any more, with the names the app has.
    fn model_gone(&self, gone: &ModelGone) -> String {
        let computer = self.outside.computer();
        let held = |id: String| {
            let name = self.outside.model(&id);
            Names::from([(id, name)])
        };
        let models = gone.id().map(held);
        let naming = Naming {
            whose: self.setting.whose,
            computer: computer.as_deref(),
            models: models.as_ref(),
        };
        gone.sentence(naming.whose, naming, self.setting.language)
    }

    /// The Fonso's words: to the person when they are final, and otherwise
    /// between two of its calls and to nobody. Of words it was stopped at, nobody
    /// can say which they would have become. They are drawn like an answer, because
    /// that is never folded away.
    fn passage(&self) -> Made {
        let text = numbered::without_number(self.text());
        if text.trim().is_empty() {
            return Made::default();
        }
        let is_final = self.content().get("final") == Some(&Value::Bool(true));
        if !is_final && self.entry.state != State::Stopped {
            return Item::Commentary {
                id: self.key.clone(),
                text: text.trim().to_owned(),
            }
            .into();
        }
        self.said(text, None)
    }

    /// Words of the Fonso's to the person.
    fn said(&self, text: &str, quote: Option<String>) -> Made {
        let rich = self.stored(self.content(), &["richUi"]);
        let rich = rich.and_then(|stored| stored.rich_ui);
        let stood_in = self.step(&["modelFallback"]);
        let stood_in = stood_in.and_then(|step| step.model_fallback);
        // The reader of tagged replies draws a callout once the line of its
        // opening tag has ended, so such a reply keeps the break it ends on.
        let markdown = match rich {
            Some(_) => text.trim_start(),
            None => text.trim(),
        };
        // A tag whose end doesn't show yet is still being written, also when
        // the entry has all of it.
        let goes_on = self.entry.state == State::Writing || self.words.is_some();
        let mut made = Made::from(Item::Said(Said {
            id: self.key.clone(),
            markdown: markdown.to_owned(),
            rich: rich.map(|stamp| (stamp, goes_on)),
            quote,
            about: None,
            time: self.time(),
        }));
        made.ties.stood_in = stood_in.map(|models| (self.message().to_owned(), models));
        made
    }

    fn thinking(&self) -> Made {
        let text = self.text().trim();
        if text.is_empty() {
            return Made::default();
        }
        let message = self.entry.message.as_deref();
        let state = message.and_then(|message| self.outside.mark(message));
        items::Entry::Reasoning(Reasoning {
            id: self.key.clone(),
            text: text.to_owned(),
            dropped: state.and_then(|state| state.dropped_reasoning(self.entry.part.as_deref())),
        })
        .into()
    }

    /// Why a step ended without anything to show.
    fn empty(&self) -> Made {
        let id = self.key.clone();
        let step = self.step(&["error", "runnerEntry"]);
        if let Some(error) = step.as_ref().and_then(|step| step.error.as_ref()) {
            return Item::Line(Line {
                said: error.said().map(|words| SaidBy {
                    from: who_said("provider", self.setting.language),
                    text: words.to_owned(),
                    open: false,
                }),
                ..line(id, LineTone::Failed, error.summary(self.setting.language))
            })
            .into();
        }
        let wrote = step.filter(|step| step.runner_entry.is_some());
        match (wrote, self.word("reason")) {
            (None, "") => Item::Line(line(
                id,
                LineTone::Failed,
                text(&list::failed_no_reply(self.setting.language)),
            ))
            .into(),
            (None, _) => self.unsupported(),
            (Some(wrote), _) => match step_reply(&[wrote], 0, false, self.setting.language) {
                Some(StepReply::RunnerWritten { summary, detail }) => Item::Line(Line {
                    more: Some(detail),
                    ..line(id, LineTone::Quiet, summary)
                })
                .into(),
                _ => self.unsupported(),
            },
        }
    }
}

/// Why a message will not be delivered, for the line under it, unless it is that
/// its model can't answer any more ([`One::model_gone`]). None for a reason this
/// version doesn't know: that it couldn't be sent is said anyway.
fn refusal(send: &QueuedSend, language: Language) -> Option<String> {
    if let Some(list) = send.model_list() {
        return Some(list.given_back(&computer_label(None, false, language), language));
    }
    if send.cause.as_deref() == Some(FOLDER_GONE) {
        return Some(folder_gone(send.path.as_deref(), language));
    }
    if send.program_switched_off() {
        return Some(text(&list::program_switched_off(language)));
    }
    if let Some(restoring) = Restoring::from_end(send) {
        return Some(restoring.words(language));
    }
    // The code stands in either place: a message that waited in line never had a
    // turn of its own.
    let codes = [send.runner_code.as_deref(), send.reason.as_deref()];
    if service_answers::cost_was_declined(codes, send.detail.as_ref()) {
        return Some(crate::spend_pause::declined_before_sending(language));
    }
    let words = match send.runner_code.as_deref() {
        Some("account_limit_exhausted") => list::account_limited(language),
        Some("account_selection_refused") => list::no_chosen_account(language),
        Some("concurrency_full") => list::account_busy(language),
        Some("account_selection_final") => match send.cause.as_deref() {
            Some(crate::spend_pause::PLACEMENT_CHANGED) => {
                return Some(crate::spend_pause::different_cost(language));
            }
            _ => list::no_allowed_account(language),
        },
        Some(NOT_CHECKED) => list::not_checked(language),
        Some(VAULT_UNAVAILABLE) => list::vault_unreachable(language),
        _ => match (send.reason.as_deref()?, send.cause.as_deref()) {
            ("host_refused", Some("attachment_unreadable")) => {
                list::attachment_unreadable(language)
            }
            ("host_refused", Some("host_configuration_invalid")) => list::host_setup(language),
            ("host_refused", Some("host_version_unsupported")) => list::host_version(language),
            ("host_refused", Some("host_policy_refused")) => list::host_policy(language),
            ("handover_failed", _) => list::host_handover(language),
            ("runner_unavailable", _) => list::runner_restarting(language),
            ("session_moving", _) => list::session_moving(language),
            ("withdrawn", _) => list::message_withdrawn(language),
            ("superseded", _) => list::message_superseded(language),
            ("expired" | "hold_expired", _) => list::message_expired(language),
            ("steer_expired", _) => list::steering_expired(language),
            ("session_ended", _) => list::session_ended(language),
            ("template_part_gone", _) => list::file_gone(language),
            _ => return None,
        },
    };
    Some(text(&words))
}
