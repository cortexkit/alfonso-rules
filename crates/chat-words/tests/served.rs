//! Checks the summary table against every recorded view and the two Automation spellings.

use std::{collections::BTreeSet, fs, path::Path};

use chat_words::{Filling, KnownSummary, Language, Of, text};
use serde_json::Value;

#[test]
fn recorded_views_name_any_unrecognized_summary() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut recorded = BTreeSet::new();
    for krate in fs::read_dir(crates).unwrap() {
        let fixtures = krate.unwrap().path().join("fixtures");
        if fixtures.is_dir() {
            walk(&fixtures, &mut recorded);
        }
    }
    let missing: Vec<_> = recorded
        .iter()
        .filter(|(_, [verb, now, one, many])| KnownSummary::find(verb, now, one, many).is_none())
        .collect();
    assert!(
        recorded.len() >= 17,
        "only these summary phrases were seen: {recorded:#?}"
    );
    assert!(
        missing.is_empty(),
        "served summaries without word files: {missing:#?}"
    );
}

type Recorded = BTreeSet<(String, [String; 4])>;

fn walk(path: &Path, found: &mut Recorded) {
    for file in fs::read_dir(path).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            walk(&path, found);
            continue;
        }
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("json") => {
                if let Ok(value) = serde_json::from_slice::<Value>(&fs::read(path).unwrap()) {
                    cases(&value, found);
                }
            }
            Some("jsonl") => {
                for line in fs::read_to_string(path).unwrap().lines() {
                    if let Ok(value) = serde_json::from_str::<Value>(line) {
                        cases(&value, found);
                    }
                }
            }
            _ => {}
        }
    }
}

fn cases(value: &Value, found: &mut Recorded) {
    match value {
        Value::Array(values) => values.iter().for_each(|value| cases(value, found)),
        Value::Object(object) => {
            if let Some(phrases) = object.get("summary").and_then(Value::as_array) {
                for phrase in phrases.iter().filter(|phrase| phrase["verb"].is_string()) {
                    let module = object
                        .get("provider")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let words = ["verb", "now", "one", "many"]
                        .map(|key| phrase[key].as_str().unwrap_or_default().to_owned());
                    found.insert((module.to_owned(), words));
                }
            }
            object.values().for_each(|value| cases(value, found));
        }
        _ => {}
    }
}

#[test]
fn an_automation_summary_preserves_its_incoming_english_spelling() {
    let language = Language::English;
    let old = KnownSummary::find("Changed", "Changing", "flow", "flows").unwrap();
    let new = KnownSummary::find("Changed", "Changing", "automation", "automations").unwrap();
    assert_eq!(old.kind, new.kind);
    assert_eq!(text(&old.folded(1, language)), "Changed 1 flow");
    assert_eq!(text(&new.folded(2, language)), "Changed 2 automations");
    let thing = || Filling::name("Nightly report", Of::Other, None);
    assert_eq!(
        text(&new.running(thing(), language)),
        "Changing Nightly report"
    );
    assert_eq!(text(&new.running(None, language)), "Changing");

    let old = KnownSummary::find("Checked flows", "Checking flows", "", "").unwrap();
    let new = KnownSummary::find("Checked automations", "Checking automations", "", "").unwrap();
    assert_eq!(old.kind, new.kind);
    assert_eq!(text(&old.folded(1, language)), "Checked flows");
    assert_eq!(
        text(&new.folded(2, language)),
        "Checked automations 2 times"
    );
    assert!(
        KnownSummary::find(
            "Checked automations",
            "Checking automations",
            "automation",
            "automations"
        )
        .is_none()
    );
    assert!(KnownSummary::find("Checked automations", "Checking", "", "").is_none());
}
