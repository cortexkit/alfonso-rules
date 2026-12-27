//! What a message can wait for without an end: its chat comes back from the backup,
//! the chat's paused last reply goes on, or the Credential Vault opens. Each can take
//! hours. An app holds such a message itself while the runner refuses it, and Chat
//! Views holds one that it accepted before. A person can't tell the two apart, so both
//! read in the words here.

use serde::{Deserialize, Serialize};

use super::ending::account_words;
use super::spend_check::{self, SPEND_CHECK};
use super::{Awaits, QueuedSend, Restoring, Zone};
use crate::phrases::sentence;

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
    /// restart, which is over soon, and for a cause that this app doesn't know:
    /// nobody knows what that one waits for.
    pub fn of_pause(cause: Option<&str>) -> Option<Self> {
        matches!(
            cause,
            Some("auth_required" | "account_limit" | "spend_limit" | SPEND_CHECK | "tool_held")
        )
        .then_some(Self::ReplyGoesOn)
    }

    /// The status line under a message that waits for this.
    pub fn line(self) -> &'static str {
        match self {
            Self::VaultOpens => "Waiting for the Credential Vault",
            Self::ChatIsBack => "Waiting for this chat to come back",
            Self::ReplyGoesOn => "Waiting for the reply before it",
        }
    }
}

/// What ends the wait for the vault, under its line.
pub const VAULT_LOCKED: &str = "It\u{2019}s locked or still starting on the Fonso\u{2019}s \
                                computer. Your message goes out by itself once it opens.";

/// What a paused reply waits for, by the pause's reason. Stop under that reply
/// frees the chat at once.
pub fn paused_words(cause: Option<&str>) -> &'static str {
    match cause {
        // A refused key gives the same cause as a missing sign-in, and only the reply's own line can tell them apart.
        Some("auth_required") => {
            "this Fonso\u{2019}s last reply is paused until its sign-in or key works again"
        }
        Some("account_limit" | "account_limit_exhausted" | "concurrency_full") => {
            "this Fonso\u{2019}s last reply is paused until a model account has room"
        }
        Some("spend_limit") => "a spending limit pauses this Fonso\u{2019}s last reply",
        Some(SPEND_CHECK) => "this Fonso’s last reply waits until your spending can be checked",
        Some("tool_held") => "this Fonso\u{2019}s last reply waits for an approval",
        Some("restart") => "this Fonso\u{2019}s last reply goes on after a restart",
        _ => "this Fonso\u{2019}s last reply is paused",
    }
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
    pub fn held_until(&self) -> Option<(Until, String)> {
        let wait: &Awaits = self.awaits.as_ref().filter(|_| self.held())?;
        let cause = wait.cause.as_deref();
        Some(match wait.reason.as_deref()? {
            KEY_UNAVAILABLE => (Until::VaultOpens, VAULT_LOCKED.into()),
            RUN_PAUSED => (Until::of_pause(cause)?, sentence(paused_words(cause))),
            _ => (Until::ChatIsBack, Restoring::from_wait(wait)?.words()),
        })
    }

    /// This message, not the turn ahead of it, needs an account. A sign-in
    /// needs the person; the runner's next check needs no action.
    fn account_wait(&self, now: i64, zone: Zone) -> Option<String> {
        let wait = self.awaits.as_ref().filter(|_| self.runner_queued())?;
        match (wait.party.as_str(), wait.reason.as_deref()?) {
            ("runner", "account_limit") => Some(account_words(wait.next_ms, now, zone)),
            ("person", "auth_required") => {
                let person = wait.person.as_ref().filter(|p| p.action == "sign_in")?;
                Some(person.sign_in_words())
            }
            _ => None,
        }
    }

    fn spend_check(&self, now: i64, zone: Zone) -> Option<String> {
        let wait = self.awaits.as_ref().filter(|_| self.state == "queued")?;
        (wait.party == "runner" && wait.reason.as_deref() == Some(SPEND_CHECK))
            .then(|| spend_check::wait_words(Some(wait), now, zone))
    }

    /// Everything that can stand under this message in the place of "Sending…",
    /// or of the turn it waits for: a sleeping Fonso, called `whose`
    /// ([`Self::sleep_words`]), a wait without an end ([`Self::held_until`]), or
    /// what its runner waits for ([`Self::wait_words`]).
    pub fn waits(&self, whose: &str, now: i64, zone: Zone) -> Option<Waits> {
        if let Some((until, reason)) = self.held_until() {
            return Some(Waits {
                line: until.line().into(),
                reason: Some(reason),
            });
        }
        let line = self
            .sleep_words(whose)
            .or_else(|| self.spend_check(now, zone))
            .or_else(|| self.account_wait(now, zone))
            .or_else(|| self.wait_words().map(str::to_owned))?;
        Some(Waits { line, reason: None })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/until/tests.rs"]
mod tests;
