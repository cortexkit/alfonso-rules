//! The owners' recorded cards: what they say, which bytes are signed, and the answer word for word.
//!
//! The recorded signatures were made by the owners' own code over their own bytes. So an answer that takes them proves that
//! the bytes made here are the same.

use std::collections::BTreeMap;

use cingulate_grant::Names;
use cortexkit_fleet_records::{
    Context, DeviceKey, KeyBook, Kind, Record as FleetRecord, Signer, encode_container, verify,
};
use p256::ecdsa::Signature;
use phone_signed::{
    Ability, Applies, ApprovalKey, Automation, Change, Compared, Computer, Decision, Destination,
    Effect, Entry, Facts, File, FileOperation, FileScope, FileState, Holder, Lasts, Launch,
    ModuleEffect, ModuleStart, Named, NotHere, OnlyNo, Pairing, Permission, Policy, ProgramChange,
    PublicKey, Reach, Reading, Record, ReplacesUnreadable, ResourceKind, Rule, RunsOn, SafetyLevel,
    SafetyLevelChange, Session, Settings, SignedCard, SignsAs, Source, SubjectKind, TakesEffect,
    Transition, Value as Shown, VaultRequest,
};
use serde_json::{Value, json};

use crate::support::{
    FILED, MINUTE, Phone, alternatives_card, at, bare, by, canonical, decode, encode,
    permission_card, reading, record_for, recorded_keys, sample, settings_card, signed,
    without_features,
};

const HEAD_ONLY: &str = "16161616161616161616161616161616";
const LASTING: &str = "23232323232323232323232323232323";
const WITH_WORKERS: &str = "24242424242424242424242424242424";

/// The recorded signature in the form in which it leaves this phone.
pub fn small(signature: &Value) -> Value {
    let signature = Signature::from_der(&decode(signature)).unwrap();
    let signature = signature.normalize_s().unwrap_or(signature);
    encode(signature.to_der().as_bytes())
}

/// Answers `card` as the recorded `params` do, with the recorded signatures, and compares. `None` if the recorded device
/// signs with an RSA key, which a phone never has.
pub fn answer_as_recorded(
    card: &SignedCard,
    params: &Value,
    keys: &BTreeMap<String, PublicKey>,
    now: i64,
) -> Option<()> {
    let mut expected = without_features(params);
    let mut signatures = Vec::new();
    let mut signer = None;
    let mut take = |of: &mut Value| {
        if let Some(key) = keys.get(of["signer"].as_str().unwrap_or_default()) {
            signer = Some(key.clone());
            signatures.push(decode(&of["signature_b64url"]));
            of["signature_b64url"] = small(&of["signature_b64url"]);
        }
    };
    if let Some(one) = expected.get_mut("grantSignature") {
        take(one);
    }
    if let Some(Value::Array(all)) = expected.get_mut("grantSignatures") {
        all.iter_mut().for_each(&mut take);
    }
    if let Some(envelope) = expected.get("envelope_b64url") {
        let envelope: Value = serde_json::from_slice(&decode(envelope)).unwrap();
        signer = keys
            .get(envelope["device_fingerprint"].as_str().unwrap())
            .cloned();
        let signature = expected.get_mut("signature_b64url").unwrap();
        signatures.push(decode(signature));
        *signature = small(signature);
    }
    let signer = signer?;
    let choice = params["choiceId"].as_str().unwrap();
    let to_sign = card
        .prepare(choice, bare(signer.fingerprint()), at(now))
        .unwrap();
    let [signature] = &signatures[..] else {
        panic!("a card takes one signature")
    };
    assert_eq!(to_sign.answer(signature, &signer).unwrap(), expected);
    Some(())
}

#[test]
fn single_permissions_are_answered_as_recorded() {
    let keys = recorded_keys();
    let (mut signed_here, mut declined) = (0, 0);
    for path in [
        "grant-card-v2.3/cases.json",
        "grant-card-secrets-v1/cases.json",
    ] {
        for case in sample(path)["cases"].as_array().unwrap() {
            let get = if case.get("get").is_some() {
                "get"
            } else {
                "operator_get_pending"
            };
            let card = signed(&case[get]["reply"]["result"]);
            assert_eq!(card.only_no(), [], "{}", case["case"]);
            assert_eq!(card.choices().count(), 1);
            let answers = [
                &case["approve"],
                &case["answer"],
                &case["decline"]["answer"],
            ];
            for params in answers.map(|answer| &answer["params"]) {
                match params["choiceId"].as_str() {
                    Some("approve") => {
                        signed_here +=
                            answer_as_recorded(&card, params, &keys, FILED).map_or(0, |()| 1);
                    }
                    Some("decline") => {
                        assert_eq!(card.decline().unwrap(), without_features(params));
                        declined += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    assert_eq!((signed_here, declined), SINGLE_ANSWERS);
}

/// How many recorded answers there are that a phone's kind of key has signed, and how many times no.
const SINGLE_ANSWERS: (i32, i32) = (29, 28);

#[test]
fn every_choice_of_how_long_is_answered_as_recorded() {
    let keys = recorded_keys();
    for (set, without_hour) in [
        ("grant-card-alternatives-v1", false),
        ("grant-card-alternatives-v1-0.98.0", true),
    ] {
        let corpus = sample(&format!("{set}/cases.json"));
        let card = signed(&corpus["served"]["get"]["reply"]["result"]);
        let mut answered = 0;
        for answer in corpus["answers"].as_array().unwrap() {
            if answer["route"] == "local-desktop" {
                continue;
            }
            let params = &answer["answer"]["params"];
            if params["choiceId"] == "decline" {
                assert_eq!(card.decline().unwrap(), without_features(params));
            } else {
                answer_as_recorded(&card, params, &keys, FILED).unwrap();
            }
            answered += 1;
        }
        assert_eq!(answered, 12, "{set}");
        let again = &corpus["vault_refiles_after_rejection"];
        assert_eq!(signed(&again["fresh_get"]["reply"]["result"]).only_no(), []);
        if without_hour {
            let mut answered = 0;
            for answer in corpus["without_an_hour"].as_array().unwrap() {
                let card = signed(&answer["get"]["reply"]["result"]);
                assert_eq!(card.choices().count(), 4);
                assert!(
                    card.choices()
                        .all(|choice| !matches!(choice.lasts, Some(Lasts::Hour { .. })))
                );
                if answer["route"] == "local-desktop" {
                    continue;
                }
                let params = &answer["answer"]["params"];
                if params["choiceId"] == "decline" {
                    assert_eq!(card.decline().unwrap(), without_features(params));
                } else {
                    answer_as_recorded(&card, params, &keys, FILED).unwrap();
                }
                answered += 1;
            }
            assert_eq!(answered, 10);
        }
    }
}

#[test]
fn a_card_with_a_choice_says_the_thing_once_and_each_choice_by_itself() {
    let sample = sample("grant-card-alternatives-v1/cases.json");
    let card = signed(&sample["served"]["get"]["reply"]["result"]);
    let vault = format!("fed-computer:{}", "1".to_owned() + &"0".repeat(31));
    let choices: Vec<_> = (card.choices())
        .map(|choice| {
            (
                choice.id.clone(),
                choice.lasts.unwrap(),
                choice.workers.unwrap(),
                choice.reach.clone(),
            )
        })
        .collect();
    let only_vault = Reach::OnlyVault {
        vault: vault.clone(),
    };
    let hour = Lasts::Hour {
        ends_at_ms: 1_800_003_599_000,
    };
    assert_eq!(
        choices,
        [
            ("once".to_owned(), Lasts::Once, false, only_vault.clone()),
            ("session".to_owned(), Lasts::Day, false, only_vault),
            (
                format!("grant:{HEAD_ONLY}"),
                hour,
                false,
                Reach::ListedComputers
            ),
            (
                format!("grant:{LASTING}"),
                Lasts::UntilRevoked,
                false,
                Reach::ListedComputers
            ),
            (
                format!("grant:{WITH_WORKERS}"),
                Lasts::UntilRevoked,
                true,
                Reach::ListedComputers
            ),
        ]
    );
    let record = |id: &str, ends_at_ms| Record {
        grant_id: id.to_owned(),
        fleet: "12".repeat(16),
        issued_at_ms: 1_799_999_999_000,
        deliver_until_ms: 1_800_000_600_000,
        ends_at_ms,
    };
    let expected = Permission {
        issuer: "claustrum".to_owned(),
        decision: Decision::Use,
        rows: vec![phone_signed::Row {
            holder: Holder::Fonso {
                name: nameless("agent-A"),
                workers: None,
            },
            subject: phone_signed::Subject {
                kind: SubjectKind::Secret,
                name: nameless("github-token"),
                destination: Some(Destination::Key {
                    rules: vec![rule("*.github.com", "/repos")],
                    location: "authorization_bearer".to_owned(),
                }),
            },
            resource: None,
            abilities: vec![use_secret()],
            signs_in: false,
            methods: Vec::new(),
        }],
        computers: vec![Computer {
            machine_id: "1".to_owned() + &"0".repeat(31),
            short_id: "10000000".to_owned(),
            name: None,
            named_by: String::new(),
            needs_id: true,
        }],
        replaces: Vec::new(),
        records: vec![
            record(WITH_WORKERS, None),
            record(HEAD_ONLY, Some(1_800_003_599_000)),
            record(LASTING, None),
        ],
        request: Some(VaultRequest {
            request_id: "01HF7YAT000000000000000001".to_owned(),
            vault,
            secret_version: "0".repeat(32),
            chat_owner: "reserved:prefrontal-core".to_owned(),
            chat: "H".to_owned(),
            chat_epoch: 1,
            durations: vec!["once".to_owned(), "session".to_owned()],
            ends_at_ms: 1_800_000_300_000,
        }),
    };
    assert_eq!(card.facts(), Some(&Facts::Permission(expected)));
}

fn nameless(id: &str) -> Named {
    Named {
        id: id.to_owned(),
        name: None,
        named_by: String::new(),
        needs_id: true,
    }
}

fn rule(host: &str, path_prefix: &str) -> Rule {
    Rule {
        host: host.to_owned(),
        port: None,
        path_prefix: path_prefix.to_owned(),
        text: format!("{host}{path_prefix}"),
    }
}

fn use_secret() -> Ability {
    Ability {
        effect: Effect::Send,
        label: "Use this secret".to_owned(),
        id: "use".to_owned(),
        digest: "68830269f3dbeae0fb95c89a3522b703a9dde4cfd673c99db667954f3e4f8bbe".to_owned(),
        is_set: false,
    }
}

#[test]
fn a_bots_permission_names_every_row_and_computer() {
    let cases = sample("grant-card-v2.3/cases.json");
    let find = |name: &str| {
        let case = (cases["cases"].as_array().unwrap().iter())
            .find(|case| case["case"] == name)
            .unwrap();
        let card = signed(&case["get"]["reply"]["result"]);
        let Some(Facts::Permission(permission)) = card.facts() else {
            panic!("a permission")
        };
        permission.clone()
    };
    let all = find("keep-existing-37-rows");
    assert_eq!(all.decision, Decision::KeepExisting);
    assert_eq!((all.rows.len(), all.computers.len()), (37, 2));
    let first = &all.rows[0];
    assert_eq!(first.subject.kind, SubjectKind::Bot);
    let resource = first.resource.as_ref().unwrap();
    assert_eq!(
        (resource.kind, resource.label.as_str()),
        (ResourceKind::Repository, "example-org/repo-00")
    );
    let abilities = |permission: &Permission| -> Vec<(Effect, String, bool)> {
        (permission.rows[0].abilities.iter())
            .map(|ability| (ability.effect, ability.label.clone(), ability.is_set))
            .collect()
    };
    let sets = [
        (Effect::Change, "Change"),
        (Effect::Read, "Read"),
        (Effect::Send, "Send"),
    ]
    .map(|(effect, label)| (effect, label.to_owned(), true));
    assert_eq!(abilities(&all), sets);
    // Sets stand first, and a single action beside them isn't lost.
    let mut mixed = sets.to_vec();
    mixed.push((Effect::Read, "List checks on a commit".to_owned(), false));
    assert_eq!(abilities(&find("use-mixed")), mixed);
}

#[test]
fn installs_with_one_permission_are_answered_as_recorded() {
    let keys = recorded_keys();
    let mut answered = 0;
    for (path, count) in [
        ("one-key.json", 1),
        ("two-keys.json", 2),
        ("vault-declared.json", 1),
    ] {
        let sample = sample(&format!("flow-install-grants-v1/{path}"));
        for (route, calls) in sample["routes"].as_object().unwrap() {
            let card = signed(&calls["get"]["reply"]["result"]);
            assert_eq!(card.only_no(), [], "{path} {route}");
            let no = &calls["decline"]["answer"]["params"];
            assert_eq!(card.decline().unwrap(), without_features(no));
            let params = &calls["approve"]["params"];
            // With several permissions these samples have a signature for each, and no computer takes that any more. The card
            // and the no are still right.
            if count == 1 {
                answer_as_recorded(&card, params, &keys, FILED).unwrap();
                answered += 1;
            }
        }
    }
    assert_eq!(answered, INSTALL_ANSWERS);
}

/// How many recorded installations a phone's kind of key has signed.
const INSTALL_ANSWERS: i32 = 6;

#[test]
fn an_install_says_what_the_automation_may_use() {
    let sample = sample("flow-install-grants-v1/two-keys.json");
    let card = signed(&sample["routes"]["paired-phone"]["get"]["reply"]["result"]);
    let Some(Facts::Install(install)) = card.facts() else {
        panic!("an install")
    };
    assert_eq!(
        install.automation,
        Automation {
            flow_id: "daily-fetch".to_owned(),
            install_id: "install-A".to_owned(),
            version: 7,
            code_hash: "0123456789abcdef".repeat(4),
            computer: Some(Computer {
                machine_id: "1".to_owned() + &"0".repeat(31),
                short_id: "10000000".to_owned(),
                name: Some("Study computer".to_owned()),
                named_by: "paired".to_owned(),
                needs_id: true,
            }),
        }
    );
    assert_eq!(install.runs_on, RunsOn::NotKnown);
    let used: Vec<_> = (install.permissions.iter())
        .map(|one| {
            let row = &one.permission.rows[0];
            let to = row.subject.destination.clone().unwrap();
            (
                one.request_id.as_str(),
                row.subject.name.id.as_str(),
                to,
                row.methods.join(" "),
            )
        })
        .collect();
    let key = Destination::Key {
        rules: vec![rule("api.github.com", "/repos")],
        location: "authorization_bearer".to_owned(),
    };
    let login = Destination::Login {
        origins: vec!["https://accounts.example.com".to_owned()],
    };
    assert_eq!(
        used,
        [
            (
                "01HF7YAT000000000000000011",
                "github-token",
                key,
                "GET POST".to_owned()
            ),
            (used[1].0, "site-password", login, String::new()),
        ]
    );
}

/// Where the owner says that two computers would look the same, the page has to show their ids. That includes one whose name is
/// what another one without a name is called, such as "Unknown computer ‹deadbeef2›".
#[test]
fn a_name_that_the_owner_calls_a_clash_never_stands_alone() {
    let (mut clashes, mut borrowed) = (0, 0);
    for case in sample("grant-payload-v1/valid.json")["cases"]
        .as_array()
        .unwrap()
    {
        // They're recorded for an invented service, and none but the real ones may ask.
        let real = |text: &Value| text.as_str().unwrap().replace("example-guard", "plexus");
        let payload = real(&case["payload_utf8"]).into_bytes();
        let issued_at_ms = case["record"]["issued_at_ms"].as_i64().unwrap();
        let record = record_for(&payload, issued_at_ms, issued_at_ms + MINUTE);
        for render in case["renders"].as_array().unwrap() {
            let drawn: Value = serde_json::from_str(&real(&render["card_jcs"])).unwrap();
            let mut card = permission_card(&record, &payload, &Names::default());
            card["grant"]["card"] = drawn.clone();
            let card = signed(&card);
            let at = format!("{} {}", case["case"], render["mode"]);
            assert_eq!(card.only_no(), [], "{at}");
            let Some(Facts::Permission(permission)) = card.facts() else {
                panic!("a permission")
            };
            for (computer, drawn) in
                (permission.computers.iter()).zip(drawn["computers"].as_array().unwrap())
            {
                if drawn["clash"] == true {
                    assert!(computer.needs_id, "{at}: {computer:?}");
                    clashes += 1;
                    let name = computer.name.as_deref().unwrap_or_default();
                    borrowed += usize::from(name.starts_with("Unknown computer"));
                }
            }
        }
    }
    assert!(clashes >= 20 && borrowed >= 6, "{clashes} {borrowed}");
}

#[test]
fn what_belongs_to_others_is_not_here() {
    let install = sample("flow-install-grants-v1/fleet-connect-only.json");
    let mut plain = install["routes"]["paired-phone"]["get"]["reply"]["result"].clone();
    let not_here = |card: &Value| match reading(card) {
        Reading::NotHere(why) => why,
        Reading::Here(_) => panic!("it isn't one of ours"),
    };
    plain["flowInstall"]
        .as_object_mut()
        .unwrap()
        .remove("secrets");
    assert_eq!(not_here(&plain), NotHere::PlainInstall);
    let card = |more: Value| {
        let mut card = json!({"elicitationId": "el_1", "kind": "grant", "options": []});
        card.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        card
    };
    assert_eq!(
        not_here(&card(json!({"kind": "vault_recovery_passkey"}))),
        NotHere::OtherKind
    );
    assert_eq!(
        not_here(&card(json!({"elicitationId": ""}))),
        NotHere::Unreadable
    );
    assert_eq!(not_here(&json!("el_1")), NotHere::Unreadable);
}

/// The owner's payloads by themselves, drawn with names and without. Each one becomes a card here.
#[test]
fn every_kind_of_row_can_be_read() {
    let sample = sample("grant-secrets-v1/valid.json");
    let mut seen = Vec::new();
    for case in sample["cases"].as_array().unwrap() {
        let payload = case["payload_utf8"].as_str().unwrap().as_bytes();
        let record = record_for(
            payload,
            case["record"]["issued_at_ms"].as_i64().unwrap(),
            FILED + MINUTE,
        );
        for render in case["renders"].as_array().unwrap() {
            let mut card = permission_card(&record, payload, &Names::default());
            // The owner's own drawing, not one made by the library that is asked again by the crate.
            card["grant"]["card"] =
                serde_json::from_str(render["card_jcs"].as_str().unwrap()).unwrap();
            let card = signed(&card);
            assert_eq!(card.only_no(), [], "{} {}", case["case"], render["mode"]);
            seen.push((
                format!(
                    "{}/{}",
                    case["case"].as_str().unwrap(),
                    render["mode"].as_str().unwrap()
                ),
                card,
            ));
        }
    }
    let permission = |name: &str| {
        let card = &seen.iter().find(|(there, _)| there == name).unwrap().1;
        match card.facts() {
            Some(Facts::Permission(permission)) => permission.clone(),
            _ => panic!("a permission"),
        }
    };
    let destination = |name: &str| {
        permission(name).rows[0]
            .subject
            .destination
            .clone()
            .unwrap()
    };
    // Nothing is shortened, and a star stays a star.
    let Destination::Key { rules, .. } = destination("multiple-host-rules/known") else {
        panic!("a key")
    };
    assert!(rules.len() > 1);
    let Destination::Login { origins } = destination("multiple-origins/known") else {
        panic!("a login")
    };
    assert!(origins.len() > 1);
    // The password is for a computer that isn't in the list.
    let elsewhere = permission("local-program-destination-only/known");
    let Some(Destination::Sudo { users, computer }) = &elsewhere.rows[0].subject.destination else {
        panic!("a password")
    };
    assert_eq!(users, &["root"]);
    assert!(
        elsewhere
            .computers
            .iter()
            .all(|listed| listed.machine_id != computer.machine_id)
    );
    // Two computers with the same name are told apart by their ids.
    let same = permission("same-flow-two-computers/same_computer_name");
    assert_eq!(same.computers.len(), 2);
    assert!(
        same.computers
            .iter()
            .all(|computer| computer.needs_id && computer.name.is_some())
    );
}

#[test]
fn no_refused_payload_can_be_allowed() {
    let sample = sample("grant-secrets-v1/refusals.json");
    let mut refused = 0;
    for case in sample["cases"].as_array().unwrap() {
        if case["decoder"] != "0.4.0" && !case["decoder"].to_string().contains("0.4.0") {
            continue;
        }
        let payload = case["payload_utf8"].as_str().unwrap().as_bytes();
        let issued = case["record"]["issued_at_ms"].as_i64().unwrap();
        let mut record: Value =
            serde_json::from_slice(&record_for(payload, issued, issued + MINUTE)).unwrap();
        for part in ["id", "issuer", "computers", "payload_digest"] {
            record[part] = case["record"][part].clone();
        }
        let card = signed(&permission_card(
            &canonical(&record),
            payload,
            &Names::default(),
        ));
        assert!(!card.only_no().is_empty(), "{}", case["case"]);
        assert_eq!(card.choices().count(), 0);
        refused += 1;
    }
    assert_eq!(refused, REFUSED_PAYLOADS);
}

/// Company accounts at GitHub have a name with an underscore, and an older library refuses all of them. The names beside it that
/// GitHub never gives out stay refused.
#[test]
fn the_repository_of_a_company_account_can_be_allowed() {
    let read = |case: &Value| {
        let payload = case["payload_utf8"].as_str().unwrap().as_bytes();
        let issued = case["record"]["issued_at_ms"].as_i64().unwrap();
        let record = record_for(payload, issued, FILED + MINUTE);
        signed(&permission_card(&record, payload, &Names::default()))
    };
    let valid = sample("grant-repository-owners-v1/valid.json");
    let card = read(&valid["cases"][0]);
    assert_eq!(card.only_no(), []);
    assert_eq!(card.choices().count(), 1);
    let Some(Facts::Permission(permission)) = card.facts() else {
        panic!("a permission")
    };
    let resource = permission.rows[0].resource.as_ref().unwrap();
    assert_eq!(resource.key, "github:anna_acme/tools");
    assert_eq!(resource.label, "anna_acme/tools");

    let refused = sample("grant-repository-owners-v1/refusals.json");
    let refused = refused["cases"].as_array().unwrap();
    assert_eq!(refused.len(), 6);
    for case in refused {
        let card = read(case);
        assert!(!card.only_no().is_empty(), "{}", case["case"]);
        assert_eq!(card.choices().count(), 0);
    }
}

/// How many there are for the version of the library that is used here.
const REFUSED_PAYLOADS: i32 = 51;

/// The vault's own cards and answers, with the signatures that the vault has accepted or refused.
#[test]
fn the_vaults_own_envelopes_are_the_same() {
    struct Keys(DeviceKey);
    impl KeyBook for Keys {
        fn device(&self, _: &str) -> Option<DeviceKey> {
            Some(self.0.clone())
        }
        fn computer(&self, _: &str) -> Vec<[u8; 32]> {
            Vec::new()
        }
    }
    let keys = recorded_keys();
    let (mut envelopes, mut containers) = (0, 0);
    for case in sample("secret-fleet-readers-v1.1/card-answers.json")
        .as_array()
        .unwrap()
    {
        let Some(filed) = case["card"].get("grant") else {
            continue;
        };
        let card = signed(&alternatives_card(filed));
        assert_eq!(card.only_no(), [], "{}", case["case"]);
        let answer = &case["answer"];
        let choice = answer["answered_choice_id"].as_str().unwrap();
        if let Some(envelope) = answer.get("secret_use_envelope_b64url") {
            let parts: Value = serde_json::from_slice(&decode(envelope)).unwrap();
            let key = ApprovalKey::new(parts["device_fingerprint"].as_str().unwrap()).unwrap();
            let now = at(parts["issued_at_ms"].as_i64().unwrap());
            let made = card.prepare(choice, bare(&key), now).unwrap();
            // One of the cases is there because its envelope is about another request.
            let same = made.bytes() == decode(envelope);
            assert_eq!(
                same,
                !case["case"].as_str().unwrap().contains("mismatch"),
                "{}",
                case["case"]
            );
            envelopes += 1;
        }
        if let Some(container) = answer.get("grant_container_b64url") {
            let container: Value = serde_json::from_slice(&decode(container)).unwrap();
            let key = &keys[container["signer"]["fingerprint"].as_str().unwrap()];
            let issued = container["record"]["issued_at_ms"].as_i64().unwrap();
            let made = card
                .prepare(choice, bare(key.fingerprint()), at(issued))
                .unwrap();
            assert!(made.answer(&decode(&container["signature"]), key).is_ok());
            containers += 1;
        }
    }
    assert_eq!((envelopes, containers), (3, 1));

    // And the other way round: what a phone signs here is good for the library with which the guards check it.
    let sample = sample("grant-card-alternatives-v1/cases.json");
    let served = &sample["served"]["get"]["reply"]["result"];
    let entry = &served["grant"]["alternatives"][0];
    let phone = Phone::new(7);
    let card = signed(served);
    let made = card
        .prepare(
            &format!("grant:{WITH_WORKERS}"),
            bare(&phone.key()),
            at(FILED),
        )
        .unwrap();
    let signature = phone.sign(made.bytes());
    let answer = made.answer(&signature, &phone.public()).unwrap();
    let signature = decode(&answer["grantSignatures"][0]["signature_b64url"]);
    let record = FleetRecord::decode(&decode(&entry["record_b64url"])).unwrap();
    let signer = Signer::Device {
        fingerprint: phone.key().as_str().to_owned(),
    };
    let payload = decode(&entry["payload_b64url"]);
    let container = encode_container(&record, &signer, &signature, Some(&payload)).unwrap();
    let device = DeviceKey {
        public_key: phone.public_bytes(),
        registered_at_ms: 0,
        removed_after: None,
    };
    let context = Context {
        expected_kinds: &[Kind::Grant],
        fleet_id: &"12".repeat(16),
        machine_id: &("1".to_owned() + &"0".repeat(31)),
        now_ms: u64::try_from(FILED).unwrap(),
        keys: &Keys(device),
        first_apply: true,
    };
    verify(&container, &context).unwrap();
}

#[test]
fn settings_are_signed_as_recorded() {
    let sample = sample("config-consent-v3/statements.json");
    let key = PublicKey::new(&decode(&sample["test_key"]["public_key_sec1_b64url"])).unwrap();
    let card_facts = &sample["card"];
    let mut accepted = 0;
    for case in sample["cases"].as_array().unwrap() {
        if case["verdict"] != "accepted" {
            continue;
        }
        let statement: Value = serde_json::from_slice(&decode(&case["statement_b64url"])).unwrap();
        let mut card = settings_card(&json!({
            "plan_digest": card_facts["plan_digest"], "base_revision": card_facts["base_revision"],
            "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
            "changes": [change(1, 4)],
        }));
        card["elicitationId"] = card_facts["elicitation_id"].clone();
        card["createdAtMs"] = 1_763_100_000_000_i64.into();
        card["expiresAtMs"] = 1_763_100_300_000_i64.into();
        let round: u64 = case["card_round"].as_str().unwrap().parse().unwrap();
        if round > 0 {
            card["round"] = round.into();
        }
        let card = signed(&card);
        let now = at(statement["issued_at_ms"].as_str().unwrap().parse().unwrap());
        if statement["decision"] == "approved" {
            let made = card.prepare("approve", by(key.fingerprint()), now).unwrap();
            assert_eq!(
                made.bytes(),
                decode(&case["statement_b64url"]),
                "{}",
                case["name"]
            );
            let answer = made
                .answer(&decode(&case["signature_b64url"]), &key)
                .unwrap();
            assert_eq!(answer["expectedRound"], round);
            assert_eq!(answer["statement"], case["statement_b64url"]);
            accepted += 1;
        }
    }
    assert_eq!(accepted, 2);
}

fn change(old: i64, new: i64) -> Value {
    json!({
        "module_id": "lamp", "path": "/brightness", "old": old, "new": new,
        "old_source": "default", "new_source": "user", "apply": "live",
    })
}

/// A recorded signature with the larger of its two possible halves. Guards that insist on the smaller one would refuse it.
#[test]
fn a_recorded_answer_of_a_desktop_comes_out_with_the_smaller_signature() {
    let card = signed(&sample("config-plan-v5/desktop-p256-get-reply.json")["result"]);
    let request = sample("config-plan-v5/desktop-p256-answer-request.json");
    let statement = decode(&request["params"]["statement"]);
    let parts: Value = serde_json::from_slice(&statement).unwrap();
    let text = |name: &str| parts[name].as_str().unwrap();
    let pairing = Pairing::new(text("device_fingerprint")).unwrap();
    let session = Session::new(text("computer"), pairing, text("pairing_id")).unwrap();
    let now = at(text("issued_at_ms").parse().unwrap());
    let keys = recorded_keys();
    let recorded = decode(&request["params"]["signature_b64url"]);
    let mut found = 0;
    for key in keys.values() {
        let made = card
            .prepare(
                "approve",
                SignsAs {
                    session: Some(&session),
                    ..bare(key.fingerprint())
                },
                now,
            )
            .unwrap();
        assert_eq!(made.bytes(), statement);
        if let Ok(answer) = made.answer(&recorded, key) {
            assert_eq!(
                answer["signature_b64url"],
                small(&request["params"]["signature_b64url"])
            );
            assert_ne!(
                answer["signature_b64url"],
                request["params"]["signature_b64url"]
            );
            found += 1;
        }
    }
    assert_eq!(found, 1);
}

#[test]
fn settings_that_came_back_say_so() {
    let card = signed(&sample("config-plan-v5/desktop-key-removed-get-reply.json")["result"]);
    let Some(Facts::Settings(settings)) = card.facts() else {
        panic!("settings")
    };
    assert_eq!(
        (settings.round, settings.unverified.as_deref()),
        (1, Some("key"))
    );
    assert_eq!(card.only_no(), []);
    assert_eq!(card.decline().unwrap()["expectedRound"], 1);
}

#[test]
fn a_plan_with_everything_is_shown_as_a_whole() {
    let sample = sample("config-plan-files-v1/phone-approve.json");
    let card = signed(&sample["operator_reads"][1]["reply"]["result"]);
    assert_eq!(card.only_no(), []);
    let module = "example-module".to_owned();
    let file = |module: &str, operation, scope, scope_id: &str, folder: &str| File {
        module_id: module.to_owned(),
        operation,
        scope,
        scope_id: scope_id.to_owned(),
        folder: folder.to_owned(),
        file: format!(".cortexkit/{module}.jsonc"),
    };
    let project = "/home/example/repos/project";
    let expected = Settings {
        round: 0,
        unverified: None,
        plan_digest: format!("sha256:{}", "ab".repeat(32)),
        base_revision: "42".to_owned(),
        changes: vec![Change {
            module_id: module.clone(),
            project_id: Some("example-project".to_owned()),
            path: "settings.enabled".to_owned(),
            old: Shown::Bool(false),
            new: Shown::Bool(true),
            compared: Compared::Changed,
            old_source: Source::Default,
            new_source: Source::Project,
            applies: Applies::Live,
            held_until: None,
        }],
        effect: Some(TakesEffect {
            rolls_back_to: None,
            modules: Vec::new(),
            reconciles: false,
            programs: Vec::new(),
        }),
        projects: Vec::new(),
        policies: Vec::new(),
        starts: Vec::new(),
        files: vec![
            file(
                &module,
                FileOperation::Write,
                FileScope::Project,
                "example-project",
                project,
            ),
            file(
                &module,
                FileOperation::Adopt,
                FileScope::Workspace,
                "example-workspace",
                "/home/example/repos",
            ),
            file(
                "another-module",
                FileOperation::Removed,
                FileScope::Project,
                "example-project",
                project,
            ),
        ],
        safety_level: Some(SafetyLevelChange {
            old: Some(SafetyLevel::Balanced),
            new: SafetyLevel::Locked,
        }),
        replaces: Some(ReplacesUnreadable {
            module_id: module,
            message: "The settings file isn't valid JSON: expected a comma on line 3.".to_owned(),
            path: Some("/home/example/.config/example/settings.jsonc".to_owned()),
        }),
        not_shown: Vec::new(),
    };
    assert_eq!(card.facts(), Some(&Facts::Settings(expected)));
    let no = crate::support::sample("config-plan-files-v1/phone-decline.json");
    // The recorded no carries a statement that nobody needs. Ours has none.
    let mut recorded = without_features(&no["answer"]["params"]);
    recorded.remove("statement");
    recorded.remove("signature_b64url");
    assert_eq!(card.decline().unwrap(), recorded);
}

#[test]
fn an_app_that_is_not_shown_everything_can_only_decline() {
    for (path, left_out) in [
        (
            "phone-without-feature.json",
            vec!["files", "safety_level", "replaces_unreadable_settings"],
        ),
        ("files-only.json", vec!["files"]),
        (
            "replaces-unreadable-settings-only.json",
            vec!["replaces_unreadable_settings"],
        ),
        ("safety-level-custom-before.json", vec!["safety_level"]),
        ("safety-level-unknown-before.json", vec!["safety_level"]),
        ("file-moved-between-folders.json", vec!["files"]),
    ] {
        let sample = sample(&format!("config-plan-files-v1/{path}"));
        let (mut whole, mut less) = (0, 0);
        for card in cards_in(&sample) {
            let card = signed(&card);
            let Some(Facts::Settings(settings)) = card.facts() else {
                panic!("settings")
            };
            if settings.not_shown.is_empty() {
                assert_eq!(card.only_no(), [], "{path}");
                whole += 1;
            } else {
                assert_eq!(settings.not_shown, left_out);
                assert!(card.only_no().contains(&OnlyNo::MoreThanShown), "{path}");
                less += 1;
            }
        }
        assert!(
            less > 0 && (whole > 0 || path == "phone-without-feature.json"),
            "{path}"
        );
    }
}

/// Every card with a plan in a recorded conversation.
fn cards_in(value: &Value) -> Vec<Value> {
    match value {
        Value::Object(members) if members.contains_key("configPlan") => vec![value.clone()],
        Value::Object(members) => members.values().flat_map(cards_in).collect(),
        Value::Array(entries) => entries.iter().flat_map(cards_in).collect(),
        _ => Vec::new(),
    }
}

/// The plans of Connected Devices itself, in the order of its samples.
#[test]
fn the_plans_of_real_changes_can_be_allowed() {
    let sample = sample("config-consent-vectors-v8.1/cases.json");
    let settings = |name: &str| {
        let case = (sample["cases"].as_array().unwrap().iter())
            .find(|case| case["name"] == name)
            .unwrap();
        let card = signed(&settings_card(
            &case["card"]["consent_request_params"]["config_plan"],
        ));
        assert_eq!(card.only_no(), [], "{name}");
        match card.facts() {
            Some(Facts::Settings(settings)) => settings.clone(),
            _ => panic!("settings"),
        }
    };
    assert_eq!(sample["cases"].as_array().unwrap().len(), 11);
    for case in sample["cases"].as_array().unwrap() {
        settings(case["name"].as_str().unwrap());
    }
    let waits = settings("module_setting_waits_for_core_restart");
    assert_eq!(waits.changes[0].applies, Applies::DaemonRestart);
    assert_eq!(
        waits.effect.unwrap().modules,
        [ModuleEffect {
            module_id: "example-module".to_owned(),
            transition: Transition::DaemonRestart,
            all_together: true,
            waits_for_start: false,
            waits_for_daemon: true,
            held: Vec::new(),
            explanation: "The complete generation takes effect when the daemon next restarts. Approval does not \
                          restart the daemon or interrupt running modules."
                .to_owned(),
        }]
    );
    let port = settings("core_service_port");
    assert!(port.effect.unwrap().reconciles);
    assert_eq!(
        port.policies,
        [Policy::OwnSettings {
            entries: Some(vec![Entry {
                path: vec!["port".to_owned()],
                old: Some(Shown::Number("4100".to_owned())),
                new: Some(Shown::Number("4200".to_owned())),
                compared: Compared::Changed,
            }]),
            reason: Some(
                "Only what differs is shown. Everything else in it stays the same.".to_owned()
            ),
        }]
    );
    // Two hidden values, and their digests say that something changes.
    let hidden = settings("credential_reference");
    assert!(matches!(
        &hidden.changes[0].new,
        Shown::Hidden { digest: Some(_) }
    ));
    assert_eq!(hidden.changes[0].compared, Compared::Changed);
}

/// Older samples of the same owner, with every section. In three of them the core's own file is hidden without a digest.
#[test]
fn a_hidden_file_and_an_unknown_part_leave_only_the_no() {
    let sample = sample("config-consent-v3/filings.json");
    let card = |name: &str| {
        let case = (sample["cases"].as_array().unwrap().iter())
            .find(|case| case["name"] == name)
            .unwrap();
        signed(&settings_card(&case["params"]["config_plan"]))
    };
    let facts = |name: &str| match card(name).facts() {
        Some(Facts::Settings(settings)) => settings.clone(),
        _ => panic!("settings"),
    };
    for name in ["plain-change", "program-only", "layer-file-only"] {
        assert_eq!(card(name).only_no(), [], "{name}");
    }
    assert_eq!(card("change-all-sections").only_no(), [OnlyNo::HiddenValue]);
    assert_eq!(card("rollback").only_no(), [OnlyNo::HiddenValue]);
    assert!(
        card("unknown-transition")
            .only_no()
            .contains(&OnlyNo::MoreThanShown)
    );

    assert_eq!(
        facts("rollback").effect.unwrap().rolls_back_to.as_deref(),
        Some("41")
    );
    // It could take effect at once, and its module waits for the restart.
    assert_eq!(
        facts("plain-change").changes[0].held_until,
        Some(Transition::ModuleRestart)
    );
    assert_eq!(
        facts("program-only").starts,
        [ModuleStart {
            module_id: "example-module".to_owned(),
            origin: Some(Source::Project),
            programs: vec![ProgramChange {
                input: "bin/tool".to_owned(),
                old: Launch::Absent,
                new: Launch::Program {
                    program: "bin/tool".to_owned(),
                    arguments: vec!["--safe".to_owned()],
                },
            }],
            changed_since_target: false,
            changed_since_active: false,
        }]
    );
    assert_eq!(
        facts("layer-file-only").policies,
        [Policy::LayerFile {
            module_id: "example-module".to_owned(),
            layer: "user".to_owned(),
            old: FileState::There {
                sha256: "a".repeat(64),
                bytes: 42
            },
            new: FileState::Absent,
        }]
    );
    let declared = &facts("change-all-sections").policies[0];
    let Policy::Declaration {
        entries,
        is_new,
        is_gone,
        reason,
        ..
    } = declared
    else {
        panic!("a declaration")
    };
    assert_eq!(
        (entries.len(), *is_new, *is_gone, reason.is_some()),
        (1, true, false, true)
    );
}

/// The three facts of a session, as the computer says them.
#[test]
fn the_facts_of_a_session_are_taken_as_they_come() {
    for case in sample("config-consent-v3/key-operations.json")["cases"]
        .as_array()
        .unwrap()
    {
        let reply = &case["reply"];
        let Some(computer) = reply["computer"].as_str() else {
            continue;
        };
        let pairing = Pairing::new(reply["device_fingerprint"].as_str().unwrap()).unwrap();
        assert!(Session::new(computer, pairing, reply["pairing_id"].as_str().unwrap()).is_some());
    }
}

/// A card without an end. It has waited for three days, was approved, couldn't be checked, and waits again without one.
#[test]
fn settings_without_an_end_can_be_approved_days_later() {
    const DAYS_LATER: i64 = 10_000 + 3 * 24 * 60 * MINUTE;
    let sample = sample("config-plan-waiting-v1/waiting-card.json");
    let recorded: Value =
        serde_json::from_slice(&decode(&sample["answer"]["params"]["statement"])).unwrap();
    let text = |name: &str| recorded[name].as_str().unwrap();
    let pairing = Pairing::new(text("device_fingerprint")).unwrap();
    let session = Session::new(text("computer"), pairing, text("pairing_id")).unwrap();
    let phone = Phone::new(7);
    let key = phone.key();
    let signs = SignsAs {
        session: Some(&session),
        ..bare(&key)
    };
    for (reads, round, unverified) in [
        ("operator_reads", 0, None),
        ("operator_reads_asked_again", 1, Some("time")),
    ] {
        let cards = cards_in(&sample[reads]);
        assert_eq!(cards.len(), 9, "three devices read it in three ways");
        for card in cards {
            assert_eq!(card.get("expiresAtMs"), None);
            let card = signed(&card);
            assert_eq!((card.only_no(), card.ends_at_ms()), (&[][..], None));
            let Some(Facts::Settings(settings)) = card.facts() else {
                panic!("settings")
            };
            assert_eq!(
                (settings.round, settings.unverified.as_deref()),
                (round, unverified)
            );
            assert_eq!(card.decline().unwrap()["expectedRound"], round);
            let made = card.prepare("approve", signs, at(DAYS_LATER)).unwrap();
            let says: Value = serde_json::from_slice(made.bytes()).unwrap();
            // The owner's sample has another moment, and in the second round another number.
            let mut expected = recorded.clone();
            expected["issued_at_ms"] = json!(DAYS_LATER.to_string());
            expected["round"] = json!(round.to_string());
            assert_eq!(says, expected);
        }
    }
}
