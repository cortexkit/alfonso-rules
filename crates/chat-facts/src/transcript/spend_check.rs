//! A check that can't answer is not a reached limit.

use super::ending::moment;
use super::{Awaits, Ending, LastRun, Tone, Zone};

pub(super) const SPEND_CHECK: &str = "spend_check";
pub(super) const UNDATED: i64 = i64::MAX;
const MINUTE: i64 = 60_000;
const WAITING: &str = "Waiting: your spending can’t be checked right now.";
const ATTENTION: &str = " The Spending Tracker may need attention. While it’s switched off, work goes on without limits.";

/// The runner's code when it gave up waiting for a spending check.
pub const SPEND_CHECK_UNAVAILABLE: &str = "spend_check_unavailable";
/// What a message says when that check kept it from being sent.
pub const SPEND_CHECK_UNSENT: &str = "Your spending couldn’t be checked, so this wasn’t sent.";

pub(super) fn wait_words(wait: Option<&Awaits>, now: i64, zone: Zone) -> String {
    let mut words = WAITING.to_owned();
    if let Some(at) = deadline(wait, now) {
        words.push_str(&format!(" It gives up at {}.", moment(at, now, zone)));
    }
    words
}

fn deadline(wait: Option<&Awaits>, now: i64) -> Option<i64> {
    wait?.deadline_ms.filter(|at| *at > now)
}

fn minute_mark(wait: Option<&Awaits>, now: i64) -> Option<i64> {
    let since = wait?.since_ms;
    (since <= now).then(|| since.checked_add(MINUTE)).flatten()
}

impl LastRun {
    fn spend_check_wait(&self) -> Option<&Awaits> {
        self.awaits
            .as_ref()
            .filter(|wait| wait.party == "runner" && wait.reason.as_deref() == Some(SPEND_CHECK))
    }

    /// Whether the reply waits because spending can't be checked, for as long as that lasts. Its line then goes by the clock of the
    /// moment at which it's drawn, also after the last change that [`Self::spend_check_next_change`] names.
    pub fn at_spend_check(&self) -> bool {
        self.is_open()
            && (self.reason.as_deref() == Some(SPEND_CHECK) || self.spend_check_wait().is_some())
    }

    /// The next time, in epoch milliseconds, when the spending check's line
    /// changes without a new reply from the runner. No timer for an undated
    /// or future start; a deadline can still change the line.
    pub fn spend_check_next_change(&self, now: i64) -> Option<i64> {
        if !self.at_spend_check() {
            return None;
        }
        let wait = self.spend_check_wait();
        minute_mark(wait, now)
            .filter(|at| *at > now)
            .into_iter()
            .chain(deadline(wait, now))
            .min()
    }

    pub(super) fn spend_check_ending(&self, now: i64, zone: Zone) -> Option<Ending> {
        if !self.at_spend_check() {
            return None;
        }
        let wait = self.spend_check_wait();
        let mut words = wait_words(wait, now, zone);
        if minute_mark(wait, now).is_some_and(|at| at <= now) {
            words.push_str(ATTENTION);
        }
        Some(Ending {
            tone: Tone::Waiting,
            words,
            said: wait.and_then(|wait| wait.message.clone()),
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/spend_check/tests.rs"]
mod tests;
