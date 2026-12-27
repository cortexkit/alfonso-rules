//! The Spending Tracker's own recorded filings, in all languages.

mod whole_cards;

use std::{fs, path::Path};

use sentences::EnglishZone;
use serde_json::Value;

#[test]
fn the_spending_trackers_filings_say_exactly_what_their_facts_say() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/spending-words-v1");
    let mut cards = Vec::new();
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let mut filed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(filed["method"], "consent.request");
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        cards.push((name, filed["params"].take()));
    }
    cards.sort_by(|(one, _), (other, _)| one.cmp(other));
    // None of these texts depends on the clock or time zone.
    let zone = EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    };
    let texts = whole_cards::prove("astrocyte", &cards, zone);
    assert_eq!((cards.len(), texts), (15, 253));
    whole_cards::pages("spending", "astrocyte", &cards, zone);
}
