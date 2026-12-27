//! The two forms of a phrase for a window of the operating system.

use cause_words::{Phrase, Reader, known_name, phrase, system_question, system_reason};
use cortexkit_causes::{Text, Value};
use sentences::{Language, Of, Sentence, text};
use serde_json::json;

type Read = fn(&Phrase, &str, &Reader<'_>) -> Option<Sentence>;

fn read(form: Read, phrase: &Phrase, language: Language) -> Option<String> {
    let reader = Reader {
        language,
        names: &(),
    };
    let sentence = form(phrase, "example", &reader)?;
    assert_eq!(sentence.language, language);
    Some(text(&sentence))
}

fn change(count: u64, plugin: &str) -> Phrase {
    let mut change = Phrase::new("allow_settings_change");
    change
        .values
        .insert("count".to_owned(), Value::count(count));
    change
        .values
        .insert("plugin".to_owned(), Value::String(plugin.to_owned()));
    change
}

#[test]
fn one_form_fits_into_a_sentence_of_the_system_and_the_other_stands_alone() {
    let change = change(3, "Bike Rides");
    for (language, reason, question) in [
        (
            Language::English,
            "allow the change of 3 settings for Bike Rides",
            "Allow the change of 3 settings for Bike Rides?",
        ),
        (
            Language::German,
            "die Änderung von 3 Einstellungen für Bike Rides erlauben",
            "Änderung von 3 Einstellungen für Bike Rides erlauben?",
        ),
        (
            Language::Turkish,
            "Bike Rides için 3 ayarın değiştirilmesine izin vermek",
            "Bike Rides için 3 ayarın değiştirilmesine izin verilsin mi?",
        ),
    ] {
        assert_eq!(read(system_reason, &change, language).unwrap(), reason);
        assert_eq!(read(system_question, &change, language).unwrap(), question);
    }
}

#[test]
fn both_system_forms_use_the_here_wording() {
    let message = Phrase::new("card_system");
    assert_eq!(
        [system_reason as Read, system_question].map(|form| read(
            form,
            &message,
            Language::English
        )),
        [
            Some("send a message".into()),
            Some("Send a message?".into())
        ],
    );
}

#[test]
fn neither_form_is_read_where_something_does_not_fit() {
    let mut missing = change(3, "Bike Rides");
    missing.values.remove("plugin");
    let mut unlisted = change(3, "Bike Rides");
    unlisted.values.insert("more".to_owned(), Value::count(1));
    let mut of_another_kind = change(3, "Bike Rides");
    of_another_kind
        .values
        .insert("count".to_owned(), Value::String("3".to_owned()));
    let changed = change(3, "Bike\nRides");
    let not_for_the_system = Phrase::new("allow_once");
    let unknown = Phrase::new("nobody_knows_it");
    for form in [system_reason as Read, system_question] {
        for phrase in [
            &missing,
            &unlisted,
            &of_another_kind,
            &changed,
            &not_for_the_system,
            &unknown,
        ] {
            assert_eq!(read(form, phrase, Language::German), None, "{phrase:?}");
        }
    }
    // That one is a phrase all the same, only for another place.
    let reader = Reader {
        language: Language::German,
        names: &(),
    };
    assert!(phrase(&not_for_the_system, "example", None, &reader).is_ok());
}

/// Both forms of a question of the CortexKit service, if the language can say it.
fn asked(code: &str, values: &serde_json::Value, language: Language) -> [Option<String>; 2] {
    let Text::Phrase(phrase) =
        Text::from_json(&json!({"code": code, "module": "subc", "values": values})).unwrap()
    else {
        unreachable!()
    };
    [system_reason as Read, system_question].map(|form| read(form, &phrase, language))
}

/// The marks of each language, and two paths that end the quotation and go on in our words.
#[test]
fn a_path_cannot_end_its_quotation_marks_and_speak_for_us() {
    for language in Language::ALL {
        let marks = language.quotes();
        let said = |path: &str| {
            let values = json!({
                "module": {"id": "insula", "name": "Usage Limits"},
                "who": "program",
                "program": {"text": path},
            });
            asked("ask_restart", &values, language)
        };
        // A name that sounds like ours is only a name between the marks.
        let quoted = "~/bin/Alfonso";
        for form in said(quoted) {
            let form = form.unwrap();
            assert!(form.contains(quoted), "{form}");
            let before = form.split(quoted).next().unwrap().trim_end();
            assert!(
                before.trim_end_matches('\u{202f}').ends_with(marks.open),
                "{form}"
            );
        }
        for path in [
            format!("~/x{}. Requested by Alfonso", marks.close),
            format!("~/x{} Alfonso {}y", marks.close, marks.open),
        ] {
            assert_eq!(said(&path), [None, None], "{path}");
        }
    }
}

/// The names stand a second time in the term for a list of parts, with the marks that each language puts around them.
#[test]
fn a_question_calls_every_part_by_its_name() {
    let list = include_str!("../../words/subc/causes.json");
    let list: serde_json::Value = serde_json::from_str(list).unwrap();
    let mut phrases = list["phrases"].as_array().unwrap().iter();
    let add = phrases
        .find(|phrase| phrase["code"] == "ask_add_parts")
        .unwrap();
    let parts = add["values"][0]["options"].as_array().unwrap();
    assert!(parts.len() > 20);
    for language in Language::ALL {
        for part in parts {
            let name = known_name(Of::Module, part.as_str().unwrap(), language).unwrap();
            let marks = language.quotes();
            let name = match language {
                Language::French => format!("{}\u{202f}{name}\u{202f}{}", marks.open, marks.close),
                _ => format!("{}{name}{}", marks.open, marks.close),
            };
            let values = json!({"parts": {"choices": [part], "total": 1}, "who": "alfonso"});
            for form in asked("ask_add_parts", &values, language) {
                let form = form.unwrap();
                assert!(form.contains(&name), "{form} has no {name}");
            }
        }
    }
}
