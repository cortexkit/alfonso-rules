//! What every rule needs while one event is handled: the time, new numbers, and the list of orders.

use phone_merge::Millis;

use crate::{
    events::{Now, Order},
    limits,
};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub orders: Vec<Order>,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    pub number: u64,
}

impl Turn {
    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether an answer hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer is in the caller's queue together with everything else.
    /// So only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for one.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if self.has_come(until) && !self.is_tick {
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
            return false;
        }
        until <= self.now.steady
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    /// The moment at which an answer that is asked for now counts as lost.
    pub fn lost_at(&self) -> Millis {
        self.after(limits::CALL + limits::REPORT)
    }

    pub fn act(&mut self, order: Order) {
        self.orders.push(order);
    }

    /// A number that was never used before.
    pub fn number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }
}

/// How long something rests after failures in a row.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rest {
    failures: usize,
    /// It mustn't begin before this moment. `None` if it can.
    pub until: Option<Millis>,
}

impl Rest {
    /// One more. Returns whether that was more often than there are pauses, and the last one is repeated.
    pub fn failed(&mut self, turn: &Turn) -> bool {
        let last = limits::PAUSES.len() - 1;
        self.until = Some(turn.after(limits::PAUSES[self.failures.min(last)]));
        self.failures += 1;
        self.failures > limits::PAUSES.len()
    }

    pub fn is_over(&self, turn: &mut Turn) -> bool {
        self.until.is_none_or(|until| turn.has_come(until))
    }
}
