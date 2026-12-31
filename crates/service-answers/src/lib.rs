//! The parts of service answers that readers share.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

#[macro_use]
mod words;

pub mod answer;
pub mod paths;
mod pool_reset;
mod vault;
mod why;

pub use answer::Unexpected;
pub use pool_reset::proved_reset;
mod retry;
pub use retry::allows_listed_retry;
mod spending;
pub use spending::{COST_DECLINED, SPEND_LIMIT_REACHED, cost_was_declined};
pub use vault::{
    ACCESS_APPROVE, RefusalClass, RequestResult, SECRET_APPROVE, VaultRefusal, VaultReply,
    read_access_approval, read_secret_approval, read_vault_reply, vault_sentence,
};
pub use why::Why;

use std::ops::Deref;

use serde_json::value::RawValue;

/// A lost connection alone is not evidence that a computer is being restored.
/// A direct refusal names its reason; a forwarded refusal names the host's reason.
pub fn held_for_restore(code: &str, detail: &serde_json::Map<String, serde_json::Value>) -> bool {
    let field = match code {
        "target_unavailable" => "reason",
        "fed_target_unavailable" => "host_reason",
        _ => return false,
    };
    detail.get(field).and_then(serde_json::Value::as_str) == Some("restoring")
}

/// JSON exactly as the computer sent it, byte for byte.
///
/// It derefs to [`RawValue`], whose `get` gives the text. Two are equal if their bytes are, so the same content with
/// its fields in another order is not equal.
#[derive(Clone, Debug)]
pub struct Json(Box<RawValue>);

impl Json {
    /// Copies the exact bytes of a borrowed JSON value.
    pub fn copy(raw: &RawValue) -> Self {
        Self(raw.to_owned())
    }
}

impl From<Box<RawValue>> for Json {
    fn from(raw: Box<RawValue>) -> Self {
        Self(raw)
    }
}

impl Deref for Json {
    type Target = RawValue;

    fn deref(&self) -> &RawValue {
        &self.0
    }
}

impl PartialEq for Json {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

impl Eq for Json {}

open_words! {
    /// How an approval stands.
    ApprovalState {
        /// It waits for the person.
        Pending => "pending",
        /// The person has answered it.
        Answered => "answered",
        /// Its time ran out.
        Expired => "expired",
        /// Whoever asked has taken it back.
        Withdrawn => "withdrawn",
    }
}

open_words! {
    /// The code with which a vault refuses a call or one of its items.
    VaultCode {
        /// Something about the envelope, its signature, its time or one of its requests isn't right. It never says what.
        ApprovalInvalid => "approval_invalid",
        /// The phone isn't paired, or the vault has no keys of it for this pairing.
        PhoneNotRegistered => "phone_not_registered",
        /// The session isn't one of a genuine app.
        PhoneNotAttested => "phone_not_attested",
        /// The vault has other keys of this phone.
        PhoneKeyConflict => "phone_key_conflict",
        /// The computer hasn't confirmed the phone's key for approvals.
        ApprovalKeyUnproven => "approval_key_unproven",
        /// The computer can't say at the moment whether the phone is paired.
        PairingUnavailable => "pairing_unavailable",
        /// The vault can't read or write its own file at the moment. Nothing has changed.
        StoreError => "store_error",
        /// The vault takes no phones, or there is no such thing.
        NotFound => "not_found",
        /// The person has switched off that phones may use the vault.
        PhoneAccessOff => "phone_access_off",
        /// The vault isn't ready to share keys or sign-ins.
        SyncNotReady => "sync_not_ready",
        /// Using saved passwords for programs is switched off.
        LocalProgramsDisabled => "secret_local_programs_disabled",
        /// The secrets are kept on another computer.
        HomeElsewhere => "secret_home_elsewhere",
        /// The vault doesn't know its own name yet, or its key for deposits can't be used.
        SetupIncomplete => "secret_setup_incomplete",
        /// The same for a vault whose secrets are kept on another computer.
        RemoteSetupIncomplete => "remote_setup_incomplete",
        /// Another envelope has decided this request, or somebody has declined it.
        AlreadyDecided => "already_decided",
        /// The request is over.
        Expired => "expired",
        /// What was signed isn't what the vault would do now.
        StatementChanged => "statement_changed",
        /// The plugin that the request is about isn't there any more.
        PrincipalNotEnrolled => "principal_not_enrolled",
        /// Another plugin has the name.
        EnrollmentNameInUse => "enrollment_name_in_use",
        /// The name still has permissions of an earlier plugin.
        EnrollmentNameHasGrants => "enrollment_name_has_grants",
        /// There is another permission in the way.
        GrantConflict => "grant_conflict",
        /// The saved key isn't the one that was signed for.
        CredentialReplaced => "credential_replaced",
        /// The vault still takes back other permissions.
        GrantRevocationsPending => "grant_revocations_pending",
        /// Something in the call is too large.
        LimitExceeded => "limit_exceeded",
        /// The call can't be read.
        InvalidParams => "invalid_params",
        /// The computer's vault is too old to know the operation.
        UnknownMethod => "unknown_method",
    }
}
