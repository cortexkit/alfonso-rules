//! A tool call as Occipital's Chat Views names it (`running`), so the open chat
//! can say what the agent does now.
//!
//! No `running` means that no call is known to run, which is not the same as idle:
//! the agent may be thinking.

use chat_words::{Filling, Language, Of, Sentence, name, rows, steps, text};
use occipital_lang::chat;
use serde_json::Value;

use crate::tool_label::{unqualified, view_key};

/// A call of a session: the newest one that still runs, or the newest step of its
/// run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    /// The call's key in its chat, by which its record is found.
    pub call_key: String,
    pub tool: String,
    /// The view the runner named for the call, when it named one. Without
    /// it there is no view and so no summary.
    pub pin: Option<String>,
    pub started_at_ms: Option<u64>,
}

impl Running {
    /// Reads the call from `value`, whose member called `pin` names the call's
    /// view. The chat's list has another name for that member than the page.
    pub fn with_pin(value: &Value, pin: &str) -> Option<Self> {
        let text = |name: &str| {
            value
                .get(name)
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        Some(Self {
            call_key: text("callKey")?,
            tool: text("tool")?,
            pin: text(pin),
            started_at_ms: value.get("startedAtMs").and_then(Value::as_u64),
        })
    }
}

/// Where a running call's words come from. Each lookup answers for the
/// exact call it is asked about, from what the app already holds, and lends
/// it rather than copying it: the view's `summary` for the pin the call
/// names, and the call's own record, or its start record while it has none,
/// for its key in this chat. Nothing is read to answer.
pub trait CallFacts {
    fn summary(&self, pin: &str) -> Option<&Value>;
    fn record(&self, call_key: &str) -> Option<&Value>;
    fn start(&self, call_key: &str) -> Option<&Value>;
}

/// Facts for a chat whose calls the app holds nothing about.
pub struct NoFacts;

impl CallFacts for NoFacts {
    fn summary(&self, _: &str) -> Option<&Value> {
        None
    }
    fn record(&self, _: &str) -> Option<&Value> {
        None
    }
    fn start(&self, _: &str) -> Option<&Value> {
        None
    }
}

/// The moving line's words for `step`, in the shared chat library's wording:
/// "Reading fold.rs", "Running a command" for a call of our own tools with no
/// summary to word it, "Using lookup" for one of somebody else's, or "Thinking"
/// without a step. The line adds the one trailing ellipsis, so the words end
/// without one, even where the library cut a long name short with its own.
///
/// `step` is the call that the line keeps until the next one begins:
/// `Now::newest_step` of the open chat, and not `Now::running`, which is `None`
/// again as soon as the call has ended. An app asks `Now::doing` first. These
/// words are for when that has none.
pub fn moving_words(step: Option<&Running>, facts: &dyn CallFacts, language: Language) -> String {
    let Some(call) = step else {
        return text(&rows::thinking(language));
    };
    let unworded = || {
        let own = own_tool_now(&call.tool, language);
        text(&own.unwrap_or_else(|| steps::unseen_tool_now(language, name(&call.tool, Of::Other))))
    };
    let summary = call.pin.as_deref().and_then(|pin| facts.summary(pin));
    let Some(summary) = summary else {
        return unworded();
    };
    let words = chat::call_words(
        &call.tool,
        Some(summary),
        facts.record(&call.call_key),
        facts.start(&call.call_key),
    );
    let line = chat::moving_line(Some(&words));
    if let Some(known) = crate::summed::known(&words) {
        let thing = line
            .what
            .as_deref()
            .and_then(|thing| Filling::name(without_ellipsis(thing), Of::Other, None));
        return text(&known.running(thing, language));
    }
    // The library says this when nothing in the summary fits the call yet.
    if line.what.is_none() && line.now == format!("Using {}", call.tool) {
        return unworded();
    }
    // Unknown summaries stay with the wording the shared library gave them.
    let whole = match line.what {
        Some(what) => format!("{} {what}", line.now),
        None => line.now,
    };
    without_ellipsis(&whole).to_owned()
}

/// What one of our own tools does, when nothing but its name is known. `None` for
/// a tool of somebody else, and for ours whose calls always have better words.
fn own_tool_now(tool: &str, language: Language) -> Option<Sentence> {
    let now = match view_key(unqualified(tool)) {
        "peer_send" => return Some(steps::write_fonso_now(language, None)),
        "say" => steps::write_person_now,
        "ask" => steps::ask_question_now,
        "bash" | "powershell" => steps::run_command_now,
        "bash_write" => steps::write_program_now,
        "read" | "aft_outline" => steps::read_some_file_now,
        "edit" | "aft_import" => steps::edit_some_file_now,
        "write" => steps::write_some_file_now,
        "patch" | "apply_patch" => steps::patch_now,
        "grep" | "aft_search" | "ast_grep_search" => steps::search_files_now,
        "glob" => steps::find_files_now,
        "aft_callgraph" => steps::trace_code_now,
        "ast_grep_replace" => steps::replace_code_now,
        "aft_delete" => steps::delete_files_now,
        "aft_move" => steps::move_file_now,
        "aft_safety" => steps::saved_edits_now,
        "ctx_search" => steps::search_history_now,
        "ctx_expand" => steps::read_history_now,
        "ctx_keep" => steps::keep_context_now,
        "peer_inbox" => steps::messages_read_now,
        "hire" => steps::team_now,
        "meeting" => steps::meeting_now,
        "meeting_wait" => steps::meeting_follow_now,
        "web_search" => steps::web_search_now,
        "code_search" => steps::search_public_code_now,
        "github_read" => steps::github_read_now,
        "github" | "github_react" | "github_watch" => steps::github_now,
        "computer_use" => steps::computer_now,
        "browser_use" => steps::browser_now,
        "work" => steps::work_other_now,
        "sidekick" => steps::research_now,
        "board" => steps::board_now,
        "ctx_memory" => steps::memory_other_now,
        "ctx_note" => steps::notes_now,
        "room" => steps::rooms_now,
        "inbox" => steps::messages_read_now,
        "codemode" => steps::program_run_now,
        "flow" => steps::automation_now,
        "athena" => steps::panel_now,
        "review" => steps::review_now,
        _ => return None,
    };
    Some(now(language))
}

fn without_ellipsis(whole: &str) -> &str {
    whole.trim_end().trim_end_matches('\u{2026}').trim_end()
}
