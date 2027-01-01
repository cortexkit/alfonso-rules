//! The list of keys, from the vault's own recorded answers.

use remove_computer::{Copies, KeyList, copies_again};
use sentences::{Language, text};
use serde_json::{Value, json};

fn recorded(name: &str) -> Value {
    include_str!("../fixtures/copies.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|case| case["case"] == name)
        .unwrap()["reply"]
        .take()
}

fn names(list: &KeyList) -> Vec<(String, Option<String>, bool)> {
    let page = list.page(Language::English);
    let row = |row: &remove_computer::KeyRow| {
        (row.name.clone(), row.kind.as_ref().map(text), row.changed)
    };
    page.rows.iter().map(row).collect()
}

#[test]
fn the_names_are_asked_for_with_what_the_vault_gave() {
    let mut copies = Copies::default();
    assert_eq!(copies.names(), None);
    copies.checked(&recorded("taken"));
    assert_eq!(
        copies.names(),
        Some(json!({"check_id": "0123456789abcdef0123456789abcdef"}))
    );
    for refused in ["not_paired", "no_list", "unknown", "check_unknown"] {
        copies.checked(&recorded("taken"));
        copies.checked(&recorded(refused));
        assert_eq!(copies.names(), None, "{refused}");
    }
}

#[test]
fn a_malformed_success_cannot_authorize_a_names_lookup() {
    let good = recorded("taken");
    let mut invalid = Vec::new();
    let mut copies = Copies::default();
    for (field, value) in [
        ("check_id", json!("")),
        ("check_id", json!("A".repeat(32))),
        ("check_id", json!("g".repeat(32))),
        ("check_id", json!("8".repeat(31))),
        ("expires_at_ms", Value::Null),
        ("expires_at_ms", json!(0)),
        ("expires_at_ms", json!(-1)),
        ("expires_at_ms", json!(3.5)),
        ("reason", json!("not_paired")),
        ("error", json!({"code":"check_unknown"})),
    ] {
        copies.checked(&good);
        assert!(copies.names().is_some());
        let mut bad = good.clone();
        bad[field] = value;
        copies.checked(&bad);
        if copies.names().is_some() {
            invalid.push(field);
        }
    }
    assert!(invalid.is_empty(), "accepted malformed fields: {invalid:?}");
}

#[test]
fn a_second_removal_does_not_transfer_a_tick_to_a_different_sign_in() {
    let mut first = recorded("names");
    let mut other = first["items"][0].clone();
    other["id"] = json!("oauth:anthropic:second");
    first["items"].as_array_mut().unwrap().push(other.clone());
    let mut list = KeyList::new("Laptop", &first).unwrap();
    list.press(0);
    let survivor = json!({"items":[other], "more":false});
    list.renew(KeyList::new("Laptop", &survivor).unwrap());
    assert!(!list.is_done(), "an unticked sign-in remains");
    assert!(list.left(Language::English).is_some());
}

#[test]
fn each_recorded_name_says_what_it_is() {
    let list = KeyList::new("Laptop", &recorded("names")).unwrap();
    let row = |name: &str, kind: &str| (name.to_owned(), Some(kind.to_owned()), false);
    assert_eq!(
        names(&list),
        [
            row("Claude", "Sign-in"),
            row("OpenAI", "API key"),
            row("build-key", "API key for Fonsos"),
            row("sudo", "Password on Studio"),
        ]
    );
    let many = KeyList::new("Laptop", &recorded("more")).unwrap();
    assert_eq!(names(&many).len(), 200);
}

#[test]
fn an_answer_without_names_makes_no_list() {
    for answer in ["empty", "check_unknown"] {
        assert_eq!(KeyList::new("Laptop", &recorded(answer)), None, "{answer}");
    }
    let blank =
        json!({"items": [{"domain": "secret", "kind": "site_login", "name": " "}], "more": false});
    assert_eq!(KeyList::new("Laptop", &blank), None);
}

#[test]
fn a_vault_is_asked_again_after_a_passing_error_and_while_it_does_not_know_the_list_yet() {
    for line in include_str!("../fixtures/copies.jsonl").lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        // A computer that has just joined again has no list in the vault until the two have connected.
        let later = matches!(case["case"].as_str(), Some("no_list" | "unknown"));
        assert_eq!(copies_again(&case["reply"]), later, "{}", case["case"]);
    }
    for code in ["vault_locked", "store_error", "other_failure"] {
        let error = json!({"error": {"code":code, "class":"transient"}});
        assert!(copies_again(&error));
        for field in ["items", "check_id", "expires_at_ms", "reason", "more"] {
            let mut mixed = error.clone();
            mixed[field] = Value::Null;
            assert!(!copies_again(&mixed));
        }
        for class in ["permanent", "unknown"] {
            assert!(!copies_again(&json!({"error":{"code":code,"class":class}})));
        }
    }
    assert!(!copies_again(&json!({"error":{"class":"transient"}})));
    assert!(!copies_again(
        &json!({"error":{"code":"check_unknown","class":"transient"}})
    ));
}

#[test]
fn a_vault_error_cannot_supply_a_checklist() {
    let mut replies = vec![recorded("check_unknown"), recorded("not_paired")];
    for code in ["vault_locked", "store_error", "other_failure"] {
        replies.push(json!({"error": {"class": "transient", "code": code}}));
    }
    let names = recorded("names");
    assert!(KeyList::new("Laptop", &names).is_some());
    for mut reply in replies {
        assert!(KeyList::new("Laptop", &reply).is_none());
        // A contradictory response is still a refusal, even alongside plausible names.
        reply["items"] = names["items"].clone();
        assert!(KeyList::new("Laptop", &reply).is_none());
    }
}

#[test]
fn a_kept_list_holds_no_ids() {
    let mut list = KeyList::new("Laptop", &recorded("names")).unwrap();
    list.press(1);
    let kept = serde_json::to_string(&list).unwrap();
    assert!(
        !kept.contains("apikey:") && !kept.contains("oauth:"),
        "{kept}"
    );
    assert_eq!(serde_json::from_str::<KeyList>(&kept).unwrap(), list);
}

#[test]
fn a_check_id_of_another_shape_is_none() {
    for id in [
        "",
        "0123456789ABCDEF0123456789ABCDEF",
        "0123456789abcdef",
        "0123456789abcdef0123456789abcdeg",
    ] {
        let mut copies = Copies::default();
        copies.checked(&json!({"check_id": id, "expires_at_ms": 1_798_600_000_000_i64}));
        assert_eq!(copies.names(), None, "{id}");
    }
}

fn sign_ins(names: &[&str]) -> KeyList {
    let items: Vec<Value> = names
        .iter()
        .map(|name| json!({"domain": "credential", "kind": "account", "name": name}))
        .collect();
    KeyList::new("Laptop", &json!({"items": items, "more": false})).unwrap()
}

#[test]
fn ticks_come_and_go_until_all_are_ticked() {
    let mut list = sign_ins(&["Google", "Linear"]);
    list.press(0);
    list.press(7);
    assert!(!list.is_done());
    let left = list.left(Language::English).unwrap();
    assert_eq!(
        (text(&left.title), text(&left.text)),
        (
            "1 key or password to change".into(),
            "Laptop had it.".into()
        )
    );
    list.press(1);
    assert!(list.is_done() && list.left(Language::English).is_none());
    list.press(1);
    assert!(!list.is_done());
}

/// A key that the person has changed is on the computer again once it was back in the account.
#[test]
fn a_second_removal_opens_everything_and_forgets_nothing_open() {
    let open = |list: &KeyList| -> Vec<String> {
        assert!(names(list).iter().all(|row| !row.2));
        names(list).into_iter().map(|row| row.0).collect()
    };
    let mut list = sign_ins(&["Google", "Google", "Linear", "Notion"]);
    list.press(2);
    list.renew(sign_ins(&["Google", "Linear"]));
    assert_eq!(open(&list), ["Google", "Linear", "Google", "Notion"]);
}
