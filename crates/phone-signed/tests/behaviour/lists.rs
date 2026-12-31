//! Cards with several signed things: several permissions on one card, and the one signature over all of them, by the owners'
//! recordings and by cards made for one question each.

use std::collections::BTreeMap;

use cingulate_grant::Names;
use phone_signed::{Facts, Holder, Lasts, MAX_THINGS, OnlyNo, PublicKey, Reach};
use serde_json::{Value, json};

use crate::installs::list_of;
use crate::recorded::small;
use crate::support::{
    FILED, MINUTE, Phone, at, bare, canonical, decode, encode, grant_card, parts, record_for,
    sample, served, signed, without_features,
};

const BATCH: &str = "grant-card-batch-v2";
const INSTALL: &str = "flow-install-grants-v2";

fn card_of(file: &Value) -> &Value {
    &file["get"]["reply"]
}

/// Each device that has signed with a phone's kind of key: its key, the text and its signature.
fn devices(inputs: &Value) -> Vec<(&str, PublicKey, Vec<u8>, Vec<u8>)> {
    (inputs.as_object().unwrap().iter())
        .filter(|(_, input)| input["algorithm"] == "p256")
        .map(|(name, input)| {
            let key = PublicKey::new(&decode(&input["public_key_b64url"])).unwrap();
            let (text, signature) = (&input["text_b64url"], &input["signature_b64url"]);
            (name.as_str(), key, decode(text), decode(signature))
        })
        .collect()
}

/// When the devices signed, by the clock of the computer.
fn moment(card: &Value) -> i64 {
    card["createdAtMs"].as_i64().unwrap()
}

fn recorded_answer(file: &Value, device: &str) -> Value {
    let mut answer = file["approve"][device]["answer"]["params"].clone();
    let signature = &mut answer["grantListSignature"]["signature_b64url"];
    *signature = small(signature);
    answer
}

/// Of each recorded card and device: the text is the same byte for byte, the signature is good for it, and the answer with it is
/// the one that Approvals has taken.
#[test]
fn several_permissions_are_signed_and_answered_as_recorded() {
    let inputs = sample(&format!("{BATCH}/signing-input.json"));
    let mut compared = 0;
    for (name, inputs) in inputs.as_object().unwrap() {
        let file = sample(&format!("{BATCH}/{name}.json"));
        let card = signed(card_of(&file));
        assert_eq!(card.only_no(), [], "{name}");
        assert!(card.signs_a_list() && card.takes_a_list(), "{name}");
        for (device, key, text, signature) in devices(inputs) {
            let now = at(moment(card_of(&file)));
            let made = card.prepare("approve", bare(key.fingerprint()), now);
            let made = made.unwrap();
            assert_eq!(made.bytes(), text, "{name} {device}");
            let answer = made.answer(&signature, &key).unwrap();
            let recorded = recorded_answer(&file, device);
            assert_eq!(answer, without_features(&recorded), "{name} {device}");
            compared += 1;
        }
        let no = &file["decline"]["answer"]["params"];
        assert_eq!(card.decline().unwrap(), without_features(no));
    }
    assert_eq!(compared, 6);
}

#[test]
fn the_recorded_plugin_permissions_keep_their_names_and_share_a_signature() {
    let file = sample(&format!("{BATCH}/plugins.json"));
    let card = signed(card_of(&file));
    assert_eq!(card.only_no(), []);
    assert!(card.signs_a_list() && card.takes_a_list());
    let Some(Facts::Permissions(permissions)) = card.facts() else {
        panic!("a list of plugin permissions");
    };
    let names: Vec<_> = permissions
        .iter()
        .map(|permission| permission.rows[0].subject.name.name.as_deref().unwrap())
        .collect();
    assert_eq!(names, ["Mail (me@example.com)", "Mail", "Post"]);

    // The plugin batch uses the same devices as the other batches; its answer carries its own signature.
    let inputs = sample(&format!("{BATCH}/signing-input.json"));
    let mut compared = 0;
    for (device, key, ..) in devices(&inputs["two-records"]) {
        let expected = recorded_answer(&file, device);
        let list = &expected["grantListSignature"];
        assert_eq!(list["digests"].as_array().unwrap().len(), 3);
        let signature = decode(&list["signature_b64url"]);
        let sign = card
            .prepare(
                "approve",
                bare(key.fingerprint()),
                at(moment(card_of(&file))),
            )
            .unwrap();
        assert_eq!(
            sign.answer(&signature, &key).unwrap(),
            without_features(&expected)
        );
        compared += 1;
    }
    assert_eq!(compared, 3);
    assert_eq!(
        card.decline().unwrap(),
        without_features(&file["decline"]["answer"]["params"])
    );
}

/// The longest card that Approvals takes: one signature of a phone over 64 permissions, and the answer that was taken.
#[test]
fn the_longest_recorded_card_is_signed_and_answered_as_recorded() {
    let file = sample("grant-card-batch-v2.1-pretag/most-records.json");
    let card = signed(card_of(&file));
    assert_eq!(card.only_no(), []);
    let Some(Facts::Permissions(permissions)) = card.facts() else {
        panic!("a list of permissions");
    };
    assert_eq!(permissions.len(), MAX_THINGS);

    let mut recorded = file["answer"]["params"].clone();
    let signature = &mut recorded["grantListSignature"]["signature_b64url"];
    *signature = small(signature);
    let signature = decode(signature);
    // The phone of the shorter cards has signed this one, too.
    let inputs = sample(&format!("{BATCH}/signing-input.json"));
    let (_, key, ..) = (devices(&inputs["two-records"]).into_iter())
        .find(|(device, ..)| *device == "paired-phone")
        .unwrap();
    let made = card
        .prepare(
            "approve",
            bare(key.fingerprint()),
            at(moment(card_of(&file))),
        )
        .unwrap();
    assert_eq!(
        made.answer(&signature, &key).unwrap(),
        without_features(&recorded)
    );
}

/// The same for automations. With a connection the envelope of the vault stands in the list, too, and both calls carry it.
#[test]
fn automations_are_signed_and_answered_as_recorded() {
    let inputs = sample(&format!("{INSTALL}/signing-input.json"));
    let (mut to_the_card, mut to_the_vault) = (0, 0);
    for (name, inputs) in inputs.as_object().unwrap() {
        let file = sample(&format!("{INSTALL}/{name}.json"));
        let card = signed(card_of(&file));
        assert_eq!(card.only_no(), [], "{name}");
        assert!(card.signs_a_list() && card.takes_a_list(), "{name}");
        // The cards that Automations itself has filed (`real-`) call their yes something else than the made-up ones.
        let yes = card.choices().next().unwrap().id.clone();
        for (device, key, text, signature) in devices(inputs) {
            let now = at(moment(card_of(&file)));
            let made = card.prepare(&yes, bare(key.fingerprint()), now).unwrap();
            assert_eq!(made.bytes(), text, "{name} {device}");
            let mut recorded = recorded_answer(&file, device);
            if !made.is_for_the_vault() {
                let answer = made.answer(&signature, &key).unwrap();
                assert_eq!(answer, without_features(&recorded), "{name} {device}");
                to_the_card += 1;
                continue;
            }
            let both = made.for_the_vault(&signature, &key, &["one"]).unwrap();
            recorded["clientFeatures"] = json!(["one"]);
            let answer: Value = serde_json::from_str(&both.answer).unwrap();
            assert_eq!(answer, recorded, "{name} {device}");
            let params: Value = serde_json::from_str(&both.params).unwrap();
            let example = &file["approve"][device]["vault_part"]["call"]["params"];
            assert_eq!(params["envelope_b64url"], example["envelope_b64url"]);
            assert_eq!(params["digests"], example["digests"]);
            let signature = small(&example["signature_b64url"]);
            assert_eq!(params["signature_b64url"], signature);
            to_the_vault += 1;
        }
        let no = &file["decline"]["answer"]["params"];
        assert_eq!(card.decline().unwrap(), without_features(no));
    }
    assert_eq!((to_the_card, to_the_vault), (6, 9));

    // One signed thing has nothing to put on a list. It keeps its own form, and its card says nothing about lists.
    let file = sample(&format!("{INSTALL}/one-key.json"));
    let card = signed(card_of(&file));
    assert_eq!(card.only_no(), []);
    assert!(!card.signs_a_list() && !card.takes_a_list());
    let keys: BTreeMap<String, PublicKey> = (inputs.as_object().unwrap().values())
        .flat_map(devices)
        .map(|(_, key, ..)| (key.fingerprint().as_str().to_owned(), key))
        .collect();
    let mut recorded = file["approve"]["paired-phone"]["answer"]["params"].clone();
    let its = &mut recorded["grantSignatures"][0];
    let key = &keys[its["signer"].as_str().unwrap()];
    let signature = decode(&its["signature_b64url"]);
    its["signature_b64url"] = small(&its["signature_b64url"]);
    let yes = card.choices().next().unwrap().id.clone();
    let made = card.prepare(&yes, bare(key.fingerprint()), at(FILED));
    let answer = made.unwrap().answer(&signature, key).unwrap();
    assert_eq!(answer, without_features(&recorded));
}

/// What the card says about its computer, for each reason that the owner knows.
#[test]
fn only_a_plain_true_says_that_a_computer_takes_a_list() {
    for set in [BATCH, INSTALL] {
        let cases = sample(&format!("{set}/signature-list-member.json"));
        for (name, case) in cases.as_object().unwrap() {
            let card = signed(card_of(case));
            let is_new = name == "everything-up-to-date";
            assert_eq!(card.takes_a_list(), is_new, "{set} {name}");
            assert_eq!(card.signs_a_list(), name != "one-signed-thing", "{name}");
            // What its computer can do is no part of what the card says.
            assert_eq!(card.only_no(), [], "{name}");
        }
        let (new, old) = (
            &cases["everything-up-to-date"],
            &cases["module-list-unreadable"],
        );
        assert!(signed(card_of(new)).is_same(&signed(card_of(old))));
        for word in [json!("true"), json!(1), json!(null), json!([true])] {
            let mut card = card_of(new).clone();
            card["signatureList"] = word;
            assert!(!signed(&card).takes_a_list());
        }
    }
}

/// Every one of the vault's six permissions is there with its own line, in the order of the card, and none is summed up.
#[test]
fn each_permission_of_the_vaults_own_card_is_in_the_facts() {
    let file = sample(&format!("{BATCH}/six-records.json"));
    let served = card_of(&file)["grant"]["records"].as_array().unwrap();
    let card = signed(card_of(&file));
    let Some(Facts::Permissions(all)) = card.facts() else {
        panic!("several permissions")
    };
    assert_eq!((all.len(), served.len()), (6, 6));
    for (permission, served) in all.iter().zip(served) {
        let payload = parts(&served["payload_b64url"]);
        assert_eq!(permission.records[0].grant_id, payload["grant_id"]);
        let computers: Vec<Value> = (permission.computers.iter())
            .map(|computer| json!(computer.machine_id))
            .collect();
        assert_eq!(json!(computers), payload["computers"]);
        assert_eq!(
            permission.rows.len(),
            payload["rows"].as_array().unwrap().len()
        );
    }
    let holders: Vec<bool> = (all.iter())
        .map(|one| matches!(one.rows[0].holder, Holder::Fonso { .. }))
        .collect();
    assert_eq!(holders, [true, false, false, false, false, false]);
    let choice = card.choices().next().unwrap();
    assert_eq!(choice.reach, Reach::ListedComputers);
    // They last until somebody revokes them, so it takes a second tap, like one of them alone.
    assert_eq!(
        (choice.lasts, choice.reaches_far),
        (Some(Lasts::UntilRevoked), true)
    );
}

/// A permission for a secret, by its number and its end.
fn entry(number: usize, change: impl FnOnce(&mut Value)) -> Value {
    let file = sample(&format!("{BATCH}/two-records.json"));
    let mut payload = parts(&card_of(&file)["grant"]["records"][0]["payload_b64url"]);
    payload["grant_id"] = json!(format!("{number:032x}"));
    change(&mut payload);
    let payload = canonical(&payload);
    let record = record_for(&payload, FILED, FILED + MINUTE);
    served(&encode(&record), &encode(&payload), &Names::default())
}

fn card_with(records: &[Value]) -> Value {
    let options = json!([
        {"id": "approve", "label": "Approve", "effect": "grant"},
        {"id": "decline", "label": "Decline", "effect": "decline"},
    ]);
    let mut card = grant_card("claustrum", &json!({"records": records}), &options);
    card["signatureList"] = true.into();
    card
}

fn plain(count: usize) -> Vec<Value> {
    (1..=count).map(|number| entry(number, |_| {})).collect()
}

/// As many as one signature can be over, and each of them can be found in it.
#[test]
fn from_two_to_as_many_as_a_signature_takes() {
    let phone = Phone::new(7);
    for count in [2, MAX_THINGS] {
        let records = plain(count);
        let card = signed(&card_with(&records));
        assert_eq!(card.only_no(), [], "{count}");
        let made = card
            .prepare("approve", bare(&phone.key()), at(FILED))
            .unwrap();
        let digests: Vec<String> = (records.iter())
            .map(|one| crate::installs::digest(&one["record_b64url"]))
            .collect();
        let text = std::str::from_utf8(made.bytes()).unwrap();
        assert_eq!(text, list_of(&digests, phone.key().as_str()));
    }
    let more = signed(&card_with(&plain(MAX_THINGS + 1)));
    assert_eq!(more.only_no(), [OnlyNo::TooManyThings(MAX_THINGS + 1)]);
    for count in [0, 1] {
        let fewer = signed(&card_with(&plain(count)));
        assert_eq!(fewer.only_no(), [OnlyNo::Unreadable("grant")], "{count}");
    }
}

/// The yes is for all of them. So whatever is wrong with one leaves only the no for the whole card.
#[test]
fn one_bad_permission_leaves_only_the_no_for_all() {
    let good = || entry(1, |_| {});
    let refused = |records: &[Value]| {
        let card = signed(&card_with(records));
        assert_eq!(card.choices().count(), 0);
        assert!(card.decline().is_some());
        card.only_no().to_vec()
    };
    let mut unreadable = entry(2, |_| {});
    unreadable["payload_b64url"] = json!("e30");
    assert_eq!(
        refused(&[good(), unreadable]),
        [OnlyNo::Unreadable("payload")]
    );
    // What the computer has drawn of it isn't signed, and the page doesn't show it.
    let mut redrawn = entry(2, |_| {});
    redrawn["card"]["rows"][0]["holder"]["workers"] = json!(true);
    assert_eq!(signed(&card_with(&[good(), redrawn])).only_no(), []);
    let mut more = entry(2, |_| {});
    more["description"] = json!("only this one");
    assert_eq!(refused(&[good(), more]), [OnlyNo::Unreadable("grant")]);
    let contradicts = [OnlyNo::Contradiction("records")];
    assert_eq!(refused(&[good(), good()]), contradicts, "the same twice");
    let other = entry(2, |payload| payload["decision"] = json!("use"));
    assert_eq!(refused(&[good(), other]), contradicts, "another decision");
    // In a permission for a secret the owner's library lets no such sign pass, and in one for a folder it does.
    let of_a_folder = |number, folder: &str| {
        entry(number, |payload| {
            *payload = json!({
                "kind": "grant-payload/v1", "grant_id": payload["grant_id"], "issuer": "plexus",
                "decision": "use", "computers": payload["computers"], "expires_at_ms": null, "replaces": [],
                "rows": [{
                    "holder": {"kind": "project", "project_root": folder},
                    "subject": {"kind": "connection", "id": "calendar"},
                    "actions": [{
                        "id": "read", "definition_digest": "00".repeat(32), "label": "Read it", "effect": "read",
                    }],
                }],
            });
        })
    };
    let mut hidden = card_with(&[of_a_folder(1, "/garden"), of_a_folder(2, "/gar\u{202e}den")]);
    hidden["requesterLabel"] = json!("reserved:plexus");
    assert_eq!(signed(&hidden).only_no(), [OnlyNo::HiddenCharacters]);

    let mut beside = card_with(&plain(2));
    beside["grant"]["alternatives"] = json!([]);
    assert_eq!(signed(&beside).only_no(), [OnlyNo::Unreadable("grant")]);
    let mut without = card_with(&plain(2));
    without["options"].as_array_mut().unwrap().remove(1);
    assert_eq!(signed(&without).only_no(), [OnlyNo::Choices]);
}

/// Different ends are said by each permission for itself.
#[test]
fn a_common_length_is_only_said_when_there_is_one() {
    let ends = |number, end: i64| entry(number, |payload| payload["expires_at_ms"] = json!(end));
    let choice = |records: &[Value]| {
        let card = signed(&card_with(records));
        assert_eq!(card.only_no(), []);
        let choice = card.choices().next().unwrap().clone();
        (choice.lasts, choice.reaches_far)
    };
    let end = FILED + 60 * MINUTE;
    let until = Some(Lasts::Until { ends_at_ms: end });
    assert_eq!(choice(&[ends(1, end), ends(2, end)]), (until, false));
    assert_eq!(choice(&[ends(1, end), ends(2, end + 1)]), (None, false));
    assert_eq!(choice(&[ends(1, end), entry(2, |_| {})]), (None, true));
}
