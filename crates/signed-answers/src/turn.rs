//! Clock, send numbers and actions for one input.

use crate::vault::Granted;
use crate::{Action, ChangeId, Millis, Now, Phase};

#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<(Phase, Action)>,
    pub granted: Vec<Granted>,
    pub phase: Phase,
    pub is_tick: bool,
    next: Option<u64>,
}

impl Turn {
    pub fn new(now: Now, first: u64) -> Self {
        Self {
            now,
            wake: None,
            actions: Vec::new(),
            granted: Vec::new(),
            phase: Phase::Input,
            is_tick: false,
            next: Some(first),
        }
    }

    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// The caller can still have an answer in its queue. Only a tick treats it as missing.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
        }
        self.is_tick
    }

    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push((self.phase, action));
    }

    pub fn change_number(&mut self) -> Option<ChangeId> {
        let next = self.next?;
        self.next = next.checked_add(1);
        Some(ChangeId(next))
    }
}
