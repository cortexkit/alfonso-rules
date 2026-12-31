//! For some weeks a setting has two names, because computers get their updates on different days. Each has its own translation.

use std::collections::BTreeSet;

use sentences::{Language, text};
use settings_words::{choice, path_at, safety, title};

use crate::needed;

#[test]
fn the_older_and_the_newest_name_each_have_their_own_words() {
    let said = |english| {
        let said = title(Language::Turkish, "aft", "sandbox.profile.head", english);
        said.map(|one| text(&one))
    };
    let older = said("Main agent sandbox level");
    assert_eq!(older.as_deref(), Some("Ana ajanın korumalı alan düzeyi"));
    let newest = said("Sandbox level for Fonsos");
    assert_eq!(newest.as_deref(), Some("Fonsoların korumalı alan düzeyi"));
    assert_eq!(said("Sandbox level for main agents"), None);
}

#[test]
fn choices_and_safety_lines_have_both_too() {
    let german = Language::German;
    let strategy = "accounts.strategy";
    for english in [
        "Keep conversations on their account",
        "Keep chats on their account",
    ] {
        let said = choice(german, "striatum", strategy, english);
        assert_eq!(text(&said.unwrap()), "Chats auf ihrem Konto lassen");
    }
    let level = "sandbox.profile.head";
    let older = safety(
        german,
        "aft",
        level,
        "Main agents' commands run without a sandbox",
    );
    let newest = safety(
        german,
        "aft",
        level,
        "Fonsos' commands run without a sandbox",
    );
    assert_eq!(
        text(&older.unwrap()),
        "Befehle der Hauptagenten laufen ohne Sandbox"
    );
    assert_eq!(
        text(&newest.unwrap()),
        "Befehle der Fonsos laufen ohne Sandbox"
    );
}

#[test]
fn a_path_with_two_names_is_still_one_path() {
    let older: BTreeSet<_> = needed()
        .into_iter()
        .filter(|one| one.is_older && !one.path.is_empty())
        .map(|one| (one.part, one.path))
        .collect();
    assert!(older.len() > 50, "{} paths", older.len());
    for (part, path) in older {
        let pointer = format!("/{}", path.replace("[]", "0").replace('.', "/"));
        assert_eq!(path_at(&part, &pointer), Some(path.as_str()), "{part}");
    }
}
