//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::{fmt, sync::Arc};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

use crate::limits;

/// Why an answer can't be read.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl Unexpected {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    /// What is wrong, in one line.
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about a project: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// What stands under one name in an object.
#[derive(Clone, Copy)]
pub(crate) enum Member<'a> {
    /// The name isn't there.
    Absent,
    /// The name is there with `null`.
    Null,
    /// The name is there more than once, and nobody can say which of them counts.
    Unclear,
    /// One value, still unread.
    Value(&'a RawValue),
}

/// An object's members, each still unread.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'a> Members<'a> {
    /// The whole answer. It may be bare or stand inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Result<Self, Unexpected> {
        if body.len() > limits::ANSWER {
            return Err(Unexpected::new(format!("{} bytes long", body.len())));
        }
        let raw: &RawValue = serde_json::from_slice(body).map_err(|error| {
            let (line, column) = (error.line(), error.column());
            Unexpected::new(format!("broken JSON (line {line}, column {column})"))
        })?;
        let not_an_object = || Unexpected::new("not an object");
        let members = Self::of(raw).ok_or_else(not_an_object)?;
        match members.get("result") {
            Member::Value(result) => Self::of(result).ok_or_else(not_an_object),
            _ => Ok(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    pub(crate) fn get(&self, name: &str) -> Member<'a> {
        let mut found = self.0.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (None, _) => Member::Absent,
            (Some(_), Some(_)) => Member::Unclear,
            (Some((_, raw)), None) if raw.get() == "null" => Member::Null,
            (Some((_, raw)), None) => Member::Value(raw),
        }
    }

    fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        match self.get(name) {
            Member::Value(raw) => serde_json::from_str(raw.get()).ok(),
            _ => None,
        }
    }

    /// A text as it came, also an empty one.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.read(name)
    }

    /// Something that is only compared and sent back. It's never changed: one that is too long is none.
    pub(crate) fn id(&self, name: &str) -> Option<Arc<str>> {
        id(self.text(name)?)
    }

    pub(crate) fn count(&self, name: &str) -> Option<u64> {
        self.read(name)
    }

    pub(crate) fn flag(&self, name: &str) -> Option<bool> {
        self.read(name)
    }

    /// `None` also for a list that is longer than the phone takes.
    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        let list: Vec<&'a RawValue> = self.read(name)?;
        (list.len() <= limits::ROWS).then_some(list)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        match self.get(name) {
            Member::Value(raw) => Self::of(raw),
            _ => None,
        }
    }
}

/// `None` for a text that names nothing.
pub(crate) fn id(text: String) -> Option<Arc<str>> {
    (!text.trim().is_empty() && text.len() <= limits::ID).then(|| text.into())
}

/// Characters that end a line or turn the direction of the text around. With them, a name could read as another one.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A text for the person, with a space for each character that would mislead them. `None` if there is nothing to read. A cut
/// text says so with its last character.
pub(crate) fn readable(text: &str, most: usize) -> Option<Arc<str>> {
    let text = text.trim();
    let mut clean: String = (text.chars().take(most))
        .map(|one| if misleads(one) { ' ' } else { one })
        .collect();
    if text.chars().nth(most).is_some() {
        clean.push('…');
    }
    (!clean.trim().is_empty()).then(|| clean.into())
}

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Each;

        impl<'de> Visitor<'de> for Each {
            type Value = Members<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        from.deserialize_map(Each)
    }
}
