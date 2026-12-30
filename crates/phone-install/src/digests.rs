//! SHA-256, over bytes and over the canonical form of JSON.

use std::fmt::Write;

use cingulate_grant::canonicalize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

/// In small hex digits.
pub(crate) fn digest_of(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        // Writing into a String can't fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The digest of the canonical form (RFC 8785), which stays the same however the members are ordered.
pub(crate) fn content_of(raw: &RawValue) -> Option<String> {
    let bytes = canonicalize(raw.get().as_bytes()).ok()?;
    Some(digest_of(&bytes))
}
