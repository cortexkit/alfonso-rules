//! Cards that have the facts of their texts beside the English.

use std::{collections::BTreeMap, path::Path};

use serde_json::Value;

use crate::support::Phone;

/// All cards with words in a JSON file of requests and replies, wherever they lie in it.
fn cards(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(members) => {
            let is_card = ["elicitationId", "kind", "options"]
                .iter()
                .all(|name| members.contains_key(*name));
            if is_card && members.contains_key("words") {
                found.push(value.clone());
            }
            members.values().for_each(|value| cards(value, found));
        }
        Value::Array(all) => all.iter().for_each(|value| cards(value, found)),
        _ => {}
    }
}

fn read(folder: &Path, found: &mut Vec<(String, Value)>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.map(|entry| entry.unwrap().path()) {
        if path.is_dir() {
            read(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            let mut all = Vec::new();
            cards(
                &serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap(),
                &mut all,
            );
            found.extend(
                all.into_iter()
                    .map(|card| (path.display().to_string(), card)),
            );
        }
    }
}

/// The recorded cards lie in the crate that reads the facts. The page is the same with the facts and without them: they are for `card-words`, which an app asks beside this.
#[test]
fn the_facts_of_the_texts_change_nothing_on_the_page() {
    let mut found = Vec::new();
    read(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../card-words/fixtures"),
        &mut found,
    );
    let mut kinds = BTreeMap::<String, usize>::new();
    for (path, card) in &found {
        let mut without = card.clone();
        without.as_object_mut().unwrap().remove("words");
        let kind = card["kind"].as_str().unwrap();
        *kinds.entry(kind.to_owned()).or_default() += 1;
        let (with, without) = (Phone::with(card), Phone::with(&without));
        assert_eq!(with.page(), without.page(), "{path}");
        // They aren't in the app's record of what it doesn't know, either.
        assert_eq!(
            with.approval.unknown(),
            without.approval.unknown(),
            "{path}"
        );
    }
    // The three kinds whose texts Approvals writes itself, and others.
    for kind in [
        "tool_permission",
        "macos_permission",
        "sandbox_escape",
        "consent",
        "package",
    ] {
        assert!(kinds.contains_key(kind), "{kinds:?}");
    }
    assert!(found.len() > 20, "{kinds:?}");
}
