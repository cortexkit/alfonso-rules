//! The card with which a computer that is back in the account asks to use the permissions for all computers, in all languages.

mod whole_cards;

use card_words::{Reader, Why, explain};
use sentences::{EnglishZone, Language};
use serde_json::Value;

#[test]
fn the_filings_of_a_returned_computer_say_exactly_what_their_facts_say() {
    let cases: Value = serde_json::from_str(include_str!(
        "../fixtures/returned-computer-card-v2/cases.json"
    ))
    .unwrap();
    // The other cases are answers to the card.
    let filed = cases
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["request"].is_object());
    let (cards, without_words): (Vec<_>, Vec<_>) = filed
        .map(|case| {
            (
                case["case"].as_str().unwrap().to_owned(),
                case["request"].clone(),
            )
        })
        .partition(|(_, card)| card["words"].is_object());
    // On the day after the computer came back.
    let zone = EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 1_798_362_000_000,
    };
    let texts = whole_cards::prove("callosum", &cards, zone);
    assert_eq!((cards.len(), texts), (5, 68));
    whole_cards::pages("returned-computer", "callosum", &cards, zone);

    let [(_, card)] = &without_words[..] else {
        panic!("one card without words")
    };
    let reader = Reader {
        language: Language::German,
        names: &(),
    };
    let why = explain(card, "callosum", &reader).unwrap_err();
    assert_eq!(why.reason, Why::MissingWords);
}
