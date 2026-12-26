//! The vault's requests of all versions, at the border to the library that reads them. One of them stands behind "once" and
//! "for a day". All others belong to cards of their own, or can only be declined.

use phone_signed::{ApprovalKey, OnlyNo, SignedCard};
use serde_json::{Value, json};

use crate::support::{
    alternatives_card, at, bare, canonical, decode, encode, parts, record_for, sample, signed,
};

/// When the samples' requests are answered. They end ten minutes later.
const ISSUED: i64 = 1_700_000_000_000;

fn cases(path: &str) -> Vec<Value> {
    sample(&format!("vault-statements-v1.1/{path}"))["cases"]
        .as_array()
        .unwrap()
        .clone()
}

/// A card with a choice of how long, whose row says what `statement` says, as far as a row can say it.
fn card_for(encoded: &Value, statement: &Value) -> Value {
    let text = |value: &Value, or: &str| value.as_str().unwrap_or(or).to_owned();
    // What isn't a request for a secret gets a row about one, and then the two differ.
    let mut use_ = if statement["use"].is_object() {
        statement["use"].clone()
    } else {
        json!({"host": "x.test", "path_prefix": "", "location": "authorization_bearer"})
    };
    // The methods of an automation stand elsewhere in a row.
    use_.as_object_mut().unwrap().remove("methods");
    let is_login = use_.get("origin").is_some() || use_.get("origins").is_some();
    let kind = if is_login {
        "site_login"
    } else {
        "agent_api_key"
    };
    let payload = canonical(&json!({
        "kind": "grant-payload/v2", "grant_id": "a1".repeat(16), "issuer": "claustrum", "decision": "use",
        "computers": ["10".repeat(16)], "expires_at_ms": null, "replaces": [],
        "rows": [{
            "holder": {"kind": "agent", "agent_id": text(&statement["agent_id"], "agent-A"), "workers": false},
            "subject": {
                "kind": "secret", "id": text(&statement["secret"]["name"], "key"),
                "destination": {"kind": kind, "use": use_},
            },
            "actions": [{
                "id": "use", "effect": "send", "label": "Use this secret",
                "definition_digest": "68830269f3dbeae0fb95c89a3522b703a9dde4cfd673c99db667954f3e4f8bbe",
            }],
        }],
    }));
    let record = record_for(&payload, ISSUED, ISSUED + 600_000);
    alternatives_card(&json!({
        "alternatives": [{"record_b64url": encode(&record), "payload_b64url": encode(&payload)}],
        "local_choices": ["once", "session"],
        "local_statement_b64url": encoded,
    }))
}

fn card_of(encoded: &Value) -> SignedCard {
    signed(&card_for(encoded, &parts(encoded)))
}

#[test]
fn only_a_request_for_a_fonsos_secret_on_a_new_computer_is_good_for_once() {
    let mut good = Vec::new();
    for case in cases("statements.json") {
        let name = case["name"].as_str().unwrap();
        let card = card_of(&case["statement_b64url"]);
        if card.only_no().is_empty() {
            assert_eq!(card.choices().count(), 3, "{name}");
            good.push(name.to_owned());
        } else {
            // Each one can be read by itself. It's only not the one that belongs to such a card.
            assert_eq!(
                card.only_no(),
                [OnlyNo::Contradiction("local_statement_b64url")],
                "{name}"
            );
        }
    }
    assert_eq!(
        good,
        ["use-v4-api-key", "use-v4-several-rules", "use-v4-login"]
    );
}

#[test]
fn the_envelopes_are_those_of_the_owner() {
    let mut compared = 0;
    for case in cases("envelopes.json") {
        let Some(key) = case["device"]["approval_key"].as_str() else {
            continue;
        };
        let [item] = case["items"].as_array().unwrap().as_slice() else {
            continue;
        };
        let encoded = &item["statement_b64url"];
        let mut card = card_for(encoded, &parts(encoded));
        card["createdAtMs"] = ISSUED.into();
        let card = signed(&card);
        if !card.only_no().is_empty() {
            continue;
        }
        let key = ApprovalKey::new(key).unwrap();
        let made = card
            .prepare(case["duration"].as_str().unwrap(), bare(&key), at(ISSUED))
            .unwrap();
        assert_eq!(
            made.bytes(),
            decode(&case["envelope_b64url"]),
            "{}",
            case["name"]
        );
        // A phone that is a second behind signs with the moment at which the card was made, here, too.
        let behind = card
            .prepare(
                case["duration"].as_str().unwrap(),
                bare(&key),
                at(ISSUED - 1_000),
            )
            .unwrap();
        assert_eq!(behind.bytes(), made.bytes());
        compared += 1;
    }
    assert_eq!(compared, 2);
}

#[test]
fn no_refused_request_can_be_allowed_and_a_newer_one_says_so() {
    let refusals = sample("vault-statements-v1.1/refusals.json");
    let statements = refusals["statements"].as_array().unwrap();
    assert_eq!(statements.len(), 39);
    // The row is a good one, so only the request can be the reason.
    let good = (cases("statements.json").iter())
        .find(|case| case["name"] == "use-v4-api-key")
        .map(|case| parts(&case["statement_b64url"]))
        .unwrap();
    for case in statements {
        let card = signed(&card_for(&case["statement_b64url"], &good));
        let expected = if case["error"] == "unknown_version" {
            // The person may still answer it on another device.
            OnlyNo::NewerVersion
        } else if case["name"] == "a-fleet-statement-for-an-hour" {
            // This statement is now readable, but doesn't offer the day promised by the card.
            OnlyNo::Contradiction("local_choices")
        } else {
            OnlyNo::Unreadable("local_statement_b64url")
        };
        assert_eq!(card.only_no(), [expected], "{}", case["name"]);
        assert!(card.decline().is_some());
    }
}

/// A chat's name isn't meant for people, but it's signed. So it's treated like all else.
#[test]
fn a_hidden_character_in_a_request_leaves_only_the_no() {
    let case = &cases("statements.json")
        .into_iter()
        .find(|case| case["name"] == "use-v4-login")
        .unwrap();
    let mut statement = parts(&case["statement_b64url"]);
    statement["scope"]["ref"] = "H\u{200d}".into();
    let card = card_of(&encode(&canonical(&statement)));
    assert_eq!(card.only_no(), [OnlyNo::HiddenCharacters]);
    let Some(phone_signed::Facts::Permission(permission)) = card.facts() else {
        panic!("a permission")
    };
    assert_eq!(permission.request.as_ref().unwrap().chat, "H⟨U+200D⟩");
}
