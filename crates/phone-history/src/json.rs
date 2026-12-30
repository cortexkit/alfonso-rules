//! Reading an answer member by member, so that one broken member doesn't cost its neighbours.

use std::{fmt, sync::Arc};

use serde_json::{Map, Value};

use crate::limits;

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
        write!(to, "not an answer about the history: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// The members of a whole answer. It may be bare or stand inside `{"result": ...}`.
pub(crate) fn answer(body: &[u8]) -> Result<Map<String, Value>, Unexpected> {
    if body.len() > limits::ANSWER {
        return Err(Unexpected::new(format!("{} bytes long", body.len())));
    }
    let value: Value = serde_json::from_slice(body).map_err(|error| {
        let (line, column) = (error.line(), error.column());
        Unexpected::new(format!("broken JSON (line {line}, column {column})"))
    })?;
    let not_an_object = || Unexpected::new("not an object");
    let Value::Object(mut members) = value else {
        return Err(not_an_object());
    };
    match members.remove("result") {
        Some(Value::Object(inner)) => Ok(inner),
        Some(_) => Err(not_an_object()),
        None => Ok(members),
    }
}

/// Something that is only compared and sent back.
pub(crate) fn id(value: &Value) -> Option<Arc<str>> {
    let id = value.as_str()?;
    (!id.trim().is_empty() && id.len() <= limits::ID).then(|| id.into())
}

/// An object, and whether everything that was asked of it until now could be read. A member that is absent or `null` is fine.
pub(crate) struct Object<'a> {
    members: &'a Map<String, Value>,
    pub is_whole: bool,
}

impl<'a> Object<'a> {
    /// `None` if it isn't an object.
    pub fn of(value: &'a Value) -> Option<Self> {
        let members = value.as_object()?;
        Some(Self {
            members,
            is_whole: true,
        })
    }

    /// A member in the form that `read` wants. One in another form is as if it weren't there, and the object isn't whole.
    pub fn take<T>(&mut self, name: &str, read: impl FnOnce(&'a Value) -> Option<T>) -> Option<T> {
        let value = self.members.get(name).filter(|value| !value.is_null())?;
        let read = read(value);
        self.is_whole &= read.is_some();
        read
    }

    /// A text that has something to read in it.
    pub fn text(&mut self, name: &str) -> Option<&'a str> {
        self.take(name, Value::as_str)
            .filter(|text| !text.trim().is_empty())
    }

    /// An id. An empty one is none: a chat without a Fonso has one.
    pub fn id(&mut self, name: &str) -> Option<Arc<str>> {
        self.text(name)?;
        self.take(name, id)
    }

    pub fn is_true(&mut self, name: &str) -> bool {
        self.take(name, Value::as_bool).unwrap_or(false)
    }

    /// An object within this one. What is broken in it makes this one broken, and the rest of it still counts.
    pub fn inner<T>(
        &mut self,
        name: &str,
        read: impl FnOnce(&mut Object<'a>) -> Option<T>,
    ) -> Option<T> {
        let mut inner = self.take(name, Object::of)?;
        let value = read(&mut inner);
        self.is_whole &= inner.is_whole && value.is_some();
        value
    }

    /// A list, without the entries that can't be read. If there are such, the object isn't whole.
    pub fn list<T>(&mut self, name: &str, read: impl Fn(&'a Value) -> Option<T>) -> Vec<T> {
        let Some(entries) = self.take(name, Value::as_array) else {
            return Vec::new();
        };
        let read: Vec<T> = entries.iter().filter_map(read).collect();
        self.is_whole &= read.len() == entries.len();
        read
    }
}
