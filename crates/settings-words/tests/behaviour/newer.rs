//! What a newer file with the published texts has that this crate doesn't know yet.

use std::{collections::BTreeMap, fmt::Write as _, fs};

use crate::{Kind, PUBLISHED, published};

/// Each text by its place: the part, then what it is.
fn by_place(json: &str) -> BTreeMap<(String, String), String> {
    let place = |one: &crate::Text| match one.kind {
        Kind::Title => format!("{}, title", one.path),
        Kind::Description => format!("{}, description", one.path),
        Kind::Choice => format!("{}, choice `{}`", one.path, one.of),
        Kind::Safety => format!("{}, safety level {}", one.path, one.of),
        // A heading has nothing but its own words to be known by. With other words it's another heading.
        Kind::Group => format!("heading “{}”", one.english),
    };
    let all = published(json).into_iter();
    all.map(|one| ((one.part.clone(), place(&one)), one.english))
        .collect()
}

/// What is new, changed and gone, in lines for a person.
fn differences(old: &str, new: &str) -> String {
    let (old, new) = (by_place(old), by_place(new));
    let mut out = String::new();
    let mut counts = [0; 3];
    for (at @ (part, what), english) in &new {
        match old.get(at) {
            None => {
                counts[0] += 1;
                writeln!(out, "new      {part}: {what}: “{english}”").unwrap();
            }
            Some(before) if before != english => {
                counts[1] += 1;
                writeln!(
                    out,
                    "changed  {part}: {what}: “{before}” is “{english}” now"
                )
                .unwrap();
            }
            Some(_) => {}
        }
    }
    for (at @ (part, what), english) in &old {
        if !new.contains_key(at) {
            counts[2] += 1;
            writeln!(out, "gone     {part}: {what}: “{english}”").unwrap();
        }
    }
    let [new, changed, gone] = counts;
    writeln!(out, "{new} new, {changed} changed, {gone} gone").unwrap();
    out
}

/// Not a check: whoever takes in a release runs it with the path of the newer file in `NEWER`, before anything is copied.
#[test]
#[ignore = "needs a newer file: NEWER=/path/to/settings-texts.json"]
fn newer_texts() {
    let file = std::env::var("NEWER").expect("NEWER is the path of the newer settings-texts.json");
    let newer = fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file}: {error}"));
    println!("{}", differences(PUBLISHED, &newer));
}

#[test]
fn a_newer_file_is_compared_text_by_text() {
    assert_eq!(
        differences(PUBLISHED, PUBLISHED),
        "0 new, 0 changed, 0 gone\n"
    );
    let old = r#"{"parts": [
        {"part": "a", "groups": ["Calls", "Limits"], "settings": [
            {"path": "one", "title": "One", "description": "Does one thing.",
             "options": [{"value": "x", "label": "Ex"}], "safety": [{"level": "open", "line": "Asks"}]},
            {"path": "two", "title": "Two"}]},
        {"part": "b", "settings": [{"path": "one", "title": "One"}]}]}"#;
    let new = old
        .replace(r#""Limits""#, r#""Bounds""#)
        .replace("Does one thing.", "Does two things.")
        .replace(r#""label": "Ex""#, r#""label": "Ix""#)
        .replace(r#""line": "Asks""#, r#""line": "Never asks""#)
        .replace(
            r#"{"path": "two", "title": "Two"}"#,
            r#"{"path": "three", "title": "Three"}"#,
        );
    let expected = "\
new      a: heading “Bounds”: “Bounds”
changed  a: one, choice `x`: “Ex” is “Ix” now
changed  a: one, description: “Does one thing.” is “Does two things.” now
changed  a: one, safety level open: “Asks” is “Never asks” now
new      a: three, title: “Three”
gone     a: heading “Limits”: “Limits”
gone     a: two, title: “Two”
2 new, 3 changed, 2 gone
";
    assert_eq!(differences(old, &new), expected);
}
