//! What the one check of the person is over, and how its signature stands in the answers.
//!
//! **A card takes one check, however many things on it need a signature:** the person has all of them on one screen. With one
//! thing, its own bytes are signed. With several, one text is signed that lists the digests of all, and each thing then travels
//! with that list and the same signature. Whoever checks a thing makes its digest from the bytes in front of him, looks for it in
//! the list, and checks the signature over the list.
//!
//! Each number of things has exactly one valid form, so a list of one is refused everywhere.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cortexkit_fleet_records::{Signer, list_signing_input};
use p256::ecdsa::Signature;
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use crate::{
    json::has_twice,
    keys::{ApprovalKey, PublicKey},
    sign::{CantSign, NoAnswer},
};

/// The most things on one card that a signature can be over, when the card itself says what they are. A card with more can only be
/// declined.
pub const MAX_THINGS: usize = 32;

/// The most permissions that a signature can be over when the person has put them together: by ticks on a card or in the review of an
/// installation, and by "Confirm…". Whoever checks such a signature does it with `cortexkit-fleet-records`, so the limit is the one of
/// that library. A card that says itself what it allows has fewer, see [`MAX_THINGS`].
pub const MAX_PICKED: usize = cortexkit_fleet_records::MAX_DIGESTS;

/// One thing on a card that a yes signs: a permission's record, an envelope, or a statement about settings.
pub(crate) struct Thing {
    /// The SHA-256 of the thing's own bytes, in small hex digits.
    pub digest: String,
    /// What is signed when it's the only thing on the card.
    pub alone: Vec<u8>,
}

/// The digest by which a list names something.
pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// What the person's check is over.
#[derive(Clone)]
pub(crate) struct Check {
    /// Exactly the bytes that Android signs.
    bytes: Vec<u8>,
    /// The digests of all things, ascending. Empty when there's only one thing, whose own bytes are signed then.
    digests: Vec<String>,
}

impl Check {
    /// `most` is the limit for what is signed here: [`MAX_THINGS`] or [`MAX_PICKED`].
    pub fn over(mut things: Vec<Thing>, most: usize, key: &ApprovalKey) -> Result<Self, CantSign> {
        if things.len() == 1
            && let Some(only) = things.pop()
        {
            return Ok(Self {
                bytes: only.alone,
                digests: Vec::new(),
            });
        }
        let mut digests: Vec<String> = things.into_iter().map(|thing| thing.digest).collect();
        digests.sort_unstable();
        let is_twice = has_twice(&digests);
        // The page already offers no yes on such a card. This holds if somebody asks for one all the same.
        if !(2..=most).contains(&digests.len()) || is_twice {
            return Err(CantSign::Form);
        }
        Ok(Self {
            bytes: list_signing_input(&digests, &signer(key)).map_err(|_| CantSign::Form)?,
            digests,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn is_over_several(&self) -> bool {
        !self.digests.is_empty()
    }

    /// Checks the signature with `key`, and writes it as it goes out, with the smaller one of its two possible `s`.
    pub fn signed(&self, signature: &[u8], key: &PublicKey) -> Result<String, NoAnswer> {
        let signature = self.signed_bytes(signature, key)?;
        Ok(URL_SAFE_NO_PAD.encode(signature))
    }

    /// The same as bytes.
    pub fn signed_bytes(&self, signature: &[u8], key: &PublicKey) -> Result<Vec<u8>, NoAnswer> {
        normal(&self.bytes, signature, key)
    }

    /// The digests of all things, ascending. Empty when there's only one.
    pub fn digests(&self) -> &[String] {
        &self.digests
    }

    /// Adds the list to the vault's call. Without one the vault checks the signature over the envelope itself.
    pub fn add_to_the_vaults(&self, params: &mut Map<String, Value>) {
        if self.is_over_several() {
            params.insert("digests".to_owned(), json!(self.digests));
        }
    }

    /// Adds the list with its signature to the card's answer. It stands there once, for all permissions on the card.
    pub fn add_to_the_cards(
        &self,
        answer: &mut Map<String, Value>,
        signature: &str,
        key: &ApprovalKey,
    ) {
        if self.is_over_several() {
            // The answer has only the key's fingerprint here. In the signed text the signer is an object, which also says that
            // it's a device's key.
            let list = json!({
                "signer": key.as_str(),
                "digests": self.digests,
                "signature_b64url": signature,
            });
            answer.insert("grantListSignature".to_owned(), list);
        }
    }
}

/// The signature with the smaller one of its two possible `s`, if it's one of these bytes by this key.
pub(crate) fn normal(bytes: &[u8], signature: &[u8], key: &PublicKey) -> Result<Vec<u8>, NoAnswer> {
    if !key.has_signed(bytes, signature) {
        return Err(NoAnswer::Wrong);
    }
    let signature = Signature::from_der(signature).map_err(|_| NoAnswer::Wrong)?;
    let signature = signature.normalize_s().unwrap_or(signature);
    Ok(signature.to_der().as_bytes().to_vec())
}

/// This phone's key, as the records name whoever has signed.
pub(crate) fn signer(key: &ApprovalKey) -> Signer {
    Signer::Device {
        fingerprint: key.as_str().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use cingulate_statements::{Device, Duration, Envelope, StatementSet};
    use serde_json::{Map, Value};

    use super::{Check, MAX_THINGS, Thing, digest};
    use crate::keys::PublicKey;

    fn decode(text: &Value) -> Vec<u8> {
        URL_SAFE_NO_PAD.decode(text.as_str().unwrap()).unwrap()
    }

    /// The vault's own calls with a list: from the same statement and the same permissions comes the same envelope, the same
    /// list and the same text, and the signature that the vault has taken is good for it.
    ///
    /// Its statements are those of a Fonso, and no card has one beside permissions. So the parts are put together here.
    #[test]
    fn a_list_for_the_vault_is_the_one_that_it_takes() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/secret-approve-digests-v1/cases.json"
        );
        let file: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let records: Vec<String> = (file["record_b64url"].as_array().unwrap().iter())
            .map(|record| digest(&decode(record)))
            .collect();
        let mut taken = Vec::new();
        for case in file["cases"].as_array().unwrap() {
            let name = case["case"].as_str().unwrap();
            let (device, what) = name.split_once('.').unwrap();
            let count = match what {
                "list_of_2" | "list_of_2_sent_again" => 1,
                "list_of_32" => 31,
                _ => continue,
            };
            let Some(key) = PublicKey::new(&decode(&file["devices"][device]["public_key_b64url"]))
            else {
                // The desktop's RSA key. A phone never has one.
                continue;
            };
            let params = &case["request"]["params"];
            let recorded: Value =
                serde_json::from_slice(&decode(&params["envelope_b64url"])).unwrap();
            let statement = case["statement_b64url"].as_str().unwrap();
            let request = recorded["items"][0]["request_id"].as_str().unwrap();
            let set = StatementSet::decode(vec![(request, statement)]).unwrap();
            let envelope = Envelope::secret_use(
                &set,
                &[0],
                Duration::Once,
                Device::ApprovalKey(key.fingerprint().as_str()),
                recorded["issued_at_ms"].as_u64().unwrap(),
            )
            .unwrap();
            assert_eq!(envelope.b64url(), params["envelope_b64url"], "{name}");
            // Which of the permissions stand beside it only the recorded list says.
            let its = params["digests"].as_array().unwrap();
            let beside: Vec<&String> = (records.iter())
                .filter(|record| its.iter().any(|one| one == *record))
                .collect();
            assert_eq!(beside.len(), count, "{name}");
            let thing = |digest: String| Thing {
                digest,
                alone: Vec::new(),
            };
            let mut things = vec![thing(digest(envelope.bytes()))];
            things.extend(beside.into_iter().cloned().map(thing));
            let check = Check::over(things, MAX_THINGS, key.fingerprint()).unwrap();
            let text = std::str::from_utf8(check.bytes()).unwrap();
            assert_eq!(text, case["signed_text"], "{name}");
            assert!(
                check
                    .signed(&decode(&params["signature_b64url"]), &key)
                    .is_ok()
            );
            let mut call = Map::new();
            check.add_to_the_vaults(&mut call);
            assert_eq!(call["digests"], params["digests"], "{name}");
            taken.push(name);
        }
        assert_eq!(taken.len(), 6, "{taken:?}");
    }
}
