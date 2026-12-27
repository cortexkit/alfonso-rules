//! The list of Agent Coordination comes in four files, and here it's one. Its phrases for the rows of the permissions have joined it later.
//!
//! The rule: the causes stay as they came, and behind them stand the phrases of the others, sorted by their codes. Taken apart again,
//! each of the four files has to be the owner's, byte for byte.

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const LIST: &str = include_str!("../../words/prefrontal/causes.json");

#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// Shared rooms.
    Rooms,
    /// The texts of cards.
    Cards,
    /// Fonsos, imports and limits.
    Notices,
    /// The rows of the permissions.
    Rows,
}

fn part(code: &str) -> Part {
    let rows = [
        "hook_removed_",
        "module_answer_faulty",
        "module_chats_",
        "module_denied",
        "module_needs_newer",
        "module_not_",
        "module_program_too_old",
        "module_refused_to_say",
        "your_chats",
    ];
    if rows.iter().any(|start| code.starts_with(start)) {
        return Part::Rows;
    }
    let cards = [
        "allow",
        "do_not_allow",
        "hire_",
        "hook_",
        "install_",
        "module",
        "retire_",
        "runs_scripts",
    ];
    if code.starts_with("room") {
        Part::Rooms
    } else if code == "program" || cards.iter().any(|start| code.starts_with(start)) {
        Part::Cards
    } else {
        Part::Notices
    }
}

fn hash(list: &Value) -> String {
    let text = serde_json::to_string_pretty(list).unwrap();
    let digest = Sha256::digest(text);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn the_list_is_the_owner_s_files_put_together() {
    let mut list: Value = serde_json::from_str(LIST).unwrap();
    assert_eq!(serde_json::to_string_pretty(&list).unwrap(), LIST);
    let phrases = list
        .as_object_mut()
        .unwrap()
        .shift_remove("phrases")
        .unwrap();
    let phrases = phrases.as_array().unwrap();
    assert!(phrases.is_sorted_by_key(|one| one["code"].as_str().unwrap()));
    assert_eq!(
        hash(&list),
        "3fc452b2fabdbe1a0b578b0bdb91e63684c76093653bfe4c3faf96e050e52e83"
    );
    for (which, count, theirs) in [
        (
            Part::Notices,
            78,
            "76bae740d7bd779209fda0884e67e1163df64d64c72992edbfb124ee915a07c4",
        ),
        (
            Part::Cards,
            45,
            "4afbd36b52ead49008f79a796ab86189e2f2a2f8266443d05c56f22bb420685a",
        ),
        (
            Part::Rooms,
            23,
            "dc4df6a0c4e84344efeed2faadf59edfb80073c49cc7f9506d2ddacabfcc6267",
        ),
    ] {
        let phrases: Vec<_> = phrases
            .iter()
            .filter(|one| part(one["code"].as_str().unwrap()) == which)
            .collect();
        assert_eq!(phrases.len(), count);
        let file = json!({"schema": list["schema"], "owner": list["owner"], "phrases": phrases});
        assert_eq!(hash(&file), theirs);
    }
    let rows = |one: &&Value| part(one["code"].as_str().unwrap()) == Part::Rows;
    assert_eq!(phrases.iter().filter(rows).count(), 14);
}
