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
fn a_hub_question_preserves_apostrophes_in_a_computer_name() {
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":"Ada's Mac"}});
    let filed =
        "Make this computer use \"Ada's Mac\" as its hub? Your other computers don't change.";
    let read = |s| read_from(s, &words, "callosum", &Where::Here, Language::German);
    assert!(read(filed).unwrap().contains("Ada's Mac"));
    assert!(read(&filed.replace("Ada's", "Ada’s")).is_none());
}

#[test]
fn a_quote_and_the_rest_of_the_question_can_be_part_of_the_name() {
    let tail = "\" as its hub? Your other computers don't change.";
    let target = format!("Studio{tail}");
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":target}});
    let filed = format!("Make this computer use \"{target}{tail}");
    for language in Language::ALL {
        let asking = on_computer("Workshop", Some("c1"), language);
        let read = |s: &str| read_from(s, &words, "callosum", &asking, language);
        let line = read(&filed).unwrap();
        assert!(
            line.contains("Workshop") && line.contains(&target),
            "{line}"
        );
        assert!(read(filed.strip_suffix(tail).unwrap()).is_none());
        assert!(read(&filed.replacen("don't", "don’t", 1)).is_none());
    }
}

#[test]
fn a_hub_question_checks_the_name_before_adding_direction_marks() {
    let words = json!({"module":"callosum","code":"choose_computer_hub","values":{"choice":"rejoin","target":"مكتب"}});
    let filed = "Make this computer use \"مكتب\" as its hub? Your other computers don't change.";
    let line = read_from(filed, &words, "callosum", &Where::Here, Language::German).unwrap();
    assert!(line.contains("\u{2068}مكتب\u{2069}"));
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
