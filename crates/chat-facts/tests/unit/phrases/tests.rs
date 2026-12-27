use super::*;

#[test]
fn sentences_get_one_stop_each() {
    assert_eq!(Vec::<&str>::new().sentences(), "");
    assert_eq!(
        ["Digest", "Lists what was done.", "", "Ready?", "3 Fonsos"].sentences(),
        "Digest. Lists what was done. Ready? 3 Fonsos"
    );
}

#[test]
fn names_read_as_a_sentence_lists_them() {
    assert_eq!(and_list::<&str>(&[], crate::Language::English), "");
    assert_eq!(and_list(&["Alma"], crate::Language::English), "Alma");
    assert_eq!(
        and_list(&["Alma", "Mae"], crate::Language::English),
        "Alma and Mae"
    );
    assert_eq!(
        and_list(&["Alma", "Mae", "Clio"], crate::Language::English),
        "Alma, Mae and Clio"
    );
    assert_eq!(
        or_list(
            &["macOS".to_owned(), "Windows".into(), "Linux".into()],
            crate::Language::English
        ),
        "macOS, Windows or Linux"
    );
}

#[test]
fn only_the_first_letter_becomes_a_capital() {
    assert_eq!(capitalized(""), "");
    assert_eq!(capitalized("two hours"), "Two hours");
    assert_eq!(capitalized("élan of GPT"), "Élan of GPT");
    assert_eq!(capitalized("5 minutes"), "5 minutes");
}
