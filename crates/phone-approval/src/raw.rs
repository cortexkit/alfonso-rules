//! Reads JSON member by member, so that one broken member doesn't hide the others.
//!
//! A card with something broken in it still has to be shown and declined. But it must never be allowed, because the broken
//! part might be what the person had to know. So the reader remembers whether anything was broken.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// An object's members, each still unread.
#[derive(Default)]
pub struct Object<'a> {
    members: Vec<(String, &'a RawValue)>,
    broken: bool,
}

impl fmt::Debug for Object<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Object")
            .field("members", &self.members.len())
            .field("broken", &self.broken)
            .finish()
    }
}

/// What stands under one name.
enum Member<'a> {
    Absent,
    /// It's there more than once. Two readers could then see two different cards.
    Twice,
    One(&'a RawValue),
}

impl<'a> Object<'a> {
    /// `None` if it isn't an object.
    pub fn read(raw: &'a RawValue) -> Option<Self> {
        Self::parse(raw.get())
    }

    /// `None` if it isn't an object.
    pub fn parse(text: &'a str) -> Option<Self> {
        let Members(members) = serde_json::from_str(text).ok()?;
        Some(Self {
            members,
            broken: false,
        })
    }

    /// Whether something that matters couldn't be read until now.
    pub fn is_broken(&self) -> bool {
        self.broken
    }

    /// What was read of it contradicts itself.
    pub fn breaks(&mut self) {
        self.broken = true;
    }

    /// Whether a member of this name is there, whatever it holds.
    pub fn has(&self, name: &str) -> bool {
        self.members.iter().any(|(member, _)| member == name)
    }

    /// Reads an object for display without changing whether the containing card can be approved.
    pub fn object(&self, name: &str) -> Option<Self> {
        match self.member(name) {
            Member::One(raw) => Self::read(raw),
            Member::Absent | Member::Twice => None,
        }
    }

    /// The names of the members, as they came.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.members.iter().map(|(name, _)| name.as_str())
    }

    fn member(&self, name: &str) -> Member<'a> {
        let mut found = self.members.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (None, _) => Member::Absent,
            (Some((_, raw)), None) => Member::One(raw),
            (Some(_), Some(_)) => Member::Twice,
        }
    }

    /// A member that matters. If it's there and can't be read, the object is broken. The service leaves out what it doesn't
    /// have, so null isn't the same as absent.
    pub fn take<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        self.take_with(name, |raw| serde_json::from_str(raw.get()).ok())
    }

    /// The same with a reader of one's own, which gives `None` for what it can't read.
    pub fn take_with<T>(
        &mut self,
        name: &str,
        read: impl FnOnce(&'a RawValue) -> Option<T>,
    ) -> Option<T> {
        let value = match self.member(name) {
            Member::Absent => return None,
            Member::Twice => None,
            Member::One(raw) => read(raw),
        };
        self.broken |= value.is_none();
        value
    }

    /// A member that has to be there.
    pub fn need<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        self.broken |= !self.has(name);
        self.take(name)
    }

    /// A member without which nothing is less clear. If it can't be read, it counts as absent.
    pub fn glance<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        match self.member(name) {
            Member::One(raw) => serde_json::from_str(raw.get()).ok(),
            Member::Absent | Member::Twice => None,
        }
    }

    /// A list whose entries are read one by one. The entries that can't be read are left out, and the object is broken.
    pub fn list<T>(
        &mut self,
        name: &str,
        read: impl Fn(&'a RawValue) -> Option<T>,
    ) -> Option<Vec<T>> {
        self.list_at(name, |_, entry| read(entry))
    }

    /// Retains each entry's original list position even when an earlier entry cannot be read.
    pub fn list_at<T>(
        &mut self,
        name: &str,
        read: impl Fn(usize, &'a RawValue) -> Option<T>,
    ) -> Option<Vec<T>> {
        let entries: Vec<&'a RawValue> =
            self.take_with(name, |raw| serde_json::from_str(raw.get()).ok())?;
        let count = entries.len();
        let read: Vec<T> = entries
            .into_iter()
            .enumerate()
            .filter_map(|(at, entry)| read(at, entry))
            .collect();
        self.broken |= read.len() != count;
        Some(read)
    }

    /// An object within this one. If something in it is broken, this one is, too, but what could be read is still given.
    pub fn inner<T>(
        &mut self,
        name: &str,
        read: impl FnOnce(&mut Object<'a>) -> Option<T>,
    ) -> Option<T> {
        let mut inner = self.take_with(name, Object::read)?;
        let value = read(&mut inner);
        self.broken |= inner.broken || value.is_none();
        value
    }
}

struct Members<'a>(Vec<(String, &'a RawValue)>);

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

/// Reads one entry of a list that is an object, and gives it only when nothing in it is broken.
pub fn whole<'a, T>(
    raw: &'a RawValue,
    read: impl FnOnce(&mut Object<'a>) -> Option<T>,
) -> Option<T> {
    let mut object = Object::read(raw)?;
    let value = read(&mut object)?;
    (!object.is_broken()).then_some(value)
}
