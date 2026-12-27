//! A list of a chat's rows as a screen holds it: kept by applying
//! [`ChangeSet`]s, with what drawing a row needs beside the row itself.
//!
//! A screen's list of thousands of rows draws again only the ones it is told
//! of. So each row here has a number that goes up whenever the row has to be
//! drawn again ([`Held::revision`]), and a name that stays while the row
//! does ([`Held::name`]).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::changes::Changing;
use super::{Above, Change, ChangeSet, Row, View, What};
use crate::rows::items::{Entry, Notice};

/// One row of a [`List`].
#[derive(Clone, Debug)]
pub struct Held {
    pub row: Row,
    /// What a screen's list knows this row by. No other row has it. A row
    /// that goes on for another one ([`Change::Put`]'s `was`) keeps that
    /// one's name, so that the list keeps its place where the reader looks.
    /// Otherwise it is the row's key, or the key and a number while another
    /// row has that name.
    pub name: Arc<str>,
    /// Goes up whenever the row has to be drawn again: for its own change,
    /// for one of `beside`, and for one of the notices that came with it.
    /// No two rows of a list ever have the same.
    pub revision: u64,
    pub beside: Beside,
}

impl Held {
    /// The language and stable name of the row for a drawing or measurement cache.
    /// Use the revision or other content checks to reject measurements of changed rows.
    pub fn drawing_key(&self) -> (chat_words::Language, &str) {
        (self.row.language, &self.name)
    }
}

/// What a row draws of the rows around it.
///
/// Settings can keep what came with a result short: then it is a sign on its
/// call's row and draws nothing of its own. So this says of a block's edges
/// both where they are with its notices and where they are without them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    /// The next row goes on in the same block.
    pub goes_on: bool,
    /// Nothing but notices, or nothing, is above it in its block. Said of a
    /// notice only when it begins the block.
    pub first: bool,
    /// Nothing but notices, or nothing, is under it in its block. Said of a
    /// notice only when it begins the block, which then holds no other thing.
    pub last: bool,
    /// The row is a call, and so is the entry above it in its block, the
    /// notices between them aside.
    pub under_a_call: bool,
    /// How many of the rows right under a call are the notices that came
    /// with its result.
    pub came: usize,
}

/// What [`List::apply`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Names came, went or moved. A change inside a row is none of these.
    pub order: bool,
    /// The places of the rows that have to be drawn again, from the top.
    pub redrawn: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct List {
    rows: Vec<Held>,
    /// Where each row is, by its key.
    places: HashMap<Arc<str>, usize>,
    /// The key of the row that has each name.
    names: HashMap<Arc<str>, Arc<str>>,
    /// How many rows don't go on in the block of the one above.
    blocks: usize,
    /// The last revision given to a row.
    revision: u64,
    order: u64,
}

impl List {
    /// Does what `changes` says. It costs the rows it names and the ones
    /// after the first that is new or goes, which at a chat's end are few.
    pub fn apply(&mut self, changes: ChangeSet) -> Applied {
        self.take(changes.changes)
    }

    fn take(&mut self, changes: Vec<Change>) -> Applied {
        let before = self.revision;
        let mut puts = Vec::new();
        let mut gone = HashSet::new();
        let mut redrawn = BTreeSet::new();
        for change in changes {
            match change {
                Change::Replace { row } => {
                    let Some(at) = self.place(&row.key) else {
                        continue;
                    };
                    let began = !self.goes_on_at(at);
                    let Some(held) = self.rows.get_mut(at) else {
                        continue;
                    };
                    self.blocks -= usize::from(began);
                    held.row = row;
                    self.blocks += usize::from(!self.goes_on_at(at));
                    self.redraw_at(at);
                    redrawn.insert(at);
                }
                Change::Remove { key } => {
                    gone.insert(key);
                }
                Change::Put { row, after, was } => {
                    gone.extend(was.clone());
                    puts.push((row, after, was));
                }
            }
        }
        let mut near = BTreeSet::new();
        let mut order = false;
        if !(puts.is_empty() && gone.is_empty()) {
            let from = self.first_change(&puts, &gone);
            order = self.lay(from, puts, &gone, &mut near);
            // The rows from there on have other places now. The new and the
            // replaced ones are known by their revision.
            redrawn.retain(|at| *at < from);
            let laid = self.rows.iter().enumerate().skip(from);
            redrawn.extend(
                laid.filter(|(_, held)| held.revision > before)
                    .map(|(at, _)| at),
            );
        }
        near.extend(&redrawn);
        self.meet_neighbors(near, &mut redrawn);
        if order {
            self.order += 1;
        }
        Applied {
            order,
            redrawn: redrawn.into_iter().collect(),
        }
    }

    /// Shows the rows of `view` in place of the ones it has. For a list
    /// whose view was made anew: the rows that are the same stay as they are.
    pub fn show(&mut self, view: &View) -> Applied {
        let old: Vec<Row> = self.rows.iter().map(|held| held.row.clone()).collect();
        let mut above = None;
        let new = view
            .rows()
            .map(|row| (above.replace(row.key.clone()), row.clone()))
            .collect();
        let mut changing = Changing::default();
        changing.compare(&old, new, &BTreeSet::new());
        self.take(changing.done(&HashMap::new()))
    }

    /// The row with this key has to be drawn again for a reason the chat
    /// doesn't know, such as a piece of thinking the person opened.
    pub fn redraw(&mut self, key: &str) {
        if let Some(at) = self.place(key) {
            self.redraw_at(at);
        }
    }

    pub fn get(&self, at: usize) -> Option<&Held> {
        self.rows.get(at)
    }

    /// Where the row with this key is.
    pub fn place(&self, key: &str) -> Option<usize> {
        self.places.get(key).copied()
    }

    /// The row with this key.
    pub fn row(&self, key: &str) -> Option<&Held> {
        self.get(self.place(key)?)
    }

    /// The row with this name.
    pub fn named(&self, name: &str) -> Option<usize> {
        self.place(self.names.get(name)?)
    }

    /// All rows, top to bottom.
    pub fn rows(&self) -> &[Held] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// How many rows the list has when each block counts as one.
    pub fn blocks(&self) -> usize {
        self.blocks
    }

    /// Goes up when names came, went or moved. Not for a change inside a row.
    pub fn order(&self) -> u64 {
        self.order
    }

    /// The first row of the block the row at `at` is in: itself, unless it
    /// goes on in one.
    pub fn block_start(&self, at: usize) -> usize {
        let mut at = at;
        while at > 0 && self.goes_on_at(at) {
            at -= 1;
        }
        at
    }

    /// The end of the block the row at `at` is in: the first row after it
    /// that isn't part of it.
    pub fn block_end(&self, at: usize) -> usize {
        let mut end = at + 1;
        while self.goes_on_at(end) {
            end += 1;
        }
        end.min(self.rows.len())
    }

    /// The notices that came with the result of the call at `at`.
    pub fn came(&self, at: usize) -> impl Iterator<Item = &Notice> {
        let came = self.get(at).map_or(0, |held| held.beside.came);
        self.rows
            .iter()
            .skip(at + 1)
            .take(came)
            .filter_map(|held| notice(&held.row))
    }

    fn redraw_at(&mut self, at: usize) {
        if let Some(row) = self.rows.get_mut(at) {
            self.revision += 1;
            row.revision = self.revision;
        }
    }

    /// The first place that has another row after the changes.
    fn first_change(&self, puts: &[Put], gone: &HashSet<Arc<str>>) -> usize {
        let gone = gone.iter().filter_map(|key| self.place(key));
        let new = puts.iter().filter_map(|(_, after, _)| match after {
            None => Some(0),
            // The row it comes after can be new itself, and is then counted.
            Some(after) => self.place(after).map(|at| at + 1),
        });
        gone.chain(new).min().unwrap_or(self.rows.len())
    }

    /// Lays the rows from `from` on again, without the ones in `gone` and
    /// with the new ones. Each place where other rows meet now goes into
    /// `near`. Says whether the names or their order changed.
    fn lay(
        &mut self,
        from: usize,
        puts: Vec<Put>,
        gone: &HashSet<Arc<str>>,
        near: &mut BTreeSet<usize>,
    ) -> bool {
        let old = self.rows.split_off(from);
        let begins = |rows: &[Held]| {
            let begin = |held: &&Held| held.row.above != Above::SameBlock;
            rows.iter().filter(begin).count()
        };
        self.blocks -= begins(&old);
        let old_names: Vec<Arc<str>> = old.iter().map(|held| held.name.clone()).collect();
        // The names of the rows that go, for the rows that take them on.
        let mut left: HashMap<Arc<str>, Arc<str>> = HashMap::new();
        for held in &old {
            if gone.contains(&held.row.key) {
                self.places.remove(&held.row.key);
                left.insert(held.row.key.clone(), held.name.clone());
            }
        }
        // A name is free for a new row only once it is known that no row
        // goes on under it.
        let kept: Vec<Option<Arc<str>>> = puts
            .iter()
            .map(|(row, _, was)| left.remove(was.as_ref().unwrap_or(&row.key)))
            .collect();
        for name in left.values() {
            self.names.remove(name);
        }
        let mut after: HashMap<Option<Arc<str>>, Held> = HashMap::with_capacity(puts.len());
        for ((row, above, _), name) in puts.into_iter().zip(kept) {
            let name = name.unwrap_or_else(|| self.new_name(&row.key));
            self.names.insert(name.clone(), row.key.clone());
            self.revision += 1;
            after.insert(
                above,
                Held {
                    row,
                    name,
                    revision: self.revision,
                    beside: Beside::default(),
                },
            );
        }

        let last = self.rows.last().map(|held| held.row.key.clone());
        self.put_after(last, &mut after);
        for held in old {
            if gone.contains(&held.row.key) {
                near.insert(self.rows.len());
                continue;
            }
            let key = held.row.key.clone();
            self.rows.push(held);
            self.put_after(Some(key), &mut after);
        }
        // A row that names a missing predecessor has no place in the list.
        for (at, held) in self.rows.iter().enumerate().skip(from) {
            match self.places.get_mut(&held.row.key) {
                Some(place) => *place = at,
                None => {
                    self.places.insert(held.row.key.clone(), at);
                }
            }
        }
        let changed = self.rows.get(from..).unwrap_or_default();
        self.blocks += begins(changed);
        let names = changed.iter().map(|held| &held.name);
        !names.eq(&old_names)
    }

    /// The new row that comes after this one, the one that comes after that,
    /// and so on.
    fn put_after(&mut self, key: Option<Arc<str>>, after: &mut HashMap<Option<Arc<str>>, Held>) {
        let mut key = key;
        while let Some(held) = after.remove(&key) {
            key = Some(held.row.key.clone());
            self.rows.push(held);
        }
    }

    /// A name for a new row that no other one has.
    fn new_name(&self, key: &Arc<str>) -> Arc<str> {
        let mut name = key.clone();
        let mut number = 2;
        while self.names.contains_key(&name) {
            name = format!("{key}~{number}").into();
            number += 1;
        }
        name
    }

    /// Works out [`Beside`] again for the rows at `near` and the ones that
    /// draw something of them. The ones that have to be drawn again for it
    /// join `redrawn`.
    fn meet_neighbors(&mut self, near: BTreeSet<usize>, redrawn: &mut BTreeSet<usize>) {
        let mut stale = BTreeSet::new();
        // A run of notices is gone over once, however many of them changed.
        let mut run = 0;
        for at in near {
            stale.insert(at.saturating_sub(1));
            stale.insert(at);
            stale.insert(at + 1);
            // What came with a call is drawn by the call, and each entry
            // looks past the notices beside it.
            for at in [at.saturating_sub(1), at, at + 1] {
                if at < run || !self.is_notice(at) {
                    continue;
                }
                let start = self.notices_start(at);
                run = self.notices_end(at);
                stale.insert(run);
                stale.insert(if self.goes_on_at(start) {
                    start - 1
                } else {
                    start
                });
            }
        }
        for at in stale {
            if self.rows.get(at).is_none() {
                continue;
            }
            let beside = self.beside(at);
            let Some(row) = self.rows.get_mut(at) else {
                continue;
            };
            let changed =
                beside != row.beside || (at + 1..=at + beside.came).any(|at| redrawn.contains(&at));
            row.beside = beside;
            if changed && redrawn.insert(at) {
                self.redraw_at(at);
            }
        }
    }

    fn beside(&self, at: usize) -> Beside {
        let call = self.is_call(at);
        // The first of the notices right above it, and the first row that is
        // none after the ones right under it.
        let start = self.notices_start(at);
        let end = self.notices_end(at);
        let looks_past = !self.is_notice(at) || !self.goes_on_at(at);
        Beside {
            goes_on: self.goes_on_at(at + 1),
            first: looks_past && !self.goes_on_at(start),
            last: looks_past && !self.goes_on_at(end),
            under_a_call: call && self.goes_on_at(start) && self.is_call(start - 1),
            came: if call { end - (at + 1) } else { 0 },
        }
    }

    /// Whether the row at `at` goes on in the block of the one above it.
    fn goes_on_at(&self, at: usize) -> bool {
        self.rows
            .get(at)
            .is_some_and(|held| held.row.above == Above::SameBlock)
    }

    /// The first of the notices that stand right above the row at `at`, in
    /// its block and with none between them. The row itself without any.
    fn notices_start(&self, at: usize) -> usize {
        let mut start = at;
        while start > 0 && self.goes_on_at(start) && self.is_notice(start - 1) {
            start -= 1;
        }
        start
    }

    /// The first row after the one at `at` and the notices that go on in its
    /// block right under it.
    fn notices_end(&self, at: usize) -> usize {
        let mut end = at + 1;
        while self.goes_on_at(end) && self.is_notice(end) {
            end += 1;
        }
        end
    }

    fn is_call(&self, at: usize) -> bool {
        let entry = self.rows.get(at).map(|held| &held.row.what);
        matches!(entry, Some(What::Entry(entry)) if matches!(**entry, Entry::Call(_)))
    }

    fn is_notice(&self, at: usize) -> bool {
        self.rows
            .get(at)
            .is_some_and(|held| notice(&held.row).is_some())
    }
}

/// A new row, the key of the one it comes after, and the one it goes on for.
type Put = (Row, Option<Arc<str>>, Option<Arc<str>>);

fn notice(row: &Row) -> Option<&Notice> {
    match &row.what {
        What::Entry(entry) => match &**entry {
            Entry::Notice(notice) => Some(notice),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/rows/steps/list/tests.rs"]
pub(super) mod tests;
