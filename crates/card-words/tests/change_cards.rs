//! What Browser and Computer Use asks before a Fonso changes one thing in Calendar, Contacts, Reminders or Notes, and the rows on the page of
//! the permissions that a lasting yes to that leaves behind.

mod whole_cards;

use card_words::{Reader, Text, Where, Words, explain, explain_row, read_row};
use sentences::{EnglishZone, Language, english};
use serde_json::Value;

const OWNER: &str = "cerebellum";

/// The recorded cards, each as it's filed with Approvals.
fn recorded() -> Vec<(String, Value)> {
    let samples = [
        include_str!("../fixtures/ability-changes-v1/change-cards.json"),
        include_str!("../fixtures/ability-changes-v1/note-cards.json"),
    ];
    samples
        .iter()
        .flat_map(|cards| serde_json::from_str::<Vec<Value>>(cards).unwrap())
        .map(|one| {
            assert_eq!(one["request"]["method"], "consent.request");
            let case = one["case"].as_str().unwrap().to_owned();
            (case, one["request"]["params"].clone())
        })
        .collect()
}

/// A made-up card for each kind of change and for each sentence that no recorded card has.
fn own() -> Vec<(String, Value)> {
    let cards: Value = serde_json::from_str(include_str!("filings/change-cards.json")).unwrap();
    let cards = cards.as_array().unwrap().iter();
    cards
        .map(|one| {
            let case = one["case"].as_str().unwrap().to_owned();
            (case, one["card"].clone())
        })
        .collect()
}

fn all() -> Vec<(String, Value)> {
    let mut cards = recorded();
    cards.extend(own());
    cards
}

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

/// None of these texts has a time that is ours to write.
fn zone() -> EnglishZone {
    EnglishZone::without_clock()
}

fn said(text: Option<&Text>) -> String {
    let Some(Text::Ours(paragraphs)) = text else {
        panic!("a text of ours, not {text:?}")
    };
    let lines = paragraphs.iter().flat_map(|one| &one.lines);
    lines.map(|line| english(line, zone())).collect()
}

fn notes(words: &Words) -> Vec<String> {
    let notes = (0..).map_while(|at| words.preview_note(at));
    notes.map(|note| said(Some(note))).collect()
}

#[test]
fn the_cards_for_one_change_match_their_filed_english_and_read_whole() {
    assert_eq!((recorded().len(), own().len()), (12, 18));
    whole_cards::prove(OWNER, &all(), zone());
    whole_cards::pages("change-cards", OWNER, &all(), zone());
}

/// A note has no filed text of its own beside it. Its English is a paragraph of the preview, which stays in English, so whoever reads another
/// language has only the note.
#[test]
fn each_note_of_a_change_is_a_paragraph_of_its_preview() {
    let mut count = 0;
    for (case, card) in all() {
        let words = explain(&card, OWNER, &reader(Language::English)).unwrap();
        let preview = card["transient_preview"]["text"].as_str().unwrap_or("");
        for note in notes(&words) {
            // The service writes straight apostrophes.
            let note = note.replace('’', "'");
            assert!(
                preview.split("\n\n").any(|one| one == note),
                "{case}: {note}"
            );
            count += 1;
        }
    }
    assert!(count > 25, "{count}");
}

/// The sentence about the lasting yes quotes the button. It has to be findable there, and say how long it counts and where it ends.
#[test]
fn the_sentence_about_a_lasting_yes_names_its_button_and_the_way_back() {
    for (language, quoted, permissions, not_asked) in [
        (
            Language::English,
            "Always allow",
            "Permissions",
            "without asking",
        ),
        (
            Language::Turkish,
            "Her zaman izin ver",
            "İzinler",
            "size sormadan",
        ),
        (
            Language::Spanish,
            "Permitir siempre",
            "«Permisos»",
            "sin preguntarte",
        ),
        (
            Language::German,
            "Immer erlauben",
            "„Berechtigungen“",
            "ohne Rückfrage",
        ),
        (
            Language::French,
            "Toujours autoriser",
            "Autorisations",
            "sans vous demander",
        ),
        (
            Language::SimplifiedChinese,
            "始终允许",
            "“权限”",
            "无需询问你",
        ),
    ] {
        let mut buttons = 0;
        for (case, card) in all() {
            let words = explain(&card, OWNER, &reader(language)).unwrap();
            let Some(button) = words.get("options/always/label") else {
                continue;
            };
            buttons += 1;
            let button = said(Some(button)).to_lowercase();
            assert!(button.contains(&quoted.to_lowercase()), "{case}: {button}");
            let all = notes(&words);
            let note = all.last().unwrap();
            for part in [quoted, permissions, not_asked] {
                assert!(note.contains(part), "{case}: {note}");
            }
        }
        assert_eq!(buttons, 6 + 12, "{language:?}");
    }
}

/// A Turkish button is a command to the app and has one form. The title and the sentences speak to the person with “siz”.
#[test]
fn no_turkish_button_for_a_change_addresses_the_person_formally() {
    for (case, card) in all() {
        let words = explain(&card, OWNER, &reader(Language::Turkish)).unwrap();
        for option in card["options"].as_array().unwrap() {
            let id = option["id"].as_str().unwrap();
            let button = said(words.get(&format!("options/{id}/label")));
            assert!(
                button.ends_with(" ver") || button.ends_with("İzin verme") || button == "Reddet",
                "{case}: {button}"
            );
            for word in button.split(' ') {
                let formal = [
                    "iniz", "ınız", "unuz", "ünüz", "siniz", "yin", "yın", "yun", "yün",
                ];
                assert!(
                    !formal.iter().any(|end| word.ends_with(end)),
                    "{case}: {button}"
                );
            }
        }
    }
}

/// The rows of each kind of change, and what an ability could use, as the history says it. A place or an account can be missing.
#[test]
fn the_rows_of_changes_match_their_filed_english_and_read_whole() {
    let recorded =
        include_str!("../../phone-permissions/fixtures/ability-changes-v1/permissions.json");
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let mut rows = recorded[0]["reply"]["grants"].as_array().unwrap().clone();
    let own: Value = serde_json::from_str(include_str!("filings/change-rows.json")).unwrap();
    rows.extend(own["grants"].as_array().unwrap().iter().cloned());
    assert_eq!(rows.len(), 1 + 14 + 31);
    for language in Language::ALL {
        let mut page = String::new();
        for row in &rows {
            let id = row["id"].as_str().unwrap();
            let words = explain_row(row, OWNER, &Where::Here, &reader(language))
                .unwrap_or_else(|why| panic!("{id}, {language:?}: {why}"));
            assert_eq!(words.first_difference(zone()), None, "{id}");
            assert_eq!(
                read_row(row, OWNER, &Where::Here, &reader(language)).is_some(),
                language != Language::English,
                "{id}"
            );
            let scope = said(words.scope());
            match words.subject().unwrap() {
                Text::AsWritten => page.push_str(&format!("{scope}\n\n")),
                name => page.push_str(&format!("{}\n    {scope}\n\n", said(Some(name)))),
            }
        }
        whole_cards::compare("change-rows", language, page.trim_end());
    }
}
