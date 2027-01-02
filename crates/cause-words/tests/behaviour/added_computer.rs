//! The questions of "Verify it's you" that come with a new computer: showing its code, adding it, pairing with it, and leaving the account.
//!
//! The window of the system shows at most 200 characters. The service shortens the names until its own English fits. A translation has to fit
//! with names that people really give, and beyond that an app shows the service's English instead. So no translation may cut a name.

use std::sync::LazyLock;

use cause_words::{Reader, Where, on_computer, phrase};
use cortexkit_causes::{CauseList, PhraseDefinition, Text, ValueType};
use sentences::{Language, text};
use serde_json::{Map, Value, json};

use crate::questions;

const WINDOW: usize = 200;
/// The names that fit in every form of a question, and those that fit in the forms that are asked most.
///
/// The service itself writes one form of its English so long that less than `EVERY_FORM` is left, and the English can't change here. It
/// shortens the names until that English fits, so in such a form a translation always fits if it has at least as much room as the English.
/// That's why each form needs `EVERY_FORM`, or the room of the English if that is smaller, in every language.
const EVERY_FORM: usize = 16;
const COMMON_FORM: usize = 20;
/// The longest name that a person can give to a computer.
const LONGEST_NAME: usize = 64;
/// The key in the form in which the service writes it, because its length counts, too.
const KEY: &str = "ab12 cd34";

const ADD: &str = "add_computer_to_account";
/// The question that version 0.1.27 and later ask instead of `ADD`. A yes also lets the new computer add others.
const ADD_NOW: &str = "add_computer_that_may_add";
const LEAVE: &str = "leave_account_on_this_computer";
/// The same since version 0.1.22.
const LEAVE_NOW: &str = "leave_account_keeps_keys";
const APPROVED: &str = "pair_approved_computer";
const INTRODUCED: &str = "pair_introduced_computer_with_alfonso";
const SHOW: &str = "show_add_computer_code";

/// Whether people see a form often. It has to leave more room then.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Often,
    Seldom,
}
use Asked::{Often, Seldom};

/// How many characters each name can have if all are equally long, in the order of `Language::ALL`. Where the question counts other computers,
/// the room is measured with 1 and with 99 of them, and the smaller one stands here. A change of the words shows in this table how much room
/// it has taken or given.
const ROOM: [(&str, &str, Asked, [usize; 6]); 28] = [
    (
        ADD,
        r#"{"network":"same","replacement":"no","scope":"this_only"}"#,
        Often,
        [128, 103, 113, 96, 109, 161],
    ),
    (
        ADD,
        r#"{"network":"same","replacement":"no","scope":"more"}"#,
        Often,
        [114, 77, 104, 78, 96, 150],
    ),
    (
        ADD,
        r#"{"network":"same","replacement":"yes","scope":"this_only"}"#,
        Seldom,
        [56, 35, 39, 30, 36, 74],
    ),
    (
        ADD,
        r#"{"network":"same","replacement":"yes","scope":"more"}"#,
        Seldom,
        [49, 22, 35, 21, 30, 69],
    ),
    (
        ADD,
        r#"{"network":"other","replacement":"no","scope":"this_only"}"#,
        Seldom,
        [71, 59, 59, 40, 44, 139],
    ),
    (
        ADD,
        r#"{"network":"other","replacement":"no","scope":"more"}"#,
        Seldom,
        [57, 33, 50, 22, 31, 128],
    ),
    (
        ADD,
        r#"{"network":"other","replacement":"yes","scope":"this_only"}"#,
        Seldom,
        [27, 30, 20, 20, 22, 63],
    ),
    (
        ADD,
        r#"{"network":"other","replacement":"yes","scope":"more"}"#,
        Seldom,
        [20, 17, 16, 17, 16, 58],
    ),
    (
        ADD_NOW,
        r#"{"network":"same","replacement":"no","scope":"this_only"}"#,
        Often,
        [103, 53, 72, 52, 59, 148],
    ),
    (
        ADD_NOW,
        r#"{"network":"same","replacement":"no","scope":"more"}"#,
        Often,
        [89, 27, 63, 34, 46, 137],
    ),
    (
        ADD_NOW,
        r#"{"network":"same","replacement":"yes","scope":"this_only"}"#,
        Seldom,
        [43, 18, 19, 18, 20, 68],
    ),
    (
        ADD_NOW,
        r#"{"network":"same","replacement":"yes","scope":"more"}"#,
        Seldom,
        [36, 20, 19, 17, 18, 62],
    ),
    (
        ADD_NOW,
        r#"{"network":"other","replacement":"no","scope":"this_only"}"#,
        Seldom,
        [56, 25, 30, 19, 17, 126],
    ),
    (
        ADD_NOW,
        r#"{"network":"other","replacement":"no","scope":"more"}"#,
        Seldom,
        [42, 19, 21, 22, 19, 115],
    ),
    (
        ADD_NOW,
        r#"{"network":"other","replacement":"yes","scope":"this_only"}"#,
        Seldom,
        [20, 17, 22, 16, 16, 57],
    ),
    (
        ADD_NOW,
        r#"{"network":"other","replacement":"yes","scope":"more"}"#,
        Seldom,
        [13, 16, 17, 13, 13, 51],
    ),
    (
        LEAVE,
        r#"{"last_approver":"no","main":"no"}"#,
        Often,
        [111, 96, 100, 98, 104, 161],
    ),
    (
        LEAVE,
        r#"{"last_approver":"no","main":"yes"}"#,
        Seldom,
        [72, 63, 63, 60, 63, 149],
    ),
    (
        LEAVE,
        r#"{"last_approver":"yes","main":"no"}"#,
        Seldom,
        [66, 55, 55, 55, 57, 144],
    ),
    (
        LEAVE,
        r#"{"last_approver":"yes","main":"yes"}"#,
        Seldom,
        [27, 22, 18, 17, 16, 132],
    ),
    (
        LEAVE_NOW,
        r#"{"last_approver":"no","main":"no"}"#,
        Often,
        [111, 92, 100, 95, 100, 149],
    ),
    (
        LEAVE_NOW,
        r#"{"last_approver":"no","main":"yes"}"#,
        Seldom,
        [72, 59, 63, 57, 59, 137],
    ),
    (
        LEAVE_NOW,
        r#"{"last_approver":"yes","main":"no"}"#,
        Seldom,
        [66, 51, 55, 54, 60, 132],
    ),
    (
        LEAVE_NOW,
        r#"{"last_approver":"yes","main":"yes"}"#,
        Seldom,
        [27, 18, 18, 16, 19, 120],
    ),
    (
        APPROVED,
        r#"{"here":"named"}"#,
        Seldom,
        [25, 17, 20, 17, 18, 25],
    ),
    (
        APPROVED,
        r#"{"here":"this_computer"}"#,
        Seldom,
        [32, 21, 26, 20, 23, 31],
    ),
    (
        INTRODUCED,
        r#"{"here":"named"}"#,
        Seldom,
        [24, 18, 21, 17, 17, 25],
    ),
    (
        INTRODUCED,
        r#"{"here":"this_computer"}"#,
        Seldom,
        [30, 23, 28, 19, 20, 31],
    ),
];

/// Read once, because the room is measured with thousands of sentences.
static DEFINITIONS: LazyLock<Vec<PhraseDefinition>> = LazyLock::new(|| {
    let list = CauseList::parse(include_str!("../../words/callosum/causes.json")).unwrap();
    let mut all = list.phrases;
    all.retain(|phrase| {
        [ADD, ADD_NOW, LEAVE, LEAVE_NOW, APPROVED, INTRODUCED, SHOW].contains(&phrase.code.as_str())
    });
    assert_eq!(all.len(), 7);
    all
});

fn definition(code: &str) -> &'static PhraseDefinition {
    DEFINITIONS.iter().find(|one| one.code == code).unwrap()
}

/// Every combination of the choices of a question, with the values that the service sends with each.
fn combinations(definition: &PhraseDefinition) -> Vec<(String, Map<String, Value>)> {
    let mut all = questions::samples(definition, Language::English).unwrap();
    all.retain(|(label, _)| !label.contains(", but no "));
    let choices = definition
        .values
        .iter()
        .filter_map(|value| value.options.as_ref());
    // With more computers, the question is asked once for one of them and once for several.
    let counted = if [ADD, ADD_NOW].contains(&definition.code.as_str()) {
        (2 + 1) * 4
    } else {
        choices.map(Vec::len).product()
    };
    assert_eq!(all.len(), counted, "{}", definition.code);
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

/// The names in the values, each of so many characters and each of another letter.
fn named(
    code: &str,
    values: &Map<String, Value>,
    characters: usize,
) -> (Map<String, Value>, Vec<String>) {
    let definition = definition(code);
    let mut values = values.clone();
    let mut names = Vec::new();
    for (value, letter) in definition.values.iter().zip('a'..) {
        let is_there = values.contains_key(&value.name);
        if value.value_type != ValueType::Name || !is_there {
            continue;
        }
        let name = if value.name == "key" {
            KEY.to_owned()
        } else {
            letter.to_string().repeat(characters)
        };
        values.insert(value.name.clone(), json!(name));
        names.push(name);
    }
    (values, names)
}

fn length(code: &str, values: &Map<String, Value>, characters: usize, language: Language) -> usize {
    let (values, _) = named(code, values, characters);
    said(code, &values, &Where::Here, language).chars().count()
}

/// How many characters each name can have in this sentence if all are equally long.
fn room(code: &str, values: &Map<String, Value>, language: Language) -> usize {
    (1..WINDOW)
        .take_while(|characters| length(code, values, *characters, language) <= WINDOW)
        .last()
        .unwrap_or(0)
}

#[test]
fn every_question_is_whole_in_each_language_and_place() {
    for language in Language::ALL {
        let places = [
            Where::Here,
            on_computer("Laptop", Some("c2"), language),
            on_computer("", None, language),
        ];
        for definition in DEFINITIONS.iter() {
            let code = definition.code.as_str();
            for (label, values) in combinations(definition) {
                let (values, names) = named(code, &values, EVERY_FORM);
                for (at, on) in places.iter().enumerate() {
                    let line = said(code, &values, on, language);
                    for name in &names {
                        assert!(line.contains(name), "{label}: {line} has no {name}");
                    }
                    // A question that has the name of the asking computer in its values says that one.
                    let has_own_name =
                        [LEAVE, LEAVE_NOW].contains(&code) || values.contains_key("local_computer");
                    assert_eq!(line.contains("Laptop"), at == 1 && !has_own_name, "{line}");
                    assert!(!line.contains(['{', '}', '$', '—', '–']), "{label}: {line}");
                    assert!(!line.contains("  "), "{label}: {line}");
                    let brings_alfonso = [APPROVED, INTRODUCED].contains(&code);
                    assert_eq!(line.contains("Alfonso"), brings_alfonso, "{label}: {line}");
                }
            }
        }
    }
}

/// No two of the choices may read alike, or somebody would allow something else than the sentence says.
#[test]
fn every_choice_changes_the_sentence() {
    for language in Language::ALL {
        for on in [Where::Here, on_computer("Laptop", Some("c2"), language)] {
            let all = DEFINITIONS.iter().flat_map(|definition| {
                let lines = combinations(definition).into_iter();
                let lines = lines.map(|(_, values)| said(&definition.code, &values, &on, language));
                lines.collect::<Vec<_>>()
            });
            let mut lines: Vec<_> = all.collect();
            let count = lines.len();
            lines.sort();
            lines.dedup();
            assert_eq!(lines.len(), count, "{language:?}");
        }
    }
}

/// Each warning makes the question longer in every language, so none is lost where several come together.
#[test]
fn a_warning_is_never_dropped_beside_another_one() {
    for (code, language) in [LEAVE, LEAVE_NOW]
        .into_iter()
        .flat_map(|code| Language::ALL.map(|language| (code, language)))
    {
        let length = |values: Value| length(code, values.as_object().unwrap(), 1, language);
        let of = |main: &str, last: &str| {
            length(json!({"last_approver": last, "main": main, "target": "a"}))
        };
        let plain = of("no", "no");
        let (main, last) = (of("yes", "no") - plain, of("no", "yes") - plain);
        assert!(main > 0 && last > 0, "{language:?}");
        assert_eq!(of("yes", "yes"), plain + main + last, "{language:?}");
    }
}

#[test]
fn every_combination_fits_into_a_window_in_each_language() {
    for definition in DEFINITIONS.iter() {
        let code = definition.code.as_str();
        for (label, mut values) in combinations(definition) {
            if values.get("others") == Some(&json!(5)) {
                values.insert("others".to_owned(), json!(99));
            }
            let least = EVERY_FORM.min(room(code, &values, Language::English));
            for language in Language::ALL {
                let length = length(code, &values, least, language);
                assert!(
                    length <= WINDOW,
                    "{code} in {language:?} has {length}: {label}"
                );
            }
        }
    }
}

#[test]
fn each_language_leaves_as_much_room_for_the_names_as_it_did() {
    let rooms = ROOM.map(|(code, values, asked, _)| {
        let values: Map<String, Value> = serde_json::from_str(values).unwrap();
        let definition = definition(code);
        // The same form as often as it has another count.
        let mut ways: Vec<_> = (combinations(definition).into_iter())
            .map(|(_, one)| one)
            .filter(|one| {
                values
                    .iter()
                    .all(|(name, value)| one.get(name) == Some(value))
            })
            .collect();
        for way in &mut ways {
            if way.get("others") == Some(&json!(5)) {
                way.insert("others".to_owned(), json!(99));
            }
        }
        let smallest = |language| {
            let rooms = ways.iter().map(|way| room(code, way, language));
            rooms.min().unwrap()
        };
        let all = Language::ALL.map(smallest);
        let least = if asked == Often {
            COMMON_FORM
        } else {
            EVERY_FORM.min(smallest(Language::English))
        };
        assert!(
            all.iter().all(|room| *room >= least),
            "{code} {values:?}: {all:?}"
        );
        all
    });
    let before = ROOM.map(|(_, _, _, room)| room);
    assert_eq!(rooms, before, "{rooms:?}");
}

/// What an app puts into the window of the system: the translation if it fits, and otherwise the English that the service has filed.
fn in_the_window<'a>(filed: &'a str, translated: &'a str) -> &'a str {
    if translated.chars().count() <= WINDOW {
        translated
    } else {
        filed
    }
}

/// A name that's too long for a translation comes out whole all the same, so nobody reads a cut one: the window has the filed English then.
#[test]
fn with_longer_names_the_window_has_the_whole_english_and_never_a_cut_translation() {
    for language in Language::ALL {
        let mut is_english = 0;
        for definition in DEFINITIONS.iter().filter(|one| one.code != SHOW) {
            let code = definition.code.as_str();
            for (label, values) in combinations(definition) {
                // The service has shortened the names just so much that its English fits.
                let fits = |characters: &usize| {
                    length(code, &values, *characters, Language::English) <= WINDOW
                };
                let asked = (1..=LONGEST_NAME).take_while(fits).last().unwrap();
                for characters in [asked, LONGEST_NAME] {
                    let (values, names) = named(code, &values, characters);
                    let filed = said(code, &values, &Where::Here, Language::English);
                    let translated = said(code, &values, &Where::Here, language);
                    for line in [&filed, &translated] {
                        assert!(!line.contains('…'), "{label}: {line}");
                        for name in &names {
                            assert!(line.contains(name), "{label}: {line} has no {name}");
                        }
                    }
                    if characters == asked {
                        let shown = in_the_window(&filed, &translated);
                        assert!(shown.chars().count() <= WINDOW, "{label}: {shown}");
                        is_english += usize::from(shown == filed);
                    }
                }
            }
        }
        // So this test would notice if the longest names were too short to matter.
        assert!(is_english > 0, "{language:?}");
    }
}

/// The apps call the button on the new computer so on the page that adds it, and whoever reads these sentences looks for that word.
#[test]
fn the_button_on_the_new_computer_is_called_as_it_is_there() {
    let quoted = |language| match language {
        Language::English => "Continue",
        Language::Turkish => "“Devam et”",
        Language::Spanish => "«Continuar»",
        Language::German => "„Weiter“",
        Language::French => "«\u{202f}Continuer\u{202f}»",
        Language::SimplifiedChinese => "“继续”",
    };
    for language in Language::ALL {
        let places = [
            Where::Here,
            on_computer("Laptop", Some("c2"), language),
            on_computer("", None, language),
        ];
        for on in places {
            let told = |code: &str, group: &str, values: Value| {
                let entry = json!({"code": code, "group": group, "values": values});
                let asked = cause_words::Asked {
                    module: "callosum",
                    changes: false,
                    same_again: false,
                    on: on.clone(),
                };
                crate::told_when(language, &entry, &asked)
            };
            let not_accepted = told("companion_not_accepted", "wait", json!({}));
            let help = text(&not_accepted.help.unwrap());
            let waits = told(
                "computer_waiting_for_continue",
                "permission",
                json!({"target": {"id": "c1"}}),
            );
            for line in [help, text(&waits.says)] {
                assert!(line.contains(quoted(language)), "{line}");
            }
        }
    }
}
