//! What a newer file with the published texts has that this crate doesn't know yet, and which texts older versions of the parts go on sending.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::Path,
};

use serde::Serialize as _;
use serde_json::{Map, Serializer, Value, json, ser::PrettyFormatter};

use crate::{Kind, OLDER, PUBLISHED, entries, published};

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

/// What `older-texts.json` has to say once a newer file is taken in. `older` is that file as it is now, `old` the file with the newest texts until
/// now, and `new` the newer one. All texts of the first two stay that `new` doesn't have in the same place, also those of a setting that `new`
/// doesn't have at all: a computer without the update still sends them.
fn older_texts(older: &str, old: &str, new: &str) -> String {
    let place = |part: &Value, kind, path: &Value, english: &Value| {
        let own = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        (own(part), kind, own(path), own(english))
    };
    let mut known: BTreeSet<_> = published(new)
        .into_iter()
        .map(|one| (one.part, one.kind, one.path, one.english))
        .collect();
    let mut kept: BTreeMap<String, (Vec<Value>, Vec<Value>)> = BTreeMap::new();
    // What was older already comes first, because the ids of the sentences count in this order.
    for json in [older, old] {
        let all: Value = serde_json::from_str(json).unwrap();
        for part in entries(&all["parts"]) {
            let name = &part["part"];
            let (groups, settings) = kept.entry(name.as_str().unwrap().to_owned()).or_default();
            for group in entries(&part["groups"]) {
                if known.insert(place(name, Kind::Group, &Value::Null, group)) {
                    groups.push(group.clone());
                }
            }
            for setting in entries(&part["settings"]) {
                let path = &setting["path"];
                let is_new = |kind, english: &Value| {
                    english.is_string() && !known.contains(&place(name, kind, path, english))
                };
                let list = |member: &str, kind, says: &str| -> Vec<Value> {
                    let all = entries(&setting[member]).iter();
                    all.filter(|one| is_new(kind, &one[says]))
                        .cloned()
                        .collect()
                };
                let mut own = Map::new();
                if is_new(Kind::Title, &setting["title"]) {
                    own.insert("title".to_owned(), setting["title"].clone());
                }
                let mut options = list("options", Kind::Choice, "label");
                for one in options.iter_mut().filter_map(Value::as_object_mut) {
                    one.retain(|member, _| member != "description");
                }
                for (member, texts) in [
                    ("options", options),
                    ("safety", list("safety", Kind::Safety, "line")),
                ] {
                    if !texts.is_empty() {
                        own.insert(member.to_owned(), Value::Array(texts));
                    }
                }
                if own.is_empty() {
                    continue;
                }
                own.shift_insert(0, "path".to_owned(), path.clone());
                let own = Value::Object(own);
                known.insert(place(name, Kind::Title, path, &own["title"]));
                for one in entries(&own["options"]) {
                    known.insert(place(name, Kind::Choice, path, &one["label"]));
                }
                for one in entries(&own["safety"]) {
                    known.insert(place(name, Kind::Safety, path, &one["line"]));
                }
                settings.push(own);
            }
        }
    }
    let parts = kept
        .into_iter()
        .filter_map(|(part, (groups, mut settings))| {
            settings.sort_by(|one, other| one["path"].as_str().cmp(&other["path"].as_str()));
            let mut own = json!({"part": part});
            if !groups.is_empty() {
                own["groups"] = Value::Array(groups);
            }
            if !settings.is_empty() {
                own["settings"] = Value::Array(settings);
            }
            (own.as_object()?.len() > 1).then_some(own)
        });
    let all = json!({"schema": "cortexkit.settings-texts/v1", "parts": parts.collect::<Vec<_>>()});
    let mut out = Vec::new();
    let mut writer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(b" "));
    all.serialize(&mut writer).unwrap();
    out.push(b'\n');
    String::from_utf8(out).unwrap()
}

/// Not a check: whoever takes in a release runs it with the path of the newer file in `NEWER`. With `UPDATE=1` it also writes the two files in
/// `fixtures`: the newer one as it is, and the texts that only older versions of the parts send.
#[test]
#[ignore = "needs a newer file: NEWER=/path/to/settings-texts.json"]
fn newer_texts() {
    let file = std::env::var("NEWER").expect("NEWER is the path of the newer settings-texts.json");
    let newer = fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file}: {error}"));
    println!("{}", differences(PUBLISHED, &newer));
    if std::env::var_os("UPDATE").is_some() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let older = older_texts(OLDER, PUBLISHED, &newer);
        fs::write(folder.join("older-texts.json"), older).unwrap();
        fs::write(folder.join("settings-texts.json"), newer).unwrap();
    }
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

#[test]
fn what_an_older_version_says_is_kept_beside_the_newest() {
    // Nothing new came, so nothing changes. The file in the repository is one that this tool could have written.
    assert_eq!(older_texts(OLDER, PUBLISHED, PUBLISHED), OLDER);

    let first = r#"{"parts": [{"part": "a", "groups": ["Calls"], "settings": [
        {"path": "one", "title": "One", "description": "Does one thing.",
         "options": [{"value": "x", "label": "Ex", "description": "As it was."}, {"value": "y", "label": "Why"}],
         "safety": [{"level": "careful", "line": "Asks"}, {"level": "locked", "line": "Asks"}, {"level": "open", "line": "Goes"}]},
        {"path": "gone", "title": "Gone"}]}]}"#;
    let second = r#"{"parts": [{"part": "a", "groups": ["Talks"], "settings": [
        {"path": "one", "title": "First", "description": "Does it.",
         "options": [{"value": "x", "label": "Ix"}, {"value": "y", "label": "Why"}],
         "safety": [{"level": "careful", "line": "Waits"}, {"level": "locked", "line": "Waits"}, {"level": "open", "line": "Goes"}]}]}]}"#;
    let none = r#"{"parts": []}"#;
    let older = older_texts(none, first, second);
    let expected = json!({"schema": "cortexkit.settings-texts/v1", "parts": [{"part": "a", "groups": ["Calls"], "settings": [
        {"path": "gone", "title": "Gone"},
        {"path": "one", "title": "One", "options": [{"value": "x", "label": "Ex"}],
         "safety": [{"level": "careful", "line": "Asks"}, {"level": "locked", "line": "Asks"}]},
    ]}]});
    assert_eq!(serde_json::from_str::<Value>(&older).unwrap(), expected);

    // The next release changes one name again and takes the older heading back.
    let third = second
        .replace("First", "Number one")
        .replace("Talks", "Calls");
    let older = older_texts(&older, second, &third);
    let older: Value = serde_json::from_str(&older).unwrap();
    assert_eq!(older["parts"][0]["groups"], json!(["Talks"]));
    let settings = entries(&older["parts"][0]["settings"]);
    let titles: Vec<&str> = settings
        .iter()
        .filter_map(|one| one["title"].as_str())
        .collect();
    assert_eq!(titles, ["Gone", "One", "First"]);
}
