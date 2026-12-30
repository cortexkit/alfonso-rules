//! An account's published reset, not the runner's next check.

use chat_words::{Filling, Language, facts, text};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::{Awaits, LastRun, QueuedSend, RunError, Zone};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// A provider reset that may be shown, either for the failed account or for
/// the first known reset in a pool. It is not a time the runner will resume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountLimitReset {
    at_ms: i64,
    name_reset: bool,
}

/// Keep explicit null distinct from a missing snapshot: only the latter
/// allows an older producer's single-account reset to stand on its own.
pub(super) fn pool_member<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

fn proved_reset(pool: Option<&Value>, failed_at: Option<i64>) -> Option<AccountLimitReset> {
    let (at_ms, multiple) = service_answers::proved_reset(pool, failed_at)?;
    Zone::Utc.at(at_ms)?;
    Some(AccountLimitReset {
        at_ms,
        name_reset: multiple,
    })
}

fn named_reset(pool: Option<&Value>) -> Option<AccountLimitReset> {
    let (at_ms, _) = service_answers::proved_reset(pool, None)?;
    AccountLimitReset::from_pool_time(at_ms)
}

impl LastRun {
    /// The reset the line for this refusal or account wait can count down to.
    /// Never derives a date from a retry, hold, or resume time.
    pub fn account_limit_reset(&self) -> Option<AccountLimitReset> {
        match self.state.as_str() {
            "error" => self.error.as_ref()?.account_limit_reset(),
            "active" | "paused" => self.awaits.as_ref()?.account_limit_reset(),
            _ => None,
        }
    }
}

impl Awaits {
    /// The pool's published reset when the runner is waiting for account quota.
    /// A recheck or deadline does not show when quota resets.
    pub fn account_limit_reset(&self) -> Option<AccountLimitReset> {
        if self.party != "runner"
            || !matches!(
                self.reason.as_deref(),
                Some("account_limit" | "account_free")
            )
        {
            return None;
        }
        named_reset(self.pool_reset.as_ref())
    }
}

impl QueuedSend {
    /// The published reset for this send's own account wait or refusal. A send
    /// held behind another turn has no reset of its own.
    pub fn account_limit_reset(&self) -> Option<AccountLimitReset> {
        if self.runner_queued() {
            self.awaits.as_ref()?.account_limit_reset()
        } else if self.unsent()
            && matches!(
                self.runner_code.as_deref(),
                Some("account_limit_exhausted" | "account_selection_refused")
            )
        {
            named_reset(self.pool_reset.as_ref())
        } else {
            None
        }
    }
}

impl RunError {
    pub(super) fn is_account_limit(&self) -> bool {
        self.provider_code.as_deref() == Some("account_limit_exhausted")
    }

    /// The published reset for an account-limit refusal, if known. A valid
    /// timed snapshot takes precedence over the failed account's timestamp.
    /// A multi-account snapshot with no time, or any malformed snapshot,
    /// rules out showing a date. An absent or untimed one-account snapshot
    /// uses only the failed account's own reset.
    pub fn account_limit_reset(&self) -> Option<AccountLimitReset> {
        if self.is_account_limit() {
            proved_reset(self.pool_reset.as_ref(), self.resets_at_ms)
        } else if self.provider_code.as_deref() == Some("account_selection_refused") {
            named_reset(self.pool_reset.as_ref())
        } else {
            None
        }
    }

    pub(super) fn account_limit_words(&self, language: Language) -> String {
        use facts::AccountLimitWindow;
        let window = match self.limit_window.as_deref() {
            Some("five_hour") => AccountLimitWindow::FiveHour,
            Some("seven_day") => AccountLimitWindow::SevenDay,
            Some("monthly") => AccountLimitWindow::Monthly,
            Some("credit") => AccountLimitWindow::Credit,
            _ => AccountLimitWindow::Other,
        };
        text(&facts::account_limit(language, window))
    }
}

impl AccountLimitReset {
    /// Validates an already published pool reset time for display. The
    /// sentence names the reset even when the pool has just one account.
    pub fn from_pool_time(at_ms: i64) -> Option<Self> {
        Zone::Utc.at(at_ms)?;
        Some(Self {
            at_ms,
            name_reset: true,
        })
    }

    /// Pass `detail` for a direct refusal, or the result object itself for a
    /// repeated enqueue. In both cases only `poolReset` gives a reset time.
    pub fn from_detail(detail: &Value) -> Option<Self> {
        match detail.get("runnerCode")?.as_str()? {
            "account_limit_exhausted" | "account_selection_refused" => {
                named_reset(detail.get("poolReset"))
            }
            _ => None,
        }
    }

    pub(super) fn append_to(self, words: &mut String, now: i64, zone: Zone, language: Language) {
        if let Some(sentence) = self.sentence(now, zone, language) {
            words.push(' ');
            words.push_str(&sentence);
        }
    }

    /// When the provider limit resets, in milliseconds since the epoch.
    pub fn resets_at_ms(self) -> i64 {
        self.at_ms
    }

    /// The reset sentence at `now`, in the given time zone. Append it to a
    /// line about the account limit; it does not say when the work goes on.
    pub fn sentence(self, now: i64, zone: Zone, language: Language) -> Option<String> {
        let at = zone.at(self.at_ms)?;
        let left = self.at_ms.saturating_sub(now);
        let clock = || Filling::words(crate::clock::time(&at, false, language));
        let day = || Filling::words(crate::clock::weekday(at.date_naive(), language));
        let whole = |value: i64| u64::try_from(value).unwrap_or_default();
        Some(text(&if self.name_reset {
            match left {
                ..=0 if zone.at(now)?.date_naive() == at.date_naive() => {
                    facts::pool_reset_today(language, clock())
                }
                ..=0 => facts::pool_reset_past(language, clock(), day()),
                1..MINUTE => facts::pool_reset_soon(language),
                MINUTE..HOUR => facts::pool_reset_minutes(language, whole(left / MINUTE)),
                HOUR..DAY => facts::pool_reset_hours(
                    language,
                    clock(),
                    whole(left / HOUR),
                    whole(left % HOUR / MINUTE),
                ),
                _ => facts::pool_reset_days(language, clock(), whole(left / DAY), day()),
            }
        } else {
            match left {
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
            }
        }))
    }

    /// The next countdown boundary, or the reset itself in the last minute.
    /// This is a display refresh, not an instruction to retry.
    pub fn next_wake(self, now: i64, zone: Zone) -> Option<i64> {
        zone.at(self.at_ms)?;
        let left = self.at_ms.saturating_sub(now);
        match left {
            ..=0 => None,
            1..MINUTE => Some(self.at_ms),
            // Whole minutes round down, so the shown span drops just after
            // the remaining time crosses a whole minute.
            _ => Some(now.saturating_add(left % MINUTE + 1)),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/account_limit/tests.rs"]
mod tests;
