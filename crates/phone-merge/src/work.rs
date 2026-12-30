//! Counts how many entries a merge looks at. A time limit in a test depends on the computer; a count doesn't.

use std::cell::Cell;

/// The number of entries that were looked at so far.
#[derive(Default)]
pub(crate) struct Work(Cell<u64>);

impl Work {
    /// Passes the entries on and counts each one.
    pub(crate) fn each<'w, I: IntoIterator>(
        &'w self,
        entries: I,
    ) -> impl Iterator<Item = I::Item> + use<'w, I> {
        entries.into_iter().inspect(|_| self.one())
    }

    /// Counts one look at an entry.
    pub(crate) fn one(&self) {
        self.0.set(self.0.get() + 1);
    }

    pub(crate) fn total(&self) -> u64 {
        self.0.get()
    }
}
