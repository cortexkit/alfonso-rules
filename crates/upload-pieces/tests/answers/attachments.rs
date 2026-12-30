//! The recorded uploads of photos for an answer, every file of them.

use std::path::Path;

use serde_json::{Value, json as value};
use upload_pieces::{
    ATTACHMENT_BYTES, AttachmentRefusal, AttachmentState, CommittedAttachment,
    LEAST_ATTACHMENT_PIECE, NewAttachment, attachment_piece, named_attachment,
    read_attachment_status, read_begun_attachment, read_committed_attachment, read_landed_piece,
};

use super::{bytes, json};

fn all() -> Vec<(String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/attachment-upload-v1");
    let mut all = Vec::new();
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|it| it == "json") {
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            all.push((name, json(&std::fs::read_to_string(&path).unwrap())));
        }
    }
    assert_eq!(all.len(), 26);
    all
}

fn recorded(name: &str) -> Value {
    let mut all = all().into_iter();
    all.find(|(file, _)| file == name).unwrap().1
}

fn reply(name: &str) -> Vec<u8> {
    bytes(&recorded(name)["reply"])
}

/// Two are left out: the computer was asked for pieces that are too small, and got the same bytes in two ways. This crate can't
/// write either of them.
#[test]
fn every_recorded_call_is_written_as_it_was() {
    let mut written = 0;
    for (file, sample) in all() {
        if matches!(
            &file[..],
            "refused-begin-small-chunk" | "refused-framed-append-both-forms"
        ) {
            continue;
        }
        let recorded = &sample["request"]["params"];
        let id = recorded["attachment_id"].as_str().unwrap_or_default();
        let ours = match sample["request"]["method"].as_str().unwrap() {
            "attachment.begin" => NewAttachment {
                mime: recorded["mime"].as_str().unwrap(),
                size: recorded["size"].as_u64().unwrap(),
                sha256: recorded["sha256"].as_str().unwrap(),
                largest_piece: recorded["max_chunk_bytes"].as_u64(),
            }
            .params(),
            "attachment.append" => attachment_piece(id, recorded["offset"].as_u64().unwrap()),
            "attachment.status" | "attachment.commit" => named_attachment(id),
            other => panic!("{other}"),
        };
        let mut ours = json(&ours);
        if let Some(bytes) = recorded.get(ATTACHMENT_BYTES) {
            ours[ATTACHMENT_BYTES] = bytes.clone();
        }
        assert_eq!(&ours, recorded, "{file}");
        written += 1;
    }
    assert_eq!(written, 24);
}

#[test]
fn every_recorded_answer_can_be_read() {
    for (file, sample) in all() {
        let reply = bytes(&sample["reply"]);
        if sample["outcome"] == "error" {
            let code = sample["reply"]["code"].as_str().unwrap().to_owned();
            let refusal = AttachmentRefusal::from(code);
            assert!(!matches!(refusal, AttachmentRefusal::Other(_)), "{file}");
            continue;
        }
        let is_read = match sample["request"]["method"].as_str().unwrap() {
            "attachment.begin" => read_begun_attachment(&reply).is_ok(),
            "attachment.append" => read_landed_piece(&reply).is_ok(),
            "attachment.status" => read_attachment_status(&reply).is_ok(),
            "attachment.commit" => read_committed_attachment(&reply).is_ok(),
            other => panic!("{other}"),
        };
        assert!(is_read, "{file}");
    }
}

#[test]
fn the_answers_say_what_was_recorded() {
    let first = read_begun_attachment(&reply("01-begin")).unwrap();
    assert_eq!(first.id, "att_0000000000000001");
    assert_eq!(first.piece_bytes, LEAST_ATTACHMENT_PIECE);
    assert_eq!(first.expires_at, Some(1_800_086_400_000));
    assert!(!first.goes_on);
    let large = read_begun_attachment(&reply("framed-begin")).unwrap();
    assert_eq!(large.piece_bytes, 1024 * 1024);
    let again = read_begun_attachment(&reply("digest-mismatch-begin-again")).unwrap();
    assert!(again.goes_on);

    let status = |name| {
        let status = read_attachment_status(&reply(name)).unwrap();
        (status.state, status.landed.into_iter().collect::<Vec<_>>())
    };
    let staging = AttachmentState::Staging;
    assert_eq!(status("02-status-before-append"), (staging.clone(), vec![]));
    assert_eq!(status("04-status-after-append"), (staging, vec![0]));
    assert_eq!(status("expired-status"), (AttachmentState::Expired, vec![]));

    let commit = |name| read_committed_attachment(&reply(name)).unwrap();
    assert_eq!(commit("05-commit"), CommittedAttachment::Whole);
    let missing = CommittedAttachment::Missing([0].into());
    assert_eq!(commit("refused-commit-gap"), missing);
}

#[test]
fn an_answer_that_says_nothing_is_none() {
    for answer in [
        value!({}),
        value!({"attachment_id": "", "chunk_bytes": 7}),
        value!({"attachment_id": "a"}),
        value!({"attachment_id": "a", "chunk_bytes": 0}),
        value!({"landed_offset": -1}),
        value!({"committed": false}),
        value!({"state": 7}),
        value!(null),
    ] {
        let answer = bytes(&answer);
        assert!(read_begun_attachment(&answer).is_err());
        assert!(read_landed_piece(&answer).is_err());
        assert!(read_attachment_status(&answer).is_err());
        assert!(read_committed_attachment(&answer).is_err());
    }
}

/// The computer refuses anything smaller.
#[test]
fn nobody_asks_for_pieces_that_are_too_small() {
    let begin = NewAttachment {
        mime: "image/png",
        size: 7,
        sha256: "c3",
        largest_piece: Some(16_384),
    };
    assert_eq!(
        json(&begin.params())["max_chunk_bytes"],
        LEAST_ATTACHMENT_PIECE
    );
}
