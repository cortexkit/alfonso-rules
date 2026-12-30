//! Reads JSON and keeps what isn't clear in it, with the place where it stands.
//!
//! A review with something strange in it is still worth showing: it says what somebody wanted to install. But nobody may say yes
//! to it, because the strange part might be what they had to know. So nothing here stops at a mistake. It's noted, and the rest is
//! read on.

use std::cell::RefCell;
use std::collections::BTreeSet;

use phone_approval::hidden::{is_blank, is_faithful};
use phone_approval::raw::Object;
use phone_approval::unseen::{line, paragraphs};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

use crate::review::Prose;

/// Something in a review that takes the yes away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flaw {
    /// Where it stands, such as `packages[1].publisher.scope`. It's made of names and never of what stands there.
    pub place: String,
    /// What is wrong with it.
    pub wrong: Wrong,
}

/// What is wrong at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// This version doesn't know the member, or the word that stands there where only a few can. A newer one may.
    NotKnown {
        /// The word. `None` for a member.
        word: Option<String>,
    },
    /// It isn't there, is there twice, or isn't of the kind that it has to be.
    NotReadable,
    /// It says something else than another place in the same review.
    Contradicts,
    /// It gives access or names something, and holds a character that nobody can see.
    Hidden,
}

/// All that was found while one answer was read.
#[derive(Debug, Default)]
pub(crate) struct Notes(RefCell<Vec<Flaw>>);

impl Notes {
    pub fn add(&self, place: impl Into<String>, wrong: Wrong) {
        let place = place.into();
        self.0.borrow_mut().push(Flaw { place, wrong });
    }

    pub fn into_flaws(self) -> Vec<Flaw> {
        self.0.into_inner()
    }
}

/// One object, with the members that it may have.
pub(crate) struct Reader<'a, 'n> {
    object: Object<'a>,
    place: String,
    pub notes: &'n Notes,
}

impl<'a, 'n> Reader<'a, 'n> {
    /// Notes every member that isn't among the `known` ones. `None` if it's no object.
    pub fn of(raw: &'a RawValue, place: String, known: &[&str], notes: &'n Notes) -> Option<Self> {
        let Some(object) = Object::read(raw) else {
            notes.add(place, Wrong::NotReadable);
            return None;
        };
        let reader = Self {
            object,
            place,
            notes,
        };
        let mut seen = BTreeSet::new();
        for name in reader.object.names() {
            if !known.contains(&name) {
                notes.add(reader.place(&line(name)), Wrong::NotKnown { word: None });
            } else if !seen.insert(name) {
                notes.add(reader.place(name), Wrong::NotReadable);
            }
        }
        Some(reader)
    }

    /// The place of a member.
    pub fn place(&self, name: &str) -> String {
        match self.place.is_empty() {
            true => name.to_owned(),
            false => format!("{}.{name}", self.place),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.object.has(name)
    }

    pub fn is_null(&mut self, name: &str) -> bool {
        self.raw(name).is_some_and(|raw| raw.get() == "null")
    }

    pub fn wrong(&self, name: &str, wrong: Wrong) {
        self.notes.add(self.place(name), wrong);
    }

    pub fn contradicts(&self, name: &str) {
        self.wrong(name, Wrong::Contradicts);
    }

    /// `None` if it isn't there. One that is there twice was noted already.
    pub fn raw(&mut self, name: &str) -> Option<&'a RawValue> {
        self.object.take_with(name, Some)
    }

    /// A member that can be left out. The service never writes null for that.
    pub fn maybe<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        let raw = self.raw(name)?;
        let value = serde_json::from_str(raw.get()).ok();
        if value.is_none() {
            self.wrong(name, Wrong::NotReadable);
        }
        value
    }

    fn must_be_there(&self, name: &str) {
        if !self.has(name) {
            self.wrong(name, Wrong::NotReadable);
        }
    }

    pub fn need<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        self.must_be_there(name);
        self.maybe(name)
    }

    /// A list that has to be there. `read` gets each entry with its place, and an entry without a value is left out.
    pub fn list<T>(
        &mut self,
        name: &str,
        read: impl FnMut(&'a RawValue, String) -> Option<T>,
    ) -> Vec<T> {
        self.must_be_there(name);
        self.maybe_list(name, read).unwrap_or_default()
    }

    pub fn maybe_list<T>(
        &mut self,
        name: &str,
        mut read: impl FnMut(&'a RawValue, String) -> Option<T>,
    ) -> Option<Vec<T>> {
        let raw = self.raw(name)?;
        let Ok(entries) = serde_json::from_str::<Vec<&'a RawValue>>(raw.get()) else {
            self.wrong(name, Wrong::NotReadable);
            return None;
        };
        let place = self.place(name);
        let entries = entries.into_iter().enumerate();
        Some(
            entries
                .filter_map(|(at, raw)| read(raw, format!("{place}[{at}]")))
                .collect(),
        )
    }

    /// An object that has to be there.
    pub fn inner(&mut self, name: &str, known: &[&str]) -> Option<Reader<'a, 'n>> {
        self.must_be_there(name);
        let raw = self.raw(name)?;
        Reader::of(raw, self.place(name), known, self.notes)
    }

    /// One of a few words. Another one is noted and still goes to the page.
    pub fn word<T>(
        &mut self,
        name: &str,
        known: impl FnOnce(&str) -> Option<T>,
        other: impl FnOnce(String) -> T,
    ) -> Option<T> {
        let word: String = self.need(name)?;
        Some(known(&word).unwrap_or_else(|| {
            let word = line(&word);
            let noted = Some(word.clone());
            self.wrong(name, Wrong::NotKnown { word: noted });
            other(word)
        }))
    }

    /// The name of a package or a version. Both are made of plain letters, so that two of them never only look the same.
    pub fn plain(&mut self, name: &str) -> Option<String> {
        let text: String = self.need(name)?;
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_graphic()) {
            self.wrong(name, Wrong::NotReadable);
            return None;
        }
        Some(text)
    }

    /// A SHA-256 in small hex digits.
    pub fn digest(&mut self, name: &str) -> Option<String> {
        let text: String = self.need(name)?;
        let is_hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if text.len() != 64 || !text.bytes().all(is_hex) {
            self.wrong(name, Wrong::NotReadable);
            return None;
        }
        Some(text)
    }

    /// Words that name something or say what it may do. They have to be visible for what they are.
    pub fn exact(&mut self, name: &str) -> Option<String> {
        let text: String = self.need(name)?;
        exact(&text, self.place(name), self.notes)
    }

    /// The same, but nothing at all is fine, too.
    pub fn exact_or_empty(&mut self, name: &str) -> Option<String> {
        let text: String = self.need(name)?;
        match text.is_empty() {
            true => Some(text),
            false => exact(&text, self.place(name), self.notes),
        }
    }

    pub fn maybe_exact(&mut self, name: &str) -> Option<String> {
        self.has(name).then(|| self.exact(name)).flatten()
    }

    /// A list of such words.
    pub fn exacts(&mut self, name: &str) -> Vec<String> {
        let notes = self.notes;
        self.list(name, |raw, place| {
            let Ok(text) = serde_json::from_str::<String>(raw.get()) else {
                notes.add(place, Wrong::NotReadable);
                return None;
            };
            exact(&text, place, notes)
        })
    }

    /// A heading or a title: one line of prose.
    pub fn label(&mut self, name: &str) -> Option<String> {
        let text: String = self.need(name)?;
        if is_blank(&text) {
            self.wrong(name, Wrong::NotReadable);
            return None;
        }
        Some(line(&text))
    }

    pub fn maybe_label(&mut self, name: &str) -> Option<String> {
        self.has(name).then(|| self.label(name)).flatten()
    }

    /// Words of an author. They can be empty.
    pub fn prose(&mut self, name: &str) -> Option<Prose> {
        self.need::<String>(name).map(|text| prose(&text))
    }

    pub fn maybe_prose(&mut self, name: &str) -> Option<Prose> {
        self.maybe::<String>(name).map(|text| prose(&text))
    }

    /// Words that have to be there, or null.
    pub fn prose_or_null(&mut self, name: &str) -> Option<Prose> {
        if self.is_null(name) {
            return None;
        }
        self.prose(name)
    }

    pub fn proses(&mut self, name: &str) -> Vec<Prose> {
        let notes = self.notes;
        self.list(name, |raw, place| {
            let text: Option<String> = serde_json::from_str(raw.get()).ok();
            if text.is_none() {
                notes.add(place, Wrong::NotReadable);
            }
            text.map(|text| prose(&text))
        })
    }
}

fn exact(text: &str, place: String, notes: &Notes) -> Option<String> {
    if is_blank(text) {
        notes.add(place, Wrong::NotReadable);
        return None;
    }
    if !is_faithful(text, false) {
        notes.add(place, Wrong::Hidden);
        return Some(line(text));
    }
    Some(text.to_owned())
}

/// The text with every character that nobody can see as its code.
pub(crate) fn prose(text: &str) -> Prose {
    Prose {
        paragraphs: paragraphs(text),
    }
}

/// Notes everything that is there more than once.
pub(crate) fn each_once<T: Ord>(
    things: impl IntoIterator<Item = T>,
    place: &str,
    notes: &Notes,
) -> bool {
    let mut seen = BTreeSet::new();
    let is_sound = things.into_iter().all(|thing| seen.insert(thing));
    if !is_sound {
        notes.add(place, Wrong::Contradicts);
    }
    is_sound
}
