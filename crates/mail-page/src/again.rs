//! When something is asked again.

use crate::given::Steady;

/// An ordinary order that has no answer after this time has none any more.
pub(crate) const ANSWER: Steady = 30_000;
/// The same for a commit, while the person stands before the system's check.
pub(crate) const CHECKED_ANSWER: Steady = 300_000;
/// A computer that couldn't say how a mailbox stands is asked again after this time.
pub(crate) const LOOK_AGAIN: Steady = 30_000;
/// For this long a lost commit is asked for.
const RESULT_FOR: Steady = 120_000;
const SECOND: Steady = 1_000;

/// The pause before another try: it doubles from one second up to a minute.
pub(crate) fn pause(failures: u32) -> Steady {
    (SECOND << failures.min(6)).min(60 * SECOND)
}

/// A lost answer to a commit can be asked for without repeating the commit. The time goes on even while nobody can be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResultCheck {
    pub until: Steady,
    next: Steady,
    /// `None` after “Check again”: that's one question.
    pause: Option<Steady>,
}

impl ResultCheck {
    pub fn automatic(now: Steady) -> Self {
        Self {
            until: now.saturating_add(RESULT_FOR),
            next: now,
            pause: Some(SECOND),
        }
    }

    pub fn once(now: Steady) -> Self {
        Self {
            until: now.saturating_add(ANSWER),
            next: now,
            pause: None,
        }
    }

    /// The moment for the next question.
    pub fn next(self) -> Steady {
        self.next.min(self.until)
    }

    /// The computer is there again, so the next question needs no pause.
    pub fn at_once(&mut self, now: Steady) {
        self.next = now;
    }

    /// The same after a question without an answer that helps. `None` if it's over.
    pub fn unanswered(self, now: Steady) -> Option<Self> {
        let pause = self.pause?;
        (now < self.until).then(|| Self {
            until: self.until,
            next: now.saturating_add(pause),
            pause: Some((pause * 2).min(16 * SECOND)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_commit_is_asked_for_ever_more_rarely_and_never_after_two_minutes() {
        let start = 7_000;
        let mut now = start;
        let mut check = ResultCheck::automatic(now);
        assert_eq!(check.next(), now);
        for delay in [1, 2, 4, 8, 16, 16] {
            check = check.unanswered(now).unwrap();
            assert_eq!(check.until, start + 120_000);
            assert_eq!(check.next(), now + delay * 1_000);
            now = check.next();
        }
        assert!(check.unanswered(start + 120_000).is_none());
        assert!(ResultCheck::once(now).unanswered(now).is_none());
    }

    #[test]
    fn a_pause_doubles_up_to_a_minute() {
        let all: Vec<_> = (0..8).map(pause).collect();
        assert_eq!(
            all,
            [1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 60_000, 60_000]
        );
    }
}
