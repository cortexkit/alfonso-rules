//! What stands under a chat's last message once its run is over, and at the end of
//! a call's row once the call is.

use super::items::{Line, LineTone, Note, SaidBy, Tone, Trailing};
use crate::clock::Zone;
use crate::transcript::{self, LastRun, Naming, Part};
use alfonso_chat_facts::Language;
use chat_words::{rows, text};

/// The last run's ending belongs under its messages, even if it left no reply.
/// `computer` is what to call the computer that serves the chat.
pub fn run_ending(
    run: &LastRun,
    now: i64,
    zone: Zone,
    computer: &str,
    language: Language,
) -> Option<Line> {
    run_ending_named(run, now, zone, computer, Naming::default(), language)
}

/// The same with what the app knows for the end of a run whose model can't answer
/// any more.
pub fn run_ending_named(
    run: &LastRun,
    now: i64,
    zone: Zone,
    computer: &str,
    naming: Naming<'_>,
    language: Language,
) -> Option<Line> {
    run_ending_saved(run, now, zone, computer, naming, &|_| None, language)
}

/// The same with `saved`, which gives what the person calls a saved key or
/// account, by its id, for a run paused at the spending limit of one.
pub fn run_ending_saved(
    run: &LastRun,
    now: i64,
    zone: Zone,
    computer: &str,
    naming: Naming<'_>,
    saved: &dyn Fn(&str) -> Option<String>,
    language: Language,
) -> Option<Line> {
    run.ending_saved(now, zone, computer, naming, saved, language)
        .map(|ending| ending_line(run, ending, false, language))
}

pub fn ending_line(
    run: &LastRun,
    ending: crate::transcript::Ending,
    countdown: bool,
    language: Language,
) -> Line {
    Line {
        id: format!("run-ending:{}", run.run_id),
        tone: match ending.tone {
            transcript::Tone::Failed => LineTone::Failed,
            transcript::Tone::Stopped => LineTone::Stopped,
            transcript::Tone::Waiting => LineTone::Waiting,
        },
        icon: None,
        text: ending.words,
        cancelled: ending.cancelled,
        countdown,
        more: None,
        actions: Vec::new(),
        said: ending.said.map(|said| SaidBy {
            from: said.who(language),
            text: said.text,
            open: false,
        }),
        models: None,
    }
}

/// Whether the stored tool call `part` failed, by its own error state. A
/// call's row and the call dialog's head both go by this. A call that never
/// answered, such as one the person stopped, is no failure: the error beside
/// it is what its runner told the model.
pub fn stored_failed(part: &Part) -> bool {
    matches!(part, Part::Tool { is_error, status, unanswered: None, .. }
        if *is_error == Some(true) || status.as_deref() == Some("error"))
}

/// Why a call has no answer, in words, from the reason its runner gives. A
/// stop is one word however it came: a runner can say `interrupted` while the
/// call is live and `cancelled` once it is stored.
pub fn unanswered_words(why: &str, language: Language) -> String {
    text(&match why {
        "cancelled" | "interrupted" => rows::call_stopped(language),
        "denied" | "refused" => rows::call_refused(language),
        "not_executed" => rows::call_not_run(language),
        "" => rows::call_no_answer(language),
        other => {
            let mut words = other.replace('_', " ");
            if let Some(first) = words.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            return words;
        }
    })
}

/// What the end of a call's row says of a call that ended without an
/// answer (why, as its runner says it) or that failed. `None` for any other
/// call, where the tool's own words stand. The call dialog's head says the
/// same of a call it steps to.
pub fn ended_note(unanswered: Option<&str>, failed: bool, language: Language) -> Option<Trailing> {
    if let Some(why) = unanswered {
        Some(Trailing::Text(Note::new(
            unanswered_words(why, language),
            Tone::Muted,
        )))
    } else if failed {
        Some(Trailing::Text(Note::new(
            text(&rows::call_failed(language)),
            Tone::Danger,
        )))
    } else {
        None
    }
}
