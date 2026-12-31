//! A setting that only repeats another one, for one app or one provider, has no sentence of its own: both have the same one.

use std::{collections::BTreeSet, fs, path::Path};

use sentences::{Language, text};
use settings_words::{choice, title};

use crate::{needed, refused::source, repeats};

#[test]
fn a_repeated_setting_sounds_like_the_one_it_repeats() {
    let all = needed();
    let mut count = 0;
    for one in &all {
        let Some(path) = repeats(one, &all) else {
            continue;
        };
        count += 1;
        for language in Language::ALL {
            let other = crate::Text {
                path: path.clone(),
                ..one.clone()
            };
            assert_eq!(one.said(language), other.said(language), "{one:?}");
        }
    }
    assert!(count > 100, "{count} repeated texts");
}

/// The files themselves, because a second sentence with the same words would sound right, too.
#[test]
fn a_repeated_setting_has_no_sentence_in_the_files() {
    let words = Path::new(env!("CARGO_MANIFEST_DIR")).join("words");
    let has = |part: &str, id: &str| {
        let file = fs::read_to_string(words.join(part).join("de.ftl")).unwrap();
        file.lines()
            .any(|line| line.starts_with(&format!("{id} = ")))
    };
    for (part, id) in [
        ("aft", "bash--memory_limit_mib"),
        ("aft", "bash--memory_limit_mib---older"),
        ("aft", "edit_mode---choice-hashline"),
    ] {
        assert!(has(part, id), "{id}");
        assert!(!has(part, &format!("harnesses--any--{id}")), "{id}");
    }
}

#[test]
fn a_title_and_a_choice_of_one_app_say_what_they_say_for_all() {
    let german = Language::German;
    for (path, english, words) in [
        (
            "harnesses.*.bash.memory_limit_mib",
            "RAM limit per command (MiB)",
            title(
                german,
                "aft",
                "bash.memory_limit_mib",
                "RAM limit per command (MiB)",
            ),
        ),
        (
            "harnesses.*.bash.memory_limit_mib",
            "Command memory limit (MiB)",
            title(
                german,
                "aft",
                "bash.memory_limit_mib",
                "Command memory limit (MiB)",
            ),
        ),
    ] {
        assert!(words.is_some());
        assert_eq!(title(german, "aft", path, english), words);
    }
    let words = choice(german, "aft", "edit_mode", "Tagged lines");
    assert!(words.is_some());
    assert_eq!(
        choice(german, "aft", "harnesses.*.edit_mode", "Tagged lines"),
        words
    );
    // It's still another setting: only the English that is published at its own path counts.
    let path = "harnesses.*.edit_mode";
    assert_eq!(
        title(german, "aft", path, "RAM limit per command (MiB)"),
        None
    );
}

/// Two settings are called “Tasks that may choose it automatically”. One is about a model and one about a provider, and German has another “it” for each.
#[test]
fn the_same_english_elsewhere_can_have_other_words() {
    let said = |path| {
        let english = "Tasks that may choose it automatically";
        text(&title(Language::German, "striatum", path, english).unwrap())
    };
    assert_eq!(
        said("models.*.automatic_for"),
        "Aufgaben, die es automatisch wählen dürfen"
    );
    assert_eq!(
        said("providers.*.automatic_for"),
        "Aufgaben, die ihn automatisch wählen dürfen"
    );
}

/// A setting with a choice and a line of a safety level. `b.*.c` repeats `c`, and `a.*.b.*.c` repeats both.
const NEWEST: &str = r#"{"schema": "cortexkit.settings-texts/v1", "parts": [
 {"part": "a", "settings": [
  {"path": "c", "title": "One", "description": "For all.",
   "options": [{"value": "x", "label": "Ask"}], "safety": [{"level": "open", "line": "Nobody asks"}]},
  {"path": "b.*.c", "title": "Other", "description": "For one.",
   "options": [{"value": "x", "label": "Ask"}], "safety": [{"level": "locked", "line": "Nobody asks"}]},
  {"path": "a.*.b.*.c", "title": "Other", "description": "For one of one.",
   "options": [{"value": "y", "label": "Ask"}], "safety": [{"level": "careful", "line": "Nobody asks"}]},
  {"path": "a.*.d", "title": "One"}]}]}"#;

const OLDER: &str = r#"{"schema": "cortexkit.settings-texts/v1", "parts": [
 {"part": "a", "settings": [
  {"path": "c", "title": "First"},
  {"path": "a.*.b.*.c", "title": "First"}]}]}"#;

const WORDS: &str = "c = One
c---older = First
c---choice-x = Ask
c---safety-open = Nobody asks
b--any--c = Other
a--any--d = One
";

/// Every kind of text: with several `*` the longest rest that has the same English counts, and an older text looks among the older ones, too.
#[test]
fn every_kind_of_text_is_shared() {
    let source = source("shared", NEWEST, OLDER, WORDS).unwrap();
    let rows = |path: &str, english: &str| -> BTreeSet<&str> {
        let row = format!("path: {path:?}, english: {english:?}, place: ");
        source
            .lines()
            .filter_map(|line| line.split_once(&row).map(|(_, place)| place))
            .collect()
    };
    for (path, repeated, english) in [
        ("a.*.b.*.c", "b.*.c", "Other"),
        ("a.*.b.*.c", "c", "First"),
        ("b.*.c", "c", "Ask"),
        ("a.*.b.*.c", "c", "Ask"),
        ("b.*.c", "c", "Nobody asks"),
        ("a.*.b.*.c", "c", "Nobody asks"),
    ] {
        assert_eq!(rows(path, english).len(), 1, "{path}: {english}");
        assert_eq!(rows(path, english), rows(repeated, english), "{path}");
    }
    // `d` isn't a setting, so this one only happens to have the English of another.
    assert_ne!(rows("a.*.d", "One"), rows("c", "One"));
}

/// The description belongs to the setting that has the sentence. The other one is described in other words, so it stays in English.
#[test]
fn a_description_is_shared_only_with_the_same_english() {
    let words = WORDS.replace(
        "b--any--c = Other\n",
        "b--any--c = Other\n    .description = For one.\n",
    );
    let of_two = source("described", NEWEST, OLDER, &words).unwrap();
    let count = |source: &str| {
        let all = source.split("DESCRIPTIONS").nth(1).unwrap();
        all.lines().filter(|line| line.contains("path: ")).count()
    };
    assert_eq!(count(&of_two), 1);
    let same = NEWEST.replace("For one of one.", "For one.");
    let of_both = source("described-same", &same, OLDER, &words).unwrap();
    assert_eq!(count(&of_both), 2);
}
