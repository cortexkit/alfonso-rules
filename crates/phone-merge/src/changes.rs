//! What has changed between two lists.

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

/// A row that is known by a key.
pub trait Keyed {
    /// The type of the key.
    type Key: Clone + Debug + Eq + Hash;

    /// What the row is known by. No two rows of a list have the same key.
    fn key(&self) -> &Self::Key;
}

/// One step from an old list to a new one. The steps are done one after the other, in their order.
#[derive(Clone, Debug, PartialEq)]
pub enum Change<R: Keyed> {
    /// Take out the row with this key.
    Remove(R::Key),
    /// Put a row in, right behind the one with the key `after`, or at the beginning. A row that has only moved is
    /// taken out and put in again.
    Put {
        /// The row it comes behind.
        after: Option<R::Key>,
        /// The row.
        row: R,
    },
    /// The row with the same key has new content and stays where it is.
    Replace(R),
}

/// The steps that turn `before` into `after`. Two equal lists give none.
///
/// One row that comes, goes, moves or changes gives one step, or two for a move, however long the list is. For larger
/// differences the result is right, but not always the shortest.
pub fn changes<R: Keyed + PartialEq + Clone>(before: &[R], after: &[R]) -> Vec<Change<R>> {
    changes_counting_work(before, after).0
}

/// [`changes`], together with the number of rows whose content it compared. Only for tests that count them.
#[doc(hidden)]
pub fn changes_counting_work<R: Keyed + PartialEq + Clone>(
    before: &[R],
    after: &[R],
) -> (Vec<Change<R>>, u64) {
    let mut compared = 0;
    // Lists mostly agree at both ends, and then only the part between needs the maps.
    let head = before
        .iter()
        .zip(after)
        .take_while(|(old, new)| old.key() == new.key())
        .count();
    let ends = before[head..].iter().rev().zip(after[head..].iter().rev());
    let tail = ends.take_while(|(old, new)| old.key() == new.key()).count();
    let old = &before[head..before.len() - tail];
    let new = &after[head..after.len() - tail];
    let stays = rows_that_stay(old, new);

    let mut steps = Vec::new();
    let mut kept = vec![false; old.len()];
    for from in stays.iter().flatten() {
        kept[*from] = true;
    }
    steps.extend(
        old.iter()
            .zip(&kept)
            .filter(|(_, kept)| !**kept)
            .map(|(row, _)| Change::Remove(row.key().clone())),
    );
    for (index, row) in after.iter().enumerate() {
        let last = if index < head {
            Some(&before[index])
        } else if index >= after.len() - tail {
            Some(&before[before.len() - (after.len() - index)])
        } else {
            stays[index - head].map(|from| &old[from])
        };
        compared += u64::from(last.is_some());
        match last {
            Some(last) if last == row => {}
            Some(_) => steps.push(Change::Replace(row.clone())),
            None => {
                let after = index
                    .checked_sub(1)
                    .map(|previous| after[previous].key().clone());
                steps.push(Change::Put {
                    after,
                    row: row.clone(),
                });
            }
        }
    }
    (steps, compared)
}

/// For each new row its place in the old list, if it can stay there while the others are taken out and put in.
///
/// Both lists are walked at once. Where they differ, the row that has the longer way to go is the one that moved. So one
/// row that jumps over many others is one move, in either direction.
fn rows_that_stay<R: Keyed>(old: &[R], new: &[R]) -> Vec<Option<usize>> {
    let mut stays = vec![None; new.len()];
    if old.is_empty() || new.is_empty() {
        return stays;
    }
    let places = |rows: &[R]| -> HashMap<R::Key, usize> {
        rows.iter()
            .enumerate()
            .map(|(index, row)| (row.key().clone(), index))
            .collect()
    };
    let (in_old, in_new) = (places(old), places(new));
    let (mut from, mut to) = (0, 0);
    while from < old.len() && to < new.len() {
        if old[from].key() == new[to].key() {
            stays[to] = Some(from);
            from += 1;
            to += 1;
            continue;
        }
        // A partner that lies behind has been passed already, so that row counts as moved.
        let way_forward = in_new
            .get(old[from].key())
            .and_then(|place| place.checked_sub(to));
        let way_back = in_old
            .get(new[to].key())
            .and_then(|place| place.checked_sub(from));
        match (way_forward, way_back) {
            (None, _) => from += 1,
            (_, None) => to += 1,
            (Some(forward), Some(back)) if forward > back => from += 1,
            _ => to += 1,
        }
    }
    stays
}
