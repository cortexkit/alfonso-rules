//! Recorded Browser and Computer Use permission rows, including scopes made up of several sentences.

use card_words::{Reader, Where, explain_row, read_row};
use sentences::{EnglishZone, Language};
use serde_json::Value;

const OWNER: &str = "cerebellum";
const ROWS: &str = include_str!("../fixtures/browser-permission-rows-v1/rows.json");

#[test]
fn the_browser_permission_rows_match_their_filed_english_and_read_whole() {
    let list: Value = serde_json::from_str(ROWS).unwrap();
    let rows = list["grants"].as_array().unwrap();
    assert_eq!(rows.len(), 30);
    let paused = rows
        .iter()
        .filter(|row| row["problem"]["reason"] == "catching_up");
    assert_eq!(paused.clone().count(), 3);
    for row in paused {
        assert_eq!(
            row["problem"]["text"],
            "This permission is on hold while this computer checks for changes."
        );
    }

    let reader = |language| Reader {
        language,
        names: &(),
    };
    for row in rows {
        let id = row["id"].as_str().unwrap();
        let proof = explain_row(row, OWNER, &Where::Here, &reader(Language::English))
            .unwrap_or_else(|why| panic!("{id}: {why}"));
        assert_eq!(
            proof.first_difference(EnglishZone::without_clock()),
            None,
            "{id}"
        );
        assert_eq!(
            proof.problem().is_some(),
            row.get("problem").is_some(),
            "{id}"
        );

        for language in Language::ALL {
            let words = read_row(row, OWNER, &Where::Here, &reader(language));
            if language == Language::English {
                assert!(words.is_none(), "{id}: English shows the filed row");
            } else {
                let words = words.unwrap_or_else(|| panic!("{id}: missing {language:?} words"));
                assert_eq!(words.language, language, "{id}");
                assert!(words.subject().is_some() && words.scope().is_some(), "{id}");
                assert_eq!(words.problem().is_some(), proof.problem().is_some(), "{id}");
            }
        }
    }
}
