//! What the build says when the texts and the word files don't fit together.

use std::{fs, path::Path};

#[path = "../../build/published.rs"]
mod published;
#[path = "../../build/words.rs"]
mod words;

const NEWEST: &str = r#"{"schema": "cortexkit.settings-texts/v1", "parts": [
 {"part": "a", "settings": [
  {"path": "one", "title": "First"}]}]}"#;

const OLDER: &str = r#"{"schema": "cortexkit.settings-texts/v1", "parts": [
 {"part": "a", "settings": [
  {"path": "one", "title": "One"},
  {"path": "one", "title": "Number one"}]}]}"#;

const WORDS: &str = "one = First\none---older = One\none---older-2 = Number one\n";

/// The problems, or nothing if everything fits.
fn problems(name: &str, newest: &str, older: &str, sentences: &str) -> Vec<String> {
    source(name, newest, older, sentences)
        .err()
        .unwrap_or_default()
}

/// The finished table as Rust, or the problems without their folder.
pub fn source(
    name: &str,
    newest: &str,
    older: &str,
    sentences: &str,
) -> Result<String, Vec<String>> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&folder).ok();
    fs::create_dir_all(folder.join("words/a")).unwrap();
    fs::write(folder.join("words/a/en.ftl"), sentences).unwrap();
    fs::write(folder.join("newest.json"), newest).unwrap();
    fs::write(folder.join("older.json"), older).unwrap();
    let texts = words::Texts {
        newest: &folder.join("newest.json"),
        older: &folder.join("older.json"),
    };
    let terms = sentences_build::shared_terms();
    let problems = match words::build(&folder.join("words"), texts, terms) {
        Ok(source) => return Ok(source),
        Err(problems) => problems,
    };
    let own = format!("{}/", folder.display());
    let problems = problems
        .iter()
        .map(|one| one.to_string().replace('\\', "/"));
    Err(problems
        .map(|one| one.replace(&own.replace('\\', "/"), ""))
        .collect())
}

#[test]
fn texts_with_all_their_sentences_fit() {
    assert_eq!(problems("fits", NEWEST, OLDER, WORDS), Vec::<String>::new());
}

#[test]
fn an_older_text_without_a_sentence_is_named() {
    let words = WORDS.replace("one---older-2 = Number one\n", "");
    assert_eq!(
        problems("missing", NEWEST, OLDER, &words),
        ["older.json:3: `one---older-2` has no English sentence"]
    );
}

#[test]
fn an_older_sentence_that_nobody_needs_is_named() {
    let words = format!("{WORDS}one---older-3 = The first\n");
    assert_eq!(
        problems("unneeded", NEWEST, OLDER, &words),
        ["words/a/en.ftl:4: the list has no `one---older-3`"]
    );
}

#[test]
fn an_older_text_that_is_the_newest_one_is_named() {
    let older = OLDER.replace("Number one", "First");
    let words = WORDS.replace("Number one", "First");
    assert_eq!(
        problems("same", NEWEST, &older, &words),
        [
            "older.json:3: “First” in `one` is the newest text of `a`, so it’s no older one. Remove it here, and its sentence from the word files"
        ]
    );
}

#[test]
fn an_older_text_that_is_there_twice_is_named() {
    let older = OLDER.replace("Number one", "One");
    let words = WORDS.replace("Number one", "One");
    assert_eq!(
        problems("twice", NEWEST, &older, &words),
        ["older.json:3: `a` has “One” twice in `one`"]
    );
}

#[test]
fn an_older_sentence_with_another_english_is_named() {
    let words = WORDS.replace("older = One", "older = Won");
    assert_eq!(
        problems("other", NEWEST, OLDER, &words),
        [
            "words/a/en.ftl: `one---older` says “Won”, and “One” is published. Read the translations again, too"
        ]
    );
}

/// `one` for each name that a person chooses, once with the same English and once with another.
const REPEATED: &str = r#"{"schema": "cortexkit.settings-texts/v1", "parts": [
 {"part": "a", "settings": [
  {"path": "one", "title": "First"},
  {"path": "for.*.one", "title": "First"},
  {"path": "of.*.one", "title": "First of these"}]}]}"#;

#[test]
fn a_sentence_for_a_repeated_setting_is_named() {
    let words = format!("{WORDS}of--any--one = First of these\n");
    let fits = problems("repeated", REPEATED, OLDER, &words);
    assert_eq!(fits, Vec::<String>::new());

    let words = format!("{words}for--any--one = First\n");
    assert_eq!(
        problems("repeated-twice", REPEATED, OLDER, &words),
        [
            "words/a/en.ftl:5: `for--any--one` isn’t needed: `for.*.one` only repeats `one` with the same English, so both have the sentence `one`. Remove this one"
        ]
    );
}

#[test]
fn a_repeated_setting_with_another_english_needs_its_own_sentence() {
    assert_eq!(
        problems("repeated-other", REPEATED, OLDER, WORDS),
        ["newest.json:5: `of--any--one` has no English sentence"]
    );
}
