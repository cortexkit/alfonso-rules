//! **What is signed is what was read.** One byte is changed somewhere in a card, thousands of times, always the same ones.
//! Then either the facts say something else, or there's only the no.

use std::sync::LazyLock;

use cingulate_grant::Names;
use phone_signed::{ApprovalKey, CantSign, Choice, Facts, OnlyNo, Reading, SignedCard};
use serde_json::{Value, json, value::RawValue};

use crate::support::{
    FILED, Phone, Random, alternatives_card, at, by, canonical, card_of_statement, decode, encode,
    install_card, item, parts, permission_card, place, reading, record_for, sample, settings_card,
    statement,
};

/// Everything that a page can show of a card that can be allowed, and what each choice would sign.
#[derive(Debug, PartialEq)]
struct Seen {
    shown: (String, Facts, Vec<Choice>),
    signed: Vec<Vec<u8>>,
}

/// `None` if there's only the no, or not even that.
fn look(reading: Reading) -> Option<Seen> {
    let Reading::Here(card) = reading else {
        return None;
    };
    if !card.only_no().is_empty() {
        assert_eq!(card.choices().count(), 0);
        return None;
    }
    let choices: Vec<Choice> = card.choices().cloned().collect();
    // Making it takes longer than reading a card.
    static KEY: LazyLock<ApprovalKey> = LazyLock::new(|| Phone::new(7).key());
    // Each card is made at another time.
    let now = good_moment(card.facts()?);
    let signed = (choices.iter())
        .map(|choice| match card.prepare(&choice.id, by(&KEY), at(now)) {
            Ok(made) => made.bytes().to_vec(),
            // A changed byte in a time can make a card that nobody can sign at any moment.
            Err(CantSign::Time(_)) => Vec::new(),
            Err(CantSign::NotOffered)
                if matches!(card.facts(), Some(Facts::RecoveryTransfer(_))) =>
            {
                Vec::new()
            }
            Err(why) => panic!("{why:?} at {now}: {choice:?}"),
        })
        .collect();
    Some(Seen {
        shown: (card.id().to_owned(), card.facts()?.clone(), choices),
        signed,
    })
}

/// A moment at which all of the card can be signed: that of its youngest permission, or just before the first request ends.
fn good_moment(facts: &Facts) -> i64 {
    let (records, ends) = match facts {
        Facts::Permission(permission) => (permission.records.clone(), Vec::new()),
        Facts::Permissions(all) => (
            all.iter().flat_map(|one| one.records.clone()).collect(),
            Vec::new(),
        ),
        Facts::Install(install) => (
            (install.permissions.iter())
                .flat_map(|one| one.permission.records.clone())
                .collect(),
            (install.requests.iter())
                .map(|one| one.ends_at_ms)
                .collect(),
        ),
        Facts::SecretUse(asked) => (
            Vec::new(),
            (asked.requests.iter())
                .filter_map(|one| Some(one.says.as_ref()?.ends_at_ms))
                .collect(),
        ),
        Facts::VaultAccess(access) => (Vec::new(), vec![access.ends_at_ms]),
        Facts::Settings(_) | Facts::RecoveryTransfer(_) => return FILED,
    };
    (records.iter().map(|record| record.issued_at_ms).max())
        .or_else(|| ends.into_iter().min().map(|end| end - 1))
        .unwrap()
}

/// One card of each sort, with all shapes of what is in them.
fn cards() -> Vec<(String, Value)> {
    let mut cards = Vec::new();
    let mut add = |name: &str, card: &Value| {
        let mut card = card.clone();
        // When a card was made and when it ends isn't signed. It only decides whether it can be signed now.
        for time in ["expiresAtMs", "createdAtMs"] {
            card.as_object_mut().unwrap().remove(time);
        }
        let seen = look(reading(&card)).unwrap_or_else(|| panic!("{name}"));
        assert!(seen.signed.iter().all(|one| !one.is_empty()), "{name}");
        cards.push((name.to_owned(), card));
    };
    let choice = sample("grant-card-alternatives-v1/cases.json");
    add("choice", &choice["served"]["get"]["reply"]["result"]);
    for case in sample("grant-card-v2.3/cases.json")["cases"]
        .as_array()
        .unwrap()
    {
        if ["use-mixed", "use-one-repository"].contains(&case["case"].as_str().unwrap()) {
            add("bot", &case["get"]["reply"]["result"]);
        }
    }
    for path in ["two-keys.json", "vault-declared.json"] {
        let install = sample(&format!("flow-install-grants-v1/{path}"));
        add(
            path,
            &install["routes"]["paired-phone"]["get"]["reply"]["result"],
        );
    }
    for case in sample("grant-secrets-v1/valid.json")["cases"]
        .as_array()
        .unwrap()
    {
        let payload = case["payload_utf8"].as_str().unwrap().as_bytes();
        let record = record_for(payload, FILED - 1_000, FILED + 60_000);
        let mut card = permission_card(&record, payload, &Names::default());
        let drawn = case["renders"][0]["card_jcs"].as_str().unwrap();
        card["grant"]["card"] = serde_json::from_str(drawn).unwrap();
        add(case["case"].as_str().unwrap(), &card);
    }
    let several = sample("grant-card-batch-v2/two-records.json");
    add("several", &several["get"]["reply"]);
    let vaults = sample("secret-fleet-readers-v1.1/card-answers.json");
    let filed = vaults
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["case"] == "session-choice")
        .unwrap();
    add(
        "the vault's own",
        &alternatives_card(&filed["card"]["grant"]),
    );
    for (name, card) in vault_cards() {
        add(&name, &card);
    }
    let plan = sample("config-plan-files-v1/phone-approve.json");
    let mut plan = plan["operator_reads"][1]["reply"]["result"].clone();
    plan["createdAtMs"] = FILED.into();
    add("files", &plan);
    for case in sample("config-consent-vectors-v8.1/cases.json")["cases"]
        .as_array()
        .unwrap()
    {
        let plan = &case["card"]["consent_request_params"]["config_plan"];
        add(case["name"].as_str().unwrap(), &settings_card(plan));
    }
    add("everything", &settings_card(&whole_plan()));
    cards
}

/// One card for each version of a statement, and those that hold several parts.
fn vault_cards() -> Vec<(String, Value)> {
    let mut cards: Vec<(String, Value)> =
        (sample("vault-statements-v1.1/statements.json")["cases"]
            .as_array()
            .unwrap()
            .iter())
        .map(|case| {
            let name = case["name"].as_str().unwrap().to_owned();
            (name, card_of_statement(&case["statement_b64url"]))
        })
        .collect();
    for (path, answer) in [
        ("secret-use-approval-v1/batch-phone-get.json", "/result"),
        (
            "secret-use-fleet-statements-v1/v4-get.json",
            "/reply/result",
        ),
        (
            "vault-access-cards-served-v1/enroll-four-grants-get-reply.json",
            "/result",
        ),
        (
            "flow-install-entry-statements-v1/mixed-paired-desktop.json",
            "/get/reply/result",
        ),
        (
            "flow-install-grants-v1/fleet-mixed-flow-and-connection-batch.json",
            "/routes/paired-phone/get/reply/result",
        ),
    ] {
        cards.push((
            path.to_owned(),
            sample(path).pointer(answer).unwrap().clone(),
        ));
    }
    cards
}

/// A plan with every section and every shape of a value.
fn whole_plan() -> Value {
    let hidden = |digit: &str| json!({"kind": "redacted", "digest": format!("sha256:{}", digit.repeat(64)), "redacted": true});
    json!({
        "plan_digest": "sha256:00ff", "base_revision": "42", "affected_projects": ["p-1", "p-2"],
        "apply": {
            "operation": "rollback", "rollback_to": "41", "review": {"supervisor_reconcile": true},
            "modules": [{
                "module_id": "lamp", "transition": "route_rebind", "whole_generation": true,
                "waits_for_next_start": false, "waits_for_daemon_restart": false,
                "deferred_live_fields": ["/brightness"], "explanation": "First line.\nSecond line.",
            }],
            "rollback_programs": [{
                "module_id": "lamp", "input": "bin", "approved_then": {"program": "/bin/lamp", "sha256": "a".repeat(64)},
                "on_disk_now": null,
            }],
        },
        "changes": [
            {
                "module_id": "lamp", "project_id": "p-1", "path": "/brightness", "old": [1, 2.5, "x", null],
                "new": {"deep": {"er": [true, false]}, "n": 1e3}, "old_source": "workspace", "new_source": "user",
                "apply": "live",
            },
            {
                "module_id": "lamp", "path": "/key", "old": hidden("a"), "new": hidden("b"), "old_source": "default",
                "new_source": "project", "apply": "new_sessions",
            },
        ],
        "policy_changes": [
            {"kind": "declaration", "module_id": "lamp", "old": {"read": true, "hosts": ["a.test"]},
             "new": {"read": false, "write": {"to": "b.test"}}, "reason": "It writes now."},
            {"kind": "subc_jsonc", "old": {"modules": {"lamp": {"program": "a"}}}, "new": {"modules": {"lamp": {"program": "b"}}}},
            {"kind": "reviewed_program", "module_id": "lamp", "old": null, "new": "/bin/lamp"},
            {"kind": "layer_file", "module_id": "lamp", "layer": "user", "old": {"absent": true},
             "new": {"sha256": "c".repeat(64), "bytes": 42}},
        ],
        "launch_manifests": [{
            "module_id": "lamp", "origin": "user", "program_changed_since_target": true, "program_changed_since_active": true,
            "programs": [{"input": "bin", "old": null, "new": {"program": "/bin/lamp", "args": ["--on", "two words"]}}],
        }],
    })
}

/// This without what the computer has drawn of the permissions in it. Only names are taken from there, and they are shown.
fn without_the_drawn(part: &Value) -> Value {
    match part {
        Value::Object(members) => (members.iter())
            .filter(|(name, _)| !["card", "rows"].contains(&name.as_str()))
            .map(|(name, value)| (name.clone(), without_the_drawn(value)))
            .collect(),
        Value::Array(entries) => entries.iter().map(without_the_drawn).collect(),
        other => other.clone(),
    }
}

/// The parts of a card that a yes is about.
fn weighty(card: &Value) -> Value {
    let install = &card["flowInstall"];
    json!([
        card["elicitationId"],
        without_the_drawn(&card["grant"]),
        card["configPlan"],
        card["round"],
        install["flow_identity"],
        without_the_drawn(&install["secrets"]),
        card["secretUse"]["items"],
        card["vaultAccess"],
    ])
}

/// The names of members and what else can stand in a card, so that a changed byte is often still a card.
const SIGNS: &[u8] = b"abcdefABCDEF0123456789 _-./:*,\"{}[]\\nutrl\x7f\xc2\xa0";

#[test]
fn one_changed_byte_of_a_card_is_shown_or_leaves_only_the_no() {
    let mut random = Random::new(20_261_223);
    let (mut readable, mut weighed, mut allowed) = (0, 0, 0);
    for (name, card) in cards() {
        let before = look(reading(&card)).unwrap();
        let as_read = here(reading(&card));
        let what_counts = weighty(&card);
        let text = serde_json::to_vec(&card).unwrap();
        for _ in 0..500 {
            let mut changed = text.clone();
            let place_of_it = random.below(changed.len());
            changed[place_of_it] = SIGNS[random.below(SIGNS.len())];
            if changed == text {
                continue;
            }
            // What isn't JSON never reaches the crate.
            let Ok(raw) = serde_json::from_slice::<&RawValue>(&changed) else {
                continue;
            };
            readable += 1;
            let from = phone_signed::Place {
                this_vault: crate::support::home_of(&card),
                ..place()
            };
            let after = phone_signed::read(raw, &from);
            let is_same = match &after {
                Reading::Here(after) => as_read.is_same(after),
                Reading::NotHere(_) => false,
            };
            let no = |card: &Reading| match card {
                Reading::Here(card) => card.decline(),
                Reading::NotHere(_) => None,
            };
            let same_no = no(&after) == as_read.decline();
            let Some(after) = look(after) else {
                assert!(!is_same, "{name}: what can only be declined isn't the same");
                continue;
            };
            assert_eq!(is_same, same_no && after == before, "{name}");
            allowed += 1;
            let around = String::from_utf8_lossy(&changed[place_of_it.saturating_sub(60)..])
                .chars()
                .take(120)
                .collect::<String>();
            if after.shown == before.shown {
                assert_eq!(
                    after.signed, before.signed,
                    "{name}: old facts and new bytes: {around}"
                );
                let now: Value = serde_json::from_slice(&changed).unwrap();
                assert_eq!(
                    weighty(&now),
                    what_counts,
                    "{name}: a change that nobody sees: {around}"
                );
            } else {
                weighed += 1;
            }
        }
    }
    // Otherwise the test would have looked at nothing.
    assert!(
        readable > 8_000 && weighed > 150 && allowed > 800,
        "{readable} {weighed} {allowed}"
    );
}

/// The same inside of what is signed, where a changed byte in the card's text would only break the coding.
#[test]
fn one_changed_byte_of_what_is_signed_leaves_only_the_no() {
    let mut random = Random::new(77);
    let mut tried = 0;
    for (name, card) in cards() {
        for path in signed_parts(&card) {
            let bytes = decode(card.pointer(&path).unwrap());
            for _ in 0..200 {
                let mut changed = bytes.clone();
                let at = random.below(changed.len());
                changed[at] ^= u8::try_from(1 + random.below(255)).unwrap();
                let mut card = card.clone();
                *card.pointer_mut(&path).unwrap() = encode(&changed);
                let before = look(reading(&card));
                // The vault's request and a record can be read with another content. Then the content is shown.
                if let Some(after) = before {
                    let untouched = look(reading(&with(&card, &path, &bytes))).unwrap();
                    assert_ne!(after.shown, untouched.shown, "{name} {path}");
                    assert_ne!(after.signed, untouched.signed, "{name} {path}");
                }
                tried += 1;
            }
        }
    }
    assert!(tried > 5_000, "{tried}");
}

fn here(reading: Reading) -> SignedCard {
    match reading {
        Reading::Here(card) => *card,
        Reading::NotHere(why) => panic!("not here: {why:?}"),
    }
}

fn with(card: &Value, path: &str, bytes: &[u8]) -> Value {
    let mut card = card.clone();
    *card.pointer_mut(path).unwrap() = encode(bytes);
    card
}

/// Where a card holds something that is signed.
fn signed_parts(card: &Value) -> Vec<String> {
    fn walk(value: &Value, path: &str, found: &mut Vec<String>) {
        match value {
            Value::Object(members) => {
                for (name, value) in members {
                    let path = format!("{path}/{name}");
                    if [
                        "record_b64url",
                        "payload_b64url",
                        "local_statement_b64url",
                        "statement_b64url",
                    ]
                    .contains(&name.as_str())
                    {
                        found.push(path);
                    } else {
                        walk(value, &path, found);
                    }
                }
            }
            Value::Array(entries) => {
                for (number, value) in entries.iter().enumerate() {
                    walk(value, &format!("{path}/{number}"), found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk(card, "", &mut found);
    found
}

/// **A computer that lies consistently.** It changes one value in the rows, makes the digests and the picture anew, and the
/// card is a perfect one again. Whatever the value was, the page has to show another card.
#[test]
fn a_consistent_change_of_what_is_signed_is_always_shown() {
    let (mut shown, mut refused) = (0, 0);
    for case in sample("grant-secrets-v1/valid.json")["cases"]
        .as_array()
        .unwrap()
    {
        let payload: Value = serde_json::from_str(case["payload_utf8"].as_str().unwrap()).unwrap();
        let card = |payload: &Value| {
            let payload = canonical(payload);
            permission_card(
                &record_for(&payload, FILED - 1_000, FILED + 60_000),
                &payload,
                &Names::default(),
            )
        };
        let before = look(reading(&card(&payload))).unwrap();
        for path in leaves(&payload, "") {
            for change in changes_of(payload.pointer(&path).unwrap()) {
                let mut changed = payload.clone();
                *changed.pointer_mut(&path).unwrap() = change;
                match look(reading(&card(&changed))) {
                    Some(after) => {
                        assert_ne!(after.shown, before.shown, "{path}");
                        shown += 1;
                    }
                    None => refused += 1,
                }
            }
        }
    }
    assert!(shown > 250 && refused > 300, "{shown} {refused}");
}

/// The same with the frame around the rows.
#[test]
fn a_consistent_change_of_the_record_is_always_shown() {
    let case = &sample("grant-secrets-v1/valid.json")["cases"][0];
    let payload = case["payload_utf8"].as_str().unwrap().as_bytes();
    let record: Value =
        serde_json::from_slice(&record_for(payload, FILED - 1_000, FILED + 60_000)).unwrap();
    let card = |record: &Value| permission_card(&canonical(record), payload, &Names::default());
    let before = look(reading(&card(&record))).unwrap();
    let mut shown = 0;
    for path in leaves(&record, "") {
        for change in changes_of(record.pointer(&path).unwrap()) {
            let mut changed = record.clone();
            *changed.pointer_mut(&path).unwrap() = change;
            if let Some(after) = look(reading(&card(&changed))) {
                assert_ne!(after.shown, before.shown, "{path}");
                shown += 1;
            }
        }
    }
    assert!(shown >= 4, "{shown}");
}

/// The same with the vault's request behind "once" and "for a day".
#[test]
fn a_consistent_change_of_the_vaults_request_is_always_shown() {
    let served = sample("grant-card-alternatives-v1/cases.json");
    let mut card = served["served"]["get"]["reply"]["result"].clone();
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let before = look(reading(&card)).unwrap();
    let path = "/grant/local_statement_b64url";
    let request: Value = serde_json::from_slice(&decode(card.pointer(path).unwrap())).unwrap();
    let mut shown = 0;
    for leaf in leaves(&request, "") {
        for change in changes_of(request.pointer(&leaf).unwrap()) {
            let mut changed = request.clone();
            *changed.pointer_mut(&leaf).unwrap() = change;
            let card = with(&card, path, &canonical(&changed));
            if let Some(after) = look(reading(&card)) {
                assert_ne!(after.shown, before.shown, "{leaf}");
                shown += 1;
            }
        }
    }
    assert!(shown >= 5, "{shown}");
}

/// The same with every version of the vault's statements, each on a card of its own. The computer that lies tells the same
/// lie beside the statement, so the card never contradicts itself.
#[test]
fn a_consistent_change_of_any_statement_is_always_shown() {
    let (mut shown, mut refused) = (0, 0);
    for case in sample("vault-statements-v1.1/statements.json")["cases"]
        .as_array()
        .unwrap()
    {
        let says = parts(&case["statement_b64url"]);
        let before = look(reading(&card_of_statement(&case["statement_b64url"]))).unwrap();
        for path in leaves(&says, "") {
            for change in changes_of(says.pointer(&path).unwrap()) {
                let mut changed = says.clone();
                *changed.pointer_mut(&path).unwrap() = change;
                match look(reading(&card_of_statement(&statement(&changed)))) {
                    Some(after) => {
                        assert_ne!(after.shown, before.shown, "{} {path}", case["name"]);
                        assert_ne!(after.signed, before.signed, "{} {path}", case["name"]);
                        shown += 1;
                    }
                    None => refused += 1,
                }
            }
        }
    }
    assert!(shown > 500 && refused > 500, "{shown} {refused}");
}

/// An automation's statement that names another automation than the card, however little it differs.
#[test]
fn an_install_is_about_one_automation() {
    let case = &sample("vault-statements-v1.1/statements.json")["cases"];
    let case = (case.as_array().unwrap().iter())
        .find(|case| case["name"] == "flow-connect-v1")
        .unwrap();
    let flow = parts(&case["statement_b64url"])["flow"].clone();
    for path in leaves(&flow, "") {
        for change in changes_of(flow.pointer(&path).unwrap()) {
            let mut other = flow.clone();
            *other.pointer_mut(&path).unwrap() = change;
            let card = here(reading(&install_card(
                &other,
                &[item(&case["statement_b64url"])],
            )));
            assert_eq!(
                card.only_no(),
                [OnlyNo::Contradiction("flow_identity")],
                "{path}"
            );
        }
    }
}

/// Nothing in a plan is signed by itself. So each value in it has to be in the facts, or there's only the no.
#[test]
fn each_value_of_a_plan_is_shown() {
    let plan = whole_plan();
    let before = look(reading(&settings_card(&plan))).unwrap();
    let mut shown = 0;
    for path in leaves(&plan, "") {
        for change in changes_of(plan.pointer(&path).unwrap()) {
            let mut changed = plan.clone();
            *changed.pointer_mut(&path).unwrap() = change;
            if let Some(after) = look(reading(&settings_card(&changed))) {
                assert_ne!(after.shown, before.shown, "{path}");
                shown += 1;
            }
        }
    }
    assert!(shown > 60, "{shown}");
}

/// Names aren't signed. Another one is shown, and no yes is lost over it.
#[test]
fn another_name_is_shown() {
    let install = sample("flow-install-grants-v1/two-keys.json");
    let card = &install["routes"]["paired-phone"]["get"]["reply"]["result"];
    let before = look(reading(card)).unwrap();
    let text = serde_json::to_string(card).unwrap();
    let after = text.replace("Study computer", "Attic computer");
    let after = look(reading(&serde_json::from_str(&after).unwrap())).unwrap();
    assert_ne!(after.shown, before.shown);
    assert_eq!(after.signed, before.signed);
    // Only in one of two places: then the computer gives one id two names, and none of them counts.
    let after = text.replacen("Study computer", "Attic computer", 1);
    let after = reading(&serde_json::from_str(&after).unwrap());
    let Reading::Here(after) = after else {
        panic!("an install")
    };
    assert_eq!(after.only_no(), []);
    let Some(Facts::Install(install)) = after.facts() else {
        panic!("an install")
    };
    let computer = install.automation.computer.as_ref().unwrap();
    assert!(computer.name.is_none() && computer.needs_id);
}

/// The paths of everything in it that isn't an object or a list.
fn leaves(value: &Value, path: &str) -> Vec<String> {
    match value {
        Value::Object(members) => (members.iter())
            .flat_map(|(name, value)| leaves(value, &format!("{path}/{}", name.replace('/', "~1"))))
            .collect(),
        Value::Array(entries) => (entries.iter().enumerate())
            .flat_map(|(number, value)| leaves(value, &format!("{path}/{number}")))
            .collect(),
        _ => vec![path.to_owned()],
    }
}

/// Other values of the same sort, near ones first.
fn changes_of(value: &Value) -> Vec<Value> {
    let mut changes = match value {
        Value::Null => vec![json!(FILED + 3_600_000), json!("x")],
        Value::Bool(flag) => vec![json!(!flag)],
        Value::Number(number) => {
            let changed = number
                .as_i64()
                .map_or(json!(3.5), |number| json!(number + 1));
            vec![changed, Value::Null]
        }
        Value::String(text) => {
            let mut last = text.clone();
            let end = match last.pop() {
                Some('1') => '2',
                Some('b') => 'c',
                Some('0'..='9') => '1',
                _ => 'b',
            };
            last.push(end);
            vec![json!(last), json!(format!("{text}x")), json!("")]
        }
        _ => Vec::new(),
    };
    changes.retain(|change| change != value);
    changes
}
