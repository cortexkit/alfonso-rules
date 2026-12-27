//! Punctuation in typed numbers. Ordinary number fields accept a decimal
//! comma; money fields keep their own stricter rule.

use std::borrow::Cow;

/// A typed number with a decimal point and without digit groups. The caller
/// still checks the value, its range, and any suffix (such as a unit).
/// Commas drawn by the app should never be part of the typed text.
pub fn normalize(text: &str) -> Option<Cow<'_, str>> {
    let text = text.trim();
    if !text.contains(',') {
        return Some(Cow::Borrowed(text));
    }
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let sign = &text[..text.len() - unsigned.len()];
    let end = unsigned
        .find(|c: char| !c.is_ascii_digit() && !matches!(c, ',' | '.'))
        .unwrap_or(unsigned.len());
    let (number, suffix) = unsigned.split_at(end);
    if suffix.contains(',') {
        return None;
    }
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    if fraction.bytes().all(|b| b.is_ascii_digit())
        && let Some(grouped) = joined(whole, ',')
    {
        return Some(Cow::Owned(format!(
            "{sign}{grouped}{}{suffix}",
            &number[whole.len()..]
        )));
    }
    let (whole, fraction) = number.split_once(',')?;
    if !digits(fraction) {
        return None;
    }
    let whole = if whole.contains('.') {
        joined(whole, '.')?
    } else if whole.is_empty() || digits(whole) && (whole == "0" || fraction.len() != 3) {
        whole.to_owned()
    } else {
        return None;
    };
    Some(Cow::Owned(format!("{sign}{whole}.{fraction}{suffix}")))
}

/// `text` without the commas that group the digits of its number. None where
/// a comma can't group them.
pub fn ungrouped(text: &str) -> Option<String> {
    if !text.contains(',') {
        return Some(text.to_owned());
    }
    let part = |c: char| c.is_ascii_digit() || matches!(c, ',' | '.');
    let (before, rest) = text.split_at(text.find(part)?);
    let end = rest.find(|c: char| !part(c)).unwrap_or(rest.len());
    let (number, after) = rest.split_at(end);
    let (whole, fraction) = number.split_at(number.find('.').unwrap_or(number.len()));
    if [before, fraction, after].iter().any(|s| s.contains(',')) {
        return None;
    }
    Some(format!("{before}{}{fraction}{after}", joined(whole, ',')?))
}

/// The digits of a whole number that `separator` groups in threes: one to
/// three digits first, which don't begin with a 0, and then groups of three.
/// None for anything else, so neither "12,50" nor "0,350" is a whole number.
pub(crate) fn joined(whole: &str, separator: char) -> Option<String> {
    let digits = |group: &str| group.bytes().all(|b| b.is_ascii_digit());
    let (first, rest) = whole.split_once(separator)?;
    let grouped = matches!(first.len(), 1..=3)
        && digits(first)
        && !first.starts_with('0')
        && rest
            .split(separator)
            .all(|group| group.len() == 3 && digits(group));
    grouped.then(|| whole.replace(separator, ""))
}

/// `text` with a point for its first comma, where that comma stands between
/// two digits and doesn't group them. The caller checks that this reads as a
/// number where it was typed before it offers it.
pub fn pointed(text: &str) -> Option<String> {
    let text = text.trim();
    let (before, after) = text.split_once(',')?;
    let between = before.ends_with(|c: char| c.is_ascii_digit())
        && after.starts_with(|c: char| c.is_ascii_digit());
    (between && ungrouped(text).is_none()).then(|| format!("{before}.{after}"))
}

const WRITE_WITH_POINT: &str = "Write it with a point: ";

/// What a number typed with a decimal comma says, with the person's own
/// digits as [`pointed`] gives them.
pub fn write_with_point(pointed: &str) -> String {
    format!("{WRITE_WITH_POINT}{pointed}")
}

/// Whether `words` are those of [`write_with_point`].
pub fn asks_for_point(words: &str) -> bool {
    words.starts_with(WRITE_WITH_POINT)
}

#[cfg(test)]
#[path = "../tests/unit/typed_number/tests.rs"]
mod tests;
