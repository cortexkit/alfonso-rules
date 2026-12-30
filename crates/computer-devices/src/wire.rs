use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::{Action, Clock, MutationReply, Outcome, PairingId, Peer, Refusal};

const MAX_EXACT_JSON_INTEGER: u64 = (1 << 53) - 1;
const WINDOW_MS: u64 = 120_000;

#[derive(Clone, Copy)]
pub(crate) struct ServerClock {
    server_ms: u64,
    received: Clock,
}

impl ServerClock {
    pub(crate) fn new(server_ms: u64, received: Clock) -> Self {
        Self {
            server_ms,
            received,
        }
    }

    pub(crate) fn now(self, clock: Clock) -> Option<u64> {
        (self.received.epoch == clock.epoch).then_some(())?;
        self.server_ms
            .checked_add(clock.steady_ms.checked_sub(self.received.steady_ms)?)
            .filter(|&ms| ms <= MAX_EXACT_JSON_INTEGER)
    }
}

pub(crate) fn name(input: &str) -> Option<String> {
    let name: String = input.nfc().collect();
    ((1..=64).contains(&name.len()) && !name.chars().any(|c| c == '|' || c.is_control()))
        .then_some(name)
}

#[derive(Clone)]
pub(crate) struct Approval {
    pub(crate) statement: Vec<u8>,
    issued_at_ms: u64,
    origin: ServerClock,
    last_sample: Clock,
}

impl Approval {
    pub(crate) fn start(
        computer: &Peer,
        phone: &str,
        own_pairing_id: &PairingId,
        action: &Action,
        origin: ServerClock,
        clock: Clock,
    ) -> Option<Self> {
        let Action::Unpair {
            target,
            check: true,
        } = action
        else {
            return None;
        };
        let issued_at_ms = origin.now(clock)?;
        let json = serde_json::to_vec(&json!({
            "v": "ck-phone-unpair/v1",
            "computer": computer.fingerprint.as_str(),
            "phone": phone,
            "phone_pairing_id": own_pairing_id.as_str(),
            "target": target.peer.fingerprint.as_str(),
            "target_pairing_id": target.pairing_id.as_str(),
            "issued_at_ms": issued_at_ms,
        }))
        .ok()?;
        let statement = cingulate_grant::canonicalize(&json).ok()?;
        Some(Self {
            statement,
            issued_at_ms,
            origin,
            last_sample: clock,
        })
    }

    pub(crate) fn current(&self, latest: ServerClock, clock: Clock) -> bool {
        let in_window = |anchor: ServerClock| {
            anchor
                .now(clock)
                .and_then(|now| now.checked_sub(self.issued_at_ms))
                .is_some_and(|age| age <= WINDOW_MS)
        };
        self.last_sample.epoch == clock.epoch
            && self.last_sample.steady_ms <= clock.steady_ms
            && in_window(self.origin)
            && in_window(latest)
    }

    pub(crate) fn signed(&mut self, clock: Clock, der: &[u8]) -> Value {
        self.last_sample = clock;
        json!({
            "issued_at_ms": self.issued_at_ms,
            "signature_b64url": URL_SAFE_NO_PAD.encode(der),
        })
    }
}

pub(crate) fn result(reply: MutationReply<'_>) -> Outcome {
    match reply {
        MutationReply::Reply(body) => {
            if serde_json::from_str::<Value>(body)
                .is_ok_and(|value| value.as_object().is_some_and(|obj| obj.is_empty()))
            {
                Outcome::Confirmed
            } else {
                Outcome::Unknown
            }
        }
        MutationReply::ErrorCode(code) => match code {
            "approval_required" => Outcome::Refused(Refusal::ApprovalRequired),
            "approval_invalid" => Outcome::Refused(Refusal::InvalidApproval),
            "not_available" => Outcome::Refused(Refusal::Unavailable),
            "fed_not_exposed" => Outcome::Refused(Refusal::NotExposed),
            "fed_bad_request" => Outcome::Refused(Refusal::BadRequest),
            "pairing_changed" => Outcome::Refused(Refusal::PairingChanged),
            _ => Outcome::Unknown,
        },
        MutationReply::Unknown => Outcome::Unknown,
        MutationReply::NotSent => Outcome::NotSent(crate::NotSent::Transport),
    }
}
