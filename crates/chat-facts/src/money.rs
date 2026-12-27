//! Money as the Spending page shows and takes it: whole cents. The wire has
//! billionths of a dollar (nanodollars); a part of a cent is dropped, never
//! rounded up, both in what was spent and in an amount the person types.

use serde_json::Value;

use crate::typed_number;

/// Nanodollars in one cent.
pub const NANOS_PER_CENT: u64 = 10_000_000;

/// The most a limit can be, in cents: the Spending Tracker's settings take
/// up to a million dollars.
pub const MAX_CENTS: u64 = 100_000_000;

/// Whole cents in an amount of nanodollars, a part of a cent dropped.
pub fn cents(nanos: u64) -> u64 {
    nanos / NANOS_PER_CENT
}

/// An amount in cents as the page writes it: "$1,234.50".
pub fn dollars(cents: u64, language: chat_words::Language) -> String {
    use chat_words::{digits, text, times};
    let whole = (cents / 100).to_string();
    text(&times::dollar_amount(
        language,
        digits(format_args!("{:02}", cents % 100)),
        digits(group_digits(&whole)),
    ))
}

/// Group a decimal string without first converting a reported count to a
/// machine integer. The vault's allowance amounts have no integer-size cap.
pub fn group_digits(whole: &str) -> String {
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// An amount of nanodollars as the page writes it, a part of a cent dropped.
pub fn of_nanos(nanos: u64, language: chat_words::Language) -> String {
    dollars(cents(nanos), language)
}

/// An amount in cents as a limit's field holds it: "10.00", with no
/// dollar sign, which the field draws before it.
pub fn typed(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// Why typed text isn't an amount the page can save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotAmount {
    /// Not a number of dollars.
    Unreadable,
    /// It has a comma where the point belongs. Holds what was typed with the
    /// point instead, which is an amount.
    DecimalComma(String),
    /// More than a limit can be.
    TooLarge,
}

/// The cents in what the person typed in a limit's field: `None` for a
/// field that is empty or holds only spaces. Otherwise it must be a plain
/// amount of dollars: one optional `$` first, a whole number written plainly
/// ("1000") or grouped in threes by commas or by spaces ("1,000",
/// "1 000"), and an optional part after a `.`; the whole number may be left
/// out only before such a part (".5"). Anything else is refused,
/// never guessed at: "12,50" is not $1,250, and "," or "$" alone is not an
/// empty field. Digits past the cent are dropped, so "4.109" is $4.10.
pub fn parse(text: &str) -> Result<Option<u64>, NotAmount> {
    read(text).map_err(|why| match typed_number::pointed(text) {
        Some(pointed) if why == NotAmount::Unreadable && read(&pointed).is_ok() => {
            NotAmount::DecimalComma(pointed)
        }
        _ => why,
    })
}

fn read(text: &str) -> Result<Option<u64>, NotAmount> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let number = text.strip_prefix('$').unwrap_or(text);
    let (whole, part) = number.split_once('.').unwrap_or((number, ""));
    let whole = whole_digits(whole).ok_or(NotAmount::Unreadable)?;
    if (whole.is_empty() && part.is_empty()) || !part.chars().all(|c| c.is_ascii_digit()) {
        return Err(NotAmount::Unreadable);
    }
    let whole = whole.trim_start_matches('0');
    if whole.len() > 7 {
        return Err(NotAmount::TooLarge);
    }
    let dollars: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().map_err(|_| NotAmount::Unreadable)?
    };
    let mut digits = part.chars().chain(std::iter::repeat('0')).take(2);
    let tens = digits.next().and_then(|c| c.to_digit(10)).unwrap_or(0);
    let ones = digits.next().and_then(|c| c.to_digit(10)).unwrap_or(0);
    let cents = dollars * 100 + u64::from(tens * 10 + ones);
    if cents > MAX_CENTS {
        return Err(NotAmount::TooLarge);
    }
    Ok(Some(cents))
}

/// Keep plain digits, including an empty string before a decimal point.
/// Grouped amounts have groups of three, all separated by commas or all by
/// spaces.
fn whole_digits(whole: &str) -> Option<String> {
    match whole.chars().find(|c| !c.is_ascii_digit()) {
        None => Some(whole.to_owned()),
        Some(separator @ (',' | ' ')) => typed_number::joined(whole, separator),
        Some(_) => None,
    }
}

/// An amount in cents as the Spending Tracker's settings take it: dollars
/// as a JSON number, exact to the cent ("5" or "4.1").
pub fn usd(cents: u64) -> Value {
    if cents.is_multiple_of(100) {
        Value::from(cents / 100)
    } else {
        Value::from(cents as f64 / 100.)
    }
}

/// The cents in a dollar amount as the settings hold it, a part of a cent
/// dropped as the Spending Tracker drops it. `None` for anything else.
pub fn cents_of_usd(value: &Value) -> Option<u64> {
    if let Some(whole) = value.as_u64() {
        return whole.checked_mul(100);
    }
    let text = value
        .as_f64()
        .filter(|v| v.is_finite() && *v >= 0.)?
        .to_string();
    parse(&text).ok().flatten()
}
