//! Words beside a single text: the question that somebody says yes to stays the one that was checked.

use card_words::{Paragraph, Reader, Where, on_computer, read_beside};
use sentences::{EnglishZone, Language, english};
use serde_json::{Value, json};

const ASKS: &str = "prefrontal";
const TEXT: &str = "Messages in shared rooms don’t leave this computer.";

fn words() -> Value {
    json!({"code": "rooms_stuck"})
}

fn read(text: &str, words: &Value, on: &Where, language: Language) -> Option<String> {
    read_from(text, words, ASKS, on, language)
}

fn read_from(
    text: &str,
    words: &Value,
    module: &str,
    on: &Where,
    language: Language,
) -> Option<String> {
    let reader = Reader {
        language,
        names: &(),
    };
    let paragraphs = read_beside(text, words, module, on, &reader)?;
    let lines = paragraphs
        .iter()
        .flat_map(|Paragraph { lines }| lines.iter());
    Some(
        lines
            .map(|line| english(line, EnglishZone::without_clock()))
            .collect(),
    )
}

#[test]
fn the_question_is_said_in_each_language_and_names_the_computer_on_a_phone() {
    let studio = on_computer("Studio", Some("c1"), Language::German);
    for language in Language::ALL {
        let here = read(TEXT, &words(), &Where::Here, language);
        assert_eq!(here.is_none(), language == Language::English);
        let there = read(TEXT, &words(), &studio, language).unwrap();
        assert!(there.contains("Studio"), "{there}");
    }
}

#[test]
fn pairing_names_the_asking_computer_without_changing_the_target() {
    const FILED: &str =
        "Pair this computer with “Laptop” (key 1234)? Only if both computers show the code 123456.";
    let words = json!({"code": "pair_computer", "values": {
        "access": "pair_only", "digits": "123456", "introduces": "none", "key": "1234", "target": "Laptop"
    }});
    for (language, here, named, unnamed) in [
        (
            Language::English,
            FILED,
            "Pair Studio with “Laptop” (key 1234)? Only if both computers show the code 123456.",
            "Pair one of your computers with “Laptop” (key 1234)? Only if both computers show the code 123456.",
        ),
        (
            Language::Turkish,
            "Bu bilgisayar “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
            "Studio bilgisayarı “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
            "Bilgisayarlarınızdan biri “Laptop” bilgisayarıyla (anahtarı: 1234) eşleştirilsin mi? Yalnızca iki bilgisayarda da 123456 kodu görünüyorsa onaylayın.",
        ),
    ] {
        let render = |on: &Where| read_from(FILED, &words, "callosum", on, language);
        let local = render(&Where::Here);
        assert_eq!(
            local.as_deref(),
            (language != Language::English).then_some(here)
        );
        assert_eq!(local.as_deref().unwrap_or(FILED), here);
        assert_eq!(
            render(&on_computer("Studio", Some("c1"), language)).as_deref(),
            Some(named)
        );
        assert_eq!(
            render(&on_computer("", None, language)).as_deref(),
            Some(unnamed)
        );
    }
}

/// The words come from the same computer as the text, but only the text is what the person is asked about.
#[test]
fn words_that_say_something_else_are_not_shown() {
    let is_read =
        |text: &str, words: &Value| read(text, words, &Where::Here, Language::German).is_some();
    assert!(is_read(TEXT, &words()));
    assert!(!is_read("Pair this computer with “Studio”?", &words()));
    assert!(!is_read(&TEXT.replace("don’t", "do"), &words()));
    assert!(!is_read(&format!("{TEXT} "), &words()));
    for wrong in [
        json!(null),
        json!("as_written"),
        json!({"code": "from_next_year"}),
        json!({"code": "rooms_stuck", "values": {"count": 3}}),
        json!({"join": "sentences", "of": [words(), words()]}),
    ] {
        assert!(!is_read(TEXT, &wrong), "{wrong}");
    }
}
