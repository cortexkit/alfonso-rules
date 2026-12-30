//! JSON as it stands on the card, without anything getting lost.
//!
//! An ordinary reader keeps the last of two members with the same name, and turns a number into the nearest one it can hold.
//! Then the page shows one thing and the computer has read another. So this reader refuses a name that comes twice, at any
//! depth, and keeps a number as its own digits.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// Every reader of a signed number has to hold it exactly, also one that keeps numbers as 64-bit floats.
pub(crate) const MAX_INTEGER: u64 = (1 << 53) - 1;

/// Deeper things aren't readable for a person anyway.
const MAX_DEPTH: u32 = 32;

/// Whether something stands twice in a list that is sorted.
pub(crate) fn has_twice<T: PartialEq>(sorted: &[T]) -> bool {
    sorted
        .iter()
        .zip(sorted.iter().skip(1))
        .any(|(one, next)| one == next)
}

/// A JSON value with its numbers as they were written and without a name twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// `None` if a name comes twice in the same object, or if it's too deep.
    pub fn read(raw: &RawValue) -> Option<Self> {
        Self::at(raw, 0)
    }

    /// The same for bytes, which may have nothing around the value but blanks.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        Self::read(serde_json::from_slice(bytes).ok()?)
    }

    fn at(raw: &RawValue, depth: u32) -> Option<Self> {
        if depth > MAX_DEPTH {
            return None;
        }
        let text = raw.get();
        Some(match text.as_bytes().first()? {
            b'{' => {
                let Members(members) = serde_json::from_str(text).ok()?;
                let mut read: Vec<(String, Self)> = Vec::with_capacity(members.len());
                for (name, raw) in members {
                    read.push((name, Self::at(raw, depth + 1)?));
                }
                let mut names: Vec<&str> = read.iter().map(|(name, _)| name.as_str()).collect();
                names.sort_unstable();
                if has_twice(&names) {
                    return None;
                }
                Self::Object(read)
            }
            b'[' => {
                let entries: Vec<&RawValue> = serde_json::from_str(text).ok()?;
                let read: Option<_> = (entries.into_iter())
                    .map(|raw| Self::at(raw, depth + 1))
                    .collect();
                Self::List(read?)
            }
            b'"' => Self::Text(serde_json::from_str(text).ok()?),
            b'n' => Self::Null,
            b't' => Self::Bool(true),
            b'f' => Self::Bool(false),
            _ => Self::Number(text.to_owned()),
        })
    }

    /// Whether both say the same. The order of an object's members says nothing.
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Object(one), Self::Object(other)) => {
                one.len() == other.len()
                    && one.iter().all(|(name, value)| {
                        (other.iter())
                            .find(|(there, _)| there == name)
                            .is_some_and(|(_, there)| value.same(there))
                    })
            }
            (Self::List(one), Self::List(other)) => {
                one.len() == other.len()
                    && one.iter().zip(other).all(|(one, other)| one.same(other))
            }
            _ => self == other,
        }
    }

    pub fn is_null(&self) -> bool {
        *self == Self::Null
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn list(&self) -> Option<&[Self]> {
        match self {
            Self::List(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn flag(&self) -> Option<bool> {
        match self {
            Self::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    /// A whole number from 0 on that every reader holds exactly.
    pub fn integer(&self) -> Option<u64> {
        match self {
            Self::Number(digits) => digits.parse().ok().filter(|&number| number <= MAX_INTEGER),
            _ => None,
        }
    }

    pub fn member(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Object(members) => {
                (members.iter()).find_map(|(there, value)| (there == name).then_some(value))
            }
            _ => None,
        }
    }

    /// Itself, if it's an object with all the `needed` members and none but these and the `optional` ones.
    pub fn closed(&self, needed: &[&str], optional: &[&str]) -> Option<&Self> {
        let Self::Object(members) = self else {
            return None;
        };
        let known = |name: &str| needed.contains(&name) || optional.contains(&name);
        ((needed.iter()).all(|name| self.member(name).is_some())
            && members.iter().all(|(name, _)| known(name)))
        .then_some(self)
    }

    /// Whether `test` holds for a text in it, the names of members included. `within` is the name of the member that the
    /// text stands under, or empty.
    pub fn any_text(&self, within: &str, test: &impl Fn(&str, &str) -> bool) -> bool {
        match self {
            Self::Text(text) => test(within, text),
            Self::List(entries) => entries.iter().any(|entry| entry.any_text(within, test)),
            Self::Object(members) => {
                (members.iter()).any(|(name, value)| test("", name) || value.any_text(name, test))
            }
            Self::Null | Self::Bool(_) | Self::Number(_) => false,
        }
    }

    /// The same value with each text written anew by `write`, the names of members included. `within` is as in
    /// [`any_text`](Self::any_text).
    pub fn with_texts(&self, within: &str, write: &impl Fn(&str, &str) -> String) -> Self {
        match self {
            Self::Text(text) => Self::Text(write(within, text)),
            Self::List(entries) => Self::List(
                entries
                    .iter()
                    .map(|entry| entry.with_texts(within, write))
                    .collect(),
            ),
            Self::Object(members) => Self::Object(
                (members.iter())
                    .map(|(name, value)| (write("", name), value.with_texts(name, write)))
                    .collect(),
            ),
            Self::Null | Self::Bool(_) | Self::Number(_) => self.clone(),
        }
    }

    /// How many bytes it takes without blanks between its parts.
    pub fn size(&self) -> usize {
        let quoted = |text: &str| serde_json::to_string(text).map_or(0, |text| text.len());
        let commas = |count: usize| count.saturating_sub(1);
        match self {
            Self::Null | Self::Bool(true) => 4,
            Self::Bool(false) => 5,
            Self::Number(digits) => digits.len(),
            Self::Text(text) => quoted(text),
            Self::List(entries) => {
                2 + commas(entries.len()) + entries.iter().map(Self::size).sum::<usize>()
            }
            Self::Object(members) => {
                let inner = (members.iter()).map(|(name, value)| quoted(name) + 1 + value.size());
                2 + commas(members.len()) + inner.sum::<usize>()
            }
        }
    }
}

/// The members of the card itself, each still unread. The text of an automation's program can be long, and this crate has no
/// use for it.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

/// A member that is there more than once, or can't be read. Two readers could see two different cards.
pub(crate) struct Broken;

impl<'a> Members<'a> {
    pub fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    /// Find a marker even if another member of the same name would make it unreadable.
    pub fn all<'b>(&'b self, name: &'b str) -> impl Iterator<Item = &'a RawValue> + 'b {
        self.0
            .iter()
            .filter_map(move |(there, raw)| (there == name).then_some(*raw))
    }

    /// The member as it came, or `None` if it isn't there.
    pub fn raw(&self, name: &str) -> Result<Option<&'a RawValue>, Broken> {
        let mut found = self.0.iter().filter(|(there, _)| there == name);
        match (found.next(), found.next()) {
            (_, Some(_)) => Err(Broken),
            (found, None) => Ok(found.map(|(_, raw)| *raw)),
        }
    }

    pub fn json(&self, name: &str) -> Result<Option<Json>, Broken> {
        match self.raw(name)? {
            Some(raw) => Json::read(raw).map(Some).ok_or(Broken),
            None => Ok(None),
        }
    }
}

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Visit;

        impl<'de> Visitor<'de> for Visit {
            type Value = Members<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Members<'de>, M::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        from.deserialize_map(Visit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<Json> {
        Json::parse(text.as_bytes())
    }

    #[test]
    fn a_name_twice_is_refused_at_any_depth() {
        assert!(read(r#"{"a":[{"b":1,"c":2}]}"#).is_some());
        assert!(read(r#"{"a":[{"b":1,"b":1}]}"#).is_none());
        assert!(read(r#"{"a":1,"\u0061":2}"#).is_none());
    }

    #[test]
    fn a_number_keeps_its_digits() {
        let long = "12345678901234567890.10";
        assert_eq!(read(long), Some(Json::Number(long.to_owned())));
        assert_eq!(
            read("9007199254740991").unwrap().integer(),
            Some(MAX_INTEGER)
        );
        for not_exact in ["9007199254740992", "-1", "1.0", "1e3", "\"1\"", "true"] {
            assert_eq!(read(not_exact).unwrap().integer(), None, "{not_exact}");
        }
    }

    #[test]
    fn only_the_order_of_members_may_differ() {
        let one = read(r#"{"a":[1,{"x":true,"y":null}],"b":"t"}"#).unwrap();
        assert!(one.same(&read(r#"{"b":"t","a":[1,{"y":null,"x":true}]}"#).unwrap()));
        assert!(!one.same(&read(r#"{"b":"t","a":[{"y":null,"x":true},1]}"#).unwrap()));
        assert!(!one.same(&read(r#"{"b":"t","a":[1.0,{"y":null,"x":true}]}"#).unwrap()));
        assert!(!one.same(&read(r#"{"b":"t","a":[1,{"y":null,"x":true}],"c":0}"#).unwrap()));
    }

    #[test]
    fn too_deep_is_refused_without_a_panic() {
        assert!(read(&format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000))).is_none());
    }

    #[test]
    fn the_size_is_that_of_the_text_without_blanks() {
        let text = r#"{"a\n":[1,"é",{}],"b":null,"c":[],"d":[true,false]}"#;
        assert_eq!(read(text).unwrap().size(), text.len());
    }
}
