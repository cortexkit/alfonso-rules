//! A Fonso whose turn is paused, as the lists of Fonsos show it.
//!
//! The service that lists the Fonsos sends the member `paused` with each one
//! whose turn stands still until something outside changes. Its row has a short
//! line, and its tip has the sentence that the chat itself shows for the same
//! reason.

use chat_words::{Language, facts, text};
use chrono::{NaiveTime, TimeDelta, TimeZone as _};
use serde_json::Value;

use super::Zone;
use super::ending::{at_time, pause_words};

/// The words name a day without its year, so a time that is a year ahead would
/// read as a near one. No limit lasts that long, so such a time is a mistake.
const LONGEST: TimeDelta = TimeDelta::days(364);

/// A turn that stands still until something outside changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FonsoPaused {
    why: Why,
    /// When the pause is looked at again. The turn may stay paused then.
    next_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    AccountLimit,
    SpendLimit,
    /// The service can send reasons that are newer than this version.
    Other,
}

impl FonsoPaused {
    /// Reads the member `paused` of one Fonso. None when the turn isn't paused:
    /// the member is `null`, or it has no `reason` that is a text. A `next_ms`
    /// that can't be a time is left out, and the Fonso is paused all the same.
    pub fn read(member: &Value) -> Option<Self> {
        let why = match member.get("reason")?.as_str()?.trim() {
            "" => return None,
            "account_limit" => Why::AccountLimit,
            "spend_limit" => Why::SpendLimit,
            _ => Why::Other,
        };
        let next_ms = member.get("next_ms").and_then(Value::as_i64);
        Some(Self { why, next_ms })
    }

    /// What holds after a patch of the watch, where `held` held before it and
    /// `member` is the patch's `paused`. A patch without the member changes
    /// nothing, and `null` ends the pause.
    pub fn after_patch(held: Option<Self>, member: Option<&Value>) -> Option<Self> {
        member.map_or(held, Self::read)
    }

    /// The short line for the Fonso's row: "Paused, next try 23:15", with the
    /// day when that isn't today. Only "Paused" without a time, once the time
    /// has passed, and for a reason that this version doesn't know.
    pub fn line(self, now: i64, zone: Zone, language: Language) -> String {
        let next = self.next(now, zone);
        text(&facts::fonso_paused(
            language,
            next.map(|at| at_time(at, now, zone, language)),
        ))
    }

    /// The sentence for the row's tip, its spoken label and the Fonso's page:
    /// what the chat says of this reason under its last message. For a reason
    /// that this version doesn't know, it's the short line without a time.
    pub fn sentence(self, now: i64, zone: Zone, language: Language) -> String {
        match self.why {
            Why::AccountLimit => {
                pause_words("account_limit", self.next(now, zone), now, zone, language)
            }
            Why::SpendLimit => Some(text(&facts::run_spending_paused(language))),
            Why::Other => None,
        }
        .unwrap_or_else(|| text(&facts::fonso_paused(language, None)))
    }

    /// When the words next change by themselves, in Unix milliseconds: at the
    /// beginning of the day of the next try, because its date goes then, and at
    /// the next try itself. None when they stay as they are.
    pub fn next_wake(self, now: i64, zone: Zone) -> Option<i64> {
        let next = self.next(now, zone)?;
        Some(
            day_begins(next, zone)
                .filter(|day| *day > now)
                .unwrap_or(next),
        )
    }

    /// The next try, while the words name it.
    fn next(self, now: i64, zone: Zone) -> Option<i64> {
        let next = self
            .next_ms
            .filter(|_| self.why != Why::Other)
            .filter(|at| *at > now && at.saturating_sub(now) <= LONGEST.num_milliseconds())?;
        zone.at(next).map(|_| next)
    }
}

/// The first moment of the day on which `ms` falls. Where the clocks are put
/// forward at midnight, the day begins later than at 00:00.
fn day_begins(ms: i64, zone: Zone) -> Option<i64> {
    let midnight = zone.at(ms)?.date_naive().and_time(NaiveTime::MIN);
    (0..=4)
        .filter_map(|half_hours| midnight.checked_add_signed(TimeDelta::minutes(30 * half_hours)))
        .find_map(|time| zone.from_local_datetime(&time).earliest())
        .map(|begins| begins.timestamp_millis())
}
