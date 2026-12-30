//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::{fmt, sync::Arc};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

use crate::{limits, words::is_exact};

/// Why a whole answer can't be read.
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
        write!(to, "not an answer of the catalog: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// What stands under one name in an object.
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
    pub(crate) fn of_answer(body: &'a [u8], most: usize) -> Result<Self, Unexpected> {
        if body.len() > most {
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

    pub(crate) fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(member, _)| member == name)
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

    /// A name, a version or an id, exactly as it came.
    pub(crate) fn exact(&self, name: &str) -> Option<Arc<str>> {
        self.text(name)
            .filter(|text| is_exact(text))
            .map(Into::into)
    }

    /// A number that counts something or stands for a moment.
    pub(crate) fn count(&self, name: &str) -> Option<i64> {
        self.read(name).filter(|count: &i64| *count >= 0)
    }

    pub(crate) fn is_true(&self, name: &str) -> bool {
        self.flag(name) == Some(true)
    }

    pub(crate) fn flag(&self, name: &str) -> Option<bool> {
        self.read(name)
    }

    /// `None` also when one of the entries is no name: a list with a hole would say less than there is.
    pub(crate) fn names(&self, name: &str) -> Option<Arc<[Arc<str>]>> {
        let list = self.list(name)?;
        if list.len() > limits::ENTRIES {
            return None;
        }
        let one = |raw: &RawValue| {
            let text: String = serde_json::from_str(raw.get()).ok()?;
            is_exact(&text).then(|| text.into())
        };
        list.into_iter().map(one).collect()
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        match self.get(name) {
            Member::Value(raw) => Self::of(raw),
            _ => None,
        }
    }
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
