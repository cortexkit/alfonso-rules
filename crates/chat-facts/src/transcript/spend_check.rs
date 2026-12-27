//! A check that can't answer is not a reached limit.

use chat_words::{Language, facts, text};

use super::ending::at_time;
use super::{Awaits, Ending, LastRun, Tone, Zone};

pub(super) const SPEND_CHECK: &str = "spend_check";
pub(super) const UNDATED: i64 = i64::MAX;
const MINUTE: i64 = 60_000;

/// The runner's code when it gave up waiting for a spending check.
pub const SPEND_CHECK_UNAVAILABLE: &str = "spend_check_unavailable";
/// The runner's word for a wait of half a minute at most, until earlier spending is added up, and its code when that took longer.
pub(super) const UNSETTLED: &str = "spending_unsettled";

/// Whether this code says that spending couldn't be checked in time. What the person can do is the same for both codes, and
/// neither says that a limit was reached.
pub fn is_spending_unchecked(code: Option<&str>) -> bool {
    matches!(code, Some(SPEND_CHECK_UNAVAILABLE | UNSETTLED))
}

/// What a message says when that check kept it from being sent.
pub fn spend_check_unsent(language: Language) -> String {
    text(&facts::spend_check_unsent(language))
}

pub(super) fn wait_words(
    wait: Option<&Awaits>,
    now: i64,
    zone: Zone,
    language: Language,
) -> String {
    let time = deadline(wait, now).map(|at| at_time(at, now, zone, language));
    text(&facts::spend_check_wait(language, time))
}

/// No time in it: until somebody has read the line, the wait is nearly over.
pub(super) fn unsettled_words(language: Language) -> String {
    text(&facts::spending_unsettled_wait(language))
}

fn deadline(wait: Option<&Awaits>, now: i64) -> Option<i64> {
    wait?.deadline_ms.filter(|at| *at > now)
}

fn minute_mark(wait: Option<&Awaits>, now: i64) -> Option<i64> {
    let since = wait?.since_ms;
    (since <= now).then(|| since.checked_add(MINUTE)).flatten()
}

impl LastRun {
    fn runner_waits(&self, reason: &str) -> Option<&Awaits> {
        self.awaits
            .as_ref()
            .filter(|wait| wait.party == "runner" && wait.reason.as_deref() == Some(reason))
    }

    fn spend_check_wait(&self) -> Option<&Awaits> {
        self.runner_waits(SPEND_CHECK)
    }

    /// Whether the reply waits until earlier spending is added up.
    pub fn at_unsettled_spending(&self) -> bool {
        self.is_open()
            && (self.reason.as_deref() == Some(UNSETTLED) || self.runner_waits(UNSETTLED).is_some())
    }

    pub(super) fn unsettled_ending(&self, language: Language) -> Option<Ending> {
        self.at_unsettled_spending().then(|| Ending {
            cancelled: false,
            tone: Tone::Waiting,
            words: unsettled_words(language),
            said: (self.runner_waits(UNSETTLED)).and_then(|wait| wait.message.clone()),
        })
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

    pub(super) fn spend_check_ending(
        &self,
        now: i64,
        zone: Zone,
        language: Language,
    ) -> Option<Ending> {
        if !self.at_spend_check() {
            return None;
        }
        let wait = self.spend_check_wait();
        let mut words = wait_words(wait, now, zone, language);
        if minute_mark(wait, now).is_some_and(|at| at <= now) {
            words.push(' ');
            words.push_str(&text(&facts::spend_check_attention(language)));
        }
        Some(Ending {
            cancelled: false,
            tone: Tone::Waiting,
            words,
            said: wait.and_then(|wait| wait.message.clone()),
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/spend_check/tests.rs"]
mod tests;
