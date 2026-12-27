//! That nothing is missing, and that it stays small.

use cause_words::{Group, table};
use sentences::Language;

#[test]
fn everything_here_is_translated_into_every_language() {
    for entry in table().entries() {
        for language in Language::ALL {
            // These samples exercise whole-sentence fallback and a phrase that only English has.
            if !matches!(
                entry.key(),
                "example/only_in_part" | "example/card_untranslated"
            ) {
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
