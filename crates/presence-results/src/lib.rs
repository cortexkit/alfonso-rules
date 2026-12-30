//! Results for signed answers to “Verify it’s you”. Keep one [`Answers`] per computer,
//! pairing and approval key, in memory only. Keep it across reconnects, not re-pairing.
//! Ask for `results: true` only when the current session lists [`FEATURE`].
//!
//! Neither a successful call nor the regular closing notice says that an answer counted.
//! Leave this reader alone on both. Silence means unknown, not a refusal or a new prompt.

use std::collections::VecDeque;

use cause_words::{Asked, Causes, Reader, on_computer, tell};
use sentences::{Language, Sentence};
use serde::Deserialize;
use serde_json::{Value, value::RawValue};
use sha2::{Digest, Sha256};

/// A session with this feature can return results on the presence watch.
pub const FEATURE: &str = "presence-result-v1";

/// The service replays at most this many results in the last two minutes.
const LIMIT: usize = 16;
const WINDOW_MS: i64 = 120_000;

/// Keep with the sending attempt so that only a result for these exact bytes stops a retry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Receipt([u8; 32]);

struct Pending {
    id: String,
    receipt: Receipt,
    until: i64,
    settled: bool,
}

/// A bounded list of recent signed answers, without statements or signatures.
#[derive(Default)]
pub struct Answers(VecDeque<Pending>);

/// Only [`Notice::Ordinary`] should reach the usual request and closure reader.
#[derive(Debug, PartialEq, Eq)]
pub enum Notice {
    /// An ordinary request, end or replay marker.
    Ordinary,
    /// A malformed, unrelated, expired or duplicate result.
    Ignored,
    /// Stop sending the matching answer, even if its call has not returned yet.
    Matched {
        /// Identifies the exact answer, not merely the request.
        receipt: Receipt,
        /// What the service decided.
        outcome: Outcome,
    },
}

/// The result of one signed answer. Only a negative result has anything to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The answer counted, whether the person said yes or no.
    Counted,
    /// The computer did not accept the answer.
    NotCounted(Reason),
}

/// The first recognized explanation, without any text from the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The computer has not yet accepted the approval key.
    KeyWaits,
    /// This device cannot approve there yet.
    KeyUnknown,
    /// The service could not verify the proof.
    InvalidProof,
    /// The request had already closed, possibly on another device.
    AlreadyClosed,
    /// No more precise reason is available.
    Unknown,
}

#[derive(Deserialize)]
struct Envelope<'a> {
    #[serde(borrow)]
    request_id: Option<&'a RawValue>,
    #[serde(borrow)]
    ended: Option<&'a RawValue>,
    // Missing and null must not be conflated: even a broken result is not an ordinary close.
    #[serde(borrow, default, deserialize_with = "present")]
    result: Option<&'a RawValue>,
}

fn present<'a, D: serde::Deserializer<'a>>(d: D) -> Result<Option<&'a RawValue>, D::Error> {
    <&RawValue>::deserialize(d).map(Some)
}

#[derive(Deserialize)]
struct ResultBody<'a> {
    counted: bool,
    answer_sha256: &'a str,
    causes: Option<Vec<Value>>,
}

impl Answers {
    /// Call before the first send. Use the exact UTF-8 bytes and the decoded signature.
    /// An identical retry does not extend the replay window. Times are steady milliseconds.
    pub fn sent(
        &mut self,
        request_id: &str,
        statement: &[u8],
        signature: &[u8],
        now_ms: i64,
    ) -> Receipt {
        let receipt = Receipt(
            Sha256::new()
                .chain_update(statement)
                .chain_update([0])
                .chain_update(signature)
                .finalize()
                .into(),
        );
        self.expire(now_ms);
        if !statement.is_empty()
            && !signature.is_empty()
            && !self.0.iter().any(|p| p.receipt == receipt)
        {
            if self.0.len() == LIMIT {
                self.0.pop_front();
            }
            self.0.push_back(Pending {
                id: request_id.to_owned(),
                receipt,
                until: now_ms.saturating_add(WINDOW_MS),
                settled: false,
            });
        }
        receipt
    }

    fn expire(&mut self, now_ms: i64) {
        while self.0.front().is_some_and(|p| now_ms >= p.until) {
            self.0.pop_front();
        }
    }

    /// Consume a whole presence notice from this pairing's watch. Only a match changes an answer.
    pub fn notice(&mut self, body: &[u8], now_ms: i64) -> Notice {
        let Ok(raw) = serde_json::from_slice::<Envelope<'_>>(body) else {
            return Notice::Ignored;
        };
        let Some(result) = raw.result else {
            return Notice::Ordinary;
        };
        let Ok(reply) = serde_json::from_str::<ResultBody<'_>>(result.get()) else {
            return Notice::Ignored;
        };
        let Some(id) = raw
            .request_id
            .and_then(|id| serde_json::from_str::<&str>(id.get()).ok())
        else {
            return Notice::Ignored;
        };
        if raw.ended.map(RawValue::get) != Some(r#""answered""#)
            || reply.answer_sha256.len() != 64
            || reply.answer_sha256.bytes().any(|b| b.is_ascii_uppercase())
        {
            return Notice::Ignored;
        }
        let mut digest = [0; 32];
        if hex::decode_to_slice(reply.answer_sha256, &mut digest).is_err() {
            return Notice::Ignored;
        }
        self.expire(now_ms);
        let receipt = Receipt(digest);
        let Some(found) = self
            .0
            .iter_mut()
            .find(|p| p.receipt == receipt && p.id == id && !p.settled)
        else {
            return Notice::Ignored;
        };
        let outcome = if reply.counted {
            if reply.causes.is_some_and(|list| !list.is_empty()) {
                return Notice::Ignored;
            }
            Outcome::Counted
        } else {
            let reason = reply
                .causes
                .iter()
                .flatten()
                .find_map(|cause| {
                    if cause.get("module")?.as_str()? != "subc" {
                        return None;
                    }
                    Some(match cause.get("code")?.as_str()? {
                        "approval_key_waits" => Reason::KeyWaits,
                        "approval_key_unknown" => Reason::KeyUnknown,
                        "approval_proof_invalid" => Reason::InvalidProof,
                        "answered_elsewhere" => Reason::AlreadyClosed,
                        _ => return None,
                    })
                })
                .unwrap_or(Reason::Unknown);
            Outcome::NotCounted(reason)
        };
        found.settled = true;
        Notice::Matched { receipt, outcome }
    }
}

impl Outcome {
    /// Lines for a single notice, using the locally known computer name. No retry action.
    pub fn words(self, language: Language, computer_name: &str) -> Vec<Sentence> {
        let Self::NotCounted(reason) = self else {
            return Vec::new();
        };
        let on = on_computer(computer_name, None, language);
        let mut lines = vec![cause_words::answer_not_accepted(language, &on)];
        let code = match reason {
            Reason::KeyWaits => "approval_key_waits",
            Reason::KeyUnknown => "approval_key_unknown",
            Reason::InvalidProof => "approval_proof_invalid",
            Reason::AlreadyClosed => "answered_elsewhere",
            Reason::Unknown => return lines,
        };
        let asked = Asked {
            module: "subc",
            on,
            changes: false,
            same_again: false,
        };
        let reader = Reader {
            language,
            names: &(),
        };
        let detail = serde_json::json!({"causes":[{"code":code,"group":"other"}]});
        if let Some(causes) = Causes::from_object(&detail)
            && let Some(told) = tell(&causes, &asked, &reader)
                .into_iter()
                .next()
                .filter(|t| t.is_known)
        {
            if reason == Reason::AlreadyClosed {
                lines.clear();
            }
            lines.push(told.says);
            lines.extend(told.help);
        }
        lines
    }
}
