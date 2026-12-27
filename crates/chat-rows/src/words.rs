//! The text a chat card can show without fetching anything else.

use std::{borrow::Cow, sync::Arc};

/// Copies the words the card holds.
pub const COPY_HINT: &str = "Copy";

use crate::rows::fold::lasted;
use crate::{
    notices::NoticeRecord,
    transcript::Key,
    wake::{WakeItem, WakeRecord},
};

pub const APPROVAL_CLOSED: &str = "This approval is no longer waiting.";
pub const ASK_UNAVAILABLE: &str = "The ask can’t be opened.";

/// The mark identifies what the words are about, independently of the title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Message,
    Rooms,
    Worker,
    WorkerAsks,
    Sidekick,
    Approval,
    Flow,
    Ask,
    Command,
    Notice,
}

impl Mark {
    pub fn name(self) -> &'static str {
        match self {
            Self::Message => "Message",
            Self::Rooms => "Rooms",
            Self::Worker => "Work delivered",
            Self::WorkerAsks => "Worker asks",
            Self::Sidekick => "Sidekick",
            Self::Approval => "Approval",
            Self::Flow => "Flow",
            Self::Ask => "Your ask",
            Self::Command => "Command",
            Self::Notice => "Notice",
        }
    }

    /// In a chat card, a sentence goes over the words rather than beside
    /// the mark, where only a short name fits.
    pub fn titled(self) -> bool {
        matches!(self, Self::Worker | Self::WorkerAsks | Self::Sidekick)
    }
}

/// A delivery can be later than the events it carries. The clock describes
/// the whole group, even when only one card is visible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delivery {
    Woken(String),
    Arrived(String),
    WithResult(String),
}

impl Delivery {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Woken(_) => "Woken",
            Self::Arrived(_) => "Arrived",
            Self::WithResult(_) => "Arrived with a result",
        }
    }

    fn time(&self) -> &str {
        match self {
            Self::Woken(t) | Self::Arrived(t) | Self::WithResult(t) => t,
        }
    }
}

/// A group already names its delivery. A single card has no heading, so
/// its time hint also says how it arrived. Compare clocks as displayed.
pub fn time_hint(
    mark: Mark,
    item: &str,
    delivery: Option<&Delivery>,
    single: bool,
) -> Option<String> {
    let verb = match mark {
        Mark::WorkerAsks => "Asked",
        Mark::Rooms => "Posted",
        Mark::Worker | Mark::Sidekick => "Delivered",
        Mark::Ask => "Answered",
        Mark::Approval => "Requested",
        Mark::Message | Mark::Command | Mark::Notice | Mark::Flow => "Sent",
    };
    let Some(how) = delivery.filter(|how| !how.time().is_empty()) else {
        return (!item.is_empty()).then(|| format!("{verb} {item}"));
    };
    let at = how.time();
    let label = if !single && matches!(how, Delivery::WithResult(_)) {
        "Arrived"
    } else {
        how.label()
    };
    Some(if item.is_empty() || (single && at == item) {
        format!("{label} {at}")
    } else if at == item {
        format!("{verb} {item}")
    } else {
        format!("{verb} {item} · {label} {at}")
    })
}

/// The line under a message of the person's that installed modules changed
/// before the model got it, by the names of those modules. None for a message
/// that nobody changed.
pub fn changed_by<T: AsRef<str>>(names: &[T]) -> Option<String> {
    let names = crate::phrases::and_list(names);
    (!names.is_empty()).then(|| format!("Changed by {names}"))
}

/// Whose words a link stands in, as far as the place that draws them knows.
/// A path in them is on the computer they come from, which can be another
/// than this one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkOrigin {
    /// The chat the words are in, by the name it is read by. A quick
    /// session's is [`crate::quick_chat::QuickChatKey::listed`].
    pub chat: Option<Key>,
    /// The Fonso whose words they are. It is known also while the Fonso's
    /// chat isn't, as while the way to its computer is down.
    pub agent: Option<String>,
    /// The paired computer that the words were read from, by its
    /// fingerprint, where they came from that computer's own list.
    pub computer: Option<String>,
    /// The computer they were written on, where they say so themselves. It
    /// goes before all of the above: a Fonso may have moved since.
    pub written_on: Option<Machine>,
}

/// A computer as Agent Coordination names it beside something that was
/// written there: by its machine id, which is not the id it is paired by.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Machine {
    pub id: String,
    pub name: Option<String>,
}

/// The complete reading. History keeps it whole, so going back to it needs
/// neither the chat row it came from nor any request to a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub mark: Mark,
    pub title: String,
    pub time: String,
    pub woke: Option<String>,
    pub reason: Option<Cow<'static, str>>,
    pub body: Body,
    /// Whose words the body is, for the links in it.
    pub origin: LinkOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Text(Words),
    Command(Command),
}

/// A short reading keeps the compact surface; a long one can use the same
/// measure as the nearby conversation and room readers, without growing past it.
pub const MIN_WIDTH: f32 = 480.;
pub const MAX_WIDTH: f32 = 720.;

impl Body {
    /// Pick a natural width once, using a typical character in the reading
    /// face plus room for the card, scrollbar and their insets.
    pub fn preferred_width(&self) -> f32 {
        let longest = |text: &str| {
            text.lines()
                .map(|line| line.chars().count())
                .max()
                .unwrap_or_default()
        };
        let count = match self {
            Self::Text(words) => longest(&words.text),
            Self::Command(command) => longest(&command.command).max(longest(&command.output)),
        };
        (60. + count as f32 * 7.5).clamp(MIN_WIDTH, MAX_WIDTH)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub text: Arc<str>,
    /// Wake excerpts are plain text, not a Markdown source.
    pub excerpt: bool,
    pub others: u64,
    /// The first words of this item in the delivered Markdown, if known.
    pub seek: Option<String>,
}

impl Words {
    pub fn whole(text: impl Into<Arc<str>>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// The stored delivery is the only whole copy, even when it brought
    /// several items. The excerpt can locate one item within that copy.
    pub fn for_wake(item: &WakeItem, wake: &WakeRecord, delivered: Option<&Arc<str>>) -> Self {
        if let Some(text) = delivered.filter(|text| !text.trim().is_empty()) {
            let others = (wake.items.len().saturating_sub(1) as u64)
                .saturating_add(wake.omitted_items.unwrap_or_default());
            let seek = item
                .excerpt
                .trim_end()
                .trim_end_matches('…')
                .split_whitespace()
                .take(6)
                .collect::<Vec<_>>()
                .join(" ");
            return Self {
                others,
                seek: (others > 0 && !seek.is_empty()).then_some(seek),
                ..Self::whole(text.clone())
            };
        }
        Self {
            text: Arc::from(item.excerpt.as_str()),
            excerpt: true,
            ..Self::default()
        }
    }

    pub fn cut_note(&self) -> Option<&'static str> {
        self.excerpt
            .then_some("This is the start of the notice; the chat holds no more of it.")
    }

    pub fn others_note(&self) -> Option<String> {
        match self.others {
            0 => None,
            1 => Some("This arrived together with 1 other thing; both are shown.".into()),
            n => Some(format!(
                "This arrived together with {n} other things; all of it is shown."
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub command: String,
    pub description: Option<String>,
    pub standing: String,
    pub output: String,
    pub cut: bool,
}

impl Command {
    /// Uses the shell module's notice, not the tool result that only said the
    /// command went to the background.
    pub fn from_record(record: &NoticeRecord) -> Option<Self> {
        super::opens::command_task(record)?;
        let text = |key| record.data.get(key).and_then(serde_json::Value::as_str);
        let number = |key| record.data.get(key).and_then(serde_json::Value::as_i64);
        let status = text("status");
        let running = status == Some("running") || text("kind") == Some("still_running");
        let ms = if running {
            number("elapsed_ms")
        } else {
            number("duration_ms")
        };
        let time = ms.filter(|ms| *ms >= 0).map(lasted);
        let standing = if running {
            let line = time.map_or_else(
                || "Still running".into(),
                |t| format!("Still running, {t} so far"),
            );
            if text("watch_reason") == Some("pattern_match") {
                format!("Watch matched · {line}")
            } else {
                line
            }
        } else if matches!(status, Some("killed" | "timed_out")) {
            let kind = if status == Some("killed") {
                "Killed"
            } else {
                "Timed out"
            };
            time.map_or_else(|| kind.into(), |t| format!("{kind} after {t}"))
        } else {
            let ended = number("exit_code").map_or_else(
                || match status {
                    Some("failed") => "Failed".into(),
                    _ => "Ended".into(),
                },
                |code| format!("Exit {code}"),
            );
            time.map_or_else(|| ended.clone(), |t| format!("{ended} · took {t}"))
        };
        Some(Self {
            command: text("command")?.into(),
            description: text("description")
                .filter(|text| !text.is_empty())
                .map(str::to_owned),
            standing,
            output: text("output_preview").unwrap_or_default().into(),
            cut: record
                .data
                .get("output_cut")
                .and_then(serde_json::Value::as_bool)
                == Some(true),
        })
    }

    pub fn cut_note(&self) -> Option<&'static str> {
        self.cut
            .then_some("The record holds only the end of the output.")
    }

    pub fn copy_text(&self) -> String {
        if self.output.is_empty() {
            format!("{}\n\n{}", self.command, self.standing)
        } else {
            format!("{}\n\n{}\n\n{}", self.command, self.standing, self.output)
        }
    }
}

pub fn woke_line(name: &str, clock: &str) -> String {
    format!("Woke {name} at {clock}")
}

/// The person's words, apart from the lines they start with that quote the
/// Fonso, each marked with ">".
pub fn quoting(written: &str) -> (Option<String>, String) {
    let mut quoted = Vec::new();
    let mut rest = written.trim();
    while let Some(marked) = rest.strip_prefix('>') {
        let (line, below) = marked.split_once('\n').unwrap_or((marked, ""));
        quoted.extend(line.trim_start_matches('>').split_whitespace());
        rest = below.trim_start_matches('\n');
    }
    let quote = quoted.join(" ");
    let quote = (!quote.is_empty()).then_some(quote);
    (quote, rest.trim().to_owned())
}

#[cfg(test)]
#[path = "../tests/unit/words/tests.rs"]
mod tests;
