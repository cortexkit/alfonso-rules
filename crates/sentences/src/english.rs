//! Fixed English forms for comparing rendered words with the English filed on an approval card.

use std::fmt::Write as _;

use chrono::{DateTime, Datelike, FixedOffset, Offset as _, Utc};

use crate::{Millis, Piece, Sentence, TimeForm};

/// The clock and fixed offset used to write an English time. No system time or zone is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnglishZone {
    /// The fixed offset east of UTC.
    pub offset: FixedOffset,
    /// The reference instant, for the current year and time left.
    pub now: Millis,
}

impl EnglishZone {
    /// UTC at the beginning of 1970, for a text of which nobody knows the clock. One without a time in it reads the same everywhere.
    pub fn without_clock() -> Self {
        Self {
            offset: Utc.fix(),
            now: 0,
        }
    }
}

/// Writes the pieces of a sentence in fixed English forms, with nothing added between them.
///
/// This formats the values; it doesn't translate the words. An app still draws the pieces in the person's own forms.
pub fn english(sentence: &Sentence, zone: EnglishZone) -> String {
    let mut out = String::new();
    for piece in &sentence.pieces {
        // Writing to a String cannot fail.
        let _ = match piece {
            Piece::Words(text) | Piece::Name { text, .. } | Piece::Quote { text, .. } => {
                out.write_str(text)
            }
            Piece::Count(count) => out.write_str(&grouped(*count)),
            Piece::Size(bytes) => out.write_str(&size(*bytes)),
            Piece::Money { nanos, currency } => out.write_str(&money(*nanos, currency)),
            Piece::Time { at, form } => out.write_str(&moment(*at, *form, zone)),
            Piece::Duration(millis) => out.write_str(&span(*millis)),
            Piece::Countdown { until } => write!(out, "<left until {until}>"),
        };
    }
    out
}

fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.bytes().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(char::from(digit));
    }
    out
}

fn money(nanos: u64, currency: &str) -> String {
    let whole = nanos / 1_000_000_000;
    let mut fraction = format!("{:09}", nanos % 1_000_000_000);
    while fraction.len() > 2 && fraction.ends_with('0') {
        fraction.pop();
    }
    match currency {
        "USD" => format!("${whole}.{fraction}"),
        "EUR" => format!("€{whole}.{fraction}"),
        "GBP" => format!("£{whole}.{fraction}"),
        _ => format!("{currency} {whole}.{fraction}"),
    }
}

fn size(bytes: u64) -> String {
    // Match the decimal units and precision of the sizes shown by Alfonso on the computer.
    const UNITS: [(f64, &str); 4] = [(1e12, "TB"), (1e9, "GB"), (1e6, "MB"), (1e3, "KB")];
    let value = bytes as f64;
    for (at, (unit, name)) in UNITS.iter().enumerate() {
        if value < *unit {
            continue;
        }
        let amount = value / unit;
        let words = match *name {
            "KB" => format!("{amount:.0}"),
            "MB" if amount >= 10. => format!("{amount:.0}"),
            "GB" if amount >= 100. => format!("{amount:.0}"),
            _ => {
                let tenths = (amount * 10.).round() / 10.;
                if tenths.fract() == 0. {
                    format!("{tenths:.0}")
                } else {
                    format!("{tenths:.1}")
                }
            }
        };
        if words == "1000"
            && let Some((_, next)) = at.checked_sub(1).and_then(|next| UNITS.get(next))
        {
            return format!("1 {next}");
        }
        return format!("{words} {name}");
    }
    format!("{bytes} B")
}

fn moment(at: Millis, form: TimeForm, zone: EnglishZone) -> String {
    if form == TimeForm::Left {
        return span(at.saturating_sub(zone.now).max(0));
    }
    // Applying the offset before conversion also checks that the local date is representable.
    let local = |at: Millis| {
        DateTime::from_timestamp_millis(
            at.checked_add(i64::from(zone.offset.local_minus_utc()) * 1_000)?,
        )
    };
    let Some(at_local) = local(at) else {
        return format!("{at} ms since 1970-01-01 UTC");
    };
    let year_here = local(zone.now).map(|now| now.year());
    let date = if year_here == Some(at_local.year()) {
        at_local.format("%-d %b")
    } else {
        at_local.format("%-d %b %Y")
    };
    match form {
        TimeForm::Moment => format!("{date}, {}", at_local.format("%H:%M")),
        _ => date.to_string(),
    }
}

fn span(millis: Millis) -> String {
    let mut left = millis.unsigned_abs();
    let sign = if millis.is_negative() { "-" } else { "" };
    if left == 0 {
        return "0 seconds".to_owned();
    }
    let mut parts = Vec::new();
    for (unit, name) in [
        (86_400_000, "day"),
        (3_600_000, "hour"),
        (60_000, "minute"),
        (1_000, "second"),
        (1, "millisecond"),
    ] {
        let count = left / unit;
        if count != 0 {
            let plural = if count == 1 { "" } else { "s" };
            parts.push(format!("{} {name}{plural}", grouped(count)));
            if parts.len() == 2 {
                break;
            }
            left %= unit;
        }
    }
    format!("{sign}{}", parts.join(" "))
}
