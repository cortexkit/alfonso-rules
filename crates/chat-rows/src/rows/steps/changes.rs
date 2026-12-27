//! Which rows of a list changed, as another list can apply it.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use super::{Item, Row, What};

/// One change to a list of rows. Applied in the order of its [`ChangeSet`],
/// each finds the rows it names.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A new row, right after the row keyed `after`, or at the top.
    Put {
        row: Row,
        after: Option<Arc<str>>,
        /// The row it goes on for, which had this key: the line of a stretch
        /// whose first part is another one now, or words that were streamed
        /// and whose saved copy this is. That row goes with this
        /// change, and no [`Change::Remove`] names it, so a list can keep
        /// the row where the reader looks at it.
        was: Option<Arc<str>>,
    },
    /// The row with this key, in its place.
    Replace {
        row: Row,
    },
    Remove {
        key: Arc<str>,
    },
}

/// What changed in a view's rows. The rows that went come first. The new ones
/// follow in the order they stand in the list, so that each finds the row it
/// comes after. A row that moved goes and is put again. No row's `after` is
/// one that goes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeSet {
    pub changes: Vec<Change>,
    /// How many parts of the chat were gone over to find the changes. The
    /// tests hold this, and never the time it took, to its limits.
    #[cfg(any(test, feature = "test-support"))]
    pub parts: usize,
}

impl ChangeSet {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// How many rows it names.
    #[cfg(any(test, feature = "test-support"))]
    pub fn rows(&self) -> usize {
        self.changes.len()
    }
}

/// Collects the changes of one update.
#[derive(Default)]
pub(super) struct Changing {
    gone: Vec<Arc<str>>,
    rest: Vec<Change>,
    /// New rows with the same words as one that went, by that one's key.
    same_words: HashMap<Arc<str>, Arc<str>>,
}

/// What a row says, and how. A saved copy of streamed words has another key,
/// since a runner numbers a saved reply's parts in its own way.
fn words(row: &Row) -> Option<(std::mem::Discriminant<Item>, &str)> {
    let What::Item(item) = &row.what else {
        return None;
    };
    let said = match &**item {
        Item::Said(said) | Item::Reply(said) => &said.markdown,
        Item::Commentary { text, .. } => text,
        _ => return None,
    };
    (!said.is_empty()).then(|| (std::mem::discriminant(&**item), said.as_str()))
}

impl Changing {
    /// Finds what changed between `old` and `new`, the rows of one stretch of
    /// the list before and now. Each new row comes with the key of the row
    /// before it. `redrawn` are the keys of calls whose records changed: what
    /// their rows draw changed, though the rows are equal.
    pub fn compare(
        &mut self,
        old: &[Row],
        new: Vec<(Option<Arc<str>>, Row)>,
        redrawn: &BTreeSet<Arc<str>>,
    ) {
        let places: HashMap<&str, usize> = old
            .iter()
            .enumerate()
            .map(|(at, row)| (&*row.key, at))
            .collect();
        let held: Vec<usize> = new
            .iter()
            .filter_map(|(_, row)| places.get(&*row.key).copied())
            .collect();
        let mut stays = vec![false; old.len()];
        for (at, rises) in held.iter().zip(rising(&held)) {
            if let Some(stays) = stays.get_mut(*at) {
                *stays = rises;
            }
        }
        for (row, stays) in old.iter().zip(&stays) {
            if !stays {
                self.gone.push(row.key.clone());
            }
        }
        self.pair_words(old, &new, &places);
        for (after, row) in new {
            let before = places
                .get(&*row.key)
                .filter(|at| stays.get(**at) == Some(&true))
                .and_then(|at| old.get(*at));
            match before {
                None => self.rest.push(Change::Put {
                    row,
                    after,
                    was: None,
                }),
                Some(before) if *before != row || redrawn.contains(&row.key) => self.replace(row),
                Some(_) => {}
            }
        }
    }

    /// Notes which new rows say what a row that went said, one for one and in
    /// their order. `places` says where each row of `old` stood.
    fn pair_words(
        &mut self,
        old: &[Row],
        new: &[(Option<Arc<str>>, Row)],
        places: &HashMap<&str, usize>,
    ) {
        let now: HashSet<&str> = new.iter().map(|(_, row)| &*row.key).collect();
        let mut went: HashMap<_, VecDeque<&Row>> = HashMap::new();
        for row in old.iter().filter(|row| !now.contains(&*row.key)) {
            if let Some(words) = words(row) {
                went.entry(words).or_default().push_back(row);
            }
        }
        if went.is_empty() {
            return;
        }
        for (_, row) in new {
            if !places.contains_key(&*row.key)
                && let Some(was) = words(row).and_then(|words| went.get_mut(&words)?.pop_front())
            {
                self.same_words.insert(row.key.clone(), was.key.clone());
            }
        }
    }

    pub fn replace(&mut self, row: Row) {
        self.rest.push(Change::Replace { row });
    }

    /// The changes, where the row keyed by each key in `goes_on` stands for
    /// the one with the key beside it, and one with the words of a row that
    /// went stands for that. Only a new row can stand for one, and only for
    /// one that went.
    pub fn done(mut self, goes_on: &HashMap<Arc<str>, Arc<str>>) -> Vec<Change> {
        if !goes_on.is_empty() || !self.same_words.is_empty() {
            let gone: HashSet<Arc<str>> = self.gone.iter().cloned().collect();
            let mut stood_for = HashSet::new();
            for change in &mut self.rest {
                if let Change::Put { row, was, .. } = change
                    && let Some(old) = goes_on
                        .get(&row.key)
                        .or_else(|| self.same_words.get(&row.key))
                        .filter(|old| gone.contains(*old) && !stood_for.contains(*old))
                {
                    *was = Some(old.clone());
                    stood_for.insert(old.clone());
                }
            }
            self.gone.retain(|key| !stood_for.contains(key));
        }
        let gone = self.gone.into_iter().map(|key| Change::Remove { key });
        gone.chain(self.rest).collect()
    }
}

/// Which of `places` can stay when the others move, for as many as possible
/// to stay: the longest run of them that only rises.
pub(super) fn rising<T: Ord + Copy>(places: &[T]) -> Vec<bool> {
    // The end of the best run of each length so far, and what each place
    // follows in its best run.
    let mut ends: Vec<usize> = Vec::new();
    let mut follows: Vec<Option<usize>> = Vec::with_capacity(places.len());
    for (at, place) in places.iter().enumerate() {
        let length = ends.partition_point(|end| places.get(*end).is_some_and(|end| end < place));
        follows.push(
            length
                .checked_sub(1)
                .and_then(|before| ends.get(before).copied()),
        );
        if let Some(end) = ends.get_mut(length) {
            *end = at;
        } else {
            ends.push(at);
        }
    }
    let mut stays = vec![false; places.len()];
    let mut next = ends.last().copied();
    while let Some(at) = next
        && let Some(stays) = stays.get_mut(at)
    {
        *stays = true;
        next = follows.get(at).copied().flatten();
    }
    stays
}
