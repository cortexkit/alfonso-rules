//! For clients that own the challenge, the signature and the one automatic retry. Neither
//! handle leaves memory. A fresh challenge cannot inherit consent: the client doesn't expose
//! the target's registration generation, and a computer can join again with the same keys.

use super::{
    Agreed, Entry, Facts, HOLDS_MS, Keyed, Note, Question, Refusal, Removal, Removed, Stage, wire,
};
use crate::{Page, Say};

/// A checked challenge and the exact facts read from it. `prepared` is single-use.
#[derive(Clone, PartialEq, Eq)]
pub struct Preview<P> {
    /// The client library's opaque prepared decision.
    pub prepared: P,
    /// Account scope, not just an entry.
    pub whole: bool,
    /// The ordered list, including the selected device first.
    pub entries: Vec<Entry>,
    /// Whether no approver would remain.
    pub last_approver: bool,
}

/// Outcome from the same client and account. A dropped future after signing is `Unknown(None)`.
#[derive(Clone, PartialEq, Eq)]
pub enum Decision<R> {
    /// Only after the client has matched the removal id and all signed facts.
    Confirmed {
        /// True for removed, false for retiring.
        finished: bool,
        /// Account scope.
        whole: bool,
        /// The exact entries in the client's receipt.
        entries: Vec<Entry>,
    },
    /// The original decision might have counted. The optional handle repeats it without signing.
    Unknown(Option<R>),
    /// A definite refusal of the first decision.
    Refused(Refusal),
    /// The person stopped the check before signing.
    Cancelled,
}

/// What to do once, using the same client. Return the number with the result on this same visit.
pub enum Operation<P, R> {
    /// Make and register the approval key, as with [`crate::Do::MakeKey`]. Return it via [`Managed::key_made`].
    MakeKey(u64),
    /// Obtain a new checked challenge. Return it via [`Managed::prepared`].
    Prepare(u64),
    /// Ask for identity confirmation, sign and send. Return via [`Managed::decided`].
    Confirm(u64, P),
    /// Check the same signed removal, without prompting. Return via [`Managed::decided`].
    Retry(u64, R),
    /// No proof remains. Return to the updated account list, not to a new signature.
    RefreshList,
}

/// One visit using a client library instead of the two raw POSTs. Drop on an account change.
pub struct Managed<P, R> {
    inner: Removal,
    prepared: Option<P>,
    retry: Option<R>,
}

impl Removal {
    /// Hand a newly opened question to the account client before issuing its first request.
    /// Never change transports while an answer or a signature may be outstanding.
    pub fn managed<P, R>(self) -> Option<Managed<P, R>> {
        if self.number != 1 || self.handed {
            return None;
        }
        Some(Managed {
            inner: self,
            prepared: None,
            retry: None,
        })
    }
}

impl<P, R> Managed<P, R> {
    /// The common page and receipt state, without access to the client's approval material.
    pub fn state(&self) -> &Removal {
        &self.inner
    }

    /// The current page and the number to return with its button press.
    pub fn page(&self, say: &Say<'_>) -> (Page, u64) {
        (self.inner.page(say), self.inner.number)
    }

    /// Act only on the exact page shown, not on a newer challenge or a later retry offer.
    pub fn press(&mut self, number: u64, now: i64) -> bool {
        let m = &mut self.inner;
        if m.number != number {
            return false;
        }
        if matches!(m.stage, Stage::ClientUnknown) {
            m.go(Stage::ClientRetry);
            return true;
        }
        if matches!(&m.stage, Stage::Ready(q) if now >= q.until) {
            self.prepared = None;
            m.ask(None, now);
            return true;
        }
        m.press(now)
    }

    /// Take one client operation. Recheck the deadline even if dispatch was delayed after the press.
    pub fn next_step(&mut self, now: i64) -> Option<Operation<P, R>> {
        let m = &mut self.inner;
        if m.handed {
            return None;
        }
        if matches!(&m.stage, Stage::Signing(q) if now >= q.until) {
            self.prepared = None;
            m.ask(None, now);
        }
        let op = match m.stage {
            Stage::MakingKey => Operation::MakeKey(m.number),
            Stage::Asking { .. } => Operation::Prepare(m.number),
            Stage::Signing(_) => Operation::Confirm(m.number, self.prepared.take()?),
            Stage::ClientRetry => match self.retry.take() {
                Some(retry) => Operation::Retry(m.number, retry),
                None => Operation::RefreshList,
            },
            _ => return None,
        };
        m.handed = true;
        Some(op)
    }

    /// What became of the approval key.
    pub fn key_made(&mut self, number: u64, keyed: Keyed, now: i64) {
        self.inner.key_made(number, keyed, now);
    }

    /// A checked challenge, a refusal, or `Err(None)` when no answer came.
    pub fn prepared(&mut self, number: u64, result: Result<Preview<P>, Option<Refusal>>, now: i64) {
        let m = &mut self.inner;
        let Stage::Asking { since, agreed } = &m.stage else {
            return;
        };
        // A press for an earlier challenge isn't carried over, because its registration may have been another one. Before the first
        // challenge there was none.
        let agreed = agreed.clone().filter(|agreed| *agreed == Agreed::Unasked);
        let since = *since;
        if !m.handed || number != m.number {
            return;
        }
        let preview = match result {
            Ok(p) if wire::asks_for(&p.entries, &m.device) => p,
            Ok(_) => return m.go(Stage::Refused(Refusal::Other)),
            Err(Some(reason)) => return m.refused_to_ask(reason, agreed.is_some()),
            Err(None) => {
                m.note = Some(Note::Unreached);
                return m.go(Stage::Unasked);
            }
        };
        let facts = Facts::checked(preview.whole, preview.entries, preview.last_approver);
        self.prepared = Some(preview.prepared);
        m.review(
            Question {
                raw: None,
                facts,
                until: since.saturating_add(HOLDS_MS),
            },
            agreed.as_ref(),
            now,
        );
    }

    /// The client owns the automatic repeat. Nothing here retries a lost reply on its own.
    pub fn decided(&mut self, number: u64, result: Decision<R>, now: i64) {
        let m = &mut self.inner;
        if !m.handed
            || number != m.number
            || !matches!(m.stage, Stage::Signing(_) | Stage::ClientRetry)
        {
            return;
        }
        match result {
            Decision::Confirmed {
                finished,
                whole,
                entries,
            } if m
                .shown
                .as_ref()
                .is_some_and(|facts| facts.whole == whole && facts.entries == entries) =>
            {
                m.go(Stage::Removed(Removed {
                    finished,
                    whole,
                    entries,
                }));
            }
            Decision::Unknown(retry) => {
                self.retry = retry;
                m.go(Stage::ClientUnknown);
            }
            Decision::Confirmed { .. } => m.go(Stage::ClientUnknown),
            _ if matches!(m.stage, Stage::ClientRetry) => m.go(Stage::ClientUnknown),
            Decision::Cancelled => m.ask(None, now),
            Decision::Refused(reason @ (Refusal::Changed | Refusal::TooLate)) => {
                m.note = Some(if reason == Refusal::Changed {
                    Note::Changed
                } else {
                    Note::TooLate
                });
                m.ask(None, now);
            }
            Decision::Refused(reason) => m.go(Stage::Refused(reason)),
        }
    }
}
