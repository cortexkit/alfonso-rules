use sentences::{Language, text};
use settings_words::{choice, group, path_at, safety, title};

use crate::needed;

#[test]
fn english_that_is_not_the_published_one_has_no_translation() {
    for one in needed() {
        let english = &one.english;
        let mut others = vec![
            format!("{english} "),
            format!(" {english}"),
            format!("{english}…"),
            format!("{english}\u{200b}"),
            english.replace('\'', "’"),
            english.replace('’', "'"),
            english.to_uppercase(),
            String::new(),
        ];
        others.retain(|other| other != english);
        for language in Language::ALL {
            for other in &others {
                assert_eq!(one.say(language, other), None, "{one:?}, {other:?}");
            }
        }
    }
}

#[test]
fn a_text_counts_only_for_its_own_setting() {
    let german = Language::German;
    let provider = "search.rerank.backend";
    assert!(title(german, "aft", provider, "Provider").is_some());
    assert_eq!(
        title(german, "aft", "search.rerank.top_n", "Provider"),
        None
    );
    assert_eq!(title(german, "broca", provider, "Provider"), None);
    assert_eq!(title(german, "", provider, "Provider"), None);
    // The setting has choices, and this is none of them.
    assert!(choice(german, "aft", provider, "Remote server").is_some());
    assert_eq!(choice(german, "aft", provider, "Provider"), None);
    // The address has no choices, so whatever stands there is what a person wrote.
    let address = "search.rerank.endpoint";
    assert_eq!(choice(german, "aft", address, "Remote server"), None);
    assert!(group(german, "colliculus", "Calls").is_some());
    assert_eq!(group(german, "aft", "Calls"), None);
    let line = "Undoing an update asks you";
    assert!(safety(german, "daemon", "confirm_update_undo", line).is_some());
    assert_eq!(
        safety(german, "daemon", "confirm_module_control", line),
        None
    );
}

/// Some parts publish a typographic apostrophe and most a plain one. In English each stays as it came.
#[test]
fn english_keeps_its_own_marks() {
    let english = Language::English;
    for (part, path, own) in [
        ("prefrontal", "autonomy.level", "If you don’t answer"),
        ("cingulate", "card_check", "Verify it's you for approvals"),
    ] {
        assert_eq!(text(&title(english, part, path, own).unwrap()), own);
    }
}

#[test]
fn a_plan_names_a_setting_by_a_pointer() {
    assert_eq!(
        path_at("aft", "/search/rerank/top_n"),
        Some("search.rerank.top_n")
    );
    assert_eq!(path_at("aft", "/$schema"), Some("$schema"));
    assert_eq!(
        path_at("aft", "/index/roots/0/path"),
        Some("index.roots.[].path")
    );
    assert_eq!(path_at("aft", "/index/roots/first/path"), None);
    assert_eq!(path_at("aft", "/index/roots//path"), None);
    // A name with a dot is one name and not two.
    assert_eq!(path_at("aft", "/search.rerank/top_n"), None);
    assert_eq!(path_at("aft", "search/rerank"), None);
    assert_eq!(path_at("aft", ""), None);
    assert_eq!(path_at("nobody", "/search"), None);
    // This one is published without a title.
    assert_eq!(path_at("plexus", "/approvals/card_check"), None);
}
