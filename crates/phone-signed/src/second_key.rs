//! The phone's second key, which signs an everyday permission without asking the person.
//!
//! The first key asks at every signature. It introduces the second one once, by signing a statement that names both. **That signature is
//! the person's yes to everything that the second key ever signs,** so this crate lets it sign only two things:
//!
//! - its own statement, once, right after Android has made it. That shows a computer that the phone really has the key. **It's the only
//!   thing that the second key signs without a card on the screen.** It allows nothing: without the first key's signature no computer
//!   takes the statement.
//! - a single permission that the computer lets pass with a tap and that is an everyday one, see [`sign_by_tap`](crate::sign_by_tap).

use std::fmt;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::canonicalize;
use serde_json::json;

use crate::{checks::normal, keys::PublicKey, sign::NoAnswer};

/// Names the form of the statement.
const STATEMENT: &str = "ck-tap-key/v1";

/// The statement with which the first key introduces the second one. It names no computer, no pairing and no time, so the same one with
/// the same signatures goes to every computer, also to one that is paired later.
#[derive(Clone, PartialEq, Eq)]
pub struct Introduction {
    bytes: Vec<u8>,
}

/// Without the bytes. With a signature they belong into no log.
impl fmt::Debug for Introduction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Introduction(..)")
    }
}

impl Introduction {
    /// `None` if both are the same key, which no computer takes.
    pub fn new(first: &PublicKey, second: &PublicKey) -> Option<Self> {
        if first == second {
            return None;
        }
        let statement = json!({
            "approval_key_fingerprint": first.fingerprint().as_str(),
            "tap_public_key_b64url": URL_SAFE_NO_PAD.encode(second.to_bytes()),
            "v": STATEMENT,
        });
        let bytes = serde_json::to_vec(&statement).ok()?;
        Some(Self {
            bytes: canonicalize(&bytes).ok()?,
        })
    }

    /// Exactly the bytes to sign with each of the two keys, with ECDSA on P-256 and SHA-256.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The signature of one of the two keys as it goes out, in DER. It's checked with that key, and written with the smaller one of its two
    /// possible `s`.
    pub fn signed(&self, signature: &[u8], by: &PublicKey) -> Result<Vec<u8>, NoAnswer> {
        normal(&self.bytes, signature, by)
    }
}
