//! The envelope and JSON readers shared by service answers.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// Why a whole answer can't be read: it isn't JSON, or not of the shape that call answers with.
///
/// Its text names fields and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl Unexpected {
    /// Describes a failure without including private answer text.
    pub fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    /// What is wrong, in one line.
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl From<serde_json::Error> for Unexpected {
    fn from(error: serde_json::Error) -> Self {
        Self(reason(&error))
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not the expected answer: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// An error in words that never quote the JSON, because an answer can hold private text.
pub fn reason(error: &serde_json::Error) -> String {
    let text = error.to_string();
    // These two texts name only a field that the reader declares.
    let named = text.starts_with("missing field") || text.starts_with("duplicate field");
    let what = match error.classify() {
        _ if named => text.split(" at line ").next().unwrap_or_default(),
        serde_json::error::Category::Data => "a value of another kind than expected",
        _ => "broken JSON",
    };
    if error.line() == 0 {
        what.to_owned()
    } else {
        format!("{what} (line {}, column {})", error.line(), error.column())
    }
}

/// Reads a JSON object. A derived reader would also take an array and fill the fields by their position, which would
/// read nonsense from a malformed row, so an array is refused here.
pub fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, String> {
    if !raw.get().starts_with('{') {
        return Err("not an object".to_owned());
    }
    serde_json::from_str(raw.get()).map_err(|error| reason(&error))
}

/// Reads any JSON value.
pub fn plain<T: DeserializeOwned>(raw: &RawValue) -> Result<T, String> {
    serde_json::from_str(raw.get()).map_err(|error| reason(&error))
}

/// The answer itself, out of its `{"result": ...}` if it stands in one.
pub fn body(bytes: &[u8]) -> Result<&RawValue, Unexpected> {
    if bytes.trim_ascii_start().starts_with(b"{") {
        let fields: Fields<'_> = serde_json::from_slice(bytes)?;
        if let Some(result) = fields.one("result") {
            return Ok(result);
        }
    }
    Ok(serde_json::from_slice(bytes)?)
}

/// An object's members, each still unread, so that one broken member doesn't hide the others.
pub struct Fields<'a>(Vec<(String, &'a RawValue)>);

impl<'a> Fields<'a> {
    /// The members of `raw`, or none if it isn't an object.
    pub fn of(raw: &'a RawValue) -> Self {
        serde_json::from_str(raw.get()).unwrap_or(Self(Vec::new()))
    }

    /// Whether a member of this name is there, whatever it holds and however often.
    pub fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(field, _)| field == name)
    }

    /// A member that is there exactly once and isn't null.
    pub fn one(&self, name: &str) -> Option<&'a RawValue> {
        let mut found = self.0.iter().filter(|(field, _)| field == name);
        let (_, raw) = found.next()?;
        (found.next().is_none() && raw.get() != "null").then_some(*raw)
    }

    /// All members in their order, also one without a name and one that is there twice.
    pub fn all(&self) -> impl Iterator<Item = (&str, &'a RawValue)> {
        self.0.iter().map(|(field, raw)| (field.as_str(), *raw))
    }

    /// The members except those of this name, in their order.
    pub fn without(&self, name: &str) -> impl Iterator<Item = (&str, &'a str)> {
        self.0
            .iter()
            .filter(move |(field, _)| field != name)
            .map(|(field, raw)| (field.as_str(), raw.get()))
    }

    /// A member's text, if it is there once and isn't empty.
    pub fn text(&self, name: &str) -> Option<String> {
        plain(self.one(name)?).ok().and_then(filled)
    }

    /// The first of `names` that is there, as text. If that one can't be read, the others are not tried: a row that
    /// names its owner in a broken field must not be given to another one.
    pub fn first_text(&self, names: &[&str]) -> Option<String> {
        for name in names {
            match self.0.iter().find(|(field, _)| field == name) {
                Some((_, raw)) if !matches!(raw.get(), "null" | "\"\"") => return self.text(name),
                _ => {}
            }
        }
        None
    }
}

impl<'de> Deserialize<'de> for Fields<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Members;

        impl<'de> Visitor<'de> for Members {
            type Value = Fields<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Fields<'de>, M::Error> {
                let mut fields = Vec::new();
                while let Some(field) = map.next_entry()? {
                    fields.push(field);
                }
                Ok(Fields(fields))
            }
        }

        from.deserialize_map(Members)
    }
}

/// An id, or `None` for an empty one, which some services send in place of leaving it out.
pub fn filled(id: String) -> Option<String> {
    (!id.trim().is_empty()).then_some(id)
}
