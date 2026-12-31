//! The questions of "Verify it's you" for a computer that was set up again: the yes pairs with it and ends the pairing with its old entry.
//!
//! The window of the system shows at most 200 characters. The service shortens the two names until its own English fits, but leaves each at
//! least 8 characters. A translation has to fit with names of that length, too.

use cause_words::{Reader, Where, on_computer, phrase};
use cortexkit_causes::{CauseList, PhraseDefinition, Text};
use sentences::{Language, text};
use serde_json::{Map, Value, json};

use crate::questions;

const WINDOW: usize = 200;
const SHORTEST_NAME: usize = 8;
/// The key and the digits in the form in which the service writes them, because their length counts, too.
const KEY: &str = "ab12 cd34";
const DIGITS: &str = "482 913";

const REPLACING: &str = "pair_computer_replacing";
const AND_DEVICES: &str = "pair_computer_replacing_and_add_devices_and_computers";
const WITH_ALFONSO: &str = "pair_computer_replacing_with_alfonso_and_add_computers";

/// How many characters each of the two names can have if both are equally long, in the order of `Language::ALL`. No number may be below 8.
/// Where the question says how many other computers come along, the room is measured with 1 and with 999 of them, and the smaller one stands
/// here. A change of the words shows in this table how much room it has taken or given.
const ROOM: [(&str, &str, [usize; 6]); 9] = [
    (
        REPLACING,
        r#"{"access":"pair_only"}"#,
        [41, 22, 35, 26, 28, 69],
    ),
    (
        REPLACING,
        r#"{"access":"pair_only","introduces":"some"}"#,
        [9, 10, 8, 9, 9, 38],
    ),
    (
        REPLACING,
        r#"{"access":"add_devices"}"#,
        [12, 13, 12, 9, 8, 27],
    ),
    (
        REPLACING,
        r#"{"access":"add_computers"}"#,
        [13, 11, 10, 9, 12, 33],
    ),
    (
        REPLACING,
        r#"{"access":"alfonso","answers":"no"}"#,
        [30, 9, 12, 10, 12, 36],
    ),
    (
        REPLACING,
        r#"{"access":"alfonso","answers":"yes"}"#,
        [15, 10, 9, 8, 8, 24],
    ),
    (AND_DEVICES, "{}", [13, 8, 8, 9, 8, 11]),
    (WITH_ALFONSO, r#"{"answers":"no"}"#, [33, 10, 9, 8, 10, 16]),
    (WITH_ALFONSO, r#"{"answers":"yes"}"#, [19, 9, 8, 9, 8, 11]),
];

fn definitions() -> Vec<PhraseDefinition> {
    let list = CauseList::parse(include_str!("../../words/callosum/causes.json")).unwrap();
    let mut all = list.phrases;
    all.retain(|phrase| phrase.code.starts_with(REPLACING));
    assert_eq!(all.len(), 3);
    all
}

fn said(code: &str, values: &Map<String, Value>, on: &Where, language: Language) -> String {
    let source = json!({"code": code, "values": values});
    let Text::Phrase(source) = Text::from_json(&source).unwrap() else {
        unreachable!()
    };
    let reader = Reader {
        language,
        names: &(),
    };
    let sentence = phrase(&source, "callosum", Some(on), &reader)
        .unwrap_or_else(|why| panic!("{code} in {language:?}: {why:?}"));
    assert_eq!(sentence.language, language);
    text(&sentence)
}

/// The same question with two names of so many characters.
fn named(values: &Map<String, Value>, characters: usize) -> Map<String, Value> {
    let mut values = values.clone();
    for (name, value) in [
        ("target", "山".repeat(characters)),
        ("old", "x".repeat(characters)),
        ("key", KEY.to_owned()),
        ("digits", DIGITS.to_owned()),
    ] {
        values.insert(name.to_owned(), json!(value));
    }
    values
}

fn length(code: &str, values: &Map<String, Value>, characters: usize, language: Language) -> usize {
    said(code, &named(values, characters), &Where::Here, language)
        .chars()
        .count()
}

#[test]
fn every_question_is_whole_in_each_language_and_place() {
    for language in Language::ALL {
        let places = [
            Where::Here,
            on_computer("Laptop", Some("c2"), language),
            on_computer("", None, language),
        ];
        for definition in definitions() {
            for (label, values) in questions::samples(&definition, language).unwrap() {
                let values = named(&values, SHORTEST_NAME);
                for (at, on) in places.iter().enumerate() {
                    let line = said(&definition.code, &values, on, language);
                    for value in ["target", "old", "key", "digits"] {
                        let value = values[value].as_str().unwrap();
                        assert!(line.contains(value), "{label}: {line} has no {value}");
                    }
                    assert_eq!(line.contains("Laptop"), at == 1, "{label}: {line}");
                    assert!(!line.contains(['{', '}', '$', '—', '–']), "{label}: {line}");
                    assert!(!line.contains("  "), "{label}: {line}");
                    let allows_alfonso = match values.get("access").and_then(Value::as_str) {
                        Some(access) => matches!(access, "add_devices" | "alfonso"),
                        None => true,
                    };
                    assert_eq!(line.contains("Alfonso"), allows_alfonso, "{label}: {line}");
                }
            }
        }
    }
}

/// No two of the choices may read alike, or somebody would allow more than the sentence says.
#[test]
fn every_permission_changes_the_sentence() {
    for language in Language::ALL {
        for on in [Where::Here, on_computer("Laptop", Some("c2"), language)] {
            let mut lines: Vec<_> = definitions()
                .iter()
                .flat_map(|definition| {
                    let samples = questions::samples(definition, language).unwrap();
                    let sent = samples
                        .into_iter()
                        .filter(|(label, _)| !label.contains(", but no "));
                    sent.map(|(_, values)| said(&definition.code, &values, &on, language))
                        .collect::<Vec<_>>()
                })
                .collect();
            let all = lines.len();
            lines.sort();
            lines.dedup();
            assert_eq!(lines.len(), all, "{language:?}");
        }
    }
}

/// The service first says how many other computers come along, and leaves that out if its whole English doesn't fit. Beside a permission it
/// never fits with two names of 8 characters, so only the rest is ever asked with such names.
#[test]
fn whatever_the_service_can_ask_with_two_names_of_8_characters_fits_into_a_window_in_each_language()
{
    let mut never_asked = Vec::new();
    for definition in definitions() {
        for (label, values) in questions::samples(&definition, Language::English).unwrap() {
            if length(&definition.code, &values, SHORTEST_NAME, Language::English) > WINDOW {
                assert_eq!(values["introduces"], "some", "{label}");
                assert!(
                    values
                        .get("access")
                        .is_none_or(|access| access != "pair_only"),
                    "{label}"
                );
                never_asked.push(label);
                continue;
            }
            for language in Language::ALL {
                let length = length(&definition.code, &values, SHORTEST_NAME, language);
                assert!(
                    length <= WINDOW,
                    "{} in {language:?} has {length} characters: {label}",
                    definition.code
                );
            }
        }
    }
    assert!(!never_asked.is_empty());
}

#[test]
fn each_language_leaves_as_much_room_for_the_two_names_as_it_did() {
    let rooms = ROOM.map(|(code, values, _)| {
        let mut values: Map<String, Value> = serde_json::from_str(values).unwrap();
        let mut ways = vec![values.clone()];
        if values.contains_key("introduces") {
            ways = [1, 999]
                .map(|others| {
                    values.insert("others".to_owned(), json!(others));
                    values.clone()
                })
                .to_vec();
        } else if code != AND_DEVICES {
            ways[0].insert("introduces".to_owned(), json!("none"));
        }
        let room = Language::ALL.map(|language| {
            let fits = |characters: &usize| {
                ways.iter()
                    .all(|way| length(code, way, *characters, language) <= WINDOW)
            };
            (1..WINDOW).take_while(fits).last().unwrap_or(0)
        });
        assert!(
            room.iter().all(|room| *room >= SHORTEST_NAME),
            "{code} {ways:?}: {room:?}"
        );
        room
    });
    assert_eq!(rooms, ROOM.map(|(_, _, room)| room));
}
