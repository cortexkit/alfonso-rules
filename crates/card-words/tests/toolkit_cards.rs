//! What Agent Foundational Toolkit asks on cards: a saved Git sign-in, an SSH key, a password for the administrator, and the reasons on
//! cards about files, folders and commands. `toolkit-cards.json` keeps the displayed text and its `words` from synthetic request samples.
//!
//! `git-push-numbered-hours`, `sudo-undoable-yes`, `sudo-undoable-no`, `read-from-another-computer`, and `write-from-another-computer`
//! are invented cases that cover phrases not used by those samples. So are all cases that begin with `invented-`: a program that a command
//! starts outside the sandbox, and a command as the administrator. Version 0.81.0 writes the name of a program between backticks and version
//! 0.82.0 between straight quotation marks, so there is one of each.

mod whole_cards;

use std::{collections::BTreeSet, path::Path};

use card_words::{Reader, Text, explain, read};
use sentences::{EnglishZone, Language, text};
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
    let both = &served["both-sentences-phone-get"]["reply"]["result"];
    cards.push(("one-program-asked-each-time".to_owned(), both.clone()));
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

/// The text at this place of the card, in one line.
fn said(card: &Value, at: &str, language: Language) -> String {
    let reader = Reader {
        language,
        names: &(),
    };
    let words = read(card, OWNER, &reader).unwrap_or_else(|| panic!("{language:?}"));
    let Some(Text::Ours(paragraphs)) = words.get(at) else {
        panic!("{at} in {language:?}")
    };
    (paragraphs.iter().flat_map(|paragraph| &paragraph.lines))
        .map(text)
        .collect()
}

/// A card with one sentence, in which a program has changed since it was allowed.
fn changed(filed: &str, program: &str) -> Value {
    json!({"kind": "consent", "title": filed, "words": {"title": {
        "code": "program_door_pin_changed", "values": {"program": program}
    }}})
}

fn first_difference(card: &Value) -> Option<(usize, String)> {
    let reader = Reader {
        language: Language::English,
        names: &(),
    };
    let words = explain(card, OWNER, &reader).unwrap();
    let different = words.first_difference(zone())?;
    Some((different.index, different.rendered))
}

#[test]
fn a_program_is_named_between_backticks_or_quotation_marks() {
    for filed in [
        "`terraform` has changed since you allowed it.",
        "\"terraform\" has changed since you allowed it.",
        "“terraform” has changed since you allowed it.",
    ] {
        let card = changed(filed, "terraform");
        assert_eq!(first_difference(&card), None, "{filed}");
        assert_eq!(
            said(&card, "title", Language::German),
            "„terraform“ hat sich geändert, seit du es erlaubt hast."
        );
    }
}

#[test]
fn one_backtick_alone_is_no_quotation_mark() {
    let ours = "“terraform” has changed since you allowed it.";
    for (filed, at) in [
        ("`terraform\" has changed since you allowed it.", 10),
        ("\"terraform` has changed since you allowed it.", 10),
        ("`terraform has changed since you allowed it.", 10),
        ("terraform` has changed since you allowed it.", 0),
    ] {
        let card = changed(filed, "terraform");
        assert_eq!(first_difference(&card), Some((at, ours.to_owned())));
    }
    // Only our quotation marks can stand for backticks, not our apostrophe.
    let card = json!({"kind": "consent", "title": "Don`t run",
        "words": {"title": {"code": "sudo_consent_dont_run"}}});
    assert_eq!(first_difference(&card), Some((3, "Don’t run".to_owned())));
}

#[test]
fn a_backtick_in_the_name_of_a_program_stays_one() {
    let name = "odd`name";
    for filed in [
        "`odd`name` has changed since you allowed it.",
        "\"odd`name\" has changed since you allowed it.",
    ] {
        let card = changed(filed, name);
        assert_eq!(first_difference(&card), None, "{filed}");
        assert_eq!(
            said(&card, "title", Language::German),
            "„odd`name“ hat sich geändert, seit du es erlaubt hast."
        );
    }
    // In a name the two marks are different characters, so these are different programs.
    for (filed, name) in [
        ("`odd\"name` has changed since you allowed it.", "odd`name"),
        ("`odd`name` has changed since you allowed it.", "odd\"name"),
    ] {
        let different = first_difference(&changed(filed, name));
        assert_eq!(different.unwrap().0, 4, "{filed}");
    }
}

/// The two answers mean the same as those for a command outside the sandbox. The words of those come from another part of CortexKit, Approvals
/// (`cingulate`), so nothing else keeps them alike.
#[test]
fn an_administrator_command_has_the_answers_of_any_other_command() {
    let cards = cards();
    let card = |name| &cards.iter().find(|(case, _)| case == name).unwrap().1;
    let program = card("invented-program-asked-once-0.82");
    let administrator = card("invented-administrator-command");
    for language in Language::ALL {
        if language == Language::English {
            continue;
        }
        for (ours, theirs) in [("allow_once", "run_once"), ("deny", "decline")] {
            assert_eq!(
                said(administrator, &format!("options/{ours}/label"), language),
                said(program, &format!("options/{theirs}/label"), language),
            );
        }
    }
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
    assert_eq!(listed.len(), 58);
    assert_eq!(codes, listed);
}
