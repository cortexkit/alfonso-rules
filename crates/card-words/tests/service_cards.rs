//! The cards of Service Connections in all languages: what a tool may do in the person's own accounts, an email before it's sent,
//! a permission that is missing at Google or Slack, and what a new plugin brings.

use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

use card_words::{Reader, Text, Why, Words, explain, read};
use sentences::{EnglishZone, Language, english};
use serde_json::{Map, Value, json};

const OWNER: &str = "plexus";

fn json_at(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn recording() -> Value {
    json_at("fixtures/service-cards-v1/cards.json")
}

/// The recorded filings, each a whole card.
fn filings() -> Vec<(String, Value)> {
    named(&recording()["filings"])
}

/// Invented cards for the phrases, forms and permissions that no recorded card has.
fn own() -> Vec<(String, Value)> {
    named(&json_at("tests/service_cards/own.json"))
}

fn named(cards: &Value) -> Vec<(String, Value)> {
    let cards = cards.as_object().unwrap();
    cards.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// The card that the replies of an installation's check become a part of. The check gives a paragraph and lists of Fonsos to pick; the title and
/// the button are those of whoever files the card.
fn installs(rows_have_words: bool) -> Vec<(String, Value)> {
    let recording = recording();
    let checks = recording["install_checks"].as_array().unwrap();
    checks
        .iter()
        .enumerate()
        .map(|(at, check)| {
            let check = &check["result"];
            let mut card = json!({
                "kind": "package", "title": "Birch", "prompt": check["card_section"],
                "options": [{"id": "not_now", "label": "Not now"}],
                "words": {
                    "title": "as_written", "prompt": check["card_section_words"],
                    "options": {"not_now": {"label": {"code": "not_now"}}},
                },
            });
            if let Some(sections) = check["card_picks"]["sections"].as_array() {
                card["card_picks"] = check["card_picks"].clone();
                card["words"]["picks"] = sections
                    .iter()
                    .map(|section| {
                        let mut words = section["words"].clone();
                        if rows_have_words {
                            let rows = section["options"].as_array().unwrap().iter();
                            words["rows"] = rows
                                .map(|row| (text(&row["id"]), json!({"label": "as_written"})))
                                .collect::<Map<_, _>>()
                                .into();
                        }
                        (text(&section["key"]), words)
                    })
                    .collect::<Map<_, _>>()
                    .into();
            }
            (format!("install-check-{}", at + 1), card)
        })
        .collect()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

/// None of these texts depends on the clock or the time zone.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

/// Every card: the recorded ones first, then the invented ones.
fn all() -> Vec<(String, Value)> {
    let mut cards = filings();
    cards.extend(installs(true));
    cards.extend(own());
    cards
}

#[test]
fn the_english_of_each_card_is_exactly_what_its_words_say() {
    assert_eq!((filings().len(), installs(true).len()), (16, 3));
    for (name, card) in all() {
        let words = explain(&card, OWNER, &reader(Language::English))
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(words.first_difference(zone()), None, "{name}");
    }
}

/// A note above a preview has no text of its own on the card. Its English is a part of the preview. Only sizes are written in another way there: the
/// preview has "80 KiB", and an app writes sizes as its device does.
#[test]
fn each_note_above_a_preview_stands_in_the_preview() {
    let straight = |text: &str| {
        let text = text.replace('’', "'").replace(['“', '”'], "\"");
        let mut words = Vec::new();
        for word in text.split(' ') {
            let after_a_number = words.last() == Some(&"#");
            match word {
                _ if word.parse::<f64>().is_ok() => words.push("#"),
                _ if after_a_number && word.starts_with(['K', 'M']) => {
                    words.extend(word.split_once('\n').map(|(_, rest)| rest));
                }
                _ => words.push(word),
            }
        }
        words.join(" ")
    };
    let mut notes = 0;
    for (name, card) in filings() {
        let words = explain(&card, OWNER, &reader(Language::English)).unwrap();
        for at in 0.. {
            let Some(note) = words.preview_note(at) else {
                break;
            };
            let preview = straight(&text(&card["transient_preview"]["text"]));
            let note = straight(&shown(note, ""));
            assert!(preview.contains(&note), "{name}: {note}");
            notes += 1;
        }
    }
    assert_eq!(notes, 6);
}

/// The check doesn't say what the names of the Fonsos to pick are. Whoever files the card has to add that; until then the card stays English,
/// because nobody may read half of a card in one language and half in another.
#[test]
fn an_installation_without_words_for_its_rows_stays_english() {
    for (name, card) in installs(false) {
        let picks = card.get("card_picks").is_some();
        assert_eq!(picks, name != "install-check-2");
        for language in Language::ALL {
            let explained = explain(&card, OWNER, &reader(language));
            if picks {
                let why = explained.unwrap_err();
                assert_eq!(why.reason, Why::MissingText);
                assert_eq!(why.path, "picks/alfonsos/rows/agent_0123456789abcdef/label");
                assert!(read(&card, OWNER, &reader(language)).is_none());
            } else {
                assert!(explained.is_ok());
            }
        }
    }
}

#[test]
fn each_phrase_and_each_permission_stands_on_a_card_or_a_row() {
    fn walk(value: &Value, codes: &mut BTreeSet<String>, choices: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                codes.extend(
                    fields
                        .get("code")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                );
                if let Some(some) = fields.get("choices").and_then(Value::as_array) {
                    choices.extend(some.iter().map(text));
                }
                fields.values().for_each(|one| walk(one, codes, choices));
            }
            Value::Array(all) => all.iter().for_each(|one| walk(one, codes, choices)),
            _ => {}
        }
    }
    let list = json_at("../cause-words/words/plexus/causes.json");
    let phrases = list["phrases"].as_array().unwrap();
    // The questions of “Verify it’s you” stand on no card. `beside.rs` reads a recorded request for each of them.
    let (questions, phrases): (Vec<_>, Vec<_>) =
        phrases.iter().partition(|one| one["as"] == "system_reason");
    assert_eq!(questions.len(), 23);
    let listed: BTreeSet<_> = phrases.iter().map(|one| text(&one["code"])).collect();
    let missing = phrases
        .iter()
        .find(|one| one["code"] == "missing_permissions")
        .unwrap();
    let options = missing["values"][0]["options"].as_array().unwrap();
    let permissions: BTreeSet<_> = options.iter().map(text).collect();
    assert_eq!((listed.len(), permissions.len()), (142, 63));

    let (mut codes, mut choices) = (BTreeSet::new(), BTreeSet::new());
    for (_, card) in all() {
        walk(&card["words"], &mut codes, &mut choices);
    }
    let on_cards = codes.len();
    for row in json_at("fixtures/permission-rows/plexus.json")["result"]["grants"]
        .as_array()
        .unwrap()
    {
        walk(&row["words"], &mut codes, &mut choices);
    }
    // No phrase of a row is one of a card, too.
    assert_eq!((on_cards, codes.len()), (79, 142));
    assert_eq!(codes, listed);
    assert_eq!(choices, permissions);
}

/// Each card as a person meets it, one page for each language.
#[test]
fn each_card_reads_as_it_did() {
    for language in Language::ALL {
        let mut page = String::new();
        for (name, card) in all() {
            let words = explain(&card, OWNER, &reader(language))
                .unwrap_or_else(|why| panic!("{name}, {language:?}: {why}"));
            assert_eq!(
                read(&card, OWNER, &reader(language)).is_some(),
                language != Language::English,
                "{name}"
            );
            write(&mut page, &name, &card, &words);
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("service-cards.{}.txt", language.tag()));
        if std::env::var_os("UPDATE").is_some() {
            fs::write(&path, &page).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            page,
            "{}",
            path.display()
        );
    }
}

fn shown(text: &Text, filed: &str) -> String {
    match text {
        Text::AsWritten => filed.to_owned(),
        Text::Ours(paragraphs) => paragraphs
            .iter()
            .map(|paragraph| {
                let lines = paragraph.lines.iter();
                lines
                    .map(|line| english(line, zone()))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

/// The title, the question, the facts, what stands above the preview, the lists to pick from, and the buttons in brackets.
fn write(page: &mut String, name: &str, card: &Value, words: &Words) {
    let say = |at: &str| Some(shown(words.get(at)?, words.filed(at).unwrap_or_default()));
    writeln!(page, "=== {name}\n").unwrap();
    for at in ["title", "prompt"] {
        writeln!(page, "{}\n", say(at).unwrap()).unwrap();
    }
    for at in 0..card["facts"].as_array().map_or(0, Vec::len) {
        let label = say(&format!("facts/{at}/label")).unwrap();
        let value = say(&format!("facts/{at}/value")).unwrap();
        // A value of several lines stands below its label.
        let value = value.replace('\n', "\n        ");
        writeln!(page, "    {label} | {value}").unwrap();
    }
    if let Some(label) = say("transient_preview/label") {
        writeln!(page, "\n    {label}").unwrap();
        for note in (0..).map_while(|at| say(&format!("preview_notes/{at}"))) {
            writeln!(page, "        {note}").unwrap();
        }
    }
    for section in card["card_picks"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let key = text(&section["key"]);
        let label = say(&format!("picks/{key}/label")).unwrap();
        writeln!(page, "\n    {label}").unwrap();
        for row in section["options"].as_array().unwrap() {
            let id = text(&row["id"]);
            let row = say(&format!("picks/{key}/rows/{id}/label")).unwrap();
            writeln!(page, "        ( ) {row}").unwrap();
        }
    }
    page.push('\n');
    if let Some(label) = say("sign_in/label") {
        writeln!(page, "[ {label} ]").unwrap();
    }
    for option in card["options"].as_array().unwrap() {
        let id = text(&option["id"]);
        let label = say(&format!("options/{id}/label")).unwrap();
        writeln!(page, "[ {label} ]").unwrap();
        for part in ["local_label", "detail"] {
            if let Some(more) = say(&format!("options/{id}/{part}")) {
                writeln!(page, "    {more}").unwrap();
            }
        }
    }
    page.push_str("\n\n");
}
