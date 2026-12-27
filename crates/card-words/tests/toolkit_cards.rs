//! What Agent Foundational Toolkit asks on cards: a saved Git sign-in, an SSH key, a password for the administrator, and the reasons on
//! cards about files, folders and commands. The cards are invented.

mod whole_cards;

use std::{collections::BTreeSet, path::Path};

use sentences::EnglishZone;
use serde_json::Value;

const OWNER: &str = "aft";

fn cards() -> Vec<(String, Value)> {
    let filed: Value = serde_json::from_str(include_str!("filings/toolkit-cards.json")).unwrap();
    (filed.as_array().unwrap().iter())
        .map(|one| {
            (
                one["case"].as_str().unwrap().to_owned(),
                one["card"].clone(),
            )
        })
        .collect()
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
    assert_eq!(listed.len(), 45);
    assert_eq!(codes, listed);
}
