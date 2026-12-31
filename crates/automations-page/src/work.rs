//! Counts what is done, for the tests: a count says the same on every computer, and a time doesn't.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// How much was done since the [`Automations`](crate::Automations) were made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How many texts were folded, so that capitals and accents don't count.
    pub folded: u64,
    /// How often two rows were compared to put them in order.
    pub compared: u64,
    /// How many automations were looked at to answer.
    pub looked_at: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Counter {
    folded: AtomicU64,
    compared: AtomicU64,
    looked_at: AtomicU64,
}

impl Counter {
    pub(crate) fn folded(&self) {
        self.folded.fetch_add(1, Relaxed);
    }

    pub(crate) fn compared(&self) {
        self.compared.fetch_add(1, Relaxed);
    }

    pub(crate) fn looked_at(&self, count: usize) {
        self.looked_at.fetch_add(count as u64, Relaxed);
    }

    pub(crate) fn so_far(&self) -> Work {
        Work {
            folded: self.folded.load(Relaxed),
            compared: self.compared.load(Relaxed),
            looked_at: self.looked_at.load(Relaxed),
        }
    }
}
