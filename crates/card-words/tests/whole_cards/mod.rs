//! Whole cards as pages to read, each text in the order in which a person meets it.

use std::{fmt::Write as _, fs, path::Path};

use card_words::{CardWords, Reader, Text, explain, read};
use sentences::{EnglishZone, Language, english};
use serde_json::Value;

/// All cards of one filer on one page for each language. In English every text has to be the filed one, letter for letter.
///
/// `name` is the first part of the pages' names in `tests/pages`. Gives how many texts the cards have.
pub fn check(name: &str, filed_by: &str, cards: &[(String, Value)], zone: EnglishZone) -> usize {
    let mut texts = 0;
    for language in Language::ALL {
        let reader = Reader {
            language,
            names: &(),
        };
        let mut page = String::new();
        for (title, card) in cards {
            let words = explain(card, filed_by, &reader)
                .unwrap_or_else(|why| panic!("{title}, {language:?}: {why}"));
            if language == Language::English {
                assert_eq!(words.first_difference(zone), None, "{title}");
                texts += words.all().count();
            } else {
                assert!(read(card, filed_by, &reader).is_some(), "{title}");
            }
            write(&mut page, title, card, &words, zone);
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{name}.{}.txt", language.tag()));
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
    texts
}

/// The title, the question, the facts, the buttons in brackets, and what happens without an answer.
fn write(page: &mut String, title: &str, card: &Value, words: &CardWords, zone: EnglishZone) {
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
    for at in ["title", "prompt", "target/label"] {
        if let Some(text) = say(at) {
            writeln!(page, "{text}\n").unwrap();
        }
    }
    for at in 0..card["facts"].as_array().map_or(0, Vec::len) {
        let label = say(&format!("facts/{at}/label")).unwrap();
        let value = say(&format!("facts/{at}/value")).unwrap();
        writeln!(page, "    {label} | {value}").unwrap();
    }
    page.push('\n');
    for option in card["options"].as_array().unwrap() {
        let id = option["id"].as_str().unwrap();
        let label = say(&format!("options/{id}/label")).unwrap();
        writeln!(page, "[ {label} ]").unwrap();
        if let Some(detail) = say(&format!("options/{id}/detail")) {
            writeln!(page, "    {detail}").unwrap();
        }
    }
    if let Some(text) = say("no_answer") {
        writeln!(page, "\n{text}").unwrap();
    }
    page.push_str("\n\n");
}
