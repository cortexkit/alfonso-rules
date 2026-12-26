//! That nothing is missing, and that it stays small.

use cause_words::{Group, table};
use sentences::Language;

#[test]
fn everything_here_is_translated_into_every_language() {
    for entry in table().entries() {
        for language in Language::ALL {
            // One sentence of the invented module lacks its German help on purpose, and all others lack it as a whole.
            if entry.key() != "example/only_in_part" {
                assert!(entry.has(language), "{} in {language:?}", entry.key());
            }
        }
    }
    let general = |group: &&str| table().find(&format!("@general/{group}")).is_some();
    assert!(Group::KNOWN.iter().all(general));
    assert_eq!(
        table()
            .entries()
            .filter(|entry| entry.key().starts_with("insula/"))
            .count(),
        37
    );
}

#[test]
fn a_sentence_costs_less_than_a_hundred_bytes_beside_its_text() {
    let size = table().size();
    assert!(size.sentences > 700);
    assert!(size.beside < 100 * size.sentences, "{size:?}");
}
