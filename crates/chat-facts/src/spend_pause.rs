//! The words for work a spending limit stopped, agreed with the phone: a
//! run paused in its chat, a delegated worker paused the same way, and
//! Voice and Media refusing a voice message or ending dictation, which
//! can't pause.

use crate::clock::Zone;
use crate::money;
use serde::Deserialize;

/// A final account refusal, not a pause. A new request needs its own
/// spending check; neither a quota reset nor another sign-in clears this one.
pub const PLACEMENT_CHANGED: &str = "spending_placement_changed";
pub const DIFFERENT_COST: &str =
    "The spending check was for a different key or cost. Send it again to check the current cost.";
pub const DIFFERENT_COST_END: &str = "No answer: the spending check was for a different key or cost. Send a new message to check the current cost.";

/// A limit on spending that stopped or paused work.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SpendLimit {
    /// Scope and period are open strings so new values stay distinct.
    pub scope: String,
    /// Unscoped limits do not name a project or agent.
    #[serde(default)]
    pub id: Option<String>,
    pub period: String,
    pub limit_nanos: u64,
    pub spent_nanos: u64,
    /// Part of `spent_nanos`, not an extra charge. Older replies give only the total.
    #[serde(default)]
    pub held_nanos: Option<u64>,
    pub resets_at_ms: i64,
    /// Why the work may not go on, when it isn't that the limit is reached or
    /// can't hold the next step ([`Stop`]).
    #[serde(default)]
    pub reason: Option<String>,
}

/// Why the Spending Tracker stopped work at a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// The limit is reached, or the next step doesn't fit into what is left.
    Limit,
    /// What the person's other computers spent can't be read, and the person
    /// chose that paid work stops then. The limit may not be reached at all.
    TotalsUnseen,
    /// A reason this app doesn't know, so it claims nothing about the limit.
    Unknown,
}

fn stop(reason: Option<&str>) -> Stop {
    match reason {
        None | Some("limit_reached") => Stop::Limit,
        Some("totals_unsynced") => Stop::TotalsUnseen,
        Some(_) => Stop::Unknown,
    }
}

const TOTALS_UNSEEN: &str = "Paused: CortexKit can\u{2019}t see what your other computers have \
                             spent. You chose to stop paid work until they\u{2019}re connected \
                             again. It goes on by itself then";
const HELD: &str = "Paused: a spending limit holds this work for now. It goes on by itself";

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// What a delegated worker's row says while a spending limit holds it.
pub const WORKER_STATE: &str = "Paused: spending limit";

/// A voice message Voice and Media wouldn't turn into text.
pub const VOICE_MESSAGE: &str = "Not turned into text: a spending limit was reached.";

/// The same, while an approval card for the limit is open.
pub const VOICE_MESSAGE_CARD: &str =
    "Not turned into text: a spending limit was reached. Approve the card, then try again.";

/// The same, held back while no limit may be reached at all: `reason` is the
/// Spending Tracker's, as Voice and Media passes it on. None when a limit is
/// the reason.
pub fn voice_message_held(reason: Option<&str>) -> Option<&'static str> {
    match stop(reason) {
        Stop::Limit => None,
        Stop::TotalsUnseen => Some(
            "Not turned into text: what your other computers have spent can\u{2019}t be checked \
             right now.",
        ),
        Stop::Unknown => Some("Not turned into text: a spending limit holds it back for now."),
    }
}

/// A voice message that Voice and Media took and then ended at a limit, before
/// it was sent to a provider: `reason` and `scope` are those of its ending. An
/// ending without a reason comes from a Voice and Media that leaves it out, so
/// it doesn't say that the limit was reached.
pub fn voice_message_ended(reason: Option<&str>, scope: Option<&str>) -> &'static str {
    match voice_message_held(Some(reason.unwrap_or_default())) {
        Some(held) => held,
        None if scope == Some("sign_in") => {
            "Not turned into text: the key that would pay for it has reached its spending limit."
        }
        None => VOICE_MESSAGE,
    }
}

/// Dictation Voice and Media ended at a limit; what was heard stays.
pub const DICTATION: &str = "Dictation stopped: a spending limit was reached.";

/// What dictation that Voice and Media ended says, from its ending's failure
/// code and the Spending Tracker's reason in it: none for any failure but a
/// spending limit. An ending without a reason comes from a Voice and Media
/// that leaves it out, so it doesn't say that the limit was reached.
pub fn dictation_ended(code: &str, reason: Option<&str>) -> Option<&'static str> {
    (code == "spend_limit_reached").then(|| match reason.map(|reason| stop(Some(reason))) {
        Some(Stop::Limit) => DICTATION,
        Some(Stop::TotalsUnseen) => {
            "Dictation stopped: what your other computers have spent can\u{2019}t be checked right now."
        }
        Some(Stop::Unknown) | None => "Dictation stopped: a spending limit holds it back for now.",
    })
}

/// What any limit this app can't name says.
const UNNAMED: &str = "Paused: a spending limit was reached.";

fn period(limit: &SpendLimit) -> Option<(&'static str, &'static str)> {
    match limit.period.as_str() {
        "day" => Some(("daily", "today")),
        "month" => Some(("monthly", "this month")),
        _ => None,
    }
}

/// Whether the limit still has money left, before rounding. The most that the
/// next step can cost is held back before it starts, so work also pauses when
/// that doesn't fit into what is left.
fn has_room(limit: &SpendLimit) -> bool {
    limit.spent_nanos < limit.limit_nanos
}

/// Who reached which limit, or whose next step doesn't fit into what is left.
fn reached(limit: &SpendLimit) -> String {
    let Some((adjective, _)) = period(limit) else {
        return UNNAMED.into();
    };
    let limits = format!(
        "{} {adjective} spending limit",
        money::of_nanos(limit.limit_nanos)
    );
    if has_room(limit) {
        let (step, whose) = match limit.scope.as_str() {
            "alfonso" => ("the Fonso\u{2019}s next step", format!("its {limits}")),
            "project" => ("the next step", format!("the project\u{2019}s {limits}")),
            "sign_in" => (
                "the next step",
                format!("the {limits} of the Fonso\u{2019}s sign-in"),
            ),
            "overall" => ("the next step", format!("your {limits}")),
            _ => return UNNAMED.into(),
        };
        return format!("Paused: {step} could cost more than {whose} has left.");
    }
    match limit.scope.as_str() {
        "alfonso" => format!("Paused: the Fonso reached its {limits}."),
        "project" => format!("Paused: the project reached its {limits}."),
        "sign_in" => format!("Paused: the Fonso\u{2019}s sign-in reached its {limits}."),
        "overall" => format!("Paused: your {limits} is reached."),
        _ => UNNAMED.into(),
    }
}

/// Even after a run ends, some of the total can still be set aside for it.
/// What remains can include estimates, so neither amount is a bill.
fn spent(limit: &SpendLimit) -> Option<String> {
    let (_, when) = period(limit)?;
    matches!(
        limit.scope.as_str(),
        "alfonso" | "project" | "sign_in" | "overall"
    )
    .then_some(())?;
    let amount = money::of_nanos(limit.spent_nanos);
    match limit.held_nanos.filter(|held| *held <= limit.spent_nanos) {
        Some(0) => Some(format!("{amount} counted {when}.")),
        Some(held) => {
            let reserved = if money::cents(held) == 0 {
                "less than $0.01".to_owned()
            } else {
                money::of_nanos(held)
            };
            Some(format!(
                "{amount} counted {when}, including {reserved} set aside."
            ))
        }
        None => Some(format!("{amount} is spent or held back {when}.")),
    }
}

/// When the limit resets, as the usage-limit line says it: "in 2 h 14 min,
/// at 00:00", "in 3 days, on Fri at 00:00".
fn resets_in(resets_at: i64, now: i64, zone: Zone) -> Option<Result<String, String>> {
    let at = zone.at(resets_at)?;
    let left = resets_at.saturating_sub(now);
    let clock = || crate::clock::clock(resets_at, zone);
    let day = || at.format("%a");
    Some(match left {
        ..=0 if zone.at(now)?.date_naive() == at.date_naive() => Err(format!("at {}", clock())),
        ..=0 => Err(format!("on {} at {}", day(), clock())),
        1..MINUTE => Ok("in under a minute".into()),
        MINUTE..HOUR => Ok(format!("in {} min", left / MINUTE)),
        HOUR..DAY => {
            let hours = left / HOUR;
            let minutes = left % HOUR / MINUTE;
            if minutes == 0 {
                Ok(format!("in {hours} h, at {}", clock()))
            } else {
                Ok(format!("in {hours} h {minutes} min, at {}", clock()))
            }
        }
        _ => {
            let days = left / DAY;
            let unit = if days == 1 { "day" } else { "days" };
            Ok(format!("in {days} {unit}, on {} at {}", day(), clock()))
        }
    })
}

/// The reset ends the period. A release of held money can let work continue
/// sooner, and even a fresh period might not have room for the next step.
fn goes_on(limit: &SpendLimit, card: bool, now: i64, zone: Zone) -> Option<String> {
    let span = match resets_in(limit.resets_at_ms, now, zone)? {
        Ok(span) => span,
        Err(at) => return Some(format!("The limit reset {at}.")),
    };
    let when = if card {
        "It resumes when you approve the card or there’s room under the limit."
    } else {
        "It resumes when there’s room under the limit."
    };
    Some(format!("{when} The limit resets {span}."))
}

/// The sentences for work paused at `limit`: who reached which limit or whose
/// next step doesn't fit, what counts against the limit, and when it resets. `card` says an approval
/// card for it is open.
pub fn paused(limit: &SpendLimit, card: bool, now: i64, zone: Zone) -> String {
    let goes_on_by_itself = match stop(limit.reason.as_deref()) {
        Stop::Limit => None,
        Stop::TotalsUnseen => Some(TOTALS_UNSEEN),
        Stop::Unknown => Some(HELD),
    };
    if let Some(words) = goes_on_by_itself {
        let or_card = if card {
            ", or when you approve the card"
        } else {
            ""
        };
        return format!("{words}{or_card}.");
    }
    let mut words = reached(limit);
    for sentence in [spent(limit), goes_on(limit, card, now, zone)]
        .into_iter()
        .flatten()
    {
        words.push(' ');
        words.push_str(&sentence);
    }
    words
}

/// When the words of [`paused`] next change: at the next whole minute of
/// the countdown, or at the reset itself in its last minute.
pub fn next_change(limit: &SpendLimit, now: i64, zone: Zone) -> Option<i64> {
    // The words for any other reason name no time.
    if stop(limit.reason.as_deref()) != Stop::Limit {
        return None;
    }
    zone.at(limit.resets_at_ms)?;
    let left = limit.resets_at_ms.saturating_sub(now);
    match left {
        ..=0 => None,
        1..MINUTE => Some(limit.resets_at_ms),
        // Whole minutes round down, so the shown span drops just after the
        // remaining time crosses a whole minute.
        _ => Some(now.saturating_add(left % MINUTE + 1)),
    }
}
