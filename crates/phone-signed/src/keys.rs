//! The key that signs, and the two fingerprints that sound alike.

use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier as _};
use sha2::{Digest, Sha256};

/// The fingerprint of this phone's approval key: 64 hex digits, the SHA-256 of the public key in its 65 raw bytes.
///
/// Permissions and envelopes name it. It isn't the [`Pairing`], which has 32 digits and which a settings statement names
/// under the same word, `device_fingerprint`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalKey(String);

impl ApprovalKey {
    /// `None` if it isn't 64 lowercase hex digits.
    pub fn new(digits: &str) -> Option<Self> {
        is_hex(digits, 64).then(|| Self(digits.to_owned()))
    }

    /// The digits.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The fingerprint under which a computer knows this phone since the pairing: 32 hex digits. It belongs to the connection
/// and has nothing to do with the [`ApprovalKey`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pairing(String);

impl Pairing {
    /// `None` if it isn't 32 lowercase hex digits.
    pub fn new(digits: &str) -> Option<Self> {
        is_hex(digits, 32).then(|| Self(digits.to_owned()))
    }

    /// The digits.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The public half of the approval key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicKey {
    key: VerifyingKey,
    fingerprint: ApprovalKey,
}

impl PublicKey {
    /// Takes the 65 raw bytes that start with `04`, and not Android's longer X.509 form. `None` if it isn't a P-256 key.
    pub fn new(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 65 {
            return None;
        }
        Some(Self {
            key: VerifyingKey::from_sec1_bytes(bytes).ok()?,
            fingerprint: ApprovalKey(format!("{:x}", Sha256::digest(bytes))),
        })
    }

    /// The 65 raw bytes that start with `04`.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.key.to_encoded_point(false).as_bytes().to_vec()
    }

    /// Its fingerprint.
    pub fn fingerprint(&self) -> &ApprovalKey {
        &self.fingerprint
    }

    /// Whether this is a signature of these bytes by this key: ECDSA on P-256 over their SHA-256, in DER.
    pub fn has_signed(&self, bytes: &[u8], signature: &[u8]) -> bool {
        Signature::from_der(signature)
            .is_ok_and(|signature| self.key.verify(bytes, &signature).is_ok())
    }
}

/// The three facts of a session with a computer that a settings statement names. `callosum.consent_key_status` and
/// `callosum.consent_key_register` say them. They're never kept longer than the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub(crate) computer: String,
    pub(crate) pairing: Pairing,
    pub(crate) pairing_id: String,
}

impl Session {
    /// `computer` is the computer's public key, 64 lowercase hex digits. `pairing_id` names this pairing and is passed on as
    /// it came. `None` if one of them can't be right.
    pub fn new(computer: &str, pairing: Pairing, pairing_id: &str) -> Option<Self> {
        let printable = pairing_id.bytes().all(|sign| sign.is_ascii_graphic());
        (is_hex(computer, 64) && (1..=256).contains(&pairing_id.len()) && printable).then(|| Self {
            computer: computer.to_owned(),
            pairing,
            pairing_id: pairing_id.to_owned(),
        })
    }
}

/// Whether it's a number of so many lowercase hex digits.
pub(crate) fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits
        && text
            .bytes()
            .all(|sign| matches!(sign, b'0'..=b'9' | b'a'..=b'f'))
}
