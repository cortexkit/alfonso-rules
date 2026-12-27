//! Whether a list only got more words since somebody last went over it.
//!
//! While a reply is written, new words come up to thirty times a second, and in a
//! long chat going over all entries for each of them would cost most of a
//! frame. [`Saw`] remembers enough of the list to tell that nothing else
//! happened. Then only the texts that grew have to be looked at.
//!
//! It says so rather too seldom than too often: whoever isn't told goes over
//! the whole list, which is always right.

use std::collections::HashMap;

use occipital_chat_list::{Entry, Held, Kind, Run, State};

/// What somebody saw when they last went over the whole list.
#[derive(Debug)]
pub(super) struct Saw {
    /// [`Held::arrangement`] and [`Held::changes`] at that time. The second goes
    /// on with the words that were taken in since.
    arrangement: u64,
    changes: u64,
    /// The texts that were being written, by their names, without their words.
    open: HashMap<String, Entry>,
}

impl Saw {
    /// `runs` are all that whoever asks draws from.
    pub(super) fn of<'r, 'a: 'r>(
        held: &Held,
        runs: impl Iterator<Item = &'r Run<'a>> + Clone,
    ) -> Self {
        let writing = |old: bool| {
            let runs = runs.clone().filter(move |run| run.old == old);
            let entries = runs.flat_map(|run| {
                super::cost::visits(run.entries.len());
                run.entries.iter().copied()
            });
            entries.filter(|entry| entry.state == State::Writing)
        };
        let mut open: HashMap<String, Entry> = writing(false)
            .filter(|entry| may_only_grow(entry))
            .map(|entry| (entry.id.clone(), without_words(entry)))
            .collect();
        // The pace takes a text in an old run for finished, so that words which
        // still come there are more than words to it. The same entry can be in an
        // old run of one view and in a fresh one of the other.
        for entry in writing(true) {
            open.remove(&entry.id);
        }
        Self {
            arrangement: held.arrangement(),
            changes: held.changes(),
            open,
        }
    }

    /// The entries that look different since the last time this was asked, in
    /// the order of the list, if each of them differs in its words alone. After
    /// `None` the whole list has to be gone over, and this made anew.
    pub(super) fn grown<'h>(&mut self, held: &'h Held) -> Option<Vec<&'h Entry>> {
        if held.arrangement() != self.arrangement {
            return None;
        }
        let names = held.changed_since(self.changes)?;
        let only_grew = |id: &str| {
            let entry = held.entry(id)?;
            let is_same = *self.open.get(id)? == without_words(entry);
            is_same.then_some(entry)
        };
        let mut grown: Vec<&Entry> = names.into_iter().map(only_grew).collect::<Option<_>>()?;
        grown.sort_by(|a, b| (&a.place, &a.id).cmp(&(&b.place, &b.id)));
        self.changes = held.changes();
        Some(grown)
    }
}

/// Whether nothing beside the words of an entry can tell that it changed. A
/// call that is told anew can have another record beside it, and a text that is
/// held only in part is drawn again whenever it is told anew.
fn may_only_grow(entry: &Entry) -> bool {
    entry.kind != Kind::Call && !entry.content.contains_key("length")
}

/// The entry as it was before anything was written in it, to compare all its
/// other members, also those that a later version of the list adds. Its version
/// isn't one of them: it rises with every word.
fn without_words(entry: &Entry) -> Entry {
    let mut entry = entry.clone();
    entry.rev = 0;
    entry.content.remove("text");
    entry
}

#[cfg(test)]
#[path = "../../tests/unit/list/grown/tests.rs"]
mod tests;
