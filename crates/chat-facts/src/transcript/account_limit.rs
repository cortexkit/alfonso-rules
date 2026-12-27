//! The end of a run that used up its account's allowance.

use chat_words::{Filling, Language, facts, text};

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

    pub(super) fn account_limit_ending(&self, now: i64, zone: Zone, language: Language) -> Ending {
        use facts::AccountLimitWindow;
        let window = match self.limit_window.as_deref() {
            Some("five_hour") => AccountLimitWindow::FiveHour,
            Some("seven_day") => AccountLimitWindow::SevenDay,
            Some("monthly") => AccountLimitWindow::Monthly,
            Some("credit") => AccountLimitWindow::Credit,
            _ => AccountLimitWindow::Other,
        };
        let mut words = text(&facts::account_limit(language, window));
        if let Some(sentence) = self
            .limit_reset()
            .and_then(|reset| reset.sentence(now, zone, language))
        {
            words.push(' ');
            words.push_str(&sentence);
        }
        Ending {
            cancelled: false,
            words,
            tone: Tone::Waiting,
            said: None,
        }
    }
}

impl AccountLimitReset {
    fn sentence(self, now: i64, zone: Zone, language: Language) -> Option<String> {
        let at = zone.at(self.0)?;
        let left = self.0.saturating_sub(now);
        let clock = || Filling::words(crate::clock::time(&at, false, language));
        let day = || Filling::words(crate::clock::weekday(at.date_naive(), language));
        let whole = |value: i64| u64::try_from(value).unwrap_or_default();
        Some(text(&match left {
            ..=0 if zone.at(now)?.date_naive() == at.date_naive() => {
                facts::account_reset_today(language, clock())
            }
            ..=0 => facts::account_reset_past(language, clock(), day()),
            1..MINUTE => facts::account_reset_soon(language),
            MINUTE..HOUR => facts::account_reset_minutes(language, whole(left / MINUTE)),
            HOUR..DAY => facts::account_reset_hours(
                language,
                clock(),
                whole(left / HOUR),
                whole(left % HOUR / MINUTE),
            ),
            _ => facts::account_reset_days(language, clock(), whole(left / DAY), day()),
        }))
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
