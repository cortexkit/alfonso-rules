//! Proves the English of the Spending Tracker's own recorded filings.

use std::{fs, path::Path};

use card_words::{Reader, explain};
use sentences::{EnglishZone, Language};
use serde_json::Value;

#[test]
fn the_spending_trackers_filings_say_exactly_what_their_facts_say() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/spending-words-v1");
    let reader = Reader {
        language: Language::English,
        names: &(),
    };
    // None of these texts depends on the clock or time zone.
    let zone = EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    };
    let mut files = 0;
    let mut texts = 0;
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let filed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(filed["method"], "consent.request");
        let card = explain(&filed["params"], "astrocyte", &reader)
            .unwrap_or_else(|why| panic!("{}: {why}", path.display()));
        assert_eq!(card.first_difference(zone), None, "{}", path.display());
        files += 1;
        texts += card.all().count();
    }
    assert_eq!((files, texts), (15, 253));
}
