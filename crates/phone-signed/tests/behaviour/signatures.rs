//! From the signatures to the answer: all of them, each by the right key over the right bytes, or none at all.

use p256::ecdsa::Signature;
use phone_signed::{ApprovalKey, CantSign, NoAnswer, Pairing, PublicKey, Session, ToSign};
use serde_json::{Value, json};

use crate::installs::{digest, list_of};
use crate::support::{FILED, Phone, at, bare, by, decode, sample, settings_card, signed};

fn install() -> phone_signed::SignedCard {
    let sample = sample("flow-install-grants-v1/two-keys.json");
    signed(&sample["routes"]["paired-phone"]["get"]["reply"]["result"])
}

fn made(phone: &Phone) -> ToSign {
    install()
        .prepare("install", bare(&phone.key()), at(FILED))
        .unwrap()
}

/// The card has two permissions. The person is asked once, and each permission can be checked with that one signature.
#[test]
fn one_signature_is_over_all_permissions_of_a_card() {
    let phone = Phone::new(7);
    let made = made(&phone);
    let sample = sample("flow-install-grants-v1/two-keys.json");
    let card = &sample["routes"]["paired-phone"]["get"]["reply"]["result"];
    let entries = card["flowInstall"]["secrets"].as_array().unwrap();
    let digests: Vec<String> = (entries.iter())
        .map(|entry| digest(&entry["grant"]["record_b64url"]))
        .collect();
    assert_eq!(digests.len(), 2);
    let text = std::str::from_utf8(made.bytes()).unwrap();
    assert_eq!(text, list_of(&digests, phone.key().as_str()));

    let good = made
        .answer(&phone.sign(made.bytes()), &phone.public())
        .unwrap();
    // Nothing but what the contract allows.
    let mut names: Vec<&String> = good.keys().collect();
    names.sort();
    assert_eq!(names, ["choiceId", "elicitationId", "grantListSignature"]);
    let list: Value = serde_json::from_str(text).unwrap();
    let its = &good["grantListSignature"];
    assert_eq!(its["digests"], list["digests"]);
    // The answer names the key alone, and the signed text says what kind of key it is, too.
    assert_eq!(its["signer"], phone.key().as_str());
    assert_eq!(list["signer"]["fingerprint"], its["signer"]);
}

#[test]
fn a_wrong_signature_gives_no_answer() {
    let phone = Phone::new(7);
    let made = made(&phone);
    let good = phone.sign(made.bytes());
    let answer = |signature: &[u8]| made.answer(signature, &phone.public());
    assert!(answer(&good).is_ok());
    assert_eq!(answer(&[]), Err(NoAnswer::Wrong));
    assert_eq!(answer(&phone.sign(b"else")), Err(NoAnswer::Wrong));
    let by_another = Phone::new(8).sign(made.bytes());
    assert_eq!(answer(&by_another), Err(NoAnswer::Wrong));
    // The two numbers without their frame are the form of the account service. Approvals refuses it.
    let raw = Signature::from_der(&good).unwrap().to_bytes().to_vec();
    assert_eq!(answer(&raw), Err(NoAnswer::Wrong));
}

/// With a signature the bytes are a permission. So they don't get into a log, whoever prints what holds them.
#[test]
fn the_bytes_are_not_in_debug() {
    let phone = Phone::new(7);
    let made = made(&phone);
    let one = made.bytes().to_vec();
    let text = format!("{made:?}");
    assert!(
        text.contains("is_over_several: true"),
        "it still says so much"
    );
    assert!(!text.contains(&format!("{one:?}")));
    let encoded = crate::support::encode(&one);
    assert!(!text.contains(encoded.as_str().unwrap()));
}

/// The page asks before the first tap what is missing. The rest of the card isn't enough to know it.
#[test]
fn a_card_says_what_a_signature_on_it_names() {
    use phone_signed::Needs;
    let needs = |path: &str, pointer: &str| signed(sample(path).pointer(pointer).unwrap()).needs();
    let result = "/result";
    let one = "secret-use-approval-v1/single-phone-get.json";
    assert_eq!(needs(one, result), Needs::Pairing);
    let access = "vault-access-cards-served-v1/enroll-four-grants-get-reply.json";
    assert_eq!(needs(access, result), Needs::Pairing);
    let settings = "config-plan-v5/desktop-key-removed-get-reply.json";
    assert_eq!(needs(settings, result), Needs::Session);
    let get = "/routes/paired-phone/get/reply/result";
    for (path, pointer) in [
        (
            "secret-use-fleet-statements-v1/v4-get.json",
            "/reply/result",
        ),
        ("flow-install-grants-v1/two-keys.json", get),
        ("flow-install-grants-v1/fleet-connect-only.json", get),
        (
            "grant-card-alternatives-v1/cases.json",
            "/served/get/reply/result",
        ),
    ] {
        assert_eq!(needs(path, pointer), Needs::OnlyTheKey, "{path}");
    }
}

#[test]
fn a_key_that_was_replaced_meanwhile_gives_no_answer() {
    let phone = Phone::new(7);
    let made = made(&phone);
    let other = Phone::new(8);
    let signature = other.sign(made.bytes());
    assert_eq!(
        made.answer(&signature, &other.public()),
        Err(NoAnswer::OtherKey)
    );
}

#[test]
fn a_signature_leaves_with_its_smaller_half() {
    let phone = Phone::new(7);
    let made = made(&phone);
    let signature = Signature::from_der(&phone.sign(made.bytes())).unwrap();
    let (r, s) = signature.split_scalars();
    let other_half = Signature::from_scalars(r, -s).unwrap();
    let large = if other_half.normalize_s().is_some() {
        other_half
    } else {
        signature
    };
    assert!(large.normalize_s().is_some());
    let answer = made
        .answer(large.to_der().as_bytes(), &phone.public())
        .unwrap();
    let its = decode(&answer["grantListSignature"]["signature_b64url"]);
    assert!(Signature::from_der(&its).unwrap().normalize_s().is_none());
}

#[test]
fn settings_need_a_session_and_name_the_pairing() {
    let card = signed(&settings_card(&json!({
        "plan_digest": "sha256:ab", "base_revision": "7",
        "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
        "changes": [], "replaces_unreadable_settings": {"module_id": "daemon", "message": "It isn't JSON."},
    })));
    let phone = Phone::new(7);
    let without = card.prepare("approve", bare(&phone.key()), at(FILED));
    assert_eq!(without.unwrap_err(), CantSign::NoSession);
    let made = card
        .prepare("approve", by(&phone.key()), at(FILED + 1))
        .unwrap();
    let statement: Value = serde_json::from_slice(made.bytes()).unwrap();
    assert_eq!(
        statement,
        json!({
            "v": "ck-config-consent/v3", "computer": "01".repeat(32), "elicitation_id": "el_1", "round": "0",
            "device_fingerprint": "75877bb41d393b5fb8455ce60ecd8dda", "decision": "approved", "base_revision": "7",
            "pairing_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0:3", "plan_digest": "sha256:ab",
            "issued_at_ms": (FILED + 1).to_string(),
        })
    );
}

#[test]
fn what_cannot_be_a_key_or_a_session_is_not_taken() {
    let phone = Phone::new(7);
    let mut bytes = phone.public_bytes();
    assert!(PublicKey::new(&bytes).is_some());
    // Android's own form is longer, and has another digest.
    assert!(PublicKey::new(&[&[0x30; 26], bytes.as_slice()].concat()).is_none());
    assert!(PublicKey::new(&bytes[1..]).is_none());
    bytes[64] ^= 1;
    assert!(PublicKey::new(&bytes).is_none());

    let (long, short) = ("ab".repeat(32), "ab".repeat(16));
    assert!(ApprovalKey::new(&long).is_some() && ApprovalKey::new(&short).is_none());
    assert!(Pairing::new(&short).is_some() && Pairing::new(&long).is_none());
    assert!(ApprovalKey::new(&long.to_uppercase()).is_none());
    let pairing = Pairing::new(&short).unwrap();
    assert!(Session::new(&short, pairing.clone(), "p:1").is_none());
    assert!(Session::new(&long, pairing.clone(), "").is_none());
    assert!(Session::new(&long, pairing, "p 1").is_none());
}
