//! That nothing is missing, and that it stays small.

use std::{fs, path::Path};

use cause_words::{Group, table};
use cortexkit_causes::CauseList;
use sentences::Language;

#[test]
fn everything_here_is_translated_into_every_language() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("words/example/astrocyte/causes.json");
    let english_proof = path
        .is_file()
        .then(|| CauseList::parse(fs::read_to_string(path).unwrap()).unwrap());
    for entry in table().entries() {
        let is_english_proof = english_proof.as_ref().is_some_and(|list| {
            entry.key().split_once('/').is_some_and(|(module, code)| {
                module == list.owner && list.phrases.iter().any(|phrase| phrase.code == code)
            })
        });
        for language in Language::ALL {
            // These samples exercise whole-sentence fallback and a phrase that only English has.
            if !matches!(
                entry.key(),
                "example/only_in_part" | "example/card_untranslated"
            ) && (!is_english_proof || language == Language::English)
            {
                assert!(entry.has(language), "{} in {language:?}", entry.key());
            }
        }
    }
    let general = |group: &&str| table().find(&format!("@general/{group}")).is_some();
    assert!(Group::KNOWN.iter().all(general));
    let of_insula = |key: &str| key.starts_with("insula/");
    assert!(table().entries().any(|entry| of_insula(entry.key())));
}

#[test]
fn a_sentence_costs_less_than_a_hundred_bytes_beside_its_text() {
    let size = table().size();
    assert!(size.sentences > 700);
    assert!(size.beside < 100 * size.sentences, "{size:?}");
}
