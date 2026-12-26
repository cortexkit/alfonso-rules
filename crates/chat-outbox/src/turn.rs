//! What every rule needs while one event is handled: the time, new numbers, and the moment at which to wake up.

use serde::{Deserialize, Serialize};

use crate::events::{Action, Millis, Now, RequestId, WriteId};
use crate::limits::{CLOCK_WAS_SET, LONGEST};

/// One call of the outbox.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    last_number: u64,
}

impl Turn {
    pub fn new(now: Now) -> Self {
        Self {
            now,
            wake: None,
            actions: Vec::new(),
            is_tick: false,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the outbox wants to be woken then.
    ///
    /// Every rule with a wait asks here. So nothing can wait without a moment at which it ends.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake_at(at);
        false
    }

    /// Whether the time of something is over. Only a [`Tick`](crate::Event::Tick), which comes last, says so. Otherwise
    /// a message would stop although its answer is waiting in the caller's queue.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake_at(until);
        }
        self.is_tick
    }

    fn wake_at(&mut self, at: Millis) {
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn request_number(&mut self) -> RequestId {
        RequestId(self.number())
    }

    pub fn write_number(&mut self) -> WriteId {
        WriteId(self.number())
    }

    /// A number that was never used before. Requests and writes count together, so a mix-up shows.
    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}

/// The moment at which something is over, on both clocks.
///
/// While the app runs, the steady clock decides, because the time of day can jump. But a restart of the device sets the
/// steady clock back to nothing, so what is kept carries the time of day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ending {
    #[serde(skip)]
    pub steady: Millis,
    #[serde(rename = "at")]
    pub real: Millis,
    /// The whole time that it had at first.
    pub given: Millis,
    /// It mustn't come too late, and its steady time was worked out at the start from a time of day that may have been
    /// wrong. See [`shift`](Self::shift).
    #[serde(skip)]
    pub is_strict: bool,
}

impl Ending {
    pub fn after(span: Millis, now: Now) -> Self {
        let given = span.clamp(0, LONGEST);
        Self {
            steady: now.steady.saturating_add(given),
            real: now.real.saturating_add(given),
            given,
            is_strict: false,
        }
    }

    /// The end of a span that has begun before, by the time of day.
    ///
    /// A beginning in the future says that somebody has set the clock back since. Then the whole span is counted from now,
    /// because nobody knows how much of it is over.
    pub fn since(begun: Millis, span: Millis, now: Now) -> Self {
        let given = span.clamp(0, LONGEST);
        let mut ending = Self {
            steady: now.steady,
            real: begun.min(now.real).saturating_add(given),
            given,
            is_strict: false,
        };
        ending.restore(now);
        ending
    }

    /// Whether it's over. It doesn't ask to be woken, unlike [`Turn::has_come`].
    pub fn is_over(self, now: Now) -> bool {
        self.steady <= now.steady
    }

    /// Whether it began in the future, by the time of day: somebody has set the clock back since, and nobody knows by how
    /// much. A minute is for clocks that correct themselves.
    ///
    /// A clock that was set back by less than the time that has passed can't be noticed. What is left then seems longer
    /// than it is.
    pub fn began_in_the_future(self, now: Now) -> bool {
        let began = self.real.saturating_sub(self.given);
        began.saturating_sub(now.real) > CLOCK_WAS_SET
    }

    /// Finds the same moment on the clocks of a new run. Says whether the record has a time that can't be right.
    ///
    /// Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
    pub fn restore(&mut self, now: Now) -> bool {
        self.given = self.given.clamp(0, LONGEST);
        let left = self.real.saturating_sub(now.real);
        self.steady = now.steady.saturating_add(left.clamp(0, self.given));
        let is_wrong = left > self.given;
        if is_wrong {
            self.real = now.real.saturating_add(self.given);
        }
        is_wrong
    }

    /// Somebody has set the clock while the app runs. The steady clock decides, so the time that is left stays the same.
    ///
    /// A strict one is the exception. A phone whose battery was empty starts with a clock that is far behind and hears the
    /// right time a minute later. If the app has started in between, it has seen more time left than there was. So when the
    /// clock is set forward, a strict one keeps its time of day, and has that much less time left.
    pub fn shift(&mut self, by: Millis) {
        if self.is_strict && by > 0 {
            self.steady = self.steady.saturating_sub(by);
        } else {
            self.real = self.real.saturating_add(by);
        }
    }
}
