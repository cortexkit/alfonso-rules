//! The end of a run that used up its account's allowance.

use super::{Ending, LastRun, RunError, Tone, Zone};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// When the account's limit resets, rather than when routing checks again.
#[derive(Clone, Copy, Debug)]
pub struct AccountLimitReset(i64);

impl LastRun {
    /// The reset this ending line can count down to, if the runner gave a time.
    pub fn account_limit_reset(&self) -> Option<AccountLimitReset> {
        self.error
            .as_ref()
            .filter(|error| self.state == "error" && error.is_account_limit())?
            .limit_reset()
    }
}

impl RunError {
    pub(super) fn is_account_limit(&self) -> bool {
        self.provider_code.as_deref() == Some("account_limit_exhausted")
    }

    fn limit_reset(&self) -> Option<AccountLimitReset> {
        self.resets_at_ms.map(AccountLimitReset)
    }

    pub(super) fn account_limit_ending(&self, now: i64, zone: Zone) -> Ending {
        let mut words = match self.limit_window.as_deref() {
            Some("five_hour") => "No answer: the Fonso’s account is at its 5-hour limit.",
            Some("seven_day") => "No answer: the Fonso’s account is at its weekly limit.",
            Some("monthly") => "No answer: the Fonso’s account is at its monthly limit.",
            Some("credit") => "No answer: the Fonso’s account has used up its credits.",
            _ => "No answer: the Fonso’s account is at its usage limit.",
        }
        .to_owned();
        if let Some(sentence) = self
            .limit_reset()
            .and_then(|reset| reset.sentence(now, zone))
        {
            words.push(' ');
            words.push_str(&sentence);
        }
        Ending {
            words,
            tone: Tone::Waiting,
            said: None,
        }
    }
}

impl AccountLimitReset {
    fn sentence(self, now: i64, zone: Zone) -> Option<String> {
        let at = zone.at(self.0)?;
        let left = self.0.saturating_sub(now);
        let clock = || crate::clock::clock(self.0, zone);
        let day = || at.format("%a");
        Some(match left {
            ..=0 if zone.at(now)?.date_naive() == at.date_naive() => {
                format!("It reset at {}.", clock())
            }
            ..=0 => format!("It reset on {} at {}.", day(), clock()),
            1..MINUTE => "It resets in under a minute.".into(),
            MINUTE..HOUR => format!("It resets in {} min.", left / MINUTE),
            HOUR..DAY => {
                let hours = left / HOUR;
                let minutes = left % HOUR / MINUTE;
                if minutes == 0 {
                    format!("It resets in {hours} h, at {}.", clock())
                } else {
                    format!("It resets in {hours} h {minutes} min, at {}.", clock())
                }
            }
            _ => {
                let days = left / DAY;
                let unit = if days == 1 { "day" } else { "days" };
                format!("It resets in {days} {unit}, on {} at {}.", day(), clock())
            }
        })
    }

    /// The next countdown boundary, or the reset itself in the last minute.
    pub fn next_wake(self, now: i64, zone: Zone) -> Option<i64> {
        zone.at(self.0)?;
        let left = self.0.saturating_sub(now);
        match left {
            ..=0 => None,
            1..MINUTE => Some(self.0),
            // Whole minutes round down, so the shown span drops just after
            // the remaining time crosses a whole minute.
            _ => Some(now.saturating_add(left % MINUTE + 1)),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/account_limit/tests.rs"]
mod tests;
