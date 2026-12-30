//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use crate::Draws;
use crate::events::{Action, Millis, Now};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub draws: Draws,
    pub transfers: crate::transfer::Transfers,
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// Which event this is. Two moments can have the same time, two events never have the same count.
    pub count: u64,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    last_number: u64,
}

impl Turn {
    pub fn new(now: Now, draws: Draws) -> Self {
        Self {
            draws,
            transfers: Default::default(),
            now,
            wake: None,
            actions: Vec::new(),
            count: 0,
            is_tick: false,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    ///
    /// Every rule with a wait asks here. So nothing can wait without a moment at which it ends.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake_at(at);
        false
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// the device can stop the app for a minute, and then the answer is in the queue together with the return of the person. So
    /// only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for an answer.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            // It's over, and the next tick says so.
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

    /// A number that was never used before. Readings, checks, signatures, answers and versions all count together, so two of them never
    /// have the same number, and a mix-up shows.
    pub fn number(&mut self) -> u64 {
        self.last_number = self.last_number.wrapping_add(1);
        self.last_number
    }
}
