//! What a message can wait for without an end: its chat comes back from the backup,
//! the chat's paused last reply goes on, or the Credential Vault opens. Each can take
//! hours. An app holds such a message itself while the runner refuses it, and Chat
//! Views holds one that it accepted before. A person can't tell the two apart, so both
//! read in the words here.

use chat_words::{HoldForm, Language, facts, text};
use serde::{Deserialize, Serialize};

use super::ending::{account_search_line, account_words};
use super::spend_check::{self, SPEND_CHECK, UNSETTLED};
use super::{Awaits, QueuedSend, Restoring, Zone};

/// The runner's word for a chat whose key it doesn't have yet.
pub const KEY_UNAVAILABLE: &str = "key_unavailable";
/// Model Runner's word for a chat whose last reply is paused.
pub const RUN_PAUSED: &str = "run_paused";

/// What a message can wait for without an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Until {
    /// The Credential Vault of the chat's computer opens: it is locked or
    /// still starting, and the chat can't be opened without its key.
    VaultOpens,
    /// The chat is back from the backup.
    ChatIsBack,
    /// The chat's last reply, which is paused, goes on or is stopped: the pause
    /// can wait for the person, the runner or a service it needs.
    ReplyGoesOn,
}

impl Until {
    /// What a last reply paused for `cause` makes a message wait for. None for a
    /// restart and for spending that is still being added up, which are over soon, and for a cause that this app doesn't know:
    /// nobody knows what that one waits for.
    pub fn of_pause(cause: Option<&str>) -> Option<Self> {
        matches!(
            cause,
            Some("auth_required" | "account_limit" | "spend_limit" | SPEND_CHECK | "tool_held")
        )
        .then_some(Self::ReplyGoesOn)
    }

    /// The status line under a message that waits for this.
    pub fn line(self, language: Language) -> String {
        use facts::SendHoldLineUntil;
        let until = match self {
            Self::VaultOpens => SendHoldLineUntil::Vault,
            Self::ChatIsBack => SendHoldLineUntil::Restore,
            Self::ReplyGoesOn => SendHoldLineUntil::Other,
        };
        text(&facts::send_hold_line(language, until))
    }
}

/// What ends the wait for the vault, under its line.
pub fn vault_locked(language: Language) -> String {
    text(&facts::send_hold_vault(language))
}

/// What a paused reply waits for, by the pause's reason. Stop under that reply
/// frees the chat at once.
pub fn paused_words(cause: Option<&str>, language: Language) -> String {
    paused_form(cause, HoldForm::Part, language)
}

fn paused_form(cause: Option<&str>, form: HoldForm, language: Language) -> String {
    let sentence: fn(Language, HoldForm) -> chat_words::Sentence = match cause {
        // A refused key gives the same cause as a missing sign-in, and only the reply's own line can tell them apart.
        Some("auth_required") => facts::send_hold_auth,
        Some("account_limit" | "account_limit_exhausted" | "concurrency_full") => {
            facts::send_hold_account
        }
        Some("spend_limit") => facts::send_hold_spending,
        Some(SPEND_CHECK) => facts::send_hold_spend_check,
        Some(UNSETTLED) => facts::send_hold_spending_unsettled,
        Some("tool_held") => facts::send_hold_tool,
        Some("restart") => facts::send_hold_restart,
        _ => facts::send_hold_unknown,
    };
    text(&sentence(language, form))
}

/// What stands under a message that waits for something other than the turn before
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    /// Shows the next check or deadline when it helps explain when the wait ends.
    pub line: String,
    /// What has to happen first. Only a wait for one of [`Until`] has it.
    pub reason: Option<String>,
}

impl QueuedSend {
    /// What Chat Views holds this message for, however long that takes, and what
    /// has to happen first. None for a message it gives up after a while, and for
    /// a wait that this app has no words for.
    pub fn held_until(&self, language: Language) -> Option<(Until, String)> {
        let wait: &Awaits = self.awaits.as_ref().filter(|_| self.held())?;
        let cause = wait.cause.as_deref();
        Some(match wait.reason.as_deref()? {
            KEY_UNAVAILABLE => (Until::VaultOpens, vault_locked(language)),
            RUN_PAUSED => (
                Until::of_pause(cause)?,
                paused_form(cause, HoldForm::Sentence, language),
            ),
            _ => (
                Until::ChatIsBack,
                Restoring::from_wait(wait)?.words(language),
            ),
        })
    }

    /// This message, not the turn ahead of it, needs an account. A sign-in
    /// needs the person; the runner's next check needs no action.
    fn account_wait(&self, now: i64, zone: Zone, language: Language) -> Option<String> {
        let wait = self.awaits.as_ref().filter(|_| self.runner_queued())?;
        let reset = self.account_limit_reset();
        let mut words = match (wait.party.as_str(), wait.reason.as_deref()?) {
            ("runner", "account_limit") => account_words(wait.next_ms, now, zone, language),
            ("runner", "account_free") if reset.is_some() => account_search_line(language),
            ("person", "auth_required") => {
                let person = wait.person.as_ref().filter(|p| p.action == "sign_in")?;
                return Some(person.sign_in_words(language));
            }
            _ => return None,
        };
        if let Some(reset) = reset {
            reset.append_to(&mut words, now, zone, language);
        }
        Some(words)
    }

    fn spend_check(&self, now: i64, zone: Zone, language: Language) -> Option<String> {
        let wait = self.awaits.as_ref().filter(|_| self.state == "queued")?;
        match wait.reason.as_deref().filter(|_| wait.party == "runner")? {
            SPEND_CHECK => Some(spend_check::wait_words(Some(wait), now, zone, language)),
            UNSETTLED => Some(spend_check::unsettled_words(language)),
            _ => None,
        }
    }

    /// Everything that can stand under this message in the place of "Sending…",
    /// or of the turn it waits for: a sleeping Fonso, called `whose`
    /// ([`Self::sleep_words`]), a wait without an end ([`Self::held_until`]), or
    /// what its runner waits for ([`Self::wait_words`]).
    pub fn waits(&self, whose: &str, now: i64, zone: Zone, language: Language) -> Option<Waits> {
        if let Some((until, reason)) = self.held_until(language) {
            return Some(Waits {
                line: until.line(language),
                reason: Some(reason),
            });
        }
        let line = self
            .sleep_words(whose, language)
            .or_else(|| self.spend_check(now, zone, language))
            .or_else(|| self.account_wait(now, zone, language))
            .or_else(|| self.wait_words(language))?;
        Some(Waits { line, reason: None })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/until/tests.rs"]
mod tests;
