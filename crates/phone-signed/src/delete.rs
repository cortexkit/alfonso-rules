//! Deleting a saved secret. It has no card: the person asks for it on the page of the secrets, the vault writes down what
//! would be deleted, and the phone signs that.
//!
//! The vault's words are in a statement again, `ck-secret-delete-statement/v1` for a secret of one computer and `/v2` for one
//! that all computers have. The library `cingulate-statements`, which reads the statements on the other cards, has neither: a
//! delete never passes through the service that shows those.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::canonicalize;
use serde_json::json;

use crate::{
    card::OnlyNo,
    checks::{Check, MAX_THINGS, Thing, digest},
    hidden::hides,
    json::{Json, MAX_INTEGER},
    keys::{ApprovalKey, PublicKey, is_hex},
    sign::{CantSign, NoAnswer, SignsAs},
    statement::Window,
};

const ONE_COMPUTER: &str = "ck-secret-delete-statement/v1";
const ALL_COMPUTERS: &str = "ck-secret-delete-statement/v2";
/// The part of an answer that holds the statement.
const PART: &str = "statement_b64url";
/// The vault keeps a request to delete for so long, and takes no signature from before it.
const WAITS_MS: i64 = 10 * 60 * 1_000;
/// Nothing that a vault writes about one secret is longer.
const MAX_BYTES: usize = 16 * 1_024;

/// What a vault would delete, in its own exact bytes.
///
/// It's only read and never made anew: the digest of these bytes is what is signed. Whoever shows it has to compare it with
/// what the person has in front of them.
#[derive(Clone, PartialEq, Eq)]
pub struct DeleteStatement {
    bytes: Vec<u8>,
    request_id: String,
    vault: String,
    name: String,
    kind: String,
    incarnation: String,
    ends_at_ms: i64,
    versions: Option<Vec<SyncedVersion>>,
}

/// Without the bytes: with a signature they delete something.
impl std::fmt::Debug for DeleteStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeleteStatement")
            .field("ends_at_ms", &self.ends_at_ms)
            .field("versions", &self.versions.as_ref().map(Vec::len))
            .finish_non_exhaustive()
    }
}

/// One saved version of a secret that all computers have.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SyncedVersion {
    /// The id under which the computers pass it on: 32 hex digits.
    pub item_id: String,
    /// Its number, from 1 on.
    pub version: i64,
}

impl DeleteStatement {
    /// Reads a statement as it stands in the vault's answer.
    ///
    /// A member that isn't known, one that is missing and bytes that aren't canonical are refused: then two readers could see
    /// two things.
    pub fn read(encoded: &str) -> Result<Self, OnlyNo> {
        let unreadable = OnlyNo::Unreadable(PART);
        if encoded.len() > MAX_BYTES {
            return Err(unreadable);
        }
        let bytes = URL_SAFE_NO_PAD.decode(encoded).map_err(|_| unreadable)?;
        let all = Json::parse(&bytes).ok_or(unreadable)?;
        if canonicalize(&bytes).ok().as_ref() != Some(&bytes) {
            return Err(unreadable);
        }
        if hides(&all) {
            return Err(OnlyNo::HiddenCharacters);
        }
        let everywhere = match all.member("v").and_then(Json::text) {
            Some(ONE_COMPUTER) => false,
            Some(ALL_COMPUTERS) => true,
            Some(_) => return Err(OnlyNo::NewerVersion),
            None => return Err(unreadable),
        };
        Self::of(&all, everywhere, &bytes).ok_or(unreadable)
    }

    fn of(all: &Json, everywhere: bool, bytes: &[u8]) -> Option<Self> {
        let mut names = vec![
            "v",
            "request_id",
            "member_id",
            "secret",
            "request_expires_at_ms",
        ];
        if everywhere {
            names.extend(["items", "all_computers"]);
        }
        let all = all.closed(&names, &[])?;
        let secret = (all.member("secret")?).closed(&["name", "kind", "incarnation"], &[])?;
        let text = |of: &Json, name: &str| {
            (of.member(name)?.text())
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let versions = match everywhere {
            true => {
                // A statement of this form always deletes on all computers, and the person is told so. One that says anything else
                // would do something else than the person was told.
                (all.member("all_computers")?.flag() == Some(true)).then_some(())?;
                Some(versions(all.member("items")?)?)
            }
            false => None,
        };
        Some(Self {
            request_id: text(all, "request_id")?,
            vault: text(all, "member_id").filter(|id| {
                id.strip_prefix("fed-computer:")
                    .is_some_and(|id| is_hex(id, 32))
            })?,
            name: text(secret, "name")?,
            kind: text(secret, "kind")?,
            incarnation: text(secret, "incarnation").filter(|id| is_hex(id, 32))?,
            ends_at_ms: i64::try_from(all.member("request_expires_at_ms")?.integer()?).ok()?,
            versions,
            bytes: bytes.to_vec(),
        })
    }

    /// The vault's id for this request.
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// The vault that would do it: `fed-computer:` and 32 digits.
    pub fn vault(&self) -> &str {
        &self.vault
    }

    /// The secret's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its kind, in the vault's word.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Which life of a secret with this name.
    pub fn incarnation(&self) -> &str {
        &self.incarnation
    }

    /// When the request ends, by the clock of the vault's computer.
    pub fn ends_at_ms(&self) -> i64 {
        self.ends_at_ms
    }

    /// The versions that are deleted on **all** computers. `None`: only the vault's own computer has this secret.
    pub fn versions(&self) -> Option<&[SyncedVersion]> {
        self.versions.as_deref()
    }

    /// Makes the bytes to sign when the person has said yes.
    ///
    /// `now` should be the time of the vault's computer, as for [`SignedCard::prepare`](crate::SignedCard::prepare). The
    /// envelope names the pairing with that computer.
    pub fn prepare(&self, by: SignsAs<'_>, now: crate::Now) -> Result<DeleteToSign, CantSign> {
        let pairing = by.pairing.ok_or(CantSign::NoPairing)?;
        let window = Window {
            from_ms: self.ends_at_ms - WAITS_MS,
            until_ms: self.ends_at_ms,
        };
        match window.state(now.ms) {
            crate::TimeState::Open => {}
            state => return Err(CantSign::Time(state)),
        }
        let issued_at = window.time_for(now.ms);
        let issued_at = (u64::try_from(issued_at).ok())
            .filter(|&ms| ms <= MAX_INTEGER)
            .ok_or(CantSign::Form)?;
        let envelope = json!({
            "v": "ck-secret-use-envelope/v1",
            "decision": "delete",
            "duration": "none",
            "device_fingerprint": pairing.as_str(),
            // Deleting has no end of its own, so the vault wants that of the request here.
            "grant_expires_at_ms": self.ends_at_ms,
            "issued_at_ms": issued_at,
            "items": [{"request_id": self.request_id, "statement_sha256": digest(&self.bytes)}],
        });
        let bytes = (serde_json::to_vec(&envelope).ok())
            .and_then(|bytes| canonicalize(&bytes).ok())
            .ok_or(CantSign::Form)?;
        let thing = Thing {
            digest: digest(&bytes),
            alone: bytes,
        };
        Ok(DeleteToSign {
            key: by.key.clone(),
            check: Check::over(vec![thing], MAX_THINGS, by.key)?,
        })
    }
}

fn versions(items: &Json) -> Option<Vec<SyncedVersion>> {
    let mut all: Vec<SyncedVersion> = Vec::new();
    for item in items.list()? {
        let item = item.closed(&["item_id", "version"], &[])?;
        let one = SyncedVersion {
            item_id: (item.member("item_id")?.text())
                .filter(|id| is_hex(id, 32))?
                .to_owned(),
            version: i64::try_from(item.member("version")?.integer()?).ok()?,
        };
        if one.version < 1 || all.iter().any(|other| other.item_id == one.item_id) {
            return None;
        }
        all.push(one);
    }
    (!all.is_empty()).then_some(all)
}

/// What is signed to delete a secret.
#[derive(Clone)]
pub struct DeleteToSign {
    key: ApprovalKey,
    check: Check,
}

/// Without the bytes, as with [`ToSign`](crate::ToSign).
impl std::fmt::Debug for DeleteToSign {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeleteToSign").finish_non_exhaustive()
    }
}

impl DeleteToSign {
    /// Exactly the bytes to sign, as with [`ToSign::bytes`](crate::ToSign::bytes).
    pub fn bytes(&self) -> &[u8] {
        self.check.bytes()
    }

    /// The parameters of `secret.delete` that do it, as JSON. **They go out once.** After a doubt the list of the vault says
    /// whether the secret is still there.
    pub fn params(&self, signature: &[u8], key: &PublicKey) -> Result<String, NoAnswer> {
        if *key.fingerprint() != self.key {
            return Err(NoAnswer::OtherKey);
        }
        let signature = self.check.signed(signature, key)?;
        let params = json!({
            "envelope_b64url": URL_SAFE_NO_PAD.encode(self.check.bytes()),
            "signature_b64url": signature,
        });
        Ok(params.to_string())
    }
}
