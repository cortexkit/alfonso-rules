//! Saved-login sign-in and an hour from the signature, as filed and answered on each route.

use phone_signed::{
    CantSign, Decision, Destination, Effect, Facts, Holder, Lasts, OnlyNo, Part, Reach,
    SIGNED_CARD_FEATURES, SignedCard, Wants,
};
use serde_json::{Value, json};

use crate::{
    recorded::small,
    support::{
        FILED, Phone, alternatives_card, at, bare, canonical, decode, encode, item, parts,
        record_for, sample, signed, statement, use_card, without_features,
    },
};

const ISSUED: i64 = 1_700_000_000_000;
const VAULT: &str = "fed-computer:11111111111111111111111111111111";
const GRANT: &str = "grant:37373737373737373737373737373737";
const WORKERS: &str = "grant:38383838383838383838383838383838";
const ORIGIN: &str = "https://login.example.test";
const ROUTES: [&str; 3] = ["paired-phone", "paired-desktop", "local-desktop"];

#[test]
fn recorded_hour_counts_from_the_signature() {
    for (name, permission) in [("main-agent-card", true), ("worker-card", false)] {
        let corpus = sample(&format!("secret-hour-v1/{name}.json"));
        for route in ROUTES {
            let case = &corpus[route];
            let card = read_case(case);
            let (choice, wire_choice) = if permission {
                check_permission(&card, false);
                ("hour", "hour")
            } else {
                check_worker(&card, false);
                ("hour", "allow")
            };
            let answer = &case["answer"];
            assert_eq!(answer["params"]["choiceId"], wire_choice);
            check_answer(&card, answer, choice, route);
            check_featureless(case, answer, "secret-hour");

            // A card can wait before it is answered; its filing time must not shorten the hour.
            let yes_at = ISSUED + 90_000;
            let to_sign = card
                .prepare(choice, bare(&Phone::new(7).key()), at(yes_at))
                .unwrap();
            let envelope: Value = serde_json::from_slice(to_sign.bytes()).unwrap();
            assert_eq!(envelope["duration"], "hour");
            assert_eq!(envelope["issued_at_ms"], yes_at);
            assert_eq!(envelope["grant_expires_at_ms"], yes_at + 3_600_000);
        }
    }
}

#[test]
fn recorded_sign_in_is_shown_on_each_route() {
    for (name, permission) in [("permission-card", true), ("worker-card", false)] {
        let corpus = sample(&format!("secret-sign-in-v1/{name}.json"));
        for route in ROUTES {
            let case = &corpus[route];
            let card = read_case(case);
            if permission {
                check_permission(&card, true);
                check_answer(
                    &card,
                    &case["answers"]["until-you-revoke-it"]["answer"],
                    GRANT,
                    route,
                );
            } else {
                check_worker(&card, true);
            }
            let once = &case["answers"][if permission { "once" } else { "allow" }]["answer"];
            assert_eq!(
                once["params"]["choiceId"],
                if permission { "once" } else { "allow" }
            );
            check_answer(&card, once, "once", route);
            check_featureless(case, once, "secret-sign-in");

            let decline = &case["answers"]["decline"]["answer"]["params"];
            assert_eq!(card.decline().unwrap(), without_features(decline));
            let old = &case["app_without_the_feature"];
            assert_eq!(
                old["get"]["reply"]["result"],
                case["get"]["reply"]["result"]
            );
            assert_eq!(old["get"]["reply"]["result"]["state"], "pending");
            assert_eq!(old["decline"]["reply"]["result"]["ok"], true);
            assert_eq!(
                card.decline().unwrap(),
                without_features(&old["decline"]["params"])
            );
        }
    }
}

fn read_case(case: &Value) -> SignedCard {
    let card = signed(&case["get"]["reply"]["result"]);
    assert_eq!(card.only_no(), []);
    assert_eq!(card.ends_at_ms(), Some(ISSUED + 600_000));
    card
}

fn check_answer(card: &SignedCard, answer: &Value, choice: &str, route: &str) {
    assert_eq!(answer["reply"]["result"]["ok"], true);
    let params = &answer["params"];
    if route == "local-desktop" && choice != GRANT {
        // The vault's own desktop asks its vault itself and only sends a choice to Approvals.
        assert_eq!(
            without_features(params),
            *json!({"elicitationId": card.decline().unwrap()["elicitationId"], "choiceId": params["choiceId"]})
                .as_object().unwrap(),
        );
        return;
    }

    // Both paired routes use the same test key. The local desktop's lasting permission uses its own.
    let phone = Phone::new(if route == "local-desktop" { 8 } else { 7 });
    let key = phone.public();
    let to_sign = card
        .prepare(choice, bare(key.fingerprint()), at(ISSUED))
        .unwrap();
    if let Some(envelope) = params.get("envelope_b64url") {
        assert_eq!(to_sign.bytes(), decode(envelope));
    }
    // The crate verifies the recorded signature over its bytes, including for the lasting permission.
    let mut expected = without_features(params);
    let signature = if choice == GRANT {
        let [signature] = expected["grantSignatures"]
            .as_array_mut()
            .unwrap()
            .as_mut_slice()
        else {
            panic!("expected one recorded signature");
        };
        &mut signature["signature_b64url"]
    } else {
        expected.get_mut("signature_b64url").unwrap()
    };
    let bytes = decode(signature);
    *signature = small(signature);
    assert_eq!(to_sign.answer(&bytes, &key).unwrap(), expected);
}

fn check_featureless(case: &Value, yes: &Value, feature: &str) {
    assert!(SIGNED_CARD_FEATURES.contains(&feature));
    let old = &case["app_without_the_feature"];
    let refused = old.get("allow").unwrap_or(old);
    let mut expected = yes["params"].clone();
    let features = expected["clientFeatures"].as_array_mut().unwrap();
    let before = features.len();
    features.retain(|name| name != feature);
    assert_eq!(features.len() + 1, before);
    assert_eq!(refused["params"], expected);
    let error = &refused["reply"]["error"];
    assert_eq!(error["code"], "elicitation_invalid_choice");
    let message = error["message"].as_str().unwrap();
    assert!(message.contains(feature) && message.contains("Decline-only"));
}

fn check_permission(card: &SignedCard, signs_in: bool) {
    let Some(Facts::Permission(permission)) = card.facts() else {
        panic!("expected a permission, got {:?}", card.facts());
    };
    let [row] = permission.rows.as_slice() else {
        panic!("expected one row, got {:?}", permission.rows);
    };
    let [ability] = row.abilities.as_slice() else {
        panic!("expected one action, got {:?}", row.abilities);
    };
    assert_eq!(permission.decision, Decision::Use);
    assert!(matches!(&row.holder, Holder::Fonso { name, workers: None } if name.id == "agent-A"));
    assert_eq!(row.signs_in, signs_in);
    assert_eq!(ability.effect, Effect::Send);
    assert_eq!(ability.id, if signs_in { "sign_in" } else { "use" });
    check_secret(
        &row.subject.name.id,
        row.subject.destination.as_ref().unwrap(),
        signs_in,
    );
    let request = permission.request.as_ref().unwrap();
    assert_eq!(request.vault, VAULT);
    assert_eq!(request.chat, "H");
    assert_eq!(request.ends_at_ms, ISSUED + 600_000);

    let mut local = vec![("once", Lasts::Once), ("session", Lasts::Day)];
    if signs_in {
        assert_eq!(request.durations, ["once", "session"]);
    } else {
        assert_eq!(request.durations, ["once", "hour", "session"]);
        local.insert(1, ("hour", Lasts::HourFromNow));
    }
    let vault = Reach::OnlyVault {
        vault: VAULT.to_owned(),
    };
    let mut expected: Vec<_> = local
        .into_iter()
        .map(|(id, lasts)| (id, lasts, false, vault.clone()))
        .collect();
    expected.push((GRANT, Lasts::UntilRevoked, false, Reach::ListedComputers));
    if !signs_in {
        expected.push((WORKERS, Lasts::UntilRevoked, true, Reach::ListedComputers));
    }
    assert_choices(card, &expected);
}

fn check_worker(card: &SignedCard, signs_in: bool) {
    let Some(Facts::SecretUse(facts)) = card.facts() else {
        panic!("expected a request, got {:?}", card.facts());
    };
    let [request] = facts.requests.as_slice() else {
        panic!("expected one request, got {:?}", facts.requests);
    };
    assert_eq!(request.only_no, None);
    let says = request.says.as_ref().unwrap();
    assert_eq!(says.signs_in, signs_in);
    assert_eq!(says.asks.part, Part::Worker);
    assert_eq!(says.asks.fonso.as_ref().unwrap().id, "agent-A");
    assert_eq!(says.asks.chat, "W1");
    assert_eq!(says.ends_at_ms, ISSUED + 600_000);
    let Wants::Secret { name, goes_to, .. } = &says.wants else {
        panic!("expected a saved secret, got {:?}", says.wants);
    };
    check_secret(name, goes_to, signs_in);

    let vault = Reach::OnlyVault {
        vault: VAULT.to_owned(),
    };
    let mut expected = vec![
        ("once", Lasts::Once, false, vault.clone()),
        ("session", Lasts::Day, false, vault.clone()),
    ];
    if !signs_in {
        expected.insert(1, ("hour", Lasts::HourFromNow, false, vault));
    }
    assert_eq!(
        says.lengths,
        expected
            .iter()
            .map(|(_, lasts, _, _)| *lasts)
            .collect::<Vec<_>>()
    );
    assert_choices(card, &expected);
}

fn assert_choices(card: &SignedCard, expected: &[(&str, Lasts, bool, Reach)]) {
    let choices: Vec<_> = card.choices().collect();
    assert_eq!(choices.len(), expected.len());
    for (choice, (id, lasts, workers, reach)) in choices.into_iter().zip(expected) {
        assert_eq!(choice.id, *id);
        assert_eq!(choice.lasts, Some(*lasts));
        assert_eq!(choice.workers, Some(*workers));
        assert_eq!(&choice.reach, reach);
    }
}

fn check_secret(name: &str, destination: &Destination, signs_in: bool) {
    if signs_in {
        assert_eq!(name, "example-login");
        assert_eq!(
            *destination,
            Destination::Login {
                origins: vec![ORIGIN.to_owned()]
            }
        );
    } else {
        assert_eq!(name, "key");
        let Destination::Key { rules, location } = destination else {
            panic!("expected an API key, got {destination:?}");
        };
        let [rule] = rules.as_slice() else {
            panic!("expected one rule, got {rules:?}");
        };
        assert_eq!(rule.host, "api.example.test");
        assert_eq!(location, "authorization_bearer");
    }
}

#[test]
fn sign_in_belongs_to_the_request_that_asks_for_it() {
    let corpus = sample("secret-sign-in-v1/worker-card.json");
    let mut served = corpus["paired-phone"]["get"]["reply"]["result"].clone();
    let items = served["secretUse"]["items"].as_array_mut().unwrap();
    let mut fill_only = parts(&items[0]["statement_b64url"]);
    fill_only.as_object_mut().unwrap().remove("sign_in");
    let second = "01HF7YAT000000000000000002";
    fill_only["request_id"] = json!(second);
    items.push(item(&statement(&fill_only)));
    let card = signed(&served);
    assert_eq!(card.only_no(), []);
    assert_eq!(card.on().len(), 2);
    let Some(Facts::SecretUse(facts)) = card.facts() else {
        panic!("expected a request card, got {:?}", card.facts());
    };
    let [sign_in, fill_only] = facts.requests.as_slice() else {
        panic!("expected two requests, got {:?}", facts.requests);
    };
    assert!(sign_in.says.as_ref().is_some_and(|says| says.signs_in));
    assert!(fill_only.says.as_ref().is_some_and(|says| !says.signs_in));
    let just_fill = card.switched(&[second]);
    let to_sign = just_fill
        .prepare("once", bare(&Phone::new(7).key()), at(ISSUED))
        .unwrap();
    let envelope: Value = serde_json::from_slice(to_sign.bytes()).unwrap();
    assert_eq!(envelope["items"].as_array().unwrap().len(), 1);
    assert_eq!(envelope["items"][0]["request_id"], second);
}

#[test]
fn refuses_a_row_that_signs_in_with_a_fill_only_statement() {
    assert_refusal(
        &sample("secret-sign-in-v1/refusals.json")["only-the-row-signs-in"],
        OnlyNo::Contradiction("local_statement_b64url"),
    );
}

#[test]
fn refuses_a_statement_that_signs_in_with_a_fill_only_row() {
    assert_refusal(
        &sample("secret-sign-in-v1/refusals.json")["only-the-statement-signs-in"],
        OnlyNo::Contradiction("local_statement_b64url"),
    );
}

#[test]
fn refuses_invalid_sign_in_actions_and_statements() {
    let corpus = sample("secret-sign-in-v1/refusals.json");
    for (name, why) in [
        ("both-actions-in-one-row", OnlyNo::Unreadable("payload")),
        ("row-for-an-api-key", OnlyNo::Unreadable("payload")),
        (
            "statement-says-false",
            OnlyNo::Unreadable("local_statement_b64url"),
        ),
        (
            "worker-statement-for-an-api-key",
            OnlyNo::Unreadable("statement_b64url"),
        ),
    ] {
        assert_refusal(&corpus[name], why);
    }
}

#[test]
fn refuses_two_hours_with_different_starts() {
    let refusal = sample("secret-hour-v1/refusal.json");
    assert_refusal(&refusal, OnlyNo::Contradiction("local_choices"));

    // The prepared hour still works alone, and ends at the recorded time.
    let mut filed = refusal["params"]["grant"].clone();
    let members = filed.as_object_mut().unwrap();
    members.remove("local_choices");
    members.remove("local_statement_b64url");
    let card = signed(&alternatives_card(&filed));
    assert_eq!(card.only_no(), []);
    let choices: Vec<_> = card.choices().collect();
    let [hour] = choices.as_slice() else {
        panic!("expected one hour, got {choices:?}");
    };
    assert_eq!(
        hour.lasts,
        Some(Lasts::Hour {
            ends_at_ms: ISSUED + 3_600_000
        })
    );
    assert_eq!(hour.reach, Reach::ListedComputers);
}

/// One choice uses the login by filling it in, another signs in with it: they don't describe one permission in two
/// lengths, so the whole card of alternatives is refused as a contradiction and nothing can be signed.
#[test]
fn alternatives_that_mix_using_a_login_and_signing_in_with_it_are_refused() {
    let use_id = "11".repeat(16);
    let sign_in_id = "22".repeat(16);
    let lasting_use = login_alternative(&use_id, "use", None);
    let lasting_sign_in = login_alternative(&sign_in_id, "sign_in", None);
    let hour_sign_in = login_alternative(&sign_in_id, "sign_in", Some(FILED + 3_600_000));

    for pair in [
        [&lasting_use, &lasting_sign_in],
        [&lasting_sign_in, &lasting_use],
        [&hour_sign_in, &lasting_use],
    ] {
        let entries: Vec<Value> = pair.iter().map(|entry| (*entry).to_owned()).collect();
        let card = signed(&alternatives_card(&json!({ "alternatives": entries })));
        assert_eq!(card.only_no(), [OnlyNo::Contradiction("alternatives")]);
        assert!(card.facts().is_none());
        assert_eq!(card.choices().count(), 0);
    }

    // Controls: the same two lengths offered for filling in alone, or for signing in alone, read cleanly.
    for action in ["use", "sign_in"] {
        let hour_id = "33".repeat(16);
        let hour = login_alternative(&hour_id, action, Some(FILED + 3_600_000));
        let card = signed(&alternatives_card(&json!({
            "alternatives": [login_alternative(&use_id, action, None), hour],
        })));
        assert_eq!(card.only_no(), [], "{action}");
        assert_eq!(card.choices().count(), 2, "{action}");
        let Some(Facts::Permission(permission)) = card.facts() else {
            panic!("expected permission facts for {action}");
        };
        assert!(
            permission
                .rows
                .iter()
                .all(|row| row.signs_in == (action == "sign_in"))
        );
    }
}

fn login_alternative(grant_id: &str, action: &str, expires_at_ms: Option<i64>) -> Value {
    let (definition_digest, label) = if action == "sign_in" {
        (
            "18f85fd642e8000935c22e19afc493f765493d0dd3716156e5cb804914ec1630",
            "Sign in with this login",
        )
    } else {
        (
            "68830269f3dbeae0fb95c89a3522b703a9dde4cfd673c99db667954f3e4f8bbe",
            "Use this secret",
        )
    };
    let payload = canonical(&json!({
        "kind": "grant-payload/v2", "grant_id": grant_id, "issuer": "claustrum", "decision": "use",
        "computers": ["10".repeat(16)], "expires_at_ms": expires_at_ms, "replaces": [],
        "rows": [{
            "holder": {"kind": "agent", "agent_id": "agent-A", "workers": false},
            "subject": {
                "kind": "secret", "id": "example-login",
                "destination": {"kind": "site_login", "use": {"origin": ORIGIN}},
            },
            "actions": [{"id": action, "effect": "send", "label": label, "definition_digest": definition_digest}],
        }],
    }));
    json!({
        "record_b64url": encode(&record_for(&payload, FILED, FILED + 10 * 60_000)),
        "payload_b64url": encode(&payload),
    })
}

fn assert_refusal(filing: &Value, why: OnlyNo) {
    assert_eq!(
        filing["reply"]["error"]["code"],
        "elicitation_invalid_request"
    );
    // Approvals refused to make these cards. Construct cards with the same signed material to test the phone's refusal too.
    let filed = &filing["params"];
    let served = if filed["kind"] == "grant" {
        alternatives_card(&filed["grant"])
    } else {
        assert_eq!(filed["kind"], "secret_use");
        use_card(filed["secret_use"]["items"].as_array().unwrap())
    };
    let card = signed(&served);
    assert_eq!(
        card.only_no(),
        [why],
        "{}",
        filing["reply"]["error"]["message"]
    );
    assert_eq!(card.choices().count(), 0);
    assert_eq!(card.decline().unwrap()["choiceId"], "decline");
    assert_eq!(
        card.prepare("once", bare(&Phone::new(7).key()), at(ISSUED))
            .unwrap_err(),
        CantSign::NotOffered,
    );
}
