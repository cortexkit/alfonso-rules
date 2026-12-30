//! A computer that has just started. It answers before all its parts are there, says so, and the parts that are missing then
//! aren't even named. Here is since when it's so, and when it's read again by itself.

use phone_merge::{Millis, Now};

/// How long after an answer the next reading comes by itself, one after the other. A computer needs seconds to start its parts,
/// and one that never gets one of them up must not be asked every few seconds for hours.
const WAITS: [Millis; 5] = [5_000, 10_000, 20_000, 40_000, 60_000];

/// After this time nobody says any more that the computer is starting.
const LONG: Millis = 5 * 60_000;

/// It exists as long as the newest list of a computer isn't all there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Starting {
    /// The time of day of the first such list, for the disk.
    pub since: Millis,
    /// The same moment on the clock that nobody can set. `None` for a list from the disk until a reading has ended.
    since_steady: Option<Millis>,
    /// It takes too long to be called a start.
    pub takes_long: bool,
    /// When it's read again by itself, on the steady clock.
    reads_at: Option<Millis>,
    /// How many of [`WAITS`] are over or running.
    waits: usize,
}

impl Starting {
    /// The first answer of this kind has come.
    pub fn new(now: Now) -> Self {
        let mut new = Self {
            since: now.real,
            since_steady: Some(now.steady),
            takes_long: false,
            reads_at: None,
            waits: 0,
        };
        new.was_read(now);
        new
    }

    /// It was so when the app ended.
    pub fn restored(since: Millis, checked_at: Millis) -> Self {
        Self {
            since,
            since_steady: None,
            takes_long: checked_at.saturating_sub(since) >= LONG,
            reads_at: None,
            waits: 0,
        }
    }

    /// A reading has ended, with an answer or without one. One that comes for another reason before the time doesn't move the
    /// next one, so many of them can't keep it from coming.
    pub fn was_read(&mut self, now: Now) {
        self.since_steady.get_or_insert_with(|| {
            // Somebody can have set the clock back since then.
            let ago = now.real.saturating_sub(self.since).max(0);
            now.steady.saturating_sub(ago)
        });
        self.look(now.steady);
        if self.reads_at.is_none_or(|at| at <= now.steady) {
            let last = WAITS.len() - 1;
            let wait = WAITS.get(self.waits.min(last)).copied().unwrap_or(LONG);
            self.reads_at = Some(now.steady.saturating_add(wait));
            self.waits = (self.waits + 1).min(last);
        }
    }

    /// Looks at the clock. Returns whether something else is said now.
    pub fn look(&mut self, steady: Millis) -> bool {
        let is_over = self.long_at().is_some_and(|at| at <= steady);
        let is_new = is_over && !self.takes_long;
        self.takes_long |= is_over;
        is_new
    }

    fn long_at(&self) -> Option<Millis> {
        self.since_steady.map(|since| since.saturating_add(LONG))
    }

    /// Whether the next reading by itself is to be made now.
    pub fn is_due(&self, steady: Millis) -> bool {
        self.reads_at.is_some_and(|at| at <= steady)
    }

    /// The next moment at which something happens here. A reading that is under way comes before the next one.
    pub fn wakes_at(&self, is_being_read: bool) -> Option<Millis> {
        let reads_at = self.reads_at.filter(|_| !is_being_read);
        let long_at = self.long_at().filter(|_| !self.takes_long);
        reads_at.into_iter().chain(long_at).min()
    }
}
