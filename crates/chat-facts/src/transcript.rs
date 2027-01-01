//! What Chat Views says of a chat, in the types this app reads it into: a message and
//! its parts, the last run, what this app may do there, and why a chat can't be
//! read. The chat's list (`alfonso_chat::list`) is told in these, and so is the one
//! message that is still read by itself ([`exact_params`]).

use crate::activity::Activity;
use chat_words::{Language, Of, facts, name, text};

use crate::clock::Zone;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::HashSet;

mod account_limit;
pub mod countdown;
mod effort_unavailable;
mod ending;
pub mod fallback;
mod fonso_paused;
mod model_gone;
mod model_list;
mod older_unavailable;
mod part;
mod queued;
mod reply_method;
mod running;
mod spend_check;
pub mod turn;
mod until;
pub use account_limit::AccountLimitReset;
pub use effort_unavailable::EffortUnavailable;
pub use ending::{
    Ending, NOT_CHECKED, Tone, VAULT_UNAVAILABLE, account_search_line, media_limit, was_stopped,
};
pub use fallback::{FallbackRound, RoundEnd};
pub use fonso_paused::FonsoPaused;
pub use model_gone::{ModelEnd, ModelGone, Naming, Whose, choose_model};
pub use model_list::WITHDRAWN as MODEL_LIST_WITHDRAWN;
pub use model_list::{ModelList, computer_label, computer_where, computer_within};
pub use older_unavailable::{OlderUnavailable, chat_needs_update, chat_needs_update_words};
pub use queued::{FOLDER_GONE, HoldWindow, QueuedSend, folder_gone};
pub use reply_method::ReplyMethod;
pub use running::{CallFacts, NoFacts, Running, moving_words};
pub use spend_check::{SPEND_CHECK_UNAVAILABLE, is_spending_unchecked, spend_check_unsent};
pub use until::{KEY_UNAVAILABLE, RUN_PAUSED, Until, Waits, paused_words, vault_locked};

#[cfg(test)]
#[path = "../tests/unit/transcript/spend_limit_tests.rs"]
mod spend_limit_tests;
#[cfg(test)]
#[path = "../tests/unit/transcript/tests.rs"]
mod tests;

/// A chat, by the harness and the id of its session.
pub type Key = (String, String);

/// Who wrote a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    /// A tool result. Its call, with the result's size, is a part of the
    /// assistant message before it.
    Tool,
    /// Any role this app does not recognize.
    Other(String),
}

impl<'de> Deserialize<'de> for Role {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(d)?.as_str() {
            "user" => Role::User,
            "assistant" => Role::Assistant,
            "tool" => Role::Tool,
            other => Role::Other(other.to_string()),
        })
    }
}

/// One part of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Markdown.
    Text(String),
    /// Chat Views removed a closing line and left no other words in this part.
    ClosingOnly,
    /// The model's reasoning before or between its replies, with the part's
    /// key within its message when the reader gives one (Occipital does), by
    /// which Magic Context names the reasoning it dropped.
    Reasoning {
        text: String,
        part_key: Option<String>,
    },
    /// Text the harness put into the session in a user message, such as a
    /// notice or a reminder, rather than something the person wrote.
    Injected {
        text: String,
        host_code: Option<String>,
    },
    /// A note the chat's host program wrote, of a kind this app knows, rather
    /// than something the person wrote. Its exact words went to the model;
    /// the app says what happened instead.
    HostNote(HostNote),
    Tool {
        tool: String,
        /// The call's arguments as JSON text, cut short when
        /// `arguments_truncated` says so.
        arguments: Option<String>,
        /// The full result, supplied only by an exact message read: the text
        /// the model was given, never the runner's stored form of it.
        content: Option<String>,
        /// The files the call returned beside that text, in order, such as a
        /// screenshot. Like `content`, only an exact message read lists them,
        /// and only from a runner that serves a tool's files by reference;
        /// elsewhere a file stays a line in the text.
        media: Vec<ToolFile>,
        arguments_truncated: bool,
        /// The size of the call's result in bytes, when the reader knows it.
        output_bytes: Option<u64>,
        /// How the call ended, such as "completed" or "error", when the
        /// reader says.
        status: Option<Box<str>>,
        /// Whether the call failed. Broca's pages mark a failure only this
        /// way, with no `status`.
        is_error: Option<bool>,
        /// When the call began running and when its answer was recorded,
        /// in Unix milliseconds, each when the runner recorded it.
        started_at_ms: Option<u64>,
        finished_at_ms: Option<u64>,
        /// Why the call ended without an answer, such as "interrupted" or
        /// "denied". An open set: a value this app doesn't know is shown as
        /// sent.
        unanswered: Option<Box<str>>,
        /// The call's key, which a live tool frame for the same call also
        /// carries, when the reader gives one (Occipital does;
        /// Prefrontal doesn't).
        call_key: Option<String>,
        /// The id the model gave the call, which a live tool frame for the
        /// same call carries too. It tells a stored call from one the stream
        /// shows when either has no key ([`LiveCall::stored_as`]).
        call_id: Option<Box<str>>,
        /// The tool schema version whose provider may supply a display view.
        schema_pin: Option<String>,
        /// Arguments bounded for a row; absent or non-object arguments stay plain.
        input: Option<Box<serde_json::Map<String, Value>>>,
        /// JSON Pointers to strings shortened in `input`, in member order.
        input_truncated_fields: Vec<String>,
        /// The part's key within its message, by which Magic Context names
        /// the part it stamped or dropped, when the reader gives one
        /// (Occipital does).
        part_key: Option<String>,
        /// The model's provider ran the call itself, such as a hosted web
        /// search, so nothing on this computer ran it. Occipital marks such a
        /// part and leaves the mark out otherwise.
        provider_executed: bool,
    },
    /// A file the message carries, such as an image the person attached:
    /// its name, type and size in bytes, each when the reader gives it.
    /// Occipital also names its digest, by which [`super::media`] reads an
    /// image, and an image's size in pixels as drawn, when it knows them.
    File {
        name: Option<String>,
        mime: Option<String>,
        bytes: Option<u64>,
        sha256: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
        /// A video's shown size and length, when Occipital has read the
        /// file as a video ([`page_video`]).
        video: Option<super::media::VideoFacts>,
    },
    /// The agent's message to the person, written with prefrontal's `say`
    /// tool. Occipital serves such a call as this part, in place of a tool
    /// call, once the call is stored without an error.
    Message(Box<SayMessage>),
    /// A part whose stored data could not be read. Its position in the
    /// parts is enough to draw the marker; the view does not use its key.
    Unreadable,
    /// A part of a type this app does not draw yet, by that type.
    Other(String),
}

/// What the agent said with `say`, as Occipital serves it in a `message`
/// part (`phone-reader-say-v1`). Its text is Markdown with display tags
/// such as badges and tables, which draw only as the message's `rich_ui`
/// stamp allows: the stamp names the tag dialect and catalog the reply was
/// written for, exactly as for the agent's ordinary reply text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SayMessage {
    pub text: String,
    /// The person's message it answers, once prefrontal's record names it.
    pub reply_to: Option<SayReply>,
    /// The images, files, links and changes it carries. Absent until
    /// prefrontal's record is stored, and on a message that names none. Read
    /// item by item: one this app can't read is left out, and the message and
    /// its other items still show.
    #[serde(default, deserialize_with = "readable_media")]
    pub media: Vec<SayMedia>,
    /// `chat`, `info`, `attention` or `urgent`: how strongly it asks for
    /// the person's attention. An open set.
    pub level: Option<String>,
    /// The `say` call whose live message gives way to this stored part.
    pub call_id: Option<String>,
    pub call_key: Option<String>,
    /// The part's key within its message, as for a tool part.
    pub part_key: Option<String>,
}

/// The person's message a `say` answers, and the words of it the agent
/// quoted. Prefrontal keeps a quote only when it matched the person's own
/// words exactly, and this app keeps one only when marked `verified`, so a
/// quote the agent made up never shows as the person's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SayReply {
    pub message_id: String,
    pub quote: Option<String>,
    /// Absent unless the quote was matched.
    #[serde(default)]
    pub verified: bool,
}

/// An image, video, file, link or change set a `say` carries. Files are
/// artifacts, so they open by their id; a link is never fetched. Members a
/// kind doesn't have are absent, and a kind this app doesn't know keeps its
/// name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SayMedia {
    pub kind: String,
    /// The item's bytes in prefrontal; for a change set, the unified diff,
    /// read only when the person opens it.
    pub artifact: Option<String>,
    pub mime: Option<String>,
    pub byte_count: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// A file's display name.
    pub name: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    /// A change set's repository.
    pub repo: Option<DiffRepo>,
    /// A change set is exactly one of a pull request, a commit (its full
    /// SHA) or a range of commits.
    pub pr: Option<PullRequest>,
    pub commit: Option<String>,
    pub range: Option<CommitRange>,
    /// A change set's files, at most 200. Absent on every other kind.
    #[serde(default)]
    pub files: Vec<DiffFile>,
    /// A change set's added and removed lines over every file.
    pub added: Option<u64>,
    pub removed: Option<u64>,
    /// A file's shown size and length when Occipital read it as a video,
    /// the same facts a video's file part carries ([`page_video`]). Absent
    /// for a file it doesn't read as a video, and for one whose read hadn't
    /// finished when the page was made; a later page carries them.
    #[serde(default, deserialize_with = "say_video")]
    pub video: Option<super::media::VideoFacts>,
}

/// The `video` member of a `say` file item, read as a file part's is: a
/// value that can't be read is logged and counts as absent, so it never
/// hides the file or the message's other items.
fn say_video<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<super::media::VideoFacts>, D::Error> {
    Ok(page_video(&Value::deserialize(d)?))
}

/// The repository a change set is in. With `host` and `owner` it has a web
/// page; a checkout on a computer names only `name`, and links nowhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffRepo {
    pub host: Option<String>,
    pub owner: Option<String>,
    pub name: String,
}

/// A pull request by its number, and the commit it was at, as a full SHA.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequest {
    pub number: u64,
    pub head: Option<String>,
}

/// The commits after `base` up to `head`, both full SHAs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitRange {
    pub base: String,
    pub head: String,
}

/// One file of a change set: its lines added and removed, or that it is
/// binary, which has no line counts. `from` is a renamed file's old path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffFile {
    pub path: String,
    pub from: Option<String>,
    pub added: Option<u64>,
    pub removed: Option<u64>,
    /// Absent unless the file is binary.
    #[serde(default)]
    pub binary: bool,
}

/// A `say` message's items, each read on its own: one this app can't read is
/// logged and left out, so it can't hide the message or its other items.
fn readable_media<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<SayMedia>, D::Error> {
    let items = Vec::<Value>::deserialize(d)?;
    Ok(items
        .into_iter()
        .filter_map(|item| match serde_json::from_value(item) {
            Ok(media) => Some(media),
            Err(error) => {
                log_line!("transcript: left out an item a message carries: {error}");
                None
            }
        })
        .collect())
}

impl SayMessage {
    /// The `message` part `value`, or none when it has no text. A quote
    /// that wasn't matched is dropped here, so nothing later can draw it.
    fn of(value: &Value) -> Option<Self> {
        let mut said: SayMessage = serde_json::from_value(value.clone()).ok()?;
        if let Some(reply) = said.reply_to.as_mut()
            && !reply.verified
        {
            reply.quote = None;
        }
        Some(said)
    }
}

/// A note the chat's host program wrote into the chat, by the `hostCode`
/// Occipital serves on it: why the reply stopped, or why the agent was asked
/// to go on or to answer. The same codes may come from any runner, so the words name the
/// agent and its host, never one program, as the phone's do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostNote {
    /// The person stopped the previous reply.
    Interrupted,
    /// The person stopped the reply during a tool call.
    InterruptedForToolUse,
    /// The reply's stream was cut before it finished.
    ContinuedAfterInterruption,
    /// The host program restarted while the agent was working.
    ContinuedAfterRestart,
    /// The reply stopped at its length limit.
    ContinuedAfterOutputLimit,
    /// The agent ended its turn without answering the person, and was reminded.
    AnswerCheck,
}

impl HostNote {
    /// The note a host code names. A code this app doesn't know is none, so
    /// its note stays the host's own text.
    pub fn of(code: &str) -> Option<Self> {
        match code {
            "interrupted" => Some(Self::Interrupted),
            "interrupted_for_tool_use" => Some(Self::InterruptedForToolUse),
            "continued_after_interruption" => Some(Self::ContinuedAfterInterruption),
            "continued_after_restart" => Some(Self::ContinuedAfterRestart),
            "continued_after_output_limit" => Some(Self::ContinuedAfterOutputLimit),
            "answer_check" => Some(Self::AnswerCheck),
            _ => None,
        }
    }

    /// The host code, as a saved chat keeps it.
    pub fn code(self) -> &'static str {
        match self {
            Self::Interrupted => "interrupted",
            Self::InterruptedForToolUse => "interrupted_for_tool_use",
            Self::ContinuedAfterInterruption => "continued_after_interruption",
            Self::ContinuedAfterRestart => "continued_after_restart",
            Self::ContinuedAfterOutputLimit => "continued_after_output_limit",
            Self::AnswerCheck => "answer_check",
        }
    }

    /// What happened, in the phone's words for it.
    pub fn words(self, language: Language) -> String {
        text(&match self {
            Self::Interrupted => facts::host_note_interrupted(language),
            Self::InterruptedForToolUse => facts::host_note_tool_interrupted(language),
            Self::ContinuedAfterInterruption => {
                facts::host_note_continued_after_interruption(language)
            }
            Self::ContinuedAfterRestart => facts::host_note_continued_after_restart(language),
            Self::ContinuedAfterOutputLimit => {
                facts::host_note_continued_after_output_limit(language)
            }
            Self::AnswerCheck => facts::host_note_answer_check(language),
        })
    }
}

/// A file a tool call returned. [`super::media`] reads its thumbnail or
/// bytes by digest; some calls also give its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolFile {
    pub name: Option<String>,
    pub mime: Option<String>,
    pub bytes: Option<u64>,
    pub sha256: Option<String>,
    /// An image's size in pixels, when the reader knows it.
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl ToolFile {
    /// The file `value` describes, or none when it isn't one: a reader that
    /// later lists another kind of thing beside files isn't drawn as one.
    fn of(value: &Value) -> Option<Self> {
        if value.get("type").and_then(Value::as_str) != Some("file") {
            return None;
        }
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
        let pixels = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
        };
        Some(Self {
            name: text("name"),
            mime: text("mime"),
            bytes: value.get("byteCount").and_then(Value::as_u64),
            sha256: text("sha256"),
            width: pixels("width"),
            height: pixels("height"),
        })
    }
}

/// The `video` member of a file part: the same facts the thumbnail read
/// answers, read with its decoder, so the chat can give the video's tile its
/// size before that read answers. Occipital leaves the member out for a file
/// it doesn't read as a video (WebM, for one), for a video whose read hadn't
/// finished when the page was made, and on pages from before it sent them;
/// the chat then waits for the thumbnail read as it always has. A member
/// that can't be read counts as absent, so it never hides the file.
fn page_video(value: &Value) -> Option<super::media::VideoFacts> {
    if value.is_null() {
        return None;
    }
    serde_json::from_value(value.clone())
        .inspect_err(|error| log_line!("transcript: unreadable video facts on a file: {error}"))
        .ok()
}

/// The host code of the two sentences Claude Code puts around a message the
/// person sent while it was working.
const CLAUDE_CODE_MID_TURN: &str = "claude_code_mid_turn";

impl Part {
    /// What a tool call is called. None for any other part.
    pub fn call_name(&self) -> Option<crate::context::CallName<'_>> {
        let Self::Tool {
            part_key, call_id, ..
        } = self
        else {
            return None;
        };
        Some(crate::context::CallName {
            part: part_key.as_deref(),
            id: call_id.as_deref(),
        })
    }

    /// The text of an injected part that the chat draws as a notice.
    ///
    /// Claude Code's sentences around a mid-turn message are neither a notice
    /// nor the person's words, so the chat draws nothing for them and this
    /// answers `None`. The step log asks here only for a step's one line, so
    /// that line names the person. An opened step shows the step as the model
    /// read it, wrapper included.
    pub fn chat_notice_text(&self) -> Option<&str> {
        match self {
            Self::Injected { text, host_code }
                if host_code.as_deref() != Some(CLAUDE_CODE_MID_TURN) =>
            {
                Some(text)
            }
            _ => None,
        }
    }
}

/// One message of the transcript.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(from = "Stored")]
pub struct Message {
    pub message_id: String,
    /// Its place in the session's history; older messages have lower ones.
    /// Absent on history from before a session moved onto a runner, which
    /// Occipital serves unnumbered.
    pub ordinal: Option<u64>,
    pub role: Role,
    pub reply_method: ReplyMethod,
    pub parts: Vec<Part>,
    /// Each part's place in its message (`order`), by the part's index: the
    /// place a live block of the same order gives way to it at. Empty when
    /// no part carries one ([`Message::placement`]).
    pub orders: Vec<Option<u64>>,
    /// Messages sent during one tool call can land as parts of one stored row.
    /// The host names each message's words part in `hostFrames`, in stored order.
    pub host_frames: Vec<HostFrame>,
    /// Present only when the producer opted this reply into display tags.
    pub rich_ui: Option<RichUi>,
    /// When it was written. Absent when the session's runner does not
    /// record write times.
    pub created_at_ms: Option<i64>,
    /// The id a client sent this message with, when Prefrontal can tell: how a
    /// message the person sent from this app is found once it arrives.
    pub client_message_id: Option<String>,
    /// Who sent it, when it isn't the person's own ([`Marks`]).
    #[serde(flatten)]
    pub marks: Marks,
    /// Why the reply failed, as its host stored it: a reply the provider
    /// refused has no words of its own, and this is all there is to show.
    /// Prefrontal sends it on OpenCode 1 replies
    /// (`transcript-claim-vectors-v1.2`).
    pub error: Option<MessageError>,
    /// The requested and answering models, only when the host knows a fallback occurred.
    pub model_fallback: Option<ModelFallback>,
    /// Present when the runner wrote the entry rather than the model.
    pub runner_entry: Option<RunnerEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct HostFrame {
    /// Index into the decoded message's `parts`, not the runner's part number.
    pub part: usize,
    pub code: String,
}

/// What the step log says of an assistant step that holds no reply.
#[derive(Debug, PartialEq, Eq)]
pub enum StepReply {
    /// The model's reply never came, or its host stored it as failed. The
    /// words say which, and the row is drawn as a failure.
    Failed(String),
    /// The runner wrote the empty entry itself, so nothing failed. `summary`
    /// is the row's quiet line and `detail` what it says when opened.
    RunnerWritten { summary: String, detail: String },
}

/// Whether the message at `at` is a step with no reply, and of which kind.
///
/// An assistant message stored with nothing in it is a reply the model never
/// gave. Pi stores a request whose reply stream ended empty (HTTP 200, no
/// content, no usage) that way, and the turn ends without the model
/// answering. A reply its host marked as failed has ended too, turn or not.
///
/// An empty entry the runner marks as its own is neither: Thalamus writes
/// one where Claude Code saved no reply for a step that finished, so that the
/// run always names a reply. Whatever its code, it is not a failure.
pub fn step_reply(
    messages: &[Message],
    at: usize,
    in_turn: bool,
    language: Language,
) -> Option<StepReply> {
    let message = messages.get(at)?;
    if message.role != Role::Assistant {
        return None;
    }
    if message.parts.is_empty()
        && let Some(entry) = &message.runner_entry
    {
        let (summary, detail) = match &entry.code {
            RunnerEntryCode::HostStoredNoReply => (
                text(&facts::step_no_reply_saved(language)),
                text(&facts::step_no_reply_saved_detail(language)),
            ),
            RunnerEntryCode::Other(code) => (
                text(&facts::step_written_by_runner(language)),
                text(&facts::step_written_by_runner_detail(
                    language,
                    name(code, Of::Other),
                )),
            ),
        };
        return Some(StepReply::RunnerWritten { summary, detail });
    }
    if let Some(error) = &message.error {
        return Some(StepReply::Failed(error.summary_form(language, true)));
    }
    // The host can store the newest reply before its first part arrives.
    // Until the turn ends, an unmarked empty reply there may still be written.
    (message.parts.is_empty() && (at + 1 < messages.len() || !in_turn))
        .then(|| StepReply::Failed(text(&facts::step_failed_no_reply(language))))
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ModelFallback {
    pub requested: String,
    pub answered: String,
    // Older saved chats parse so the format check can discard them quietly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<ModelFallbackReason>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ModelFallbackReason {
    pub by: ModelFallbackBy,
    /// The provider's refusal category, an open lowercase id. Absent when
    /// the provider named none, which a runner then leaves out: the reason
    /// still stands on `by` and `cause`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub cause: ModelFallbackCause,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelFallbackBy {
    Client,
    Provider,
    #[serde(untagged)]
    Other(String),
}

impl<'de> Deserialize<'de> for ModelFallbackBy {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Ok(match name.as_str() {
            "client" => Self::Client,
            "provider" => Self::Provider,
            _ => Self::Other(name),
        })
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelFallbackCause {
    RefusedHere,
    Round,
    #[serde(untagged)]
    Other(String),
}

impl<'de> Deserialize<'de> for ModelFallbackCause {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Ok(match name.as_str() {
            "refused_here" => Self::RefusedHere,
            "round" => Self::Round,
            _ => Self::Other(name),
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct RunnerEntry {
    pub code: RunnerEntryCode,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunnerEntryCode {
    HostStoredNoReply,
    #[serde(untagged)]
    Other(String),
}

impl<'de> Deserialize<'de> for RunnerEntryCode {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let code = String::deserialize(d)?;
        Ok(match code.as_str() {
            "host_stored_no_reply" => Self::HostStoredNoReply,
            _ => Self::Other(code),
        })
    }
}

/// The error a host stored on a reply that failed.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MessageError {
    /// The host's name for the kind of failure, such as `APIError` or
    /// `ProviderAuthError`. Open, so a new name passes as it is.
    pub name: String,
    /// The provider's or host's own words. May be empty.
    pub message: String,
    /// The provider's HTTP status, when the failure was a provider's answer.
    pub status_code: Option<u16>,
    /// Whether the host judged that sending again may work.
    pub is_retryable: Option<bool>,
}

impl MessageError {
    /// The provider's words to show separately from the app's summary.
    /// A blank reply has nothing for the reader to open.
    pub fn said(&self) -> Option<&str> {
        let words = self.message.trim();
        (!words.is_empty()).then_some(words)
    }

    /// What failed, in this app's own words: the provider's or host's text
    /// is quoted apart from it ([`MessageError::said`]), never shown as
    /// the app's.
    pub fn summary(&self, language: Language) -> String {
        self.summary_form(language, false)
    }

    fn summary_form(&self, language: Language, as_step: bool) -> String {
        text(&match (self.name.as_str(), self.status_code, as_step) {
            ("APIError", Some(status), true) if self.is_retryable == Some(true) => {
                facts::step_error_retry(language, u64::from(status))
            }
            ("APIError", Some(status), false) if self.is_retryable == Some(true) => {
                facts::message_error_retry(language, u64::from(status))
            }
            ("APIError", status, true) => {
                facts::step_error_refused(language, status.map(u64::from))
            }
            ("APIError", status, false) => {
                facts::message_error_refused(language, status.map(u64::from))
            }
            ("ProviderAuthError", _, true) => facts::step_error_auth(language),
            ("ProviderAuthError", _, false) => facts::message_error_auth(language),
            ("MessageAbortedError", _, true) => facts::step_error_stopped(language),
            ("MessageAbortedError", _, false) => facts::reply_was_stopped(language),
            ("MessageOutputLengthError", _, true) => facts::step_error_length(language),
            ("MessageOutputLengthError", _, false) => facts::message_error_length(language),
            (_, _, true) => facts::step_error_unknown(language),
            (_, _, false) => facts::message_error_unknown(language),
        })
    }
}

#[derive(Clone, Debug, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RichUi {
    pub dialect: String,
    pub catalog_digest: String,
}

/// A message as its host serves it, read into a [`Message`] with its
/// optional members read leniently. Hosts serve replies without the tag a
/// model writes at a reply's start (Broca since 0.4.19), so the text is
/// kept as served.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    pub message_id: String,
    /// Its place in the session's history; older messages have lower ones.
    /// Absent on history from before a session moved onto a runner, which
    /// Occipital serves unnumbered.
    pub ordinal: Option<u64>,
    pub role: Role,
    #[serde(default)]
    pub reply_method: ReplyMethod,
    // Keep the raw part keys long enough to resolve the host's references.
    pub parts: Vec<Value>,
    // Absent on a row that holds no message a host wrapped in its own
    // sentences, and on every row from a runner older than the list.
    #[serde(default, deserialize_with = "present_host_frames")]
    pub host_frames: Option<Value>,
    // A malformed or absent opt-in must not hide an otherwise readable message.
    #[serde(default, deserialize_with = "optional_rich_ui")]
    pub rich_ui: Option<RichUi>,
    /// When it was written. Absent when the session's runner does not
    /// record write times.
    pub created_at_ms: Option<i64>,
    /// The id a client sent this message with, when Prefrontal can tell: how a
    /// message the person sent from this app is found once it arrives.
    pub client_message_id: Option<String>,
    /// Who sent it, when it isn't the person's own ([`Marks`]).
    #[serde(flatten)]
    pub marks: Marks,
    // A malformed error must not hide an otherwise readable message.
    #[serde(default, deserialize_with = "optional_error")]
    pub error: Option<MessageError>,
    // An absent or unreadable fallback claim must not hide the reply itself.
    #[serde(default, deserialize_with = "optional_model_fallback")]
    pub model_fallback: Option<ModelFallback>,
    // Model replies have no mark; an unreadable mark must not hide the entry.
    #[serde(default, deserialize_with = "optional_runner_entry")]
    pub runner_entry: Option<RunnerEntry>,
}

fn present_host_frames<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    // An explicit null is an unreadable list, not an absent member.
    Value::deserialize(d).map(Some)
}

fn resolve_host_frames(value: Value, parts: &[Value]) -> Option<Vec<HostFrame>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct WireFrame {
        part_key: String,
        code: String,
    }

    let frames: Vec<WireFrame> = serde_json::from_value(value).ok()?;
    let mut seen = HashSet::new();
    frames
        .into_iter()
        .map(|frame| {
            let mut matching = parts.iter().enumerate().filter(|(_, part)| {
                part.get("partKey").and_then(Value::as_str) == Some(frame.part_key.as_str())
            });
            let (part, _) = matching.next()?;
            (matching.next().is_none() && seen.insert(part)).then_some(HostFrame {
                part,
                code: frame.code,
            })
        })
        .collect()
}

fn optional_model_fallback<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<ModelFallback>, D::Error> {
    #[derive(Deserialize)]
    struct WireFallback {
        requested: String,
        answered: String,
        #[serde(flatten)]
        extra: serde_json::Map<String, Value>,
    }

    // A null member says the same as a missing one: no fallback. Only a
    // member that is there and can't be read is worth a line in the log.
    let value = Value::deserialize(d)?;
    if value.is_null() {
        return Ok(None);
    }
    let Ok(WireFallback {
        requested,
        answered,
        extra,
    }) = serde_json::from_value(value)
    else {
        log_line!("transcript: unreadable model fallback");
        return Ok(None);
    };
    // The wire puts the reason's fields beside the model names. A partial
    // or unreadable reason must not hide the two models.
    let reason = if ["by", "category", "cause"]
        .iter()
        .any(|field| extra.contains_key(*field))
    {
        match serde_json::from_value(Value::Object(extra)) {
            Ok(reason) => Some(reason),
            Err(_) => {
                log_line!("transcript: unreadable model fallback reason");
                None
            }
        }
    } else {
        None
    };
    Ok(Some(ModelFallback {
        requested,
        answered,
        reason,
    }))
}

fn optional_runner_entry<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RunnerEntry>, D::Error> {
    let entry = match Value::deserialize(d)? {
        // A null mark says the same as a missing one: the model's own reply.
        Value::Null => return Ok(None),
        object @ Value::Object(_) => serde_json::from_value(object).ok(),
        _ => None,
    };
    match entry {
        Some(entry) => Ok(Some(entry)),
        None => {
            log_line!("transcript: unreadable runner entry");
            Ok(None)
        }
    }
}

fn optional_error<'de, D: Deserializer<'de>>(d: D) -> Result<Option<MessageError>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).ok())
}

fn optional_rich_ui<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RichUi>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).ok())
}

impl From<Stored> for Message {
    fn from(stored: Stored) -> Self {
        let Stored {
            message_id,
            ordinal,
            role,
            reply_method,
            parts,
            host_frames,
            rich_ui,
            created_at_ms,
            client_message_id,
            marks,
            error,
            model_fallback,
            runner_entry,
        } = stored;
        let host_frames = host_frames.map_or_else(Vec::new, |value| {
            resolve_host_frames(value, &parts).unwrap_or_else(|| {
                log_line!("transcript: unreadable hostFrames on {message_id}");
                Vec::new()
            })
        });
        let orders: Vec<Option<u64>> = parts
            .iter()
            .map(|part| part.get("order").and_then(Value::as_u64))
            .collect();
        Message {
            message_id,
            ordinal,
            reply_method: reply_method.for_role(&role),
            role,
            parts: parts.iter().map(Part::of).collect(),
            orders: if orders.iter().any(Option::is_some) {
                orders
            } else {
                Vec::new()
            },
            host_frames,
            rich_ui,
            created_at_ms,
            client_message_id,
            marks,
            error,
            model_fallback,
            runner_entry,
        }
    }
}

/// The marks Occipital puts on a message a module sent rather than the
/// person. At most one mark identifies the sender; a hand-off also says
/// what the sender's message carries.
/// A runner sets them only once it serves llm-runner's `message_marks`, and
/// `sent_by` once it serves the senders of messages.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Marks {
    /// The words are another agent's, carried by a module: a head's brief
    /// and steers to its worker, or a peer's message to a head.
    pub speaks_for: Option<SpeaksFor>,
    /// The module's own message to the agent, such as Prefrontal's status line
    /// or Magic Context's reminders.
    pub notice: Option<NoticeMark>,
    /// A module's message that set neither mark.
    pub sent_by: Option<SentBy>,
    /// What a voice call hands the agent: the person's words inside the
    /// call module's framing. Absent means false, because an Occipital that
    /// doesn't mark hand-offs yet sends no member for one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hand_off: bool,
}

/// The agent whose words a message or a notice carries.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeaksFor {
    pub agent_id: String,
}

/// The module that sent a notice, and how the runner delivered it, such as
/// `steer`, when it names a mode.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NoticeMark {
    pub sender: String,
    pub delivered_as: Option<String>,
}

/// The module that sent a message with neither mark.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SentBy {
    pub module: String,
}

/// The model a send naming none would use next.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct NextModel {
    pub provider: String,
    pub model: String,
    /// The effort chosen for the chat, when one is.
    pub variant: Option<String>,
    /// The effort the runner sends when none is chosen, from the vendor's
    /// documented default; Occipital names it only without `variant`. It
    /// is kept apart from `variant` so that sending the selection back, as
    /// the model picker does, never turns the vendor's default into a
    /// choice the chat keeps.
    #[serde(rename = "defaultVariant")]
    pub default_variant: Option<String>,
    /// The service tier, such as `"fast"`, that a send naming none would use
    /// next. Occipital sends it beside `model` rather than inside it, so it
    /// is set from there ([`with_tier`]); absent when the reader doesn't
    /// say, which for a session whose runner can't be given a tier means
    /// the tier is unknown.
    #[serde(skip)]
    pub service_tier: Option<String>,
}

/// The bounds Occipital enforces for this session, after combining its model
/// and runner limits. Counts are always present; byte and image bounds may be unknown.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentLimits {
    pub max_images: u64,
    pub max_files: u64,
    pub image_bytes: Option<u64>,
    pub image_long_edge_px: Option<u64>,
    // Older servers and models without a known combined file limit omit it.
    #[serde(default)]
    pub files_bytes: Option<u64>,
}

/// `model` with the service tier the reply states beside it.
pub fn with_tier(model: Option<NextModel>, tier: Option<String>) -> Option<NextModel> {
    model.map(|model| NextModel {
        service_tier: tier,
        ..model
    })
}

/// The run a session last started, as its reader last saw it.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LastRun {
    pub run_id: String,
    /// `"active"` while the run goes on, `"paused"` while it waits to go on;
    /// then how it ended, such as `"completed"`, `"max_steps"`, `"error"`
    /// or `"cancelled"`. Open, so a new word passes as it is.
    pub state: String,
    /// Why a run that goes on waits or is paused, or why it was cut off,
    /// such as `"compaction_wait"`, `"auth_required"` or `"runner_crash"`.
    /// Open, like `state`.
    pub reason: Option<String>,
    /// What failed, for a run that ended in `"error"`.
    pub error: Option<RunError>,
    /// The earliest time the runner resumes a run it paused for an account
    /// limit (`reason: "account_limit"`), in milliseconds since the epoch;
    /// absent when the runner names none (`phone-reader-account-pause-v1`).
    pub resume_not_before_ms: Option<i64>,
    /// What the run waits on, when the runner says (runner contract 0.8.45,
    /// `phone-reader-run-awaits-v2`). Absent says nothing, not that the run
    /// doesn't wait. One this app can't read is left out rather than losing
    /// the rest of the run, as Occipital does with one it can't read.
    #[serde(default, deserialize_with = "optional_awaits")]
    pub awaits: Option<Awaits>,
    /// The spending limit a paused run reached, as Chat Views passes it
    /// (samples in `fixtures/phone-reader-spend-limit-v1`). The runner takes
    /// it away once the run goes on or ends. One this app can't read is left
    /// out, and the pause still shows, without it.
    #[serde(default, deserialize_with = "optional_spend_limit")]
    pub spend_limit: Option<RunSpendLimit>,
}

fn optional_spend_limit<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<RunSpendLimit>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).ok())
}

/// The limit a run paused at, in Chat Views' words for it.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunSpendLimit {
    pub scope: String,
    /// The agent, project or sign-in the limit covers; absent for the
    /// overall limit.
    #[serde(default)]
    pub id: Option<String>,
    pub period: String,
    pub limit_nanos: u64,
    pub spent_nanos: u64,
    /// Older replies include reservations in the total without naming their share.
    #[serde(default)]
    #[cfg_attr(feature = "samples", serde(skip_serializing_if = "Option::is_none"))]
    pub held_nanos: Option<u64>,
    pub resets_at_ms: i64,
    /// Why, when it isn't that the limit is reached.
    #[serde(default)]
    pub reason: Option<String>,
    /// The person's approval card for this pause, while it is open.
    #[serde(default)]
    pub card_id: Option<String>,
}

impl RunSpendLimit {
    /// The limit as the Spending Tracker names it everywhere else.
    pub fn limit(&self) -> crate::spend_pause::SpendLimit {
        crate::spend_pause::SpendLimit {
            scope: self.scope.clone(),
            id: self.id.clone(),
            period: self.period.clone(),
            limit_nanos: self.limit_nanos,
            spent_nanos: self.spent_nanos,
            held_nanos: self.held_nanos,
            resets_at_ms: self.resets_at_ms,
            reason: self.reason.clone(),
        }
    }
}

fn optional_awaits<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Awaits>, D::Error> {
    let mut value = Value::deserialize(d)?;
    if let Some(wait) = value.as_object_mut()
        && matches!(
            wait.get("reason").and_then(Value::as_str),
            Some(spend_check::SPEND_CHECK | spend_check::UNSETTLED)
        )
        && wait.get("sinceMs").is_none_or(Value::is_null)
    {
        // The reason and deadline still count, but an undated wait has no age.
        wait.insert("sinceMs".into(), spend_check::UNDATED.into());
    }
    Ok(serde_json::from_value(value).ok())
}

/// What a run waits on: who ends the wait, why, and when it moves.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Awaits {
    /// Who ends the wait: `runner` (it goes on by itself), `caller` (whoever
    /// sent the turn, by sending again), `person` (the person must act, as
    /// `person` says) or `nobody` (the run's ending is final). Open: one this
    /// app doesn't know is no information, never a failure.
    pub party: String,
    /// The runner's reason code, such as `account_limit` or
    /// `provider_retry`. Open.
    pub reason: Option<String>,
    /// Which case of `reason` this is, where it has several, such as why a last
    /// reply is paused. Open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The folder that a chat from the backup worked in, where the wait is for
    /// the person to choose one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// When the wait began, in milliseconds since the epoch. An undated
    /// spending check uses `i64::MAX` and doesn't count down from it.
    pub since_ms: i64,
    /// When the wait is expected to move by itself, if known.
    pub next_ms: Option<i64>,
    /// When the runner gives up, if it will.
    pub deadline_ms: Option<i64>,
    /// What routing knows about account resets, separate from the next try or deadline.
    /// Kept as sent, even when malformed. Use [`Self::account_limit_reset`] for display.
    #[serde(
        default,
        deserialize_with = "account_limit::pool_member",
        skip_serializing_if = "Option::is_none"
    )]
    pub pool_reset: Option<Value>,
    /// Which try this is, from 1, when the wait is a retry.
    pub attempt: Option<u32>,
    /// What the person must do, when `party` is `person`.
    pub person: Option<PersonAction>,
    /// Words about the wait, labelled by whose they are; they open under the
    /// wait's line, never in it.
    pub message: Option<Said>,
}

/// What the person must do to end a wait.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PersonAction {
    /// `sign_in`, `approve` or `answer`. Open.
    pub action: String,
    /// `key_refused` distinguishes a rejected key from a sign-in. Older
    /// replies and ordinary sign-in requests omit the cause.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// What to act on, as a label to show, such as an account's name.
    pub on: Option<String>,
}

/// Words someone else wrote, shown as a quote under this app's own line.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    /// Whose words they are: `runner`, `plugin` (a sign-in plugin), `host`
    /// (the program running the Alfonso) or `provider` (the model's
    /// provider). Open.
    pub from: String,
}

impl Said {
    /// Whose words these are, for "Show what … said" and the quote's
    /// caption: "its runner", "the model's provider".
    pub fn who(&self, language: Language) -> String {
        who_said(&self.from, language)
    }
}

/// Whose words a quote of `from` holds: the runner, a sign-in plugin, the
/// host program running the Alfonso, or the model's provider.
pub fn who_said(from: &str, language: Language) -> String {
    text(&match from {
        "runner" => facts::explanation_runner(language),
        "plugin" => facts::explanation_plugin(language),
        "host" => facts::explanation_host(language),
        "provider" => facts::explanation_provider(language),
        other => facts::explanation_other(language, name(&other.replace('_', " "), Of::Other)),
    })
}

/// What made a run fail.
#[cfg_attr(feature = "samples", derive(Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RunError {
    /// The kind of failure, such as `"permanent"` (the provider refused the
    /// request), `"transient"`, `"auth_required"`, `"provider_unavailable"`,
    /// `"context_overflow"` or `"compaction"`. Open.
    pub class: String,
    /// When the provider can be used again, for `"provider_unavailable"`,
    /// or when the model's account frees up, for an account wait.
    /// Occipital also sends `retryAfterSecs` for a `"transient"` failure, one
    /// that may not happen again; it is left out, since a wait of seconds is
    /// over long before anyone reads it.
    pub resets_at_ms: Option<i64>,
    /// The code the runner contract names for the failure, when it names
    /// one: `account_limit_exhausted`, `account_selection_refused` and
    /// `concurrency_full` are waits on the model's accounts, which the
    /// agent's side goes on from, and `account_selection_final` means no
    /// account may serve it. Open.
    pub provider_code: Option<String>,
    /// Which case of `provider_code` this is, where the code has several,
    /// as the withdrawn list of AI models does ([`ModelList`]). It also comes
    /// without a code ([`EffortUnavailable`]). Open.
    pub cause: Option<String>,
    /// Which account limit stopped the run, when the runner knows. The set of
    /// values isn't fixed: one the app doesn't know reads as a plain usage limit.
    pub limit_window: Option<String>,
    /// What routing knows about the pool, separate from the failed account's
    /// `limitWindow` and `resetsAtMs`. Kept as sent, even when malformed.
    #[serde(
        default,
        deserialize_with = "account_limit::pool_member",
        skip_serializing_if = "Option::is_none"
    )]
    pub pool_reset: Option<Value>,
    /// What else the runner says of the failure, by its code: the model a run
    /// had when that model is gone ([`ModelGone`]), or the effort that couldn't
    /// be used and with what ([`EffortUnavailable`]). Most failures have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// No request of this run to a model left the computer. A run without a
    /// finished step can still have written something, and only the runner knows
    /// the difference, so absent means that it isn't said.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nothing_ran: bool,
}

impl RunError {
    /// The run ended because its model can't answer any more.
    pub fn model_gone(&self) -> Option<ModelGone> {
        ModelGone::of(self.provider_code.as_deref(), self.detail.as_ref())
    }

    /// The run ended because the person didn't allow its next step's cost.
    pub fn cost_was_declined(&self) -> bool {
        service_answers::cost_was_declined([self.provider_code.as_deref()], self.detail.as_ref())
    }

    /// The line of a run that the Spending Tracker ended, if the runner says why.
    fn at_limit(&self, language: Language) -> Option<String> {
        let limit = self.detail.as_ref()?.get("limit")?;
        let reason = limit.get("reason").and_then(Value::as_str);
        crate::spend_pause::ended(reason, self.nothing_ran, language)
    }

    /// The run ended because its program couldn't use the chosen effort.
    pub fn effort_unavailable(&self) -> Option<EffortUnavailable> {
        EffortUnavailable::of(self.cause.as_deref(), self.detail.as_ref())
    }
}

/// What a session's reader lets this app do in it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Sender {
    /// Whether the app may stop the session's running turn. Absent means no.
    #[serde(default)]
    pub interrupt: bool,
    /// Older Chat Views and a runner that hasn't answered yet leave out
    /// whether the person may also stop the tools’ background work.
    #[serde(rename = "stopAll")]
    pub stop_all: Option<bool>,
    /// How a message from this app may be delivered, such as `steer` (into
    /// the running turn, at its next tool step) and `idle_start` (as the
    /// next turn). Absent means none is named.
    #[serde(default)]
    pub modes: Vec<String>,
    /// Whether "Send now" may move a queued message into the running turn:
    /// the runner offers it and the chat's host takes a steer. Absent means
    /// no, as from Occipital builds before it said so.
    #[serde(default)]
    pub promote: bool,
    /// Only a chat whose current runner offers withdrawal may take a waiting
    /// message back. Older readers omit this even if they offer Send now.
    #[serde(default, rename = "takeBack")]
    pub take_back: bool,
    /// Only an explicit offer permits a guarded retry. An ordinary send cannot
    /// claim the old refusal and could duplicate a retry from another device.
    /// Keep a withdrawn offer distinct from an older sender without this field.
    #[serde(default, rename = "retryUnsent")]
    pub retry_unsent: Option<bool>,
}

impl Sender {
    /// Whether a message may be added to the running turn ([`Mode::Steer`]).
    pub fn steers(&self) -> bool {
        self.modes.iter().any(|mode| mode == "steer")
    }
}

/// A final chat read refusal, either private or archived. The module's words
/// are for the log, not the chat pane.
#[derive(Debug)]
pub struct NotReadable {
    /// The daemon operation that was refused, by its name on the wire.
    pub op: &'static str,
    pub message: String,
    /// The archive the Fonso rests in, when that is why.
    pub archive: Option<String>,
}

impl NotReadable {
    pub const CODE: &'static str = "chat_not_readable";
    /// What an app says when the owner has declined to let apps read this chat.
    pub fn words(language: Language) -> String {
        text(&facts::chat_not_readable(language))
    }

    pub fn from_code(op: &'static str, code: &str, message: &str) -> Option<Self> {
        (code == Self::CODE).then(|| Self {
            op,
            message: message.to_owned(),
            archive: None,
        })
    }
}

pub fn archived_chat_id(refusal: &subc_protocol::ErrorBody) -> Option<&str> {
    if !matches!(
        refusal.code.as_str(),
        "session_held_elsewhere" | "session_moved"
    ) {
        return None;
    }
    refusal
        .detail
        .as_ref()?
        .get("archive")?
        .as_str()
        .filter(|id| !id.is_empty())
}

pub fn archived_words(agent: &str, language: Language) -> String {
    text(&facts::chat_archived(language, name(agent, Of::Fonso)))
}

/// Why a chat read was refused for a moment after a restart: the chat's
/// runner, or the vault behind it, had not yet loaded what opens its chats.
/// Occipital passes the runner's reason as the refusal's `detail.cause`. The
/// app keeps asking as it does for any passing refusal; this only lets it say
/// what it is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlocking {
    KeyUnavailable,
    CredentialsUnavailable,
}

impl Unlocking {
    pub fn from_refusal(refusal: &subc_protocol::ErrorBody) -> Option<Self> {
        if refusal.code != "provider_unavailable" {
            return None;
        }
        // Older readers omit detail. Other causes (including shapes this
        // app doesn't know) leave the ordinary refusal in place.
        match refusal.detail.as_ref()?.get("cause")?.as_str()? {
            "key_unavailable" => Some(Self::KeyUnavailable),
            "credentials_unavailable" => Some(Self::CredentialsUnavailable),
            _ => None,
        }
    }

    /// One sentence for both causes, the same as the phone app's: a person
    /// can do nothing different about either.
    pub fn words(self, language: Language) -> String {
        text(&facts::chat_unlocking(language))
    }
}

/// A chat that isn't back from the backup yet on this computer, as the refusal
/// of a read or of a message says it. It comes back by itself, or once the
/// person did what the words name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restoring {
    /// Why it isn't back: an open set. The first version that says this names
    /// none.
    reason: Option<String>,
    /// The folder it worked in where the backup is from.
    path: Option<String>,
}

impl Restoring {
    const CODE: &str = "session_restoring";

    pub fn from_refusal(refusal: &subc_protocol::ErrorBody) -> Option<Self> {
        let detail = refusal.detail.as_ref()?;
        let said = |member: &str| detail.get(member)?.as_str();
        // The refusal of a message has the runner's code in `runnerCode` and
        // the reason in `cause`. The refusal of a read has the code in `cause`
        // and the reason in `reason`.
        let reason = if said("runnerCode") == Some(Self::CODE) {
            "cause"
        } else if said("cause") == Some(Self::CODE) {
            "reason"
        } else {
            return None;
        };
        Some(Self {
            reason: said(reason).map(str::to_owned),
            path: said("path").map(str::to_owned),
        })
    }

    /// The same of a message that Chat Views kept and couldn't deliver. Its
    /// entry doesn't name the folder.
    pub fn from_end(end: &QueuedSend) -> Option<Self> {
        (end.runner_code.as_deref() == Some(Self::CODE)).then(|| Self {
            reason: end.cause.clone(),
            path: None,
        })
    }

    /// The same of a message that Chat Views keeps until the chat is back. None
    /// where it waits for something else, and for a reason that this app doesn't
    /// know: nobody can say then that the chat comes back.
    pub fn from_wait(wait: &Awaits) -> Option<Self> {
        let known = matches!(
            wait.cause.as_deref(),
            None | Some("needs_folder" | "still_used" | "failing" | "restoring")
        );
        (wait.reason.as_deref() == Some(Self::CODE) && known).then(|| Self {
            reason: wait.cause.clone(),
            path: wait.path.clone(),
        })
    }

    /// The sentences agreed with the phones.
    pub fn words(&self, language: Language) -> String {
        text(&match self.reason.as_deref() {
            Some("needs_folder") => facts::chat_restore_folder(
                language,
                self.path.as_deref().map(|path| name(path, Of::Address)),
            ),
            Some("still_used") => facts::chat_restore_in_use(language),
            Some("failing") => facts::chat_restore_retrying(language),
            // Only for a message: the chat itself is there to read.
            Some("needs_owner") => facts::chat_restore_needs_owner(language),
            _ => facts::chat_restoring(language),
        })
    }
}

/// The refusal of a chat whose messages are neither here nor in the backup.
/// It never changes by itself.
pub const NOT_BACKED_UP: &str = "session_not_backed_up";
/// A chat is lost on this computer and the backup doesn't have its messages.
pub fn not_backed_up_words(language: Language) -> String {
    text(&facts::chat_not_backed_up(language))
}

/// Why a chat read failed. `NotReadable` is the one refusal that is final:
/// the chat's owner lets no app read it, so the app stops reading that chat.
/// Everything else is `Failed`, which the caller words and may ask again;
/// `F` is what that caller keeps of it, its text or a typed cause.
#[derive(Debug)]
pub enum ReadError<F = String> {
    NotReadable(NotReadable),
    Failed(F),
}

impl From<&str> for ReadError {
    fn from(words: &str) -> Self {
        Self::Failed(words.to_owned())
    }
}

impl Message {
    /// An exact read can insert parts before the selected call. Both the
    /// template and the dialog must use the same unambiguous returned part.
    pub fn keyed_tool(&self, key: &str) -> Option<&Part> {
        let mut matches = self.parts.iter().filter(
            |part| matches!(part, Part::Tool { call_key: Some(candidate), .. } if candidate == key),
        );
        let part = matches.next()?;
        matches.next().is_none().then_some(part)
    }
}

/// Whether Occipital serves a chat, from its harness or recorded runner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Readable {
    /// No runner has been recorded yet; wait for its binding.
    #[default]
    Unrecorded,
    /// Its runner is not one whose chats Occipital serves.
    Unsupported,
    /// The reader refused the chat for every app.
    NotReadable,
    /// Occipital serves this chat.
    Ready,
}

impl Readable {
    /// The empty transcript pane's sentence while its chat cannot be read:
    /// shown for Alfonso chats, steps, runs and delegated work.
    pub fn waiting(self, language: Language) -> Option<String> {
        Some(text(&match self {
            Self::Unrecorded => facts::chat_looking(language),
            Self::Unsupported => facts::chat_unsupported(language),
            Self::NotReadable => facts::chat_not_readable(language),
            Self::Ready => return None,
        }))
    }
}

/// The runners, as Entorhinal names them, whose sessions Occipital serves.
/// Occipital reads from and sends to each of them on the app's behalf, Pi
/// heads on `thalamus-pi` included, so the app keeps one reader.
const OCCIPITAL_RUNNERS: &[(&str, &str)] = &[
    ("thalamus-harness", "thalamus-harness"),
    ("thalamus-pi", "thalamus-harness"),
    ("broca", "broca"),
];

/// The diagnostic module for a runner Entorhinal names. Several runner
/// names can belong to the same module.
pub fn runner_module(runner: &str) -> Option<&'static str> {
    OCCIPITAL_RUNNERS
        .iter()
        .find_map(|&(name, module)| (name == runner).then_some(module))
}

/// Whether `runner`, as Entorhinal names a session's runner, is one whose
/// sessions Occipital serves.
pub fn hosted_by_runner(runner: &str) -> bool {
    runner_module(runner).is_some()
}

/// Broca hosts worker sessions that Entorhinal does not record as Alfonso
/// sessions. Occipital reads them by harness and session without a binding.
pub fn readable_for(harness: &str, runner: Option<&str>) -> Readable {
    if harness == "broca" {
        return Readable::Ready;
    }
    match runner {
        Some(runner) if hosted_by_runner(runner) => Readable::Ready,
        Some(_) => Readable::Unsupported,
        None => Readable::Unrecorded,
    }
}

/// An exact message read names its ordinal, not a page size or a time window.
pub fn exact_params(key: &Key, ordinal: u64) -> Value {
    let session = crate::quick_chat::listed_session(key);
    if key.0 == "broca" {
        serde_json::json!({ "messageOrdinal": ordinal, "session": session })
    } else {
        serde_json::json!({ "harness": key.0, "messageOrdinal": ordinal, "session": session })
    }
}

/// One exact read. A runner may still be recording the call's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactMessage {
    pub message: Message,
    pub unavailable: Option<String>,
}

/// Decodes the exact reader's reply, wrapped in `result` like every
/// Occipital reply, preserving an unavailable result's reason rather than
/// treating its page row as a complete call.
pub fn exact_message(
    body: &[u8],
    message_id: &str,
    language: Language,
) -> Result<ExactMessage, String> {
    let unreadable = || text(&facts::full_call_unreadable(language));
    let value: Value = serde_json::from_slice(body).map_err(|_| unreadable())?;
    let inner = value.get("result").ok_or_else(unreadable)?;
    let unavailable = inner
        .get("fullContentUnavailable")
        .and_then(Value::as_str)
        .map(str::to_string);
    if inner.get("fullContent").and_then(Value::as_bool) != Some(true) && unavailable.is_none() {
        return Err(text(&facts::full_call_missing(language)));
    }
    let rows = inner.get("messages").and_then(Value::as_array);
    let (messages, _) = messages(rows.cloned().unwrap_or_default());
    let message = messages
        .into_iter()
        .find(|message| message.message_id == message_id)
        .ok_or_else(|| text(&facts::full_message_missing(language)))?;
    Ok(ExactMessage {
        message,
        unavailable,
    })
}

/// The file types a page says a message may carry: none when it takes no
/// files, the listed types when it does, and unknown when it says neither.
/// A runner may name only the kinds of file (`"image"`, `"pdf"`); then it's the
/// types of those kinds that a person can send from here.
/// An `"unknown"` capability offers no files rather than guessing; any
/// other answer this app doesn't know offers none too.
pub fn accepts(
    takes: Option<Value>,
    types: Option<Vec<String>>,
    kinds: Option<Vec<String>>,
) -> Option<Vec<String>> {
    let of_a_kind = |kind: &String| match kind.as_str() {
        "image" => &["image/png", "image/jpeg", "image/gif", "image/webp"][..],
        "pdf" => &["application/pdf"][..],
        "text" => &["text/plain", "text/markdown"][..],
        _ => &[][..],
    };
    match takes {
        Some(Value::Bool(true)) => Some(types.unwrap_or_else(|| {
            let kinds = kinds.iter().flatten();
            kinds.flat_map(of_a_kind).map(|&it| it.into()).collect()
        })),
        Some(_) => Some(Vec::new()),
        None => types,
    }
}

/// The messages of `rows` this app can read, oldest first, and a line for
/// each one it cannot. Readers differ in the order they send a page in
/// (Prefrontal sends the newest first, Occipital the oldest), so a page whose
/// messages are all numbered is put in order by ordinal, never by place in the
/// reply. A page of unnumbered history, which only Occipital sends and never
/// mixes with numbered messages, keeps its own order, oldest first.
fn messages(rows: Vec<Value>) -> (Vec<Message>, Vec<String>) {
    let mut read = Vec::new();
    let mut unreadable = Vec::new();
    for row in rows {
        match serde_json::from_value::<Message>(row.clone()) {
            Ok(message) => read.push(message),
            Err(error) => {
                let id = row
                    .get("messageId")
                    .and_then(Value::as_str)
                    .unwrap_or("?")
                    .to_string();
                unreadable.push(format!("{id}: {error}"));
            }
        }
    }
    if read.iter().all(|message| message.ordinal.is_some()) {
        read.sort_by_key(|message: &Message| message.ordinal);
    }
    (read, unreadable)
}

/// The messages in a recorded page of a chat, bare or wrapped, for tests that need
/// real ones. An unreadable recording fails the test.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
#[allow(clippy::expect_used, reason = "only tests use this recording reader")]
pub fn page_messages(body: &[u8]) -> Vec<Message> {
    let mut page: Value = serde_json::from_slice(body).expect("a recorded page is JSON");
    if let Some(result) = page.get_mut("result") {
        page = result.take();
    }
    let rows = page
        .get_mut("messages")
        .and_then(Value::as_array_mut)
        .expect("a recorded page has a messages array");
    let (messages, unreadable) = messages(std::mem::take(rows));
    assert!(
        unreadable.is_empty(),
        "unreadable recorded messages: {unreadable:?}"
    );
    messages
}

/// The last run in a recorded reply or notice, bare or wrapped. A missing or
/// unreadable run fails the test.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
#[allow(clippy::expect_used, reason = "only tests use this recording reader")]
pub fn recorded_run(body: &[u8]) -> LastRun {
    let mut body: Value = serde_json::from_slice(body).expect("a recorded reply is JSON");
    if let Some(result) = body.get_mut("result") {
        body = result.take();
    }
    let run = body.get_mut("lastRun").expect("a recorded run has lastRun");
    serde_json::from_value(run.take()).expect("the recorded lastRun can be read")
}
