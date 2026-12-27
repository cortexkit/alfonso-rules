//! Runs the program over lists that differ from the words in one thing.

mod cards;

use std::{fs, path::PathBuf, process::Command};

use serde_json::{Value, json};

/// Four causes of Usage Limits as the words have them, changed. The lines that the tests expect stay the same when the list grows.
fn list(change: impl Fn(&mut Value)) -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../cause-words/words/insula/causes.json"
    );
    let mut list: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let kept = [
        "account_gone",
        "address_not_allowed",
        "refused",
        "vault_locked",
    ];
    let causes = list["causes"].as_array_mut().unwrap();
    causes.retain(|cause| kept.iter().any(|code| cause["code"] == *code));
    change(&mut list);
    serde_json::to_string_pretty(&list).unwrap()
}

/// What the program says about these files, without the path, and how it ends.
fn check(name: &str, texts: &[String]) -> (String, Option<i32>) {
    let folder = std::env::temp_dir().join(format!("cause-check-{}-{name}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let files: Vec<PathBuf> = (1..=texts.len())
        .map(|number| folder.join(format!("{number}.json")))
        .collect();
    for (file, text) in files.iter().zip(texts) {
        fs::write(file, text).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_cause-check"))
        .args(&files)
        .output()
        .unwrap();
    let said = String::from_utf8(output.stdout).unwrap();
    let said = said.replace(
        &format!("{}{}", folder.display(), std::path::MAIN_SEPARATOR),
        "",
    );
    fs::remove_dir_all(folder).unwrap();
    (said, output.status.code())
}

fn code<'a>(list: &'a mut Value, code: &str) -> &'a mut Value {
    let causes = list["causes"].as_array_mut().unwrap();
    causes
        .iter_mut()
        .find(|cause| cause["code"] == code)
        .unwrap()
}

#[test]
fn a_list_that_the_words_know_is_right() {
    let (said, end) = check("same", &[list(|_| ())]);
    assert_eq!(
        (said.as_str(), end),
        ("1.json: all 4 causes of insula have their words\n", Some(0))
    );
    // A program may add an optional value, stop sending a code, or be older than the words.
    let (_, end) = check(
        "newer",
        &[list(|list| {
            let values = code(list, "refused")["values"].as_array_mut().unwrap();
            values.push(json!({"name": "until", "type": "time", "optional": true}));
            code(list, "account_gone")["retired"] = json!(true);
            list["causes"].as_array_mut().unwrap().pop();
        })],
    );
    assert_eq!(end, Some(0));
}

#[test]
fn whatever_a_person_would_not_read_rightly_is_found_with_its_line() {
    for (what, change, says) in [
        (
            "code",
            (|list| {
                list["causes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"code": "zebra", "group": "other", "about": "New."}));
            }) as fn(&mut Value),
            "1.json:40: `zebra` has no words\n",
        ),
        (
            "group",
            |list| code(list, "account_gone")["group"] = json!("input"),
            "1.json:6: group of \"account_gone\" changed from \"not_found\" to \"input\"\n",
        ),
        (
            "lost",
            |list| code(list, "address_not_allowed")["values"] = json!([]),
            "1.json:11: value \"provider\" of \"address_not_allowed\" was removed\n",
        ),
        (
            "of",
            |list| code(list, "address_not_allowed")["values"][0]["of"] = json!("program"),
            "1.json:11: \"of\" of \"address_not_allowed\".provider changed from Some(\"provider\") to Some(\"program\")\n",
        ),
        (
            "optional",
            |list| code(list, "address_not_allowed")["values"][0]["optional"] = json!(true),
            "1.json:11: optional of \"address_not_allowed\".provider changed from false to true\n",
        ),
        (
            "new",
            |list| {
                code(list, "account_gone")["values"] = json!([{"name": "account", "type": "name"}])
            },
            "1.json:6: new value \"account\" on \"account_gone\" is required; added values must be optional\n",
        ),
        (
            "rules",
            |list| code(list, "account_gone")["about"] = json!(""),
            "1.json:6: about of \"account_gone\" must be one non-blank line without control characters: \"\"\n",
        ),
        (
            "owner",
            |list| {
                list["owner"] = json!("newer-than-this");
                list["causes"].as_array_mut().unwrap().truncate(1);
            },
            "1.json:6: `account_gone` has no words\n",
        ),
    ] {
        let (said, end) = check(what, &[list(change)]);
        assert_eq!((said.as_str(), end), (says, Some(1)), "{what}");
    }
}

#[test]
fn one_wrong_list_among_several_is_enough() {
    let wrong = list(|list| code(list, "account_gone")["group"] = json!("input"));
    let (said, end) = check("several", &[wrong, list(|_| ())]);
    assert_eq!(end, Some(1));
    assert!(said.contains("2.json: all 4 causes of insula"));
    let output = Command::new(env!("CARGO_BIN_EXE_cause-check"))
        .arg("nowhere.json")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        Command::new(env!("CARGO_BIN_EXE_cause-check"))
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn the_translations_are_counted_for_each_language() {
    let output = Command::new(env!("CARGO_BIN_EXE_cause-check"))
        .arg("--translations")
        .output()
        .unwrap();
    let said = String::from_utf8(output.stdout).unwrap();
    for tag in ["en", "tr", "es", "de", "fr", "zh-Hans"] {
        assert!(
            said.lines()
                .any(|line| line.starts_with(&format!("{tag}: "))),
            "{said}"
        );
    }
    assert!(output.status.success());
}
