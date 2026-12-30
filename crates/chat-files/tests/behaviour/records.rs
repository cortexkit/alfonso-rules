//! Upload records written by the app before the rules moved here.

use chat_files::{Action, Event, Kept, OwnerId, PhotosSay, Record};
use chat_outbox::{ComputerId, FilesSay};
use serde_json::json;

use crate::support::*;

const HALF_SENT: &[u8] = include_bytes!("../../fixtures/android-records/half-sent.record");
const FINISHED: &[u8] = include_bytes!("../../fixtures/android-records/finished.record");
const QUESTION_PHOTO: &[u8] =
    include_bytes!("../../fixtures/android-records/question-photo.record");

fn restored(owner: &str, size: u64, bytes: &[u8]) -> App {
    let mut app = App::at_studio();
    app.lines.push(Kept {
        owner: OwnerId::new(owner),
        file: photo("f1", size),
        record: Some(Record::new(bytes.to_vec())),
    });
    app.starts_again();
    app
}

#[test]
fn a_half_sent_android_upload_resumes_under_its_old_id() {
    let mut app = restored("m1", 256 * KIB, HALF_SENT);
    let status = called(&app.brings("m1", to_mila()));
    assert_eq!(status.operation, "upload.status");
    assert_eq!(status.params, r#"{"upload_id":"up1"}"#);

    let piece = called(&app.answers(&status, json!({"committed": 128 * KIB})));
    assert_eq!(piece.operation, "upload.chunk");
    assert_eq!(piece.params, r#"{"upload_id":"up1","offset":131072}"#);
    let piece = piece.piece.expect("the second piece");
    assert_eq!((piece.offset, piece.length), (128 * KIB, 128 * KIB));
}

#[test]
fn a_finished_android_upload_is_ready_without_another_call() {
    let mut app = restored("m1", 7, FINISHED);
    assert_eq!(
        said(&app.brings("m1", to_mila())),
        FilesSay::Ready(vec![attachment(&photo("f1", 7), "up1")])
    );
}

#[test]
fn an_android_question_photo_keeps_its_attachment_id() {
    let mut app = restored("q1", 1, QUESTION_PHOTO);
    let owner = OwnerId::new("q1");
    let computer = ComputerId::new("studio");
    app.does(Event::CarriesPhotos {
        computer: computer.clone(),
        max_bytes: Some(1024 * KIB),
    });
    let actions = app.does(Event::BringPhotos {
        owner: owner.clone(),
        computer: computer.clone(),
        photos: vec![photo("f1", 1).id],
    });
    let status = called(&actions);
    assert_eq!(status.operation, "attachment.status");
    assert_eq!(status.params, r#"{"attachment_id":"at1"}"#);

    assert_eq!(
        app.answers(&status, json!({"state": "committed"})),
        [Action::PhotosSay {
            owner,
            computer,
            says: PhotosSay::There(vec!["at1".to_owned()]),
        }]
    );
}

#[test]
fn new_upload_records_have_the_same_bytes_as_android_records() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 256 * KIB));
    app.takes(&first);
    assert_eq!(app.record("f1").unwrap().bytes(), HALF_SENT);

    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    let finish = called(&app.takes(&piece));
    app.answers(&finish, json!({"attachment_id": "up1"}));
    assert_eq!(app.record("f1").unwrap().bytes(), FINISHED);

    let mut app = App::at_studio();
    let computer = ComputerId::new("studio");
    app.does(Event::CarriesPhotos {
        computer: computer.clone(),
        max_bytes: Some(1024 * KIB),
    });
    let file = photo("f1", 1);
    app.has("q1", vec![file.clone()]);
    let begin = called(&app.does(Event::BringPhotos {
        owner: OwnerId::new("q1"),
        computer,
        photos: vec![file.id],
    }));
    let piece = called(&app.answers(
        &begin,
        json!({"attachment_id": "at1", "chunk_bytes": 128 * KIB, "max_bytes": 20 * 1024 * KIB}),
    ));
    let commit = called(&app.answers(&piece, json!({"landed_offset": 0, "landed_count": 1})));
    app.answers(
        &commit,
        json!({"committed": true, "size": 1, "sha256": file.sha256}),
    );
    assert_eq!(app.record("f1").unwrap().bytes(), QUESTION_PHOTO);
}
