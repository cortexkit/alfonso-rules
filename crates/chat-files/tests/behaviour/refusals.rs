//! What each refusal of an operation leads to: all that were recorded, and those that no sample shows.

use std::collections::BTreeSet;
use std::path::Path;

use chat_files::Call;
use chat_outbox::{Address, FileTrouble, FilesSay, NotRun, Outcome, Wanted};
use serde_json::{Value, json};

use crate::support::*;

/// What happens after a refusal.
#[derive(Clone, Debug, PartialEq)]
enum Then {
    /// It begins anew at once.
    Anew,
    /// It goes on with a piece from here.
    From(u64),
    /// The same is asked again after five seconds.
    Later,
    Stops(FileTrouble),
    /// The owner hears it as it was said.
    Hears,
}

use Then::{Anew, From, Hears, Later, Stops};

/// A file of 20 bytes, in the state in which this operation is asked.
fn before(operation: &str) -> (App, Call) {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 20)]);
    let begin = called(&app.brings("m1", to_mila()));
    if operation == "upload.begin" {
        return (app, begin);
    }
    let piece = called(&app.answers(&begin, begun("up1")));
    match operation {
        "upload.chunk" => return (app, piece),
        "upload.status" => {
            app.loses(&piece);
            let status = called(&app.waits(5 * SECOND));
            return (app, status);
        }
        _ => {}
    }
    let finish = called(&app.takes(&piece));
    if operation == "upload.finish" {
        return (app, finish);
    }
    assert_eq!(operation, "upload.place");
    app.answers(&finish, json!({ "attachment_id": "up1" }));
    let into_project = Wanted {
        into_project: true,
        ..to_mila()
    };
    let place = called(&app.brings("m1", into_project));
    (app, place)
}

fn then(operation: &str, outcome: Outcome) -> Then {
    let (mut app, call) = before(operation);
    assert_eq!(call.operation, operation);
    let mut actions = app.ends(&call, outcome.clone());
    // What becomes of the old upload is another matter.
    actions.retain(|action| {
        !matches!(action, chat_files::Action::Call(call) if call.operation == "upload.abort")
    });
    if actions.is_empty() {
        let again = called(&app.waits(5 * SECOND));
        assert_eq!(again.operation, operation);
        return Later;
    }
    if let [chat_files::Action::Call(call)] = &actions[..] {
        return match &call.piece {
            Some(piece) => From(piece.offset),
            None if call.operation == "upload.begin" => Anew,
            None => panic!("{}", call.operation),
        };
    }
    match said(&actions) {
        FilesSay::Stopped { why, code } => {
            let Outcome::Refused { code: said, .. } = &outcome else {
                panic!("{outcome:?}");
            };
            assert_eq!(code.as_ref(), Some(said));
            Stops(why)
        }
        FilesSay::Refused {
            operation: its,
            outcome: heard,
        } => {
            assert_eq!((its, heard), (operation, outcome));
            Hears
        }
        FilesSay::Ready(parts) => panic!("{parts:?}"),
    }
}

/// The recorded refusals of the operations, by their files.
fn recorded() -> Vec<(&'static str, Then)> {
    vec![
        ("phone-upload-v2/refusal-checksum_mismatch.json", Anew),
        ("phone-upload-v2/refusal-chunk_mismatch.json", Anew),
        (
            "phone-upload-v2/refusal-destination_unsafe.json",
            Stops(FileTrouble::FolderUnsafe),
        ),
        (
            "phone-upload-v2/refusal-disk_floor.json",
            Stops(FileTrouble::NoSpace),
        ),
        ("phone-upload-v2/refusal-offset_gap.json", From(0)),
        (
            "phone-upload-v2/refusal-session_on_other_machine.json",
            Hears,
        ),
        ("phone-upload-v2/refusal-upload_expired.json", Anew),
        ("phone-upload-v2/refusal-upload_not_yours.json", Anew),
        (
            "phone-upload-v2/refusal-upload_too_large.json",
            Stops(FileTrouble::TooLarge {
                limit: Some(2_147_483_648),
            }),
        ),
        ("phone-upload-v2/refusal-upload_unknown.json", Anew),
        (
            "phone-uploads-folder-check-v1/02-finish-folder-unknown.json",
            Later,
        ),
        (
            "phone-uploads-folder-check-v1/03-finish-folder-changed.json",
            Stops(FileTrouble::FolderChanged),
        ),
        (
            "phone-uploads-folder-check-v1/06-place-folder-changed.json",
            Stops(FileTrouble::FolderChanged),
        ),
        ("phone-uploads-folder-gone-v1/02-for-the-folder.json", Hears),
        (
            "phone-uploads-not-permitted-v2/02-finish-not-permitted.json",
            Stops(FileTrouble::NotPermitted),
        ),
        ("phone-uploads-prompt-v4/refusal-upload_sent.json", Anew),
    ]
}

/// The samples lie beside the crate that reads them.
fn samples() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../upload-pieces/fixtures")
}

fn read(name: &str) -> Option<Value> {
    let text = std::fs::read_to_string(samples().join(name)).ok()?;
    serde_json::from_str(&text).ok()
}

/// The operation and the answer in a file.
fn sample(name: &str) -> (String, Value) {
    let file = read(name).expect("the sample");
    let request = read(&name.replace(".json", ".request.json"));
    let request = request.as_ref().unwrap_or(&file);
    let operation = request.get("method").or(request.get("op"));
    let operation = operation.and_then(Value::as_str).expect("an operation");
    let answer = file.get("refusal").unwrap_or(&file).clone();
    (operation.to_owned(), answer)
}

#[test]
fn each_recorded_refusal_has_its_meaning() {
    for (name, expected) in recorded() {
        let (operation, answer) = sample(name);
        let code = answer["code"].as_str().expect("a refusal");
        let outcome = refused(code, &answer["detail"]);
        assert_eq!(then(&operation, outcome), expected, "{name}");
    }
}

/// A new sample without a line, and a line without its sample.
#[test]
fn the_table_has_a_line_for_each_recorded_refusal() {
    let mut found = BTreeSet::new();
    for folder in std::fs::read_dir(samples()).expect("the samples") {
        let folder = folder.expect("the samples").path();
        let folder_name = folder
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if !folder_name.starts_with("phone-upload") {
            continue;
        }
        for file in std::fs::read_dir(folder).expect("the samples") {
            let file = file.expect("the samples").file_name();
            let name = format!("{folder_name}/{}", file.to_string_lossy());
            if !name.ends_with(".json") || name.ends_with(".request.json") {
                continue;
            }
            let (operation, answer) = sample(&name);
            if operation.starts_with("upload.") && answer.get("code").is_some() {
                found.insert(name);
            }
        }
    }
    let lines: BTreeSet<_> = recorded()
        .into_iter()
        .map(|(name, _)| name.to_owned())
        .collect();
    assert_eq!(lines, found);
}

#[rustfmt::skip]
#[test]
fn refusals_without_a_sample() {
    for (operation, code, detail, expected) in [
        ("upload.chunk", "upload_unknown", json!(null), Anew),
        ("upload.chunk", "upload_gone", json!(null), Anew),
        ("upload.chunk", "chunk_mismatch", json!({"committed": 5}), Anew),
        ("upload.place", "upload_expired", json!(null), Anew),
        ("upload.place", "destination_unsafe", json!({"cause": "not_permitted"}), Stops(FileTrouble::NotPermitted)),
        ("upload.finish", "destination_unsafe", json!({"cause": "a_later_one"}), Stops(FileTrouble::FolderUnsafe)),
        ("upload.finish", "disk_floor", json!(null), Stops(FileTrouble::NoSpace)),
        ("upload.begin", "upload_too_large", json!(null), Stops(FileTrouble::TooLarge { limit: None })),
        ("upload.begin", "media_unsupported", json!(null), Stops(FileTrouble::NotTaken)),
        ("upload.begin", "provider_unavailable", json!(null), Later),
        ("upload.chunk", "provider_unavailable", json!(null), Later),
        ("upload.place", "provider_unavailable", json!(null), Later),
        ("upload.begin", "session_moving", json!(null), Hears),
        ("upload.chunk", "session_released", json!({"deleteAfterMs": 7}), Hears),
        ("upload.finish", "a_later_code", json!(null), Hears),
    ] {
        let outcome = refused(code, &detail);
        assert_eq!(then(operation, outcome), expected, "{operation}: {code}");
    }
    for operation in ["upload.begin", "upload.finish", "upload.place"] {
        for why in [NotRun::NoConnection, NotRun::NotReady] {
            assert_eq!(then(operation, Outcome::DidNotRun(why)), Later);
        }
        for why in [NotRun::NotOffered, NotRun::TooLarge] {
            assert_eq!(then(operation, Outcome::DidNotRun(why)), Hears);
        }
        for answer in ["", "nonsense", "{}", r#"{"result":null}"#] {
            assert_eq!(then(operation, Outcome::Answered(answer.to_owned())), Later, "{answer}");
        }
    }
}

#[test]
fn the_recorded_prompt_upload_does_not_need_the_missing_folder() {
    let (operation, answer) = sample("phone-uploads-folder-gone-v1/01-for-the-prompt.json");
    let (mut app, call) = before(&operation);
    let chunk = called(&app.answers(&call, answer));
    assert_eq!(chunk.operation, "upload.chunk");
    assert_eq!(chunk.piece.unwrap().offset, 0);
}

#[test]
fn a_gap_without_a_number_is_asked_for() {
    let (mut app, piece) = before("upload.chunk");
    let status = app.refuses(&piece, "offset_gap", Value::Null);
    assert_eq!(step(&status).0, "upload.status");
}

#[test]
fn a_file_that_always_arrives_damaged_stops_after_two_more_tries() {
    let (mut app, mut finish) = before("upload.finish");
    for round in 2..=3 {
        let begin = called(&app.refuses(&finish, "checksum_mismatch", Value::Null));
        // It's counted over an end of the app, too.
        app.did_not_run(&begin, NotRun::NoConnection);
        app.starts_again();
        let begin = called(&app.brings("m1", to_mila()));
        assert_eq!(begin.operation, "upload.begin");
        let piece = called(&app.answers(&begin, begun(&format!("up{round}"))));
        finish = called(&app.takes(&piece));
    }
    let actions = app.refuses(&finish, "checksum_mismatch", Value::Null);
    let says = said(&actions[..1]);
    let expected = FilesSay::Stopped {
        why: FileTrouble::Damaged,
        code: Some("checksum_mismatch".to_owned()),
    };
    assert_eq!(says, expected);
    // The person sends it again, and it has all its tries once more.
    app.starts_again();
    let begin = called(&app.brings("m1", to_mila()));
    let piece = called(&app.answers(&begin, begun("up9")));
    let finish = called(&app.takes(&piece));
    let begin = called(&app.refuses(&finish, "checksum_mismatch", Value::Null)[..1]);
    assert_eq!(begin.operation, "upload.begin");
}

#[test]
fn a_computer_that_loses_every_upload_gets_them_with_pauses() {
    let (mut app, mut piece) = before("upload.chunk");
    let begin = called(&app.refuses(&piece, "upload_unknown", Value::Null));
    piece = called(&app.answers(&begin, begun("up2")));
    assert_eq!(app.refuses(&piece, "upload_unknown", Value::Null), []);
    assert_eq!(app.waits(5 * SECOND - 1), []);
    assert_eq!(step(&app.waits(1)).0, "upload.begin");
}

#[test]
fn a_folder_that_is_allowed_now_gets_the_same_upload() {
    for (operation, answer) in [
        ("upload.finish", json!({ "path": "/project/a.jpg" })),
        ("upload.place", json!({ "path": "/project/a.jpg" })),
    ] {
        let (mut app, call) = before(operation);
        app.refuses(
            &call,
            "destination_unsafe",
            json!({ "cause": "not_permitted" }),
        );
        // The person has allowed it, perhaps hours later, and presses "Send again".
        app.starts_again();
        let wanted = Wanted {
            into_project: operation == "upload.place",
            ..to_mila()
        };
        let mut again = called(&app.brings("m1", wanted));
        if again.operation == "upload.status" {
            again = called(&app.answers(&again, json!({ "committed": 20 })));
        }
        assert_eq!((again.operation, &again.params), (operation, &call.params));
        assert!(matches!(
            said(&app.answers(&again, answer)),
            FilesSay::Ready(_)
        ));
    }
}

/// Such a computer would put it into the folder that the project had when the upload began.
#[test]
fn an_upload_of_a_computer_that_does_not_look_again_is_not_used_again() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 20)]);
    let begin = called(&app.brings("m1", to_mila()));
    let answer = json!({ "upload_id": "up1", "destination": "folder" });
    let piece = called(&app.answers(&begin, answer));
    let finish = called(&app.takes(&piece));
    app.refuses(
        &finish,
        "destination_unsafe",
        json!({ "cause": "not_permitted" }),
    );
    app.starts_again();
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(begin.operation, "upload.begin");
}

/// The Fonso has moved while the first call was out. What the old chat says must not count for the new one, or the message
/// would be held back from a chat that has never been asked.
#[test]
fn what_the_last_chat_refuses_is_no_answer_of_the_next_one() {
    for refusal in [
        refused("session_on_other_machine", &json!(null)),
        refused("media_unsupported", &json!(null)),
        Outcome::DidNotRun(NotRun::NotOffered),
    ] {
        let mut app = App::at_studio();
        app.has("m1", vec![photo("f1", 1_000)]);
        let first = called(&app.brings("m1", to_mila()));
        let moved = Address {
            harness: "claude".to_owned(),
            ..studio()
        };
        let wanted = Wanted {
            to: moved,
            ..to_mila()
        };
        assert_eq!(app.brings("m1", wanted), []);
        let next = called(&app.ends(&first, refusal));
        assert_eq!(next.operation, "upload.begin");
        assert!(next.params.contains("claude"), "{}", next.params);
    }
}
