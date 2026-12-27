use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use serde_json::{Value, json};

fn prove(case: &str, cards: &[Value], edit_list: impl FnOnce(&mut Value)) -> (PathBuf, Output) {
    let (folder, list) = folder_with_list(case, edit_list);
    let card_folder = folder.join("cards");
    fs::create_dir_all(&card_folder).unwrap();
    for (number, card) in cards.iter().enumerate() {
        fs::write(card_folder.join(format!("{number}.json")), card.to_string()).unwrap();
    }
    let output = run("--cards", &card_folder, &list);
    fs::remove_dir_all(&folder).unwrap();
    (card_folder, output)
}

/// The same for a file with notices.
fn prove_notices(case: &str, notices: &Value) -> (PathBuf, Output) {
    let (folder, list) = folder_with_list(case, |_| {});
    let file = folder.join("notices.json");
    fs::write(&file, notices.to_string()).unwrap();
    let output = run("--notices", &file, &list);
    fs::remove_dir_all(&folder).unwrap();
    (file, output)
}

fn folder_with_list(case: &str, edit_list: impl FnOnce(&mut Value)) -> (PathBuf, PathBuf) {
    let folder = std::env::temp_dir().join(format!("cause-check-{}-{case}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let mut list: Value = serde_json::from_str(include_str!(
        "../../../cause-words/words/example/causes.json"
    ))
    .unwrap();
    edit_list(&mut list);
    let path = folder.join("causes.json");
    fs::write(&path, list.to_string()).unwrap();
    (folder, path)
}

fn run(option: &str, texts: &Path, list: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cause-check"))
        .arg(option)
        .args([texts, list])
        .args(["--now-ms", "1798412400000", "--offset-minutes", "60"])
        .output()
        .unwrap()
}

fn card() -> Value {
    json!({"kind":"consent", "title":"Version 1,204", "prompt":"Go over the daily limit by $0.0375?",
        "words":{"title":{"code":"version","values":{"number":1204}},
            "prompt":{"code":"over_daily_limit","values":{"amount":{"currency":"USD","nanos":37500000}}}}})
}

#[test]
fn card_proof_says_when_all_english_matches() {
    let (folder, output) = prove("matches", &[card()], |_| {});
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{}: English matches\n", folder.join("0.json").display())
    );
}

#[test]
fn card_proof_shows_each_cards_first_difference_or_unreadable_member() {
    let mut different = card();
    different["prompt"] = json!("Go over the daily limit by $0.04?");
    let mut incomplete = card();
    incomplete["words"]
        .as_object_mut()
        .unwrap()
        .remove("prompt");
    let (folder, output) = prove("different", &[different, incomplete], |_| {});
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "{}: prompt differs at character 32\n  Filed: \"Go over the daily limit by $0.04?\"\n  Words: \"Go over the daily limit by $0.0375?\"\n{}: prompt: a text has no words\n",
            folder.join("0.json").display(),
            folder.join("1.json").display()
        )
    );
}

#[test]
fn card_proof_does_not_accept_a_different_phrase_list() {
    let (_, output) = prove("wrong-list", &[card()], |list| {
        list["phrases"].as_array_mut().unwrap().pop();
    });
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("the built words do not have this phrase list for example")
    );
}

fn notice() -> Value {
    json!({"title": "Version 1,204", "body": "Go over the daily limit by $0.0375?",
        "words": {"title": {"code": "version", "values": {"number": 1204}},
            "body": {"code": "over_daily_limit", "values": {"amount": {"currency": "USD", "nanos": 37500000}}}}})
}

#[test]
fn notice_proof_takes_rows_alerts_and_bare_notices() {
    let mut old = notice();
    old.as_object_mut().unwrap().remove("words");
    let (file, output) = prove_notices(
        "notices-match",
        &json!([{"case": "a-row", "row": notice()}, {"case": "an-alert", "plaintext": notice()}, notice(), {"case": "old", "row": old}]),
    );
    let file = file.display();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "{file}: a-row: English matches\n{file}: an-alert: English matches\n{file}: notice 3: English matches\n{file}: old: it has no words, so it stays as it came\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn notice_proof_shows_every_difference_and_what_cannot_be_read() {
    let mut different = notice();
    different["title"] = json!("Version 1204");
    different["body"] = json!("Go over the daily limit by $0.04?");
    let mut unknown = notice();
    unknown["words"]["title"]["code"] = json!("from_next_year");
    let (file, output) = prove_notices(
        "notices-different",
        &json!([{"case": "both", "row": different}, {"case": "unknown", "row": unknown}]),
    );
    let file = file.display();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "{file}: both: title differs at character 10\n  Filed: \"Version 1204\"\n  Words: \"Version 1,204\"\n{file}: both: body differs at character 32\n  Filed: \"Go over the daily limit by $0.04?\"\n  Words: \"Go over the daily limit by $0.0375?\"\n{file}: unknown: title: there is no such phrase\n"
        )
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn notice_proof_without_a_notice_to_compare_says_so() {
    let mut old = notice();
    old.as_object_mut().unwrap().remove("words");
    for (case, notices) in [
        ("notices-old", json!([old])),
        ("notices-none", json!([])),
        ("notices-no-list", notice()),
    ] {
        let (_, output) = prove_notices(case, &notices);
        assert_eq!(output.status.code(), Some(2), "{case}");
    }
}
