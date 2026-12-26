//! Answers to signed approvals from a Credential Vault.

use std::fmt;

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::VaultCode;
use crate::answer::{Fields, Unexpected, body, object};

/// The operation that brings a signed yes for the use of saved keys.
pub const SECRET_APPROVE: &str = "secret.approve";

/// The operation that brings a signed yes for a plugin or a module that wants into the vault.
pub const ACCESS_APPROVE: &str = "access.approve";

open_words! {
    /// What can be done about a refusal. Only the vault's own refusals say it.
    RefusalClass {
        /// It passes by itself.
        Transient => "transient",
        /// Trying again doesn't help.
        Permanent => "permanent",
        /// Somebody has to sign in anew.
        AuthRequired => "auth_required",
        /// The call was too large.
        ContextOverflow => "context_overflow",
    }
}

/// Why a vault has refused a whole call.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct VaultRefusal {
    /// The code.
    pub code: VaultCode,
    /// What can be done about it. `None` when the vault doesn't say.
    pub class: Option<RefusalClass>,
    /// The vault's more specific reason, if it gave one.
    pub reason: Option<String>,
    /// The vault's words for the person, cleaned and limited as plain text.
    #[serde(default, deserialize_with = "read_sentence")]
    pub message: Option<String>,
}

impl fmt::Debug for VaultRefusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The extra members are not for the record: the vault can put any text in them.
        out.debug_struct("VaultRefusal")
            .field("code", &self.code)
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

fn read_sentence<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(from)?
        .as_deref()
        .and_then(vault_sentence))
}

/// A vault's sentence for the person, never a log entry or markup.
pub fn vault_sentence(text: &str) -> Option<String> {
    const MOST: usize = 500;
    let mut chars = text.trim().chars();
    let mut line: String = chars.by_ref().take(MOST).map(|ch| {
        if ch.is_control() || matches!(ch, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            ' '
        } else {
            ch
        }
    }).collect();
    if line.trim().is_empty() {
        return None;
    }
    if chars.next().is_some() {
        line.push('…');
    }
    Some(line)
}

/// What a vault has answered: what was asked for, or a refusal of all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultReply<T> {
    /// It has done what the call says.
    Done(T),
    /// It has refused.
    Refused(VaultRefusal),
}

/// What became of one of the requests in an envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestResult {
    /// The request.
    pub request: String,
    /// The code of a refusal. `None` when it's granted.
    pub refused: Option<VaultCode>,
}

/// Reads the answer of [`SECRET_APPROVE`]: what became of each request, in the order of the answer.
///
/// It's read as a whole or not at all, because the answer decides whether the caller can report a grant.
/// The caller checks whether these are the requests that were signed.
pub fn read_secret_approval(bytes: &[u8]) -> Result<VaultReply<Vec<RequestResult>>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        results: Vec<&'a RawValue>,
    }
    read_vault_reply(bytes, |raw| {
        let wire: Wire<'_> = object(raw)?;
        wire.results.into_iter().map(read_result).collect()
    })
}

fn read_result(raw: &RawValue) -> Result<RequestResult, String> {
    #[derive(Deserialize)]
    struct Wire {
        request_id: String,
        outcome: String,
        code: Option<VaultCode>,
    }
    let wire: Wire = object(raw)?;
    let refused = match (wire.outcome.as_str(), wire.code) {
        ("granted", None) => None,
        ("refused", Some(code)) => Some(code),
        _ => return Err("an outcome that isn't known".to_owned()),
    };
    Ok(RequestResult {
        request: wire.request_id,
        refused,
    })
}

/// Reads the answer of [`ACCESS_APPROVE`]: the id of the request that is granted now.
pub fn read_access_approval(bytes: &[u8]) -> Result<VaultReply<String>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        state: String,
        request_id: String,
    }
    read_vault_reply(bytes, |raw| {
        let wire: Wire = object(raw)?;
        match wire.state.as_str() {
            "approved" => Ok(wire.request_id),
            _ => Err("a state that isn't known".to_owned()),
        }
    })
}

/// Reads a refusal, or else what was asked for.
pub fn read_vault_reply<T>(
    bytes: &[u8],
    done: impl FnOnce(&RawValue) -> Result<T, String>,
) -> Result<VaultReply<T>, Unexpected> {
    let raw = body(bytes)?;
    if Fields::of(raw).has("error") {
        // An answer with both a refusal and something done says two things, and neither may be believed.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            error: VaultRefusal,
        }
        let wire: Wire = object(raw).map_err(Unexpected::new)?;
        return Ok(VaultReply::Refused(wire.error));
    }
    done(raw).map(VaultReply::Done).map_err(Unexpected::new)
}
