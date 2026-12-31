//! Whole cards as pages to read, each text in the order in which a person meets it.

// Not every test program needs every part.
#![allow(dead_code)]

use std::{fmt::Write as _, fs, path::Path};

use card_words::{Reader, Text, Words, explain, read};
use sentences::{EnglishZone, Language, english};
use serde_json::Value;

/// How many rows of a list are written out if they're the same in every language.
const ROWS_AS_WRITTEN: usize = 5;

/// Every filed English text has to be the one that its facts give, letter for letter. Gives how many texts the cards have.
pub fn prove(filed_by: &str, cards: &[(String, Value)], zone: EnglishZone) -> usize {
    let reader = Reader {
        language: Language::English,
        names: &(),
    };
    let texts = cards.iter().map(|(title, card)| {
        let words = explain(card, filed_by, &reader).unwrap_or_else(|why| panic!("{title}: {why}"));
        assert_eq!(words.first_difference(zone), None, "{title}");
        words.all().count()
    });
    texts.sum()
}

/// All cards of one filer on one page for each language. `name` is the first part of the pages' names in `tests/pages`.
pub fn pages(name: &str, filed_by: &str, cards: &[(String, Value)], zone: EnglishZone) {
    for language in Language::ALL {
        let reader = Reader {
            language,
            names: &(),
        };
        let mut page = String::new();
        for (title, card) in cards {
            let words = explain(card, filed_by, &reader)
                .unwrap_or_else(|why| panic!("{title}, {language:?}: {why}"));
            if language != Language::English {
                assert!(read(card, filed_by, &reader).is_some(), "{title}");
            }
            if !page.is_empty() {
                page.push_str("\n\n");
            }
            write(&mut page, title, card, &words, zone);
        }
        compare(name, language, &page);
    }
}

/// The page as it stands in `tests/pages`, or written there with `UPDATE=1`.
pub fn compare(name: &str, language: Language, page: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/pages")
        .join(format!("{name}.{}.txt", language.tag()));
    if std::env::var_os("UPDATE").is_some() {
        fs::write(&path, page).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        page,
        "{}",
        path.display()
    );
}

/// The title, the question, the facts, the fields to type in, what stands above a preview, the lists to pick from, the buttons in
/// brackets, and what happens without an answer.
fn write(page: &mut String, title: &str, card: &Value, words: &Words, zone: EnglishZone) {
    let say = |at: &str| {
        Some(match words.get(at)? {
            Text::AsWritten => words.filed(at).unwrap().to_owned(),
            Text::Ours(paragraphs) => paragraphs
                .iter()
                .flat_map(|paragraph| &paragraph.lines)
                .map(|line| english(line, zone))
                .collect::<Vec<_>>()
                .join("\n"),
        })
    };
    writeln!(page, "=== {title}\n").unwrap();
    for at in ["title", "prompt", "target/label", "command_note"] {
        if let Some(text) = say(at) {
            writeln!(page, "{text}\n").unwrap();
        }
    }
    for at in 0..card["facts"].as_array().map_or(0, Vec::len) {
        let label = say(&format!("facts/{at}/label")).unwrap();
        let value = say(&format!("facts/{at}/value")).unwrap();
        // A value of several lines stands below its label.
        let value = value.replace('\n', "\n        ");
        writeln!(page, "    {label} | {value}").unwrap();
    }
    for input in card["inputs"].as_array().into_iter().flatten() {
        let id = input["id"].as_str().unwrap();
        let label = say(&format!("inputs/{id}/label")).unwrap();
        writeln!(page, "    {label} | ________").unwrap();
    }
    if let Some(label) = say("transient_preview/label") {
        writeln!(page, "\n    {label}").unwrap();
    }
    // An app puts them above the text of the preview, which no card has with it.
    for note in (0..).map_while(|at| say(&format!("preview_notes/{at}"))) {
        writeln!(page, "        {note}").unwrap();
    }
    for section in card["card_picks"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let key = section["key"].as_str().unwrap();
        let label = say(&format!("picks/{key}/label")).unwrap();
        writeln!(page, "\n    {label}").unwrap();
        let mut as_written = 0;
        for row in section["options"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            let at = format!("picks/{key}/rows/{id}/label");
            // The names of a person's own folders read alike in every language, so a few of them are enough.
            if matches!(words.get(&at), Some(Text::AsWritten)) {
                as_written += 1;
                if as_written > ROWS_AS_WRITTEN {
                    continue;
                }
            }
            writeln!(page, "        ( ) {}", say(&at).unwrap()).unwrap();
        }
        if as_written > ROWS_AS_WRITTEN {
            let more = as_written - ROWS_AS_WRITTEN;
            writeln!(page, "        (+ {more})").unwrap();
        }
    }
    page.push('\n');
    for option in card["options"].as_array().unwrap() {
        let id = option["id"].as_str().unwrap();
        let label = say(&format!("options/{id}/label")).unwrap();
        writeln!(page, "[ {label} ]").unwrap();
        for part in ["local_label", "detail"] {
            if let Some(more) = say(&format!("options/{id}/{part}")) {
                let more = more.replace('\n', "\n    ");
                writeln!(page, "    {more}").unwrap();
            }
        }
    }
    if let Some(text) = say("no_answer") {
        writeln!(page, "\n{text}").unwrap();
    }
}
