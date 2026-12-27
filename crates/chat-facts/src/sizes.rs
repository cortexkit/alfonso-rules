//! How much data something holds, in words. Every place that says a size
//! says it this way, except a form that states a limit in units of 1,024.

const UNITS: [(f64, &str); 4] = [(1e12, "TB"), (1e9, "GB"), (1e6, "MB"), (1e3, "KB")];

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
pub fn size(bytes: u64) -> String {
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
            _ => tenths(amount),
        };
        // Rounding can reach the next unit, as 999.7 MB does.
        if words == "1000"
            && let Some((_, next)) = at.checked_sub(1).and_then(|next| UNITS.get(next))
        {
            return format!("1 {next}");
        }
        return format!("{words} {name}");
    }
    format!("{bytes} B")
}

/// The unit `bytes` is worded in, by [`size`].
pub fn unit_of(bytes: u64) -> (f64, &'static str) {
    UNITS
        .iter()
        .copied()
        .find(|(unit, _)| bytes as f64 >= *unit)
        .unwrap_or((1., "B"))
}

#[cfg(test)]
#[path = "../tests/unit/sizes/tests.rs"]
mod tests;
