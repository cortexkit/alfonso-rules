use serde::{Deserialize, Serialize};

use super::{Decimal, Operation, Provider, Request, True, codes, request};
use crate::Private;

/// No parameters, or a result that says nothing more.
#[derive(Debug, Serialize, Deserialize)]
pub struct Empty {}

/// What a source of mail is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceCall {
    Addresses,
    State,
    Watch,
    GapSeen,
}

impl SourceCall {
    pub fn of(self, source: Provider) -> Operation {
        Operation {
            part: source.module(),
            name: match self {
                Self::Addresses => "mail.source_addresses",
                Self::State => "mail.source_state",
                Self::Watch => "mail.source_state_watch",
                Self::GapSeen => "mail.gap_seen",
            },
        }
    }

    fn request(self, source: Provider, params: &impl Serialize) -> Request {
        let operation = self.of(source);
        request(operation.part, operation.name, params)
    }
}

pub fn addresses_request(source: Provider) -> Request {
    SourceCall::Addresses.request(source, &Empty {})
}

pub fn source_watch(source: Provider) -> Request {
    SourceCall::Watch.request(source, &Empty {})
}

codes!(Reason {
    UseGmail => "use_gmail",
    Twice => "twice",
    MailClosed => "mail_closed",
    PermissionMissing => "permission_missing",
    NotReadable => "not_readable",
    Unreachable => "computer_unreachable",
    TooOld => "too_old",
    NotYet => "not_yet",
    Timeout => "timeout",
    CallerCancelled => "caller_cancelled",
});

#[derive(Clone, Debug, Deserialize)]
#[serde(from = "RawAddresses")]
pub struct Addresses {
    pub source: Provider,
    pub addresses: Vec<Address>,
    /// A row couldn't be read, so the list lacks at least one account.
    pub left_out: bool,
    /// This version of the source gives no address to a Fonso yet, also where
    /// it has none to list.
    pub not_yet: bool,
}

#[derive(Deserialize)]
struct RawAddresses {
    source: Provider,
    #[serde(default)]
    not_yet: bool,
    addresses: Vec<serde_json::Value>,
}

/// One unreadable row doesn't hide the accounts beside it.
impl From<RawAddresses> for Addresses {
    fn from(raw: RawAddresses) -> Self {
        let listed = raw.addresses.len();
        let addresses: Vec<Address> = raw
            .addresses
            .into_iter()
            .filter_map(|row| serde_json::from_value(row).ok())
            .collect();
        Self {
            source: raw.source,
            left_out: addresses.len() < listed,
            not_yet: raw.not_yet
                || (addresses.iter()).any(|row| row.reason == Some(Reason::NotYet)),
            addresses,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Address {
    pub address_id: Private,
    pub address: Private,
    pub account_name: Private,
    pub can_assign: bool,
    pub reason: Option<Reason>,
    #[serde(default)]
    pub account_names: Vec<Private>,
    pub count: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct SourceStateRequest {
    pub assignment_id: String,
    pub revision: Decimal,
}

impl SourceStateRequest {
    pub fn request(&self, source: Provider) -> Request {
        SourceCall::State.request(source, self)
    }
}

codes!(StateCode {
    Ok => "ok",
    Pending => "pending",
    Starting => "starting",
    Unknown => "unknown",
    MailClosed => "mail_closed",
    SignInNeeded => "sign_in_needed",
    LimitReached => "limit_reached",
    Unreachable => "computer_unreachable",
    MayHaveMissed => "may_have_missed",
    FonsoElsewhere => "fonso_elsewhere",
    PermissionMissing => "permission_missing",
    TooOld => "too_old",
    ClockWrong => "clock_wrong",
});

#[derive(Clone, Debug, Deserialize)]
pub struct SourceState {
    pub assignment_id: String,
    pub revision: Decimal,
    #[serde(deserialize_with = "nullable_ms")]
    pub last_checked_ms: Option<i64>,
    #[serde(deserialize_with = "nullable_ms")]
    pub next_check_ms: Option<i64>,
    pub state: State,
    pub gap: Option<Gap>,
}

fn nullable_ms<'de, D: serde::Deserializer<'de>>(value: D) -> Result<Option<i64>, D::Error> {
    Option::deserialize(value)
}

#[derive(Clone, Debug, Deserialize)]
pub struct State {
    pub code: StateCode,
    pub retry_at_ms: Option<i64>,
    pub credential_id: Option<Private>,
    pub home_computer_id: Option<String>,
    pub computer_id: Option<String>,
    pub permission: Option<String>,
    pub permission_state: Option<String>,
    #[serde(default)]
    pub checks_less_often: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Gap {
    pub assignment_id: String,
    pub revision: Decimal,
    pub gap_id: String,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
}

#[derive(Deserialize, Serialize)]
pub struct GapSeen {
    pub assignment_id: String,
    pub expected_revision: Decimal,
    pub gap_id: String,
}

impl GapSeen {
    pub fn request(&self, source: Provider) -> Request {
        SourceCall::GapSeen.request(source, self)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct GapAcknowledged {
    pub acknowledged: True,
}
