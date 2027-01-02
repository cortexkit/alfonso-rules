//! What Fonsos and Projects asks before a Fonso creates a workspace, adds a project or installs packages, as it's filed with Approvals.

mod whole_cards;

use std::{fs, path::Path};

use card_words::{Reader, read};
use sentences::{EnglishZone, Language};
use serde_json::Value;

const OWNER: &str = "entorhinal";

/// The recorded cards. Those for an Approvals that knows no `words` are `legacy`.
fn recorded(is_legacy: bool) -> Vec<(String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/project-cards-v1");
    let mut cards: Vec<(String, Value)> = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().path())
        .map(|path| {
            let card: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(card["method"], "consent.request");
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (name, card["params"].clone())
        })
        .filter(|(name, _)| name.ends_with("-legacy") == is_legacy)
        .collect();
    cards.sort_by(|one, other| one.0.cmp(&other.0));
    cards
}

fn zone() -> EnglishZone {
    EnglishZone::without_clock()
}

#[test]
fn the_cards_match_their_filed_english_and_read_whole() {
    let (speaking, _) = told_apart();
    whole_cards::prove(OWNER, &speaking, zone());
    whole_cards::pages("project-cards", OWNER, &speaking, zone());
}

/// A card without words, or with a text that its words leave out, stays in English as a whole.
#[test]
fn the_others_stay_in_english() {
    let (_, mute) = told_apart();
    let names: Vec<&str> = mute.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["catalog-install-consumer-words-missing"]);
    for (name, card) in mute.iter().chain(&recorded(true)) {
        assert!(speaks(card).is_none(), "{name}");
    }
}

fn speaks(card: &Value) -> Option<()> {
    let reader = Reader {
        language: Language::Turkish,
        names: &(),
    };
    read(card, OWNER, &reader).map(|_| ())
}

type Cards = Vec<(String, Value)>;

fn told_apart() -> (Cards, Cards) {
    let cards = recorded(false);
    cards
        .into_iter()
        .partition(|(name, _)| name != "catalog-install-consumer-words-missing")
}
