//! External text enters a sentence here, before the language table adds any punctuation.

use phone_approval::Millis;

use crate::{
    Device, Key,
    en::{say, words},
};

mod unicode;

/// One app sentence. Nested sentences are flattened into these parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    /// The pattern that made the whole sentence.
    pub key: Key,
    /// The app's words and the words or values they surround, in reading order.
    pub parts: Vec<Part>,
}

/// One piece of a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// App words, including any spaces and quotation marks that belong beside another part.
    Words(String),
    /// A name the caller can draw differently from the rest of the sentence.
    Name {
        /// The name, with any needed direction isolation.
        text: String,
        /// The kind of thing named and, where known, its identity.
        of: Whose,
    },
    /// Outside words, with the quotation marks in the surrounding `Words`.
    Quoted(String),
    /// Outside words that can't be confused with the app's words, such as a plain address.
    Plain(String),
    /// A moment to be rendered by the caller.
    Moment(Moment),
    /// A whole number to be rendered by the caller.
    Number(u64),
    /// An amount of money, written out to the last digit. It's never rounded or written in another way.
    Money(String),
}

/// Whose name this is, for an app that can draw a face or icon beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whose {
    /// A Fonso, with its id if known.
    Fonso(Option<String>),
    /// A computer, with its id if known.
    Computer(Option<String>),
    /// A plugin and its id.
    Plugin(String),
    /// A program.
    Program,
    /// A service and its id.
    Service(String),
    /// A project, with its id if known.
    Project(Option<String>),
    /// A workspace, with its id if known.
    Workspace(Option<String>),
    /// A name without its own icon.
    Thing,
}

/// A point on one of the two clocks used by an approval page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// A countdown on the steady clock.
    Left {
        /// The steady deadline in milliseconds, not a duration.
        until: Millis,
    },
    /// A time of day by the computer's clock.
    At {
        /// Unix milliseconds.
        at: Millis,
    },
}

/// Write a sentence for tests. The clock markers show the exact input, not a formatted time.
pub fn text(sentence: &Sentence) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    for part in &sentence.parts {
        match part {
            Part::Words(text)
            | Part::Name { text, .. }
            | Part::Quoted(text)
            | Part::Plain(text)
            | Part::Money(text) => {
                out.push_str(text);
            }
            Part::Number(number) => {
                let _ = write!(out, "{number}");
            }
            Part::Moment(Moment::Left { until }) => {
                let _ = write!(out, "<left until {until}>");
            }
            Part::Moment(Moment::At { at }) => {
                let _ = write!(out, "<at {at}>");
            }
        }
    }
    out
}

pub(crate) type Filling = Vec<Part>;

pub(crate) fn name(text: Option<&str>, of: Whose) -> Option<Filling> {
    visible(text?).map(|text| vec![Part::Name { text, of }])
}

pub(crate) fn quoted(text: Option<&str>) -> Option<Filling> {
    visible(text?).map(|text| vec![Part::Quoted(text)])
}

pub(crate) fn marked(text: Option<&str>) -> Filling {
    quoted(text).unwrap_or_else(|| vec![Part::Quoted("…".to_owned())])
}

pub(crate) fn plain_address_or_marked(text: &str) -> Filling {
    if text.bytes().any(|b| b.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:/-".contains(&b))
    {
        vec![Part::Plain(text.to_owned())]
    } else {
        crate::en::say(Key::Quoted, [marked(Some(text))]).parts
    }
}

pub(crate) fn number(value: usize) -> Filling {
    vec![Part::Number(value as u64)]
}

/// "$1,234.50", from billionths of a dollar. At least two digits stand behind the point, and up to nine when they are needed, so a
/// part of a cent is never lost.
pub(crate) fn money(nanos: u64) -> Filling {
    const DOLLAR: u64 = 1_000_000_000;
    let digits = (nanos / DOLLAR).to_string();
    let mut whole = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            whole.push(',');
        }
        whole.push(digit);
    }
    let mut rest = format!("{:09}", nanos % DOLLAR);
    while rest.len() > 2 && rest.ends_with('0') {
        rest.pop();
    }
    vec![Part::Money(format!("${whole}.{rest}"))]
}

pub(crate) fn moment(value: Moment) -> Filling {
    vec![Part::Moment(value)]
}

pub(crate) fn device_words(device: Device, first: bool) -> Filling {
    words(match (device, first) {
        (Device::AndroidPhone, false) => Key::ThisPhone,
        (Device::IPhone, false) => Key::ThisIPhone,
        (Device::IPad, false) => Key::ThisIPad,
        (Device::Computer, false) => Key::ThisComputer,
        (Device::AndroidPhone, true) => Key::ThisPhoneFirst,
        (Device::IPhone, true) => Key::ThisIPhoneFirst,
        (Device::IPad, true) => Key::ThisIPadFirst,
        (Device::Computer, true) => Key::ThisComputerFirst,
    })
    .parts
}

pub(crate) fn lock_words(device: Device) -> Filling {
    words(match device {
        Device::AndroidPhone => Key::LockScreenLock,
        Device::IPhone | Device::IPad => Key::LockPasscode,
        Device::Computer => Key::LockPassword,
    })
    .parts
}

pub(crate) fn settings_words(device: Device) -> Filling {
    words(match device {
        Device::AndroidPhone => Key::SettingsAndroid,
        Device::IPhone | Device::IPad => Key::SettingsApp,
        Device::Computer => Key::SettingsComputer,
    })
    .parts
}

pub(crate) fn computer(name_: Option<&str>, id: Option<&str>, first: bool) -> Filling {
    name(name_, Whose::Computer(id.map(str::to_owned))).unwrap_or_else(|| {
        words(if first {
            Key::TheComputerFirst
        } else {
            Key::TheComputer
        })
        .parts
    })
}

pub(crate) fn listed(mut values: Vec<Filling>) -> Option<Filling> {
    let tail = values.pop()?;
    let Some(before) = values.pop() else {
        return Some(tail);
    };
    let Some(first) = values
        .into_iter()
        .reduce(|left, right| say(Key::ListComma, [left, right]).parts)
    else {
        return Some(say(Key::ListTwo, [before, tail]).parts);
    };
    Some(say(Key::ListThree, [first, before, tail]).parts)
}

// Outside names can have line breaks and directional controls. Only spaces and visible characters belong inline;
// the joiner remains between characters so sequences such as family emoji still draw as one.
fn visible(input: &str) -> Option<String> {
    const JOINER: char = '\u{200d}';
    let mut out = String::new();
    for ch in input.chars() {
        if (ch.is_whitespace() && ch != '\u{0085}') || matches!(ch, '\u{001c}'..='\u{001f}') {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else if ch == JOINER || (!ch.is_control() && !in_ranges(ch, unicode::INVISIBLE)) {
            out.push(ch);
        }
    }
    let trimmed = out.trim_matches([' ', JOINER]);
    if trimmed.is_empty() {
        None
    } else if trimmed
        .chars()
        .any(|ch| in_ranges(ch, unicode::RIGHT_TO_LEFT))
    {
        Some(format!("\u{2068}{trimmed}\u{2069}"))
    } else {
        Some(trimmed.to_owned())
    }
}

fn in_ranges(ch: char, ranges: &[(u32, u32)]) -> bool {
    let value = u32::from(ch);
    let at = ranges.partition_point(|&(_, end)| end < value);
    ranges.get(at).is_some_and(|&(start, _)| start <= value)
}
