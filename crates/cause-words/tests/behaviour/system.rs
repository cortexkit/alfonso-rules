//! The two forms of a phrase for a window of the operating system.

use cause_words::{Phrase, Reader, phrase, system_question, system_reason};
use cortexkit_causes::Value;
use sentences::{Language, Sentence, text};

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
            "die Änderung von 3 Einstellungen für Bike Rides zu erlauben",
            "Änderung von 3 Einstellungen für Bike Rides erlauben?",
        ),
        (
            Language::Turkish,
            "Bike Rides için 3 ayarın değiştirilmesine izin vermeye",
            "Bike Rides için 3 ayarın değiştirilmesine izin verilsin mi?",
        ),
    ] {
        assert_eq!(read(system_reason, &change, language).unwrap(), reason);
        assert_eq!(read(system_question, &change, language).unwrap(), question);
    }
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
