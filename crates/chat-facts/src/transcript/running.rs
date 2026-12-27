//! The newest tool call still running in a chat, as Occipital's Chat Views
//! names it (`running`), so the open chat can say what the agent does now.
//!
//! No `running` means that no call is known to run, which is not the same as idle:
//! the agent may be thinking.

use chat_words::{Filling, Language, Of, name, rows, steps, text};
use occipital_lang::chat;
use serde_json::Value;

/// The newest call still running in a session.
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

/// The moving line's words for `running`, in the shared chat library's
/// wording: "Reading fold.rs", "Using bash" for a call with no summary to
/// word it, or "Thinking" while no call is known to run. The line adds the
/// one trailing ellipsis, so the words end without one, even where the
/// library cut a long name short with its own.
pub fn moving_words(
    running: Option<&Running>,
    facts: &dyn CallFacts,
    language: Language,
) -> String {
    let Some(call) = running else {
        return text(&rows::thinking(language));
    };
    let summary = call.pin.as_deref().and_then(|pin| facts.summary(pin));
    let Some(summary) = summary else {
        return text(&steps::unseen_tool_now(
            language,
            name(&call.tool, Of::Other),
        ));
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
    // Unknown summaries stay with the wording the shared library gave them.
    let whole = match line.what {
        Some(what) => format!("{} {what}", line.now),
        None => line.now,
    };
    without_ellipsis(&whole).to_owned()
}

fn without_ellipsis(whole: &str) -> &str {
    whole.trim_end().trim_end_matches('\u{2026}').trim_end()
}
