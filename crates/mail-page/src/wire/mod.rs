//! The requests to the three services that share the work, and strict readers of their answers.
//!
//! There's no connection, clock or storage here. An unknown code stays what it is, so that whoever reads it can't take it for a good one. A
//! member that nobody knows is ignored in an answer. Only a rule and a change are read whole or not at all: a condition that was left out
//! would make the rule wider than it is.

#![allow(
    missing_docs,
    reason = "the members are those of the contract `mail-assignments/v1` and `mail-source/v1`"
)]

mod assignments;
mod provider;

pub use assignments::*;
pub use provider::*;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::Private;

/// The id of a part of CortexKit, and what it's asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Operation {
    /// The part, as the catalog of a computer names it.
    pub part: &'static str,
    /// The operation.
    pub name: &'static str,
}

/// Who has which address, and every change of it: Fonsos and Projects.
pub const REGISTRY: &str = "entorhinal";

/// One request: for whom it is, and its whole body.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    pub operation: Operation,
    /// `{"method":…,"params":…}` as JSON.
    pub body: String,
}

fn request(part: &'static str, name: &'static str, params: &impl Serialize) -> Request {
    // None of the parameters here can fail to become JSON. If one did, the service would refuse the empty body.
    let body = serde_json::to_value(params)
        .map(|params| serde_json::json!({"method": name, "params": params}).to_string())
        .unwrap_or_default();
    Request {
        operation: Operation { part, name },
        body,
    }
}

macro_rules! codes {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
        #[serde(from = "String")]
        pub enum $name {
            $($variant,)+
            /// A code that this version doesn't know. It can be anything, so it isn't shown or logged.
            Other(Private),
        }

        impl From<String> for $name {
            fn from(code: String) -> Self {
                match code.as_str() {
                    $($text => Self::$variant,)+
                    _ => Self::Other(code.into()),
                }
            }
        }
    };
}
use codes;

/// A service-owned counter. Other computers only test equality, never order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Decimal(String);

impl TryFrom<String> for Decimal {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty()
            || (value.len() > 1 && value.starts_with('0'))
            || !value.bytes().all(|byte| byte.is_ascii_digit())
            || value.parse::<u64>().is_err()
        {
            return Err("expected unsigned decimal text");
        }
        Ok(Self(value))
    }
}

impl Decimal {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where a mailbox is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Gmail,
    AppleMail,
}

impl Provider {
    /// The part of CortexKit that reads it.
    pub fn module(self) -> &'static str {
        match self {
            Self::Gmail => "plexus",
            Self::AppleMail => "cerebellum",
        }
    }
}

codes!(RefusalCode {
    AddressTaken => "address_taken",
    Changed => "changed_since_review",
    Expired => "review_ended",
    NotVerified => "not_verified",
    OperatorDeclined => "operator_declined",
    ConfirmationDeclined => "operator_confirmation_declined",
    PresenceUnavailable => "operator_presence_unavailable",
    SummaryInvalid => "operator_summary_invalid",
    TooMany => "too_many",
    NotAnAddress => "not_an_address",
    SubjectTooLong => "subject_too_long",
    Unreachable => "computer_unreachable",
    TooOld => "too_old",
    UnknownOperation => "unknown_operation",
    CallerForbidden => "caller_forbidden",
    SourceUnavailable => "source_unavailable",
    PermissionMissing => "permission_missing",
    AssignmentsPresent => "assignments_present",
    NotRestricted => "not_restricted",
    NotCurrent => "assignment_not_current",
});

#[derive(Clone, Debug, Deserialize)]
pub struct Refusal {
    pub code: RefusalCode,
    pub cause: Option<RefusalCode>,
    // What the service says in its own words is for developers. It can have anything in it.
    #[serde(rename = "message")]
    _message: Private,
    pub detail: Option<Box<Detail>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Detail {
    #[serde(alias = "owner_agent_id")]
    pub agent_id: Option<String>,
    pub computer_id: Option<String>,
    pub assignment_id: Option<String>,
    pub revision: Option<Decimal>,
    pub max: Option<usize>,
    pub reason: Option<Reason>,
    pub cause: Option<RefusalCode>,
    pub addresses: Option<Vec<Private>>,
    /// The same request can work later.
    #[serde(default)]
    pub retryable: bool,
}

#[derive(Clone, Debug)]
pub enum Error {
    /// It isn't an answer that this version can read.
    Unreadable,
    /// The service said no.
    Refused(Refusal),
}

/// Reads an answer: exactly one of a result and a refusal.
pub fn decode<T: DeserializeOwned>(body: &[u8]) -> Result<T, Error> {
    #[derive(Deserialize)]
    #[serde(bound = "T: DeserializeOwned")]
    struct Envelope<T> {
        result: Option<T>,
        error: Option<Refusal>,
    }

    let envelope = serde_json::from_slice(body).map_err(|_| Error::Unreadable)?;
    match envelope {
        Envelope {
            result: Some(result),
            error: None,
        } => Ok(result),
        Envelope {
            result: None,
            error: Some(error),
        } => Err(Error::Refused(error)),
        _ => Err(Error::Unreadable),
    }
}
