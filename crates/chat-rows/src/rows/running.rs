//! How long a call has run so far, in the words that stand where the time it
//! took stands once it has ended ([`lasted`](super::fold::lasted)), but in
//! whole seconds.
//!
//! An app writes them again only when they change ([`changes_in`]), and draws
//! nothing but them again.

use std::time::Duration;

use chat_words::{Language, digits, text, times};

/// A call that is over sooner than this shows no number, so that short ones
/// don't flash one.
const FROM_MS: i64 = 3_000;
const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;

/// How long a call that began at `began` has run at `now`, both in Unix
/// milliseconds: "12 s", "3 m 20 s", "1 h 05 m". None in its first three
/// seconds, and when nobody knows when it began (0).
///
/// Unlike the time of an ended call it isn't rounded, so it never says more
/// than has passed.
pub fn so_far(began: i64, now: i64, language: Language) -> Option<String> {
    let ms = now.checked_sub(began).filter(|_| began > 0)?;
    if ms < FROM_MS {
        return None;
    }
    let of = |unit: i64, whole: i64| ms % whole / unit;
    let count = |unit| u64::try_from(ms / unit).unwrap_or_default();
    Some(text(&if ms < MINUTE {
        times::span_seconds(language, digits(ms / SECOND))
    } else if ms < HOUR {
        times::span_minutes_seconds(
            language,
            count(MINUTE),
            digits(format_args!("{:02}", of(SECOND, MINUTE))),
        )
    } else {
        times::span_hours_minutes(
            language,
            count(HOUR),
            digits(format_args!("{:02}", of(MINUTE, HOUR))),
        )
    }))
}

/// How long until [`so_far`] says something else. None when it never does. For
/// a call that begins later than now, because its computer's clock is ahead,
/// that is when the first number comes.
pub fn changes_in(began: i64, now: i64) -> Option<Duration> {
    let ms = now.checked_sub(began).filter(|_| began > 0)?;
    let left = if ms < FROM_MS {
        FROM_MS - ms
    } else if ms < HOUR {
        SECOND - ms % SECOND
    } else {
        MINUTE - ms % MINUTE
    };
    u64::try_from(left).ok().map(Duration::from_millis)
}

#[cfg(test)]
#[path = "../../tests/unit/rows/running/tests.rs"]
mod tests;
