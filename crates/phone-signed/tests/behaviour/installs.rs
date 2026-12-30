//! Automations that bring requests of the vault along, alone and beside permissions.

use phone_signed::{
    Destination, Facts, Install, InstallWants, Lasts, NoAnswer, OnlyNo, Reach, Rule, RunsOn,
    SignedCard, SignsAs, ThisComputer, VaultCall, read,
};
use serde_json::{Value, json, value::to_raw_value};

use crate::{
    recorded::small,
    requests::{ISSUED, cases},
    support::{
        FILED, Phone, at, bare, by, decode, install_card, item, parts, place, sample, signed,
        statement, without_features,
    },
};

fn install(card: &SignedCard) -> &Install {
    match card.facts() {
        Some(Facts::Install(install)) => install,
        other => panic!("not an install: {other:?}"),
    }
}

fn grants(name: &str) -> Value {
    sample(&format!("flow-install-grants-v1/{name}.json"))["routes"]["paired-phone"].clone()
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn older_installs_are_answered_as_recorded() {
    let phone = Phone::new(7);
    for (path, get, answer, count) in [
        ("flow-install-secrets-v1", "phone-get", "allow", 2),
        ("flow-install-secrets-v2", "phone-get", "allow", 2),
        (
            "flow-install-entry-statements-v1",
            "credential-phone",
            "credential-phone",
            1,
        ),
        (
            "flow-install-entry-statements-v1",
            "mixed-paired-desktop",
            "mixed-paired-desktop",
            3,
        ),
    ] {
        let file = |name: &str| sample(&format!("{path}/{name}.json"));
        let (get, answer) = (file(get), file(answer));
        let card = signed(&get.get("get").unwrap_or(&get)["reply"]["result"]);
        let params = &answer.get("answer").unwrap_or(&answer)["params"];
        assert_eq!(card.only_no(), [], "{path}");
        let envelope = parts(&params["envelope_b64url"]);
        let choice = card.choices().next().unwrap();
        assert_eq!(choice.id, "install");
        assert_eq!(
            (choice.lasts, choice.reaches_far),
            (Some(Lasts::WhileInstalled), false)
        );
        let now = envelope["issued_at_ms"].as_i64().unwrap();
        let made = card.prepare("install", by(&phone.key()), at(now)).unwrap();
        let signature = phone.sign(made.bytes());
        let features: Vec<&str> = (params["clientFeatures"].as_array().unwrap().iter())
            .map(|name| name.as_str().unwrap())
            .collect();
        let both = made
            .for_the_vault(&signature, &phone.public(), &features)
            .unwrap();
        assert_eq!(&json(&both.answer), params, "{path}");
        assert_eq!((both.requests.len(), both.all_or_nothing), (count, true));
        assert_eq!(install(&card).requests.len(), count);
    }
    let no = sample("flow-install-secrets-v1/decline.json");
    let card = signed(&sample("flow-install-secrets-v1/phone-get.json")["reply"]["result"]);
    assert_eq!(card.decline().unwrap(), without_features(&no["params"]));
    // This one was declined, and has a connection.
    let recorded = sample("flow-install-entry-statements-v1/connect-phone.json");
    let card = signed(&recorded["get"]["reply"]["result"]);
    assert_eq!(card.only_no(), []);
    let no = without_features(&recorded["answer"]["params"]);
    assert_eq!(card.decline().unwrap(), no);
}

/// The vault has granted these calls, and Approvals has taken these answers.
#[test]
fn installs_on_a_new_computer_go_to_the_vault_first_and_the_card_hears_no_envelope() {
    let vault = sample("connect-flow-v2.1/cases.json");
    let key =
        phone_signed::PublicKey::new(&hex(&vault["phone"]["consent_public_key_hex"])).unwrap();
    let calls: Vec<&Value> = (vault["cases"].as_array().unwrap().iter())
        .filter(|case| {
            ["consent-key-granted", "fleet-bound-credential-v2-granted"]
                .contains(&case["case"].as_str().unwrap())
        })
        .flat_map(|case| case["calls"].as_array().unwrap())
        .collect();
    let mut compared = 0;
    for (set, name) in [
        ("flow-install-grants-v1", "fleet-connect-only"),
        ("flow-install-grants-v1", "fleet-bound-credential"),
        ("flow-install-grants-v1-0.98.0", "fleet-connect-only"),
        ("flow-install-grants-v1-0.98.0", "fleet-bound-credential"),
    ] {
        let all = sample(&format!("{set}/{name}.json"));
        let recorded = &all["routes"]["paired-phone"];
        let card = signed(&recorded["get"]["reply"]["result"]);
        assert_eq!(card.only_no(), [], "{name}");
        // Only the approval key counts here.
        let made = card
            .prepare("approve", bare(key.fingerprint()), at(FILED))
            .unwrap();
        let encoded = |call: &Value| {
            decode(
                call.pointer("/request/envelope_b64url")
                    .unwrap_or(&json!("")),
            )
        };
        let call = (calls.iter())
            .find(|call| encoded(call) == made.bytes())
            .unwrap();
        assert_eq!(call["reply"]["results"][0]["outcome"], "granted");
        let signature = decode(&call["request"]["signature_b64url"]);
        let params = &recorded["approve"]["params"];
        let features: Vec<&str> = (params["clientFeatures"].as_array().unwrap().iter())
            .map(|name| name.as_str().unwrap())
            .collect();
        let both = made.for_the_vault(&signature, &key, &features).unwrap();
        let mut expected = call["request"].clone();
        expected["signature_b64url"] = small(&expected["signature_b64url"]);
        // The vault's sample leaves out what it doesn't need.
        expected["card_ref"] = "el_1".into();
        assert_eq!(json(&both.params), expected, "{name}");
        assert_eq!(&json(&both.answer), params, "{name}");
        assert_eq!(both.call, VaultCall::SecretApprove);
        compared += 1;
    }
    assert_eq!(compared, 4);
}

#[test]
fn a_saved_key_and_connection_use_one_recorded_signature() {
    let all = sample("flow-install-grants-v1-0.98.0/saved-key-and-connection.json");
    for route in ["paired-phone", "paired-desktop", "local-desktop"] {
        let recorded = &all["routes"][route];
        let card = signed(&recorded["get"]["reply"]["result"]);
        assert!(card.signs_a_list(), "{route}");
        let key =
            phone_signed::PublicKey::new(&decode(&recorded["signer_public_keys_sec1_b64url"][0]))
                .unwrap();
        let params = &recorded["approve"]["params"];
        let made = card
            .prepare("install", bare(key.fingerprint()), at(FILED))
            .unwrap();
        let mut expected = without_features(params);
        let signature = &mut expected["grantListSignature"]["signature_b64url"];
        let recorded_signature = decode(signature);
        *signature = small(signature);
        assert_eq!(
            made.answer(&recorded_signature, &key).unwrap(),
            expected,
            "{route}"
        );
        assert_eq!(
            card.decline().unwrap(),
            without_features(&recorded["decline"]["answer"]["params"]),
        );
    }
}

fn hex(digits: &Value) -> Vec<u8> {
    let digits = digits.as_str().unwrap();
    (0..digits.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).unwrap())
        .collect()
}

/// The text that is signed for several things, written by hand as the contract has it.
pub fn list_of(digests: &[String], key: &str) -> String {
    let mut digests: Vec<String> = digests.iter().map(|one| format!("\"{one}\"")).collect();
    digests.sort_unstable();
    let digests = digests.join(",");
    format!(
        r#"{{"digests":[{digests}],"kind":"signature-list/v1","signer":{{"fingerprint":"{key}","key":"device"}}}}"#
    )
}

pub fn digest(encoded: &Value) -> String {
    use sha2::Digest as _;
    format!("{:x}", sha2::Sha256::digest(decode(encoded)))
}

/// A saved key is a permission there, and a new connection a request. One card has both, and the person is asked once.
#[test]
fn permissions_and_requests_on_one_card_are_signed_together() {
    let recorded = grants("fleet-mixed-flow-and-connection-batch");
    let served = &recorded["get"]["reply"]["result"];
    let card = signed(served);
    assert_eq!(card.only_no(), []);
    let facts = install(&card);
    assert_eq!((facts.permissions.len(), facts.requests.len()), (1, 1));
    // The permission names the computer by its machine id, and that's what the page can compare.
    assert_eq!(facts.runs_on, RunsOn::NotKnown);
    assert_eq!(
        facts.automation.computer.as_ref().unwrap().machine_id,
        format!("{:0>32}", "b")
    );
    assert_eq!(facts.vault, Some(format!("fed-computer:{:0>32}", "a")));
    let choice = card.choices().next().unwrap();
    assert_eq!((choice.lasts, &choice.reach), (None, &Reach::EachPart));

    let phone = Phone::new(7);
    let made = card
        .prepare("approve", bare(&phone.key()), at(FILED))
        .unwrap();
    let signature = phone.sign(made.bytes());
    let both = made
        .for_the_vault(&signature, &phone.public(), &["x"])
        .unwrap();
    let (call, answer) = (json(&both.params), json(&both.answer));

    let entries = served["flowInstall"]["secrets"].as_array().unwrap();
    let record = (entries.iter().find_map(|entry| entry.get("grant"))).unwrap();
    let digests = [
        digest(&record["record_b64url"]),
        digest(&call["envelope_b64url"]),
    ];
    let list = list_of(&digests, phone.key().as_str());
    assert_eq!(std::str::from_utf8(made.bytes()).unwrap(), list);
    // Both calls carry the same list and the same signature, and neither has another one.
    let list = json(&list);
    let expected = json!({
        "signer": phone.key().as_str(),
        "digests": list["digests"], "signature_b64url": call["signature_b64url"],
    });
    assert_eq!(answer["grantListSignature"], expected);
    assert_eq!(call["digests"], list["digests"]);
    // The order in which they're written down depends on a switch of the JSON library that another crate can turn on.
    let names = |of: &Value| {
        let mut names: Vec<String> = of.as_object().unwrap().keys().cloned().collect();
        names.sort_unstable();
        names
    };
    assert_eq!(
        names(&call),
        ["card_ref", "digests", "envelope_b64url", "signature_b64url"]
    );
    assert_eq!(
        names(&answer),
        [
            "choiceId",
            "clientFeatures",
            "elicitationId",
            "grantListSignature"
        ]
    );

    // A signature over one of the two alone gives nothing, neither for the vault nor for the card.
    let alone = phone.sign(&decode(&call["envelope_b64url"]));
    assert_eq!(
        made.for_the_vault(&alone, &phone.public(), &[]),
        Err(NoAnswer::Wrong)
    );
}

#[test]
fn an_install_says_what_it_wants_and_where_it_runs() {
    let card = sample("flow-install-entry-statements-v1/mixed-paired-desktop.json");
    let card = signed(&card["get"]["reply"]["result"]);
    let facts = install(&card);
    let vault = format!("fed-computer:{}", "2".repeat(32));
    // The statements don't name its machine id. The computer is the vault's own.
    assert_eq!(facts.automation.computer, None);
    assert_eq!(facts.runs_on, RunsOn::Member(facts.vault.clone().unwrap()));
    let kinds: Vec<&str> = (facts.requests.iter())
        .map(|one| match &one.wants {
            InstallWants::Secret { .. } => "secret",
            InstallWants::SavedKey { .. } => "saved key",
            InstallWants::Connection { .. } => "connection",
        })
        .collect();
    let mut sorted = kinds.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, ["connection", "saved key", "secret"]);
    assert!(
        facts
            .requests
            .iter()
            .all(|one| one.lasts == Lasts::WhileInstalled)
    );
    // The card is over with the first of them.
    assert_eq!(
        card.ends_at_ms(),
        facts.requests.iter().map(|one| one.ends_at_ms).min()
    );

    // It runs on another computer than the vault's. That's the one that the card comes from, as a rule.
    let card = signed(&sample("flow-install-secrets-v2/phone-get.json")["reply"]["result"]);
    let facts = install(&card);
    assert_eq!(
        facts.runs_on,
        RunsOn::Member(format!("fed-computer:{}", "1".repeat(32)))
    );
    assert_eq!(facts.vault, Some(vault.clone()));
    let key = &facts.requests[0];
    let goes_to = Destination::Key {
        rules: vec![Rule {
            host: "x.test".to_owned(),
            port: None,
            path_prefix: "/repos/a".to_owned(),
            text: "x.test/repos/a".to_owned(),
        }],
        location: "header:X-Api-Key".to_owned(),
    };
    assert_eq!(
        (&key.goes_to, &key.methods),
        (&goes_to, &vec!["GET".to_owned()])
    );
    assert_eq!(
        card.choices().next().unwrap().reach,
        Reach::OnlyVault { vault }
    );
}

/// An automation needs all it asks for. So one bad part takes all with it.
#[test]
fn one_bad_part_leaves_only_the_no() {
    let find = |name: &str| {
        let case =
            (cases("statements.json", "cases").into_iter()).find(|case| case["name"] == name);
        parts(&case.unwrap()["statement_b64url"])
    };
    let (secret, connection) = (find("flow-v1-api-key"), find("flow-connect-v1"));
    let flow = secret["flow"].clone();
    let with = |says: &Value, name: &str, value: Value| {
        let mut says = says.clone();
        says[name] = value;
        item(&statement(&says))
    };
    let good = item(&statement(&secret));
    let reason = |entries: &[Value]| {
        let card = signed(&install_card(&flow, entries));
        assert!(card.decline().is_some() && card.choices().next().is_none());
        card.only_no().to_vec()
    };
    assert_eq!(
        signed(&install_card(
            &flow,
            &[good.clone(), item(&statement(&connection))]
        ))
        .only_no(),
        []
    );
    let other_flow = json!({"flow_id": "daily-fetch", "install_id": "install-B", "version": 7, "code_hash": flow["code_hash"]});
    let both = {
        let mut both = item(&statement(&connection));
        both["grant"] = json!({});
        both
    };
    let foreign = format!("fed-computer:{}", "7".repeat(32));
    let part = "statement_b64url";
    for (bad, expected) in [
        (
            with(
                &connection,
                "v",
                "ck-secret-flow-connect-statement/v3".into(),
            ),
            OnlyNo::NewerVersion,
        ),
        (
            json!({"request_id": connection["request_id"], part: "e30"}),
            OnlyNo::Unreadable(part),
        ),
        (json!({part: good[part]}), OnlyNo::Unreadable("secrets")),
        (both, OnlyNo::Unreadable("secrets")),
        (
            with(&connection, "member_id", foreign.into()),
            OnlyNo::Contradiction("member_id"),
        ),
        (
            with(&connection, "flow", other_flow),
            OnlyNo::Contradiction("asker"),
        ),
        (
            item(&statement(&find("flow-connect-v2"))),
            OnlyNo::Contradiction("mode"),
        ),
        (
            item(&statement(&find("use-v1-api-key"))),
            OnlyNo::Contradiction(part),
        ),
        (good.clone(), OnlyNo::Contradiction("request_id")),
        (
            {
                let mut hidden = connection.clone();
                hidden["connect"]["name"] = "Work\u{2066} mail".into();
                item(&statement(&hidden))
            },
            OnlyNo::HiddenCharacters,
        ),
        (
            with(
                &secret,
                "secret",
                json!({"name": "login", "kind": "site_login", "incarnation": "1"}),
            ),
            OnlyNo::Contradiction("request_id"),
        ),
    ] {
        assert_eq!(reason(&[good.clone(), bad]), [expected]);
    }
    // A login that would be sent like a key.
    let strange = with(
        &secret,
        "secret",
        json!({"name": "login", "kind": "site_login", "incarnation": "1"}),
    );
    assert_eq!(reason(&[strange]), [OnlyNo::Contradiction("secret")]);
    // A Fonso's request alone.
    let fonsos = item(&statement(&find("use-v1-api-key")));
    assert_eq!(reason(&[fonsos]), [OnlyNo::Contradiction(part)]);
}

/// A vault makes permissions only where its statements say "fleet", too.
#[test]
fn an_older_request_beside_a_permission_leaves_only_the_no() {
    let recorded = grants("fleet-mixed-flow-and-connection-batch");
    let card = &recorded["get"]["reply"]["result"];
    let entry = "/flowInstall/secrets/1/statement_b64url";
    let mut says = parts(card.pointer(entry).unwrap());
    says["v"] = "ck-secret-flow-connect-statement/v1".into();
    says.as_object_mut().unwrap().remove("mode");
    let mut older = card.clone();
    *older.pointer_mut(entry).unwrap() = statement(&says);
    assert_eq!(signed(&older).only_no(), [OnlyNo::Contradiction("secrets")]);
    // Another version of the automation in one of the two.
    let mut says = parts(card.pointer(entry).unwrap());
    says["flow"]["version"] = 8.into();
    let mut other = card.clone();
    *other.pointer_mut(entry).unwrap() = statement(&says);
    assert_eq!(
        signed(&other).only_no(),
        [OnlyNo::Contradiction("flow_identity")]
    );
    // One id for both.
    let mut twice = card.clone();
    twice["flowInstall"]["secrets"][0]["request_id"] =
        card["flowInstall"]["secrets"][1]["request_id"].clone();
    assert_eq!(signed(&twice).only_no(), [OnlyNo::Contradiction("secrets")]);
    // On another computer than the one that asks, by the permission.
    let mut elsewhere = place();
    elsewhere.this_vault = crate::support::home_of(card);
    elsewhere.this_computer = ThisComputer::Known("c".repeat(32));
    let phone_signed::Reading::Here(card) = read(&to_raw_value(card).unwrap(), &elsewhere) else {
        panic!("an install")
    };
    assert_eq!(card.only_no(), [OnlyNo::OtherComputer]);
}

/// The page says before the first prompt how many there will be.
#[test]
fn the_choice_counts_the_envelope_as_one_signature() {
    let find = |name: &str| {
        let case =
            (cases("statements.json", "cases").into_iter()).find(|case| case["name"] == name);
        case.unwrap()["statement_b64url"].clone()
    };
    let encoded = find("flow-connect-v2");
    let flow = parts(&encoded)["flow"].clone();
    // Sixteen requests are still one signature.
    let many: Vec<Value> = (0..16)
        .map(|number| {
            let mut says = parts(&encoded);
            says["request_id"] = format!("01HF7YAT0000000000000001{number:02}").into();
            item(&statement(&says))
        })
        .collect();
    let card = signed(&install_card(&flow, &many));
    let key = Phone::new(7).key();
    let by = SignsAs {
        pairing: None,
        ..by(&key)
    };
    let made = card.prepare("allow", by, at(ISSUED)).unwrap();
    // All of them are in the one envelope that is signed.
    let envelope: Value = serde_json::from_slice(made.bytes()).unwrap();
    assert!(envelope["items"].is_array());
    let more = [many, vec![item(&encoded)]].concat();
    assert_eq!(
        signed(&install_card(&flow, &more)).only_no(),
        [OnlyNo::Unreadable("secrets")]
    );
}
