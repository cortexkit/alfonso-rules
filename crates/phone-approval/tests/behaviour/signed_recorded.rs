//! The owners' recorded cards on the page: opened, chosen, signed and answered word for word as recorded.
//!
//! The recorded signatures were made by the owners' own code over their own bytes, and the page lets out only what they fit.

use std::collections::BTreeMap;

use p256::ecdsa::Signature;
use phone_approval::{Action, Line, SignEnd, Signer, SigningHere, State};
use phone_approval_fakes::sample;
use phone_signed::{Facts, PublicKey};
use serde_json::{Map, Value, json};

use crate::signed_support::{
    Key, decode, digest, encode, handed_of, own_key, pairing, parts, recorded, session, sign_of,
};
use crate::support::{Phone, SECOND, START, answer_of, id};

const BOT_GRANTS: &str = "bot-grants-served-v1/cases.json";

/// The public keys of the recorded signatures, by fingerprint.
fn keys() -> BTreeMap<String, PublicKey> {
    fn collect(value: &Value, found: &mut BTreeMap<String, PublicKey>) {
        match value {
            Value::Object(members) => {
                for (name, value) in members {
                    if name.contains("public_key") && name.ends_with("sec1_b64url") {
                        let one = vec![value.clone()];
                        for key in value.as_array().unwrap_or(&one) {
                            if let Some(key) = PublicKey::new(&decode(key)) {
                                found.insert(key.fingerprint().as_str().to_owned(), key);
                            }
                        }
                    }
                    collect(value, found);
                }
            }
            Value::Array(entries) => entries.iter().for_each(|entry| collect(entry, found)),
            _ => {}
        }
    }
    let mut found = BTreeMap::new();
    collect(&sample(BOT_GRANTS), &mut found);
    for path in [
        "grant-card-v2.3/cases.json",
        "grant-card-secrets-v1/cases.json",
        "flow-install-grants-v1/two-keys.json",
        "config-consent-v3/statements.json",
        "secret-rule-port-v1/permission-card.json",
    ] {
        collect(&recorded(path), &mut found);
    }
    found
}

/// The vault of the computer that a recorded card comes from, by its first statement. The samples come from several.
fn home_of(card: &Value) -> String {
    fn first(value: &Value) -> Option<String> {
        match value {
            Value::Object(members) => members.iter().find_map(|(name, value)| {
                let is_one = name.ends_with("statement_b64url") && value.is_string();
                let says = if is_one { parts(value) } else { Value::Null };
                let names = ["asking_member_id", "member_id", "computer"];
                let home = names.iter().find_map(|name| says[*name].as_str());
                home.map(str::to_owned).or_else(|| first(value))
            }),
            Value::Array(entries) => entries.iter().find_map(first),
            _ => None,
        }
    }
    first(card).unwrap_or_else(|| crate::signed_support::HERE.to_owned())
}

/// A signature in the form in which it leaves this phone.
fn small(signature: &Value) -> Value {
    let signature = Signature::from_der(&decode(signature)).unwrap();
    let signature = signature.normalize_s().unwrap_or(signature);
    encode(signature.to_der().as_bytes())
}

fn without_features(params: &Value) -> Map<String, Value> {
    let mut params = params.as_object().unwrap().clone();
    params.remove("clientFeatures");
    params
}

/// Everything that a signature can name, with this key.
fn ready(key: &PublicKey) -> SigningHere {
    SigningHere::Ready(Box::new(Signer {
        key: key.clone(),
        pairing: Some(pairing()),
        session: Some(session(1)),
    }))
}

/// Allows the card for this length at this time of the computer that checks it, and lets the prompt end with this signature.
/// Gives what goes out.
fn plays(card: &Value, length: &str, now: i64, key: &PublicKey, signature: &[u8]) -> Vec<Action> {
    let mut phone = Phone::new();
    phone.now.real = now;
    phone.vault = home_of(card);
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.may_sign(ready(key));
    phone.waits(SECOND);
    if phone.yes().choice.id != length {
        phone.chooses(length);
        phone.waits(SECOND);
    }
    if phone.yes().choice.reaches_far {
        assert_eq!(phone.allows(), [], "a first tap does nothing");
        phone.waits(SECOND);
    }
    // The last tap is what counts, and the recorded bytes name its moment.
    phone.now.real = now;
    phone.may_sign(ready(key));
    let sign = sign_of(&phone.allows()).unwrap_or_else(|| panic!("{:?}", phone.page()));
    let end = SignEnd::Signature(signature.to_vec());
    let actions = phone.is_signed(sign.id, end);
    assert_eq!(sign_of(&actions), None, "a card takes one signature");
    actions
}

/// Answers the card as the recorded `params` do. `None` if they were signed with a sort of key that no phone has.
fn answers(
    card: &Value,
    params: &Value,
    keys: &BTreeMap<String, PublicKey>,
    now: i64,
) -> Option<()> {
    let mut expected = without_features(params);
    let mut length = params["choiceId"].as_str().unwrap().to_owned();
    let mut signatures = Vec::new();
    let mut key = None;
    if let Some(envelope) = expected.get("envelope_b64url").map(parts) {
        key = keys.get(envelope["device_fingerprint"].as_str().unwrap());
        if length == "allow" {
            // A Fonso's card has one yes, and the length stands in the envelope.
            length = envelope["duration"].as_str().unwrap().to_owned();
        }
        let signature = expected.get_mut("signature_b64url").unwrap();
        signatures.push(decode(signature));
        *signature = small(signature);
    }
    for name in ["grantSignature", "grantSignatures"] {
        let Some(member) = expected.get_mut(name) else {
            continue;
        };
        let entries = match member {
            Value::Array(all) => all.iter_mut().collect(),
            one => vec![one],
        };
        for entry in entries {
            key = Some(keys.get(entry["signer"].as_str().unwrap())?);
            signatures.push(decode(&entry["signature_b64url"]));
            entry["signature_b64url"] = small(&entry["signature_b64url"]);
        }
    }
    let [signature] = &signatures[..] else {
        panic!("a card takes one signature")
    };
    let actions = plays(card, &length, now, key?, signature);
    let (_, sent) = answer_of(&actions).unwrap_or_else(|| panic!("{actions:?}"));
    let features = json!(phone_approval::CLIENT_FEATURES);
    assert_eq!(sent["clientFeatures"], features);
    assert_eq!(without_features(&sent), expected);
    Some(())
}

fn declines(card: &Value, params: &Value) {
    let mut phone = Phone::with(card);
    let [no] = &phone.offered()[..] else {
        panic!("one no")
    };
    let (_, sent) = answer_of(&phone.taps(&no.clone())).expect("a no goes out");
    assert_eq!(without_features(&sent), without_features(params));
}

#[test]
fn permissions_are_answered_as_recorded() {
    let keys = keys();
    let (mut allowed, mut declined) = (0, 0);
    let mut plays = |card: &Value, params: &Value| match params["choiceId"].as_str() {
        Some("decline") => {
            declines(card, params);
            declined += 1;
        }
        Some(_) => allowed += answers(card, params, &keys, START).map_or(0, |()| 1),
        None => {}
    };
    for path in [
        "grant-card-v2.3/cases.json",
        "grant-card-secrets-v1/cases.json",
    ] {
        for case in recorded(path)["cases"].as_array().unwrap() {
            let get = case.get("get").unwrap_or(&case["operator_get_pending"]);
            let card = &get["reply"]["result"];
            plays(card, &case["approve"]["params"]);
            plays(card, &case["answer"]["params"]);
            plays(card, &case["decline"]["answer"]["params"]);
        }
    }
    // The card with a choice of how long, each choice of it.
    let sample = recorded("grant-card-alternatives-v1/cases.json");
    for answer in sample["answers"].as_array().unwrap() {
        if answer["route"] != "local-desktop" {
            plays(
                &sample["served"]["get"]["reply"]["result"],
                &answer["answer"]["params"],
            );
        }
    }
    for path in ["one-key.json", "vault-declared.json"] {
        let sample = recorded(&format!("flow-install-grants-v1/{path}"));
        for calls in sample["routes"].as_object().unwrap().values() {
            let card = &calls["get"]["reply"]["result"];
            plays(card, &calls["approve"]["params"]);
            plays(card, &calls["decline"]["answer"]["params"]);
        }
    }
    // Keys for other ports and for addresses of digits.
    let sample = recorded("secret-rule-port-v1/permission-card.json");
    for calls in sample.as_object().unwrap().values() {
        let card = &calls["get"]["reply"]["result"];
        plays(card, &calls["approve"]["answer"]["params"]);
        plays(card, &calls["decline"]["answer"]["params"]);
    }
    assert_eq!((allowed, declined), (48, 39));
}

#[test]
fn recorded_bot_grants_sign_the_served_rows() {
    let keys = keys();
    let recording = sample(BOT_GRANTS);
    for case in recording["cases"].as_array().unwrap() {
        let card = &case["get"]["reply"]["result"];
        let now = card["createdAtMs"].as_i64().unwrap();
        let params = &case["approve"]["params"];
        assert!(
            answers(card, params, &keys, now).is_some(),
            "{}",
            case["case"]
        );
        let end = &case["approve"]["reply"]["result"]["elicitation"];
        assert_eq!(end["answeredChoiceId"], params["choiceId"]);
    }
}

/// Seven groups at once, one of them newer than this version, and as many repositories as fit in one record. Nobody has recorded a
/// yes to these cards, so this phone's own key signs. What it signs are the bytes that the vault filed.
#[test]
fn a_bots_card_with_every_group_is_whole_and_signs_the_filed_bytes() {
    let recording = sample("bot-grants-served-v1.3/issue-label-cards.json");
    let mut seen = Vec::new();
    for case in recording["cases"].as_array().unwrap() {
        let name = case["case"].as_str().unwrap();
        let card = &case["get"]["reply"]["result"];
        let filed = &case["file"]["params"]["grant"];
        for bytes in ["record_b64url", "payload_b64url"] {
            assert_eq!(card["grant"][bytes], filed[bytes], "{name}");
        }
        let mut phone = Phone::new();
        phone.now.real = card["createdAtMs"].as_i64().unwrap();
        phone.vault = home_of(card);
        phone.opens(Some(card), id(card));
        phone.reads(card);
        phone.may_sign(ready(&own_key().public()));
        phone.waits(SECOND);

        let signed = phone.page().signed.expect("a card to sign");
        assert_eq!(signed.only_no, [], "{name}");
        let Some(Facts::Permission(permission)) = signed.facts.as_deref() else {
            panic!("{name}: a permission")
        };
        let row = &parts(&filed["payload_b64url"])["rows"];
        assert_eq!(permission.rows.len(), row.as_array().unwrap().len());
        seen.push((permission.rows.len(), permission.rows[0].abilities.len()));

        let sign = phone.allows_for_sure();
        // The signature covers the digest of the record, and the record names that of its payload.
        let says: Value = serde_json::from_slice(&sign.bytes).unwrap();
        let record = decode(&filed["record_b64url"]);
        assert_eq!(says["record_digest"], digest(&record), "{name}");
        let named = &parts(&filed["record_b64url"])["payload_digest"];
        assert_eq!(*named, digest(&decode(&filed["payload_b64url"])), "{name}");
        let (_, sent) = answer_of(&phone.gives(&sign)).expect("the yes goes out");
        assert_eq!(sent["choiceId"], "approve", "{name}");
        let one = sent
            .get("grantSignature")
            .unwrap_or_else(|| &sent["grantSignatures"][0]);
        let signature = decode(&one["signature_b64url"]);
        assert!(own_key().public().has_signed(&sign.bytes, &signature));
    }
    assert_eq!(seen, [(1, 7), (42, 7), (3, 1)]);
}

#[test]
fn saved_keys_on_a_new_computer_are_answered_as_recorded() {
    let keys = keys();
    for name in [
        "v4",
        "local-v2",
        "local-v2-ssh",
        "v4-flat-host",
        "v4-flat-prefix",
        "v4-flat-login",
    ] {
        let file = |what: &str| {
            recorded(&format!(
                "secret-use-fleet-statements-v1/{name}-{what}.json"
            ))
        };
        let (get, answer) = (file("get"), file("answer"));
        let params = &answer["params"];
        let now = parts(&params["envelope_b64url"])["issued_at_ms"].as_i64();
        answers(&get["reply"]["result"], params, &keys, now.unwrap()).unwrap();
    }
}

/// What the vault's contract prints and what the vault has recorded, with its own signatures.
#[test]
fn the_vaults_calls_are_those_of_its_own_samples() {
    let phone_key = own_key().public();
    let mut card = recorded("secret-use-approval-v1/single-phone-get.json")["result"].clone();
    card["elicitationId"] = "card-1".into();
    let calls = recorded("vault-access-approval-vectors-v1/cases.json");
    let mut samples = vec![(
        card,
        "hour",
        recorded("vault-wire-contract-v1/approve.request.json"),
    )];
    for (name, call) in [
        ("grant-with-computer", "approve_phone_allow"),
        ("enroll-zero-grants", "approve_enroll_zero_grants"),
        ("enroll-four-grants", "approve_enroll_four_grants"),
    ] {
        let path = format!("vault-access-cards-served-v1/{name}-get-reply.json");
        let mut cases = calls["cases"].as_array().unwrap().iter();
        let found = cases.find(|case| case["name"] == call).unwrap();
        samples.push((
            recorded(&path)["result"].clone(),
            "allow",
            found["params"].clone(),
        ));
    }
    for (card, length, mut expected) in samples {
        let now = parts(&expected["envelope_b64url"])["issued_at_ms"].as_i64();
        let signature = decode(&expected["signature_b64url"]);
        let actions = plays(&card, length, now.unwrap(), &phone_key, &signature);
        let yes = handed_of(&actions).expect("it's for the vault");
        expected["signature_b64url"] = small(&expected["signature_b64url"]);
        let params: Value = serde_json::from_str(&yes.params).unwrap();
        assert_eq!(params, expected);
        let answer: Value = serde_json::from_str(&yes.answer).unwrap();
        assert_eq!(answer["choiceId"], "allow");
        assert_eq!(
            answer["clientFeatures"],
            json!(phone_approval::CLIENT_FEATURES)
        );
    }
}

/// The recorded signature of the settings is only a placeholder, so what the phone signs is compared, and the answer around it.
#[test]
fn settings_are_signed_as_recorded() {
    let sample = recorded("config-plan-files-v1/phone-approve.json");
    let card = &sample["operator_reads"][1]["reply"]["result"];
    let params = &sample["answer"]["params"];
    let says = parts(&params["statement"]);
    let text = |name: &str| says[name].as_str().unwrap();
    let session = phone_signed::Session::new(
        text("computer"),
        phone_signed::Pairing::new(text("device_fingerprint")).unwrap(),
        text("pairing_id"),
    );
    let mut phone = Phone::new();
    phone.now.real = text("issued_at_ms").parse::<i64>().unwrap() - SECOND;
    phone.vault = home_of(card);
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.may_sign(SigningHere::Ready(Box::new(Signer {
        session,
        ..crate::signed_support::signer()
    })));
    phone.waits(SECOND);
    let sign = phone.allows_for_sure();
    assert_eq!(sign.bytes, decode(&params["statement"]));
    let (_, sent) = answer_of(&phone.gives(&sign)).unwrap();
    let mut sent = without_features(&sent);
    sent.insert(
        "signature_b64url".to_owned(),
        params["signature_b64url"].clone(),
    );
    assert_eq!(sent, without_features(params));
}

/// Every other recorded card, signed with a key of our own: the page lets it out, and the envelope is the recorded one but for
/// what names the phone.
#[test]
fn installs_with_requests_go_to_the_vault() {
    for (get, answer) in [
        (
            "flow-install-secrets-v1/phone-get",
            "flow-install-secrets-v1/allow",
        ),
        (
            "flow-install-secrets-v2/phone-get",
            "flow-install-secrets-v2/allow",
        ),
        (
            "flow-install-entry-statements-v1/credential-phone",
            "flow-install-entry-statements-v1/credential-phone",
        ),
        (
            "flow-install-entry-statements-v1/mixed-paired-desktop",
            "flow-install-entry-statements-v1/mixed-paired-desktop",
        ),
    ] {
        let (get, answer) = (
            recorded(&format!("{get}.json")),
            recorded(&format!("{answer}.json")),
        );
        let card = &get.get("get").unwrap_or(&get)["reply"]["result"];
        let params = &answer.get("answer").unwrap_or(&answer)["params"];
        let now = parts(&params["envelope_b64url"])["issued_at_ms"].as_i64();
        let mut phone = Phone::new();
        phone.now.real = now.unwrap() - SECOND;
        phone.vault = home_of(card);
        phone.opens(Some(card), id(card));
        phone.reads(card);
        phone.is_ready();
        phone.waits(SECOND);
        let yes = handed_of(&phone.allows_and_signs()).expect("it's for the vault");
        let sent: Value = serde_json::from_str(&yes.answer).unwrap();
        assert_eq!(without_features(&sent), without_features(params));
        assert!(yes.all_or_nothing);
    }
}

/// An automation with a key for a port. What the page shows is the text of the owner's library, and the envelope is the recorded one.
#[test]
fn an_automation_with_a_key_for_a_port_goes_to_the_vault() {
    let all = recorded("secret-rule-port-v1/install-card.json");
    let calls = &all["paired-phone"];
    let card = &calls["get"]["reply"]["result"];
    let params = &calls["approve"]["answer"]["params"];
    let mut phone = Phone::new();
    let now = parts(&params["envelope_b64url"])["issued_at_ms"].as_i64();
    phone.now.real = now.unwrap() - SECOND;
    phone.vault = home_of(card);
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.is_ready();
    phone.waits(SECOND);
    let Some(Facts::Install(install)) = phone.signed().facts.as_deref().cloned() else {
        panic!("an automation")
    };
    let texts: Vec<String> = (install.requests.iter())
        .flat_map(|request| match &request.goes_to {
            phone_signed::Destination::Key { rules, .. } => rules.iter(),
            other => panic!("a key, not {other:?}"),
        })
        .map(|rule| rule.text.clone())
        .collect();
    assert_eq!(json!(texts), all["rule_texts"]);

    let yes = handed_of(&phone.allows_and_signs()).expect("it's for the vault");
    let sent = serde_json::from_str(&yes.answer).unwrap();
    assert_eq!(without_features(&sent), without_features(params));
}

/// Each recorded card with several signed things, as it goes over the page: the yes of the phone, and the no. What the yes is
/// called is the card's own matter.
#[test]
fn cards_with_one_signature_for_several_things_are_answered_as_recorded() {
    let batch = ["two-records", "six-records"].map(|name| ("grant-card-batch-v2", name));
    let made_up = [
        "two-keys",
        "two-keys-and-connection",
        "one-key-and-connection",
    ]
    .map(|name| ("flow-install-grants-v2", name));
    let filed = ["real-two-keys", "real-mixed-flow-and-connection"]
        .map(|name| ("flow-install-grants-v2", name));
    let mut yeses = std::collections::BTreeSet::new();
    let mut over_the_vault = 0;
    for (set, name) in batch.into_iter().chain(made_up).chain(filed) {
        let inputs = recorded(&format!("{set}/signing-input.json"));
        let input = &inputs[name]["paired-phone"];
        let key = PublicKey::new(&decode(&input["public_key_b64url"])).unwrap();
        let file = recorded(&format!("{set}/{name}.json"));
        let card = &file["get"]["reply"];
        let call = &file["approve"]["paired-phone"];
        let mut expected = without_features(&call["answer"]["params"]);
        let signature = &mut expected["grantListSignature"]["signature_b64url"];
        *signature = small(signature);
        let choice = expected["choiceId"].as_str().unwrap().to_owned();
        let now = card["createdAtMs"].as_i64().unwrap();
        let signature = decode(&input["signature_b64url"]);
        let actions = plays(card, &choice, now, &key, &signature);
        let answer = match handed_of(&actions) {
            Some(yes) => {
                let params: Value = serde_json::from_str(&yes.params).unwrap();
                let example = &call["vault_part"]["call"]["params"];
                assert_eq!(params["digests"], example["digests"], "{name}");
                assert_eq!(params["envelope_b64url"], example["envelope_b64url"]);
                over_the_vault += 1;
                serde_json::from_str(&yes.answer).unwrap()
            }
            None => answer_of(&actions).expect("it goes to the card").1,
        };
        assert_eq!(without_features(&answer), expected, "{name}");
        declines(card, &file["decline"]["answer"]["params"]);
        yeses.insert(choice);
    }
    assert_eq!(over_the_vault, 3);
    assert_eq!(yeses.len(), 2, "both names of a yes: {yeses:?}");
}

/// "For an hour" is a permission that this phone finishes at the yes. The answer names the time instead of the record.
#[test]
fn an_hour_from_the_yes_is_answered_as_recorded() {
    let keys: BTreeMap<String, PublicKey> = [7, 8]
        .map(|seed| Key::new(seed).public())
        .map(|key| (key.fingerprint().as_str().to_owned(), key))
        .into();
    for file in ["key-card", "login-card-in-its-last-hour"] {
        let all = recorded(&format!("grant-hour-v1-pretag/{file}.json"));
        for route in ["paired-phone", "paired-desktop", "local-desktop"] {
            let card = &all[route]["get"]["reply"]["result"];
            for answer in ["answer", "another_time"] {
                let params = &all[route][answer]["params"];
                let now = params["issuedAtMs"].as_i64().unwrap();
                assert_eq!(
                    answers(card, params, &keys, now),
                    Some(()),
                    "{file} {route}"
                );
            }
        }
    }
}

/// The computer doesn't take a time that can't be right, and the card stays open. The reply has the computer's time, by which the app
/// sets its clock for this computer, and the next yes goes by that one.
#[test]
fn an_hour_with_a_refused_time_is_signed_again_by_the_clock_of_the_computer() {
    let hour = "grant:39393939393939393939393939393939";
    let all = recorded("grant-hour-v1-pretag/time-refusals.json");
    let first = recorded("grant-hour-v1-pretag/key-card.json");
    let card = &first["paired-phone"]["get"]["reply"]["result"];
    for code in ["signed_before_card", "signed_ahead", "hour_over"] {
        let mut phone = Phone::new();
        phone.now.real = 1_700_000_000_000 + 5 * 60_000;
        phone.vault = home_of(card);
        phone.opens(Some(card), id(card));
        phone.reads(card);
        phone.may_sign(ready(&own_key().public()));
        phone.waits(SECOND);
        phone.chooses(hour);
        phone.waits(SECOND);
        let signs = |phone: &mut Phone| {
            let sign = sign_of(&phone.allows()).unwrap_or_else(|| panic!("{:?}", phone.page()));
            let signature = own_key().sign(&sign.bytes);
            let actions = phone.is_signed(sign.id, SignEnd::Signature(signature));
            answer_of(&actions).expect("the answer goes out")
        };
        let (number, sent) = signs(&mut phone);
        assert_eq!(sent["choiceId"], hour);

        let reply = &all[code]["refused"]["reply"];
        assert_eq!(reply["result"]["code"], code);
        let served = &reply["result"]["elicitation"]["servedAtMs"];
        let served = served.as_i64().unwrap();
        phone.is_answered(number, serde_json::to_vec(reply).unwrap());
        assert_eq!(phone.state(), State::Open { without: None }, "{code}");
        assert_eq!(phone.page().line, Some(Line::NotAnswered));
        let clock = served - phone.now.steady;
        phone.may_sign_at(ready(&own_key().public()), Some(clock));
        phone.waits(SECOND);
        assert_eq!(phone.yes().choice.id, hour, "the choice is still there");
        let (_, sent) = signs(&mut phone);
        let issued = sent["issuedAtMs"].as_i64().unwrap();
        assert!(
            (served..served + 10_000).contains(&issued),
            "{code}: {issued}"
        );
    }
}
