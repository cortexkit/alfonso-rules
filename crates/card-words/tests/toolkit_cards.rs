//! What Agent Foundational Toolkit asks on cards: a saved Git sign-in, an SSH key, a password for the administrator, and the reasons on
//! cards about files, folders and commands. `toolkit-cards.json` keeps the displayed text and its `words` from synthetic request samples.
//!
//! `git-push-numbered-hours`, `sudo-undoable-yes`, `sudo-undoable-no`, `read-from-another-computer`, and `write-from-another-computer`
//! are invented cases that cover phrases not used by those samples.

mod whole_cards;

use std::{collections::BTreeSet, path::Path};

use sentences::EnglishZone;
use serde_json::{Value, json};

const OWNER: &str = "aft";

fn cards() -> Vec<(String, Value)> {
    let filed: Value = serde_json::from_str(include_str!("filings/toolkit-cards.json")).unwrap();
    let mut cards: Vec<_> = (filed.as_array().unwrap().iter())
        .map(|one| {
            (
                one["case"].as_str().unwrap().to_owned(),
                one["card"].clone(),
            )
        })
        .collect();
    let served: Value = serde_json::from_str(include_str!(
        "../fixtures/sandbox-escape-v1.8/asked-each-time.json"
    ))
    .unwrap();
    let card = &served["phone-get"]["reply"]["result"];
    assert_eq!(
        card["commandNote"],
        served["desktop-get"]["reply"]["result"]["commandNote"]
    );
    assert_eq!(card["options"].as_array().unwrap().len(), 2);
    assert_eq!(card["options"][0]["id"], "run_once");
    assert_eq!(card["options"][1]["id"], "decline");
    cards.push(("asked-each-time".to_owned(), card.clone()));
    cards
}

/// None of these texts depends on the clock or time zone.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

#[test]
fn the_cards_of_the_toolkit_read_whole_in_every_language() {
    let cards = cards();
    whole_cards::prove(OWNER, &cards, zone());
    whole_cards::pages("toolkit-cards", OWNER, &cards, zone());
}

#[test]
fn the_toolkit_files_exact_labels_for_both_hour_choices() {
    let cards = cards();
    let fixed_hour = json!({"code": "local_secret_allow_hour"});
    let numbered_hours = json!({"code": "local_secret_allow_hours", "values": {"hours": 1}});
    for (name, english, phrase) in [
        ("git-fetch", "Allow for an hour", &fixed_hour),
        ("git-push", "Allow for an hour", &fixed_hour),
        ("ssh-login", "Allow for an hour", &fixed_hour),
        (
            "git-push-numbered-hours",
            "Allow for 1 hour",
            &numbered_hours,
        ),
    ] {
        let (_, card) = cards.iter().find(|(case, _)| case == name).unwrap();
        let option = card["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|option| option["id"] == "hour")
            .unwrap();
        assert_eq!(option["label"], english, "{name}");
        assert_eq!(&card["words"]["options"]["hour"]["label"], phrase, "{name}");
    }
}

#[test]
fn each_phrase_of_the_toolkit_stands_on_a_card_or_in_a_row() {
    /// Phrases of Approvals on the same cards name their module.
    fn walk(value: &Value, codes: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                if let Some(code) = fields.get("code").and_then(Value::as_str)
                    && !fields.contains_key("module")
                {
                    codes.insert(code.to_owned());
                }
                fields.values().for_each(|one| walk(one, codes));
            }
            Value::Array(all) => all.iter().for_each(|one| walk(one, codes)),
            _ => {}
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cause-words/words/aft/causes.json");
    let list: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let listed: BTreeSet<_> = (list["phrases"].as_array().unwrap().iter())
        .map(|one| one["code"].as_str().unwrap().to_owned())
        .collect();
    let mut codes = BTreeSet::new();
    for (_, card) in cards() {
        walk(&card["words"], &mut codes);
    }
    let rows = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/permission-rows/aft.json");
    let rows: Value = serde_json::from_slice(&std::fs::read(rows).unwrap()).unwrap();
    for row in rows["grants"].as_array().unwrap() {
        walk(&row["words"], &mut codes);
    }
    assert_eq!(listed.len(), 47);
    assert_eq!(codes, listed);
}
