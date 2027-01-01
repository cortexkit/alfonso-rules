//! An order that goes out again until its answer is there.

use crate::Steady;

/// After that an order without an answer counts as lost.
const ANSWERS: Steady = 30_000;

/// So long another order waits for this one's answer.
const GOES_FIRST: Steady = 5_000;

/// When the same order goes out the next time.
#[derive(Clone, Debug)]
pub(crate) struct Again {
    /// The order whose answer counts. `None` until the first one went out.
    number: Option<u64>,
    is_out: bool,
    /// While it's out: when it counts as lost. Otherwise when it goes out again.
    at: Steady,
    tries: u32,
}

impl Again {
    /// It goes out with the next orders, whatever has happened.
    pub(crate) fn at_once(now: Steady) -> Self {
        Self {
            number: None,
            is_out: false,
            at: now,
            tries: 0,
        }
    }

    pub(crate) fn at(&self) -> Steady {
        self.at
    }

    pub(crate) fn is_out(&self) -> bool {
        self.is_out
    }

    /// Until when an order waits that has to arrive after this one. `None` once this one has an answer, whatever it says.
    pub(crate) fn goes_first_until(&self) -> Option<Steady> {
        self.is_out
            .then(|| self.at.saturating_sub(ANSWERS).saturating_add(GOES_FIRST))
    }

    /// Whether this is the answer that is awaited.
    pub(crate) fn is(&self, number: u64) -> bool {
        self.is_out && self.number == Some(number)
    }

    /// Whether it goes out now. Only an order that was never out goes without the app having asked what the time brings.
    pub(crate) fn is_due(&self, now: Steady, woke: bool) -> bool {
        self.number.is_none() || (woke && now >= self.at)
    }

    pub(crate) fn goes(&mut self, number: u64, now: Steady) {
        self.number = Some(number);
        self.is_out = true;
        self.at = now.saturating_add(ANSWERS);
    }

    /// The same for an order during which a person stands before the system's check. That takes as long as it takes.
    pub(crate) fn goes_without_end(&mut self, number: u64) {
        self.goes(number, 0);
        self.at = Steady::MAX;
    }

    /// The device has a network again. A try that waits goes at once, and the pauses begin anew.
    pub(crate) fn is_online(&mut self, now: Steady) {
        self.tries = 0;
        if !self.is_out {
            self.number = None;
            self.at = now;
        }
    }

    /// No answer came, or one that can be another one later. It goes out again, first soon and then ever later.
    pub(crate) fn failed(&mut self, now: Steady) {
        let pause = match self.tries {
            0..=4 => 1_000 << self.tries,
            5..=20 => 30_000,
            _ => 300_000,
        };
        self.is_out = false;
        self.at = now.saturating_add(pause);
        self.tries = self.tries.saturating_add(1);
    }
}
