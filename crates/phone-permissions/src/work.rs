//! Counts what is looked at, for the tests: a count says the same on every computer, and a time doesn't.

use std::cell::Cell;

/// How much was done since the object was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How often two rows were compared, to join them or to put them in order.
    pub compared: u64,
    /// How many rows a search looked at.
    pub searched: u64,
    /// How many rows were looked at to find those that keep others from counting.
    pub linked: u64,
    /// How many rows were made for the screen.
    pub made: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Counter(Cell<Work>);

impl Counter {
    pub(crate) fn count(&self, what: impl FnOnce(&mut Work)) {
        let mut work = self.0.get();
        what(&mut work);
        self.0.set(work);
    }

    pub(crate) fn total(&self) -> Work {
        self.0.get()
    }
}
