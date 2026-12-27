use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

use serde_json::{Value, json};

fn prove(case: &str, cards: &[Value], edit_list: impl FnOnce(&mut Value)) -> (PathBuf, Output) {
    let folder = std::env::temp_dir().join(format!("cause-check-{}-{case}", std::process::id()));
    let list_path = folder.join("causes.json");
    let card_folder = folder.join("cards");
    fs::create_dir_all(&card_folder).unwrap();
    let mut list: Value = serde_json::from_str(include_str!(
        "../../../cause-words/words/example/causes.json"
    ))
    .unwrap();
    edit_list(&mut list);
    fs::write(&list_path, list.to_string()).unwrap();
    for (number, card) in cards.iter().enumerate() {
        fs::write(card_folder.join(format!("{number}.json")), card.to_string()).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_cause-check"))
        .arg("--cards")
        .arg(&card_folder)
        .arg(list_path)
        .args(["--now-ms", "1798412400000", "--offset-minutes", "60"])
        .output()
        .unwrap();
    fs::remove_dir_all(&folder).unwrap();
    (card_folder, output)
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
            "{}: prompt differs at character 32\n  Filed: \"Go over the daily limit by $0.04?\"\n  Words: \"Go over the daily limit by $0.0375?\"\n{}: prompt: a card text has no words\n",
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
