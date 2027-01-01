//! The rule as somebody types it. What may be typed is what the services take, so that nobody reads "not accepted" after the last press.

use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization as _, char::is_combining_mark};

use super::{LIMITS, Limits};
use crate::Private;

const ADDRESS_LENGTH: usize = 100;

/// Whose mail counts. Without anything in it all new mail does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The senders. One of them is enough.
    pub from: Vec<Private>,
    /// What the subject contains.
    pub subject: Option<Private>,
}

impl Rule {
    /// Whether a message with this sender and this subject counts. The services decide it for real mail. It's here to say what the two
    /// fields mean together, and to check that this crate means the same.
    pub fn applies(&self, from: &str, subject: &str) -> bool {
        (self.from.is_empty()
            || self
                .from
                .iter()
                .any(|address| address.eq_ignore_ascii_case(from)))
            && self
                .subject
                .as_ref()
                .is_none_or(|needle| contains(&normal(subject), &normal(needle)))
    }
}

/// One spelling for every way to write the same text: composed, in small letters, and one sigma.
fn normal(text: &str) -> String {
    text.nfc()
        .flat_map(char::to_lowercase)
        .map(|one| if one == 'ς' { 'σ' } else { one })
        .nfc()
        .collect()
}

fn contains(text: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    // A mark that follows belongs to the last letter: "cafe" isn't in a text that has an accent there.
    text.match_indices(needle).any(|(at, _)| {
        !text
            .get(at + needle.len()..)
            .is_some_and(|rest| rest.starts_with(is_combining_mark))
    })
}

/// A part of the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The senders.
    From,
    /// The subject.
    Subject,
}

/// Why what was typed can't be a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    /// It isn't one address.
    From,
    /// Too many senders.
    TooMany(usize),
    /// The subject is too long.
    SubjectTooLong(usize),
}

/// What stands in the fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// The senders that are complete. `None` if the field isn't there.
    pub from: Option<Vec<Private>>,
    /// What stands in the field behind them.
    pub typed_from: Private,
    /// Somebody is still typing there, so an address that isn't complete yet is no mistake.
    is_typing: bool,
    /// The subject. `None` if the field isn't there.
    pub subject: Option<Private>,
}

impl Draft {
    /// The fields of a saved rule.
    pub fn new(rule: &Rule) -> Self {
        Self {
            from: (!rule.from.is_empty()).then(|| rule.from.clone()),
            subject: rule.subject.clone(),
            typed_from: Private::default(),
            is_typing: false,
        }
    }

    /// The fields that can still be added.
    pub fn missing(&self) -> Vec<Field> {
        [
            self.from.is_none().then_some(Field::From),
            self.subject.is_none().then_some(Field::Subject),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Adds an empty field.
    pub fn add(&mut self, field: Field) {
        match field {
            Field::From => {
                self.from.get_or_insert_default();
            }
            Field::Subject => {
                self.subject.get_or_insert_default();
            }
        }
    }

    /// Takes a field away with everything in it.
    pub fn remove(&mut self, field: Field) {
        match field {
            Field::From => {
                self.from = None;
                self.typed_from = Private::default();
            }
            Field::Subject => self.subject = None,
        }
    }

    /// The field for senders has this text now. With a comma or a new line in it, what stands before becomes complete.
    pub fn type_from(&mut self, value: &str, limits: Limits) {
        if self.from.is_none() {
            return;
        }
        self.typed_from = value.into();
        self.is_typing = true;
        if split(value).len() > 1 {
            self.end_from(limits);
        }
    }

    /// The person has left the field for senders, or pressed Enter in it. Valid entries become complete even when an invalid one stands among
    /// them. The rejected text stays in the field, so that it can be corrected.
    pub fn end_from(&mut self, limits: Limits) {
        let Some(chips) = self.from.as_mut() else {
            return;
        };
        let mut rejected = Vec::new();
        for item in split(&self.typed_from)
            .into_iter()
            .map(str::trim)
            .filter(|item| !item.is_empty())
        {
            let Some(address) = bare(item) else {
                rejected.push(item);
                continue;
            };
            if chips.iter().any(|chip| chip.eq_ignore_ascii_case(address)) {
                continue;
            }
            if chips.len() >= limits.from {
                rejected.push(item);
            } else {
                chips.push(address.into());
            }
        }
        self.typed_from = rejected.join(", ").into();
        self.is_typing = false;
    }

    /// Takes one sender away.
    pub fn remove_from(&mut self, address: &str) {
        if let Some(chips) = &mut self.from {
            chips.retain(|chip| *chip != address);
        }
    }

    /// The field for the subject has this text now. A subject is one line, so a line break or a tab that was pasted becomes a space.
    pub fn type_subject(&mut self, value: &str) {
        if self.subject.is_some() {
            let line: String = value
                .chars()
                .map(|one| if one.is_control() { ' ' } else { one })
                .collect();
            self.subject = Some(line.into());
        }
    }

    /// What it is once the person leaves the field for senders.
    fn ended(&self, limits: Limits) -> Self {
        let mut ended = self.clone();
        ended.end_from(limits);
        ended
    }

    /// The rule as it stands there, without what isn't complete. A sender that is still being typed counts as soon as it's an address, so
    /// leaving the field changes nothing on the page. Otherwise a press on the button right after typing would mean a page that is gone.
    pub fn preview(&self) -> Rule {
        Rule {
            from: self.ended(LIMITS).from.unwrap_or_default(),
            subject: self
                .subject
                .clone()
                .filter(|value| !value.chars().all(char::is_whitespace)),
        }
    }

    /// Whether it differs from the saved rule.
    pub fn dirty(&self, saved: &Rule) -> bool {
        self.preview() != *saved || !self.typed_from.trim().is_empty()
    }

    /// What is wrong in a field. What somebody is still typing as a sender isn't called wrong before they have left the field.
    pub fn issue(&self, field: Field, limits: Limits) -> Option<Invalid> {
        match field {
            Field::From => {
                let typed = self.typed_from.trim();
                if self
                    .from
                    .as_ref()
                    .is_some_and(|chips| chips.len() >= limits.from)
                {
                    return Some(Invalid::TooMany(limits.from));
                }
                (!self.is_typing && !typed.is_empty() && bare(typed).is_none())
                    .then_some(Invalid::From)
            }
            Field::Subject => self
                .subject
                .as_ref()
                .is_some_and(|text| text.chars().count() > limits.subject)
                .then_some(Invalid::SubjectTooLong(limits.subject)),
        }
    }

    /// The rule to send, if everything in the fields is complete and accepted.
    pub fn rule(&self, limits: Limits) -> Option<Rule> {
        let rule = self.preview();
        (self.ended(limits).typed_from.trim().is_empty()
            && rule.from.len() <= limits.from
            && self.issue(Field::Subject, limits).is_none())
        .then_some(rule)
    }
}

/// Parts a pasted list. A comma in a display name or between angle brackets parts nothing.
fn split(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let (mut angles, mut quoted, mut escaped) = (false, false, false);
    for (at, ch) in input.char_indices() {
        match ch {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' if !angles => quoted = !quoted,
            '<' if !quoted => angles = true,
            '>' if !quoted => angles = false,
            ',' | '\n' | '\r' if !quoted && !angles => {
                parts.extend(input.get(start..at));
                start = at + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.extend(input.get(start..));
    parts
}

/// The address in what was typed, without a display name before it.
fn bare(typed: &str) -> Option<&str> {
    let address = match typed.split_once('<') {
        Some((_, address)) => address.strip_suffix('>')?.trim(),
        None => typed,
    };
    is_address(address).then_some(address)
}

/// Whether the services take it as one address.
fn is_address(address: &str) -> bool {
    let Some((before, after)) = address.split_once('@') else {
        return false;
    };
    address.len() <= ADDRESS_LENGTH
        && before.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|one| one.is_ascii_alphanumeric() || b"!#$%&'+-/=^_`{|}~".contains(&one))
        })
        && after.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .bytes()
                    .all(|one| one.is_ascii_alphanumeric() || one == b'-')
        })
}
