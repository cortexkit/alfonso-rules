//! When two readings of a card are the same one, so that a choice already made still holds.

use phone_signed::SignedCard;
use serde_json::{Value, json};

use crate::{
    requests::cases,
    support::{FILED, item, parts, sample, settings_card, signed, statement, use_card},
};

fn is_same(one: &SignedCard, other: &SignedCard) -> bool {
    let same = one.is_same(other);
    assert_eq!(same, other.is_same(one), "it has two directions");
    assert!(one.is_same(one) && other.is_same(other));
    same
}

/// A served card of each kind.
fn cards() -> Vec<Value> {
    [
        (
            "grant-card-alternatives-v1/cases.json",
            "/served/get/reply/result",
        ),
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
        (
            "flow-install-grants-v1/two-keys.json",
            "/routes/paired-phone/get/reply/result",
        ),
        (
            "config-plan-v5/desktop-key-removed-get-reply.json",
            "/result",
        ),
    ]
    .iter()
    .map(|(path, at)| sample(path).pointer(at).unwrap().clone())
    .collect()
}

#[test]
fn a_new_end_and_what_nobody_reads_change_nothing() {
    for card in cards() {
        let before = signed(&card);
        assert_eq!(before.only_no(), []);
        let mut other = card.clone();
        other["expiresAtMs"] = json!(before.ends_at_ms().unwrap() + 60_000);
        other["createdAtMs"] = json!(FILED - 1);
        other["servedAtMs"] = json!(FILED);
        other["title"] = "Another title".into();
        other["prompt"] = "Something else?".into();
        other["news"] = json!({"from": "a later version"});
        other["options"][0]["label"] = "Go on".into();
        assert!(is_same(&before, &signed(&other)), "{}", card["kind"]);
        // The order of the options says nothing.
        other["options"].as_array_mut().unwrap().reverse();
        assert!(is_same(&before, &signed(&other)), "{}", card["kind"]);
    }
}

#[test]
fn another_card_and_another_reason_are_not_the_same() {
    let all = cards();
    for (number, card) in all.iter().enumerate() {
        let before = signed(card);
        for (other, another) in all.iter().enumerate() {
            assert_eq!(is_same(&before, &signed(another)), number == other);
        }
        let mut id = card.clone();
        id["elicitationId"] = "el_other".into();
        assert!(!is_same(&before, &signed(&id)));
        let mut check = card.clone();
        check["requirePresence"] = true.into();
        assert!(!is_same(&before, &signed(&check)));
        let mut options = card.clone();
        options["options"][0]["effect"] = "strange".into();
        assert!(!is_same(&before, &signed(&options)));
    }
}

#[test]
fn a_higher_round_is_another_question() {
    let plan = |digest: &str| {
        json!({
            "plan_digest": digest, "base_revision": "7",
            "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null}, "changes": [],
            "replaces_unreadable_settings": {"module_id": "daemon", "message": "It isn't JSON."},
        })
    };
    let card = settings_card(&plan("sha256:ab"));
    let mut again = card.clone();
    again["round"] = 1.into();
    assert!(!is_same(&signed(&card), &signed(&again)));
    assert!(!is_same(
        &signed(&card),
        &signed(&settings_card(&plan("sha256:ac")))
    ));
}

/// What the person has switched on isn't a part of the card.
#[test]
fn the_switches_dont_make_another_card() {
    let card = sample("secret-use-approval-v1/batch-phone-get.json")["result"].clone();
    let read = signed(&card);
    let one = read.switched(&read.on()[..1]);
    let none: [&str; 0] = [];
    assert!(is_same(&read, &one) && is_same(&one, &read.switched(&none)));
    assert_ne!(read.on(), one.on());
}

/// Two statements that say the same to a person, in different bytes. What is signed isn't the same.
#[test]
fn the_same_words_in_other_bytes_are_not_the_same() {
    let says = |name: &str| {
        let case =
            (cases("statements.json", "cases").into_iter()).find(|case| case["name"] == name);
        parts(&case.unwrap()["statement_b64url"])
    };
    let flat = says("use-v1-api-key");
    let mut listed = flat.clone();
    listed["v"] = "ck-secret-use-statement/v3".into();
    listed["use"] = json!({
        "location": flat["use"]["location"],
        "rules": [{"host": "*.x.test", "path_prefix": ""}, {"host": "y.test", "path_prefix": ""}],
    });
    let mut turned = listed.clone();
    turned["durations"] = json!(["permanent", "session", "hour", "once"]);
    let card = |says: &Value| signed(&use_card(&[item(&statement(says))]));
    let (one, other) = (card(&listed), card(&turned));
    assert_eq!((one.only_no(), other.only_no()), (&[][..], &[][..]));
    assert_eq!(one.facts(), other.facts());
    assert!(one.choices().eq(other.choices()));
    assert!(!is_same(&one, &other));
}
