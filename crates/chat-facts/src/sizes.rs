//! How much data something holds, in words. Every place that says a size
//! says it this way, except a form that states a limit in units of 1,024.

use chat_words::{Language, SizeUnit, decimal, digits, text, times};

const UNITS: [(f64, SizeUnit); 4] = [
    (1e12, SizeUnit::Tera),
    (1e9, SizeUnit::Giga),
    (1e6, SizeUnit::Mega),
    (1e3, SizeUnit::Kilo),
];

/// One decimal, without a trailing ".0": "6.1", "100".
pub fn tenths(value: f64) -> String {
    let rounded = (value * 10.).round() / 10.;
    if rounded.fract() == 0. {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

/// A size in words: "980 B", "14 KB", "4.1 MB", "214 MB", "31.2 GB",
/// "100 GB". Sizes count in thousands, as storage is sold.
pub fn size(bytes: u64, language: Language) -> String {
    let value = bytes as f64;
    for (at, (unit, kind)) in UNITS.iter().copied().enumerate() {
        if value < unit {
            continue;
        }
        let amount = value / unit;
        let whole = kind == SizeUnit::Kilo
            || kind == SizeUnit::Mega && amount >= 10.
            || kind == SizeUnit::Giga && amount >= 100.;
        let rounded = if whole {
            amount.round_ties_even()
        } else {
            (amount * 10.).round() / 10.
        };
        // Rounding can reach the next unit, as 999.7 MB does.
        if rounded == 1000.
            && let Some((_, next)) = at.checked_sub(1).and_then(|next| UNITS.get(next))
        {
            return text(&times::size(language, digits(1), *next));
        }
        let amount = if whole {
            format!("{amount:.0}")
        } else {
            tenths(amount)
        };
        return text(&times::size(language, decimal(language, amount), kind));
    }
    text(&times::size(language, digits(bytes), SizeUnit::Bytes))
}

/// The unit `bytes` is worded in, by [`size`].
pub fn unit_of(bytes: u64, language: Language) -> (f64, String) {
    let (unit, kind) = UNITS
        .iter()
        .copied()
        .find(|(unit, _)| bytes as f64 >= *unit)
        .unwrap_or((1., SizeUnit::Bytes));
    (unit, text(&times::size_suffix(language, kind)))
}

#[cfg(test)]
#[path = "../tests/unit/sizes/tests.rs"]
mod tests;
