//! A setting's value, with nothing lost and nothing rounded.

use crate::{json::Json, keys::is_hex};

/// A value as it stands on the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `null`: it isn't set.
    Null,
    /// Yes or no.
    Bool(bool),
    /// A number in its own digits.
    Number(String),
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Value>),
    /// Members with their names, in the card's order.
    Object(Vec<(String, Value)>),
    /// The computer hides it, for example where a password is kept.
    Hidden {
        /// The digest of what is hidden, 64 hex digits. Two of them say whether it changes. `None`: nobody can tell, and the
        /// card can only be declined.
        digest: Option<String>,
    },
}

/// Whether two values differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compared {
    /// They do. For two hidden ones, their digests say so.
    Changed,
    /// They don't.
    Same,
    /// Something in them is hidden without a digest.
    NotKnown,
}

impl Value {
    pub(crate) fn of(json: &Json) -> Self {
        match json {
            Json::Null => Self::Null,
            Json::Bool(flag) => Self::Bool(*flag),
            Json::Number(digits) => Self::Number(digits.clone()),
            Json::Text(text) => Self::Text(text.clone()),
            Json::List(entries) => Self::List(entries.iter().map(Self::of).collect()),
            Json::Object(_) if json.member("redacted").is_some() => Self::Hidden {
                digest: digest(json),
            },
            Json::Object(members) => {
                let read = |(name, value): &(String, Json)| (name.clone(), Self::of(value));
                Self::Object(members.iter().map(read).collect())
            }
        }
    }

    /// Whether a part of it is hidden so that nobody can compare it.
    pub(crate) fn is_unknown(&self) -> bool {
        match self {
            Self::Hidden { digest } => digest.is_none(),
            Self::List(entries) => entries.iter().any(Self::is_unknown),
            Self::Object(members) => members.iter().any(|(_, value)| value.is_unknown()),
            _ => false,
        }
    }
}

/// The digest of a hidden value, if the object is one in exactly the known form. Any other object that calls itself
/// redacted counts as hidden without a digest.
fn digest(hidden: &Json) -> Option<String> {
    let hidden = hidden.closed(&["kind", "digest", "redacted"], &[])?;
    let digits = hidden.member("digest")?.text()?.strip_prefix("sha256:")?;
    let known = hidden.member("kind")?.text() == Some("redacted")
        && hidden.member("redacted")?.flag() == Some(true)
        && is_hex(digits, 64);
    known.then(|| digits.to_owned())
}

/// Compares two sides of a change. The order of members says nothing.
pub(crate) fn compare(old: &Json, new: &Json) -> Compared {
    if Value::of(old).is_unknown() || Value::of(new).is_unknown() {
        Compared::NotKnown
    } else if old.same(new) {
        Compared::Same
    } else {
        Compared::Changed
    }
}
