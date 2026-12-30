use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json as value};
use upload_pieces::{
    AttachmentLimits, BegunUpload, FinishedUpload, FolderRefusal, NewUpload, UploadDestination,
    UploadRefusal, named_upload, read_aborted_upload, read_attachment_limits, read_begun_upload,
    read_committed, read_finished_upload, read_placed_upload, read_refused_upload, upload_piece,
};

use super::{bytes, json, sample};

/// An operation as it was recorded: its name, its parameters and its answer.
struct Recorded {
    file: String,
    operation: String,
    params: Value,
    answer: Value,
}

/// Every operation in the folders about uploads, whatever it is.
fn all() -> Vec<Recorded> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let read = |path: &Path| json(&std::fs::read_to_string(path).unwrap());
    let mut all = Vec::new();
    for folder in std::fs::read_dir(fixtures).unwrap() {
        let folder = folder.unwrap().path();
        let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
        if !name.starts_with("phone-upload") {
            continue;
        }
        for file in std::fs::read_dir(&folder).unwrap() {
            let path = file.unwrap().path();
            let file = path.file_name().unwrap().to_str().unwrap().to_owned();
            let Some(stem) = file.strip_suffix(".json") else {
                continue;
            };
            if stem.ends_with(".request") {
                continue;
            }
            let answer = read(&path);
            let is_in_one = answer.get("op").is_some();
            let (operation, params, answer) = if is_in_one {
                let said = answer.get("reply").or(answer.get("refusal")).unwrap();
                (
                    answer["op"].clone(),
                    answer["request"].clone(),
                    said.clone(),
                )
            } else {
                let request = read(&folder.join(format!("{stem}.request.json")));
                (request["method"].clone(), request["params"].clone(), answer)
            };
            all.push(Recorded {
                file: format!("{name}/{file}"),
                operation: operation.as_str().unwrap().to_owned(),
                params,
                answer,
            });
        }
    }
    all
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value[name].as_str().unwrap()
}

/// What the other apps have asked when the samples were recorded, asked by this crate.
fn asked(operation: &str, recorded: &Value) -> Value {
    let params = match operation {
        "upload.begin" => NewUpload {
            session: text(recorded, "session"),
            harness: "opencode2",
            name: text(recorded, "name"),
            mime: text(recorded, "mime"),
            size: recorded["size"].as_u64().unwrap(),
            sha256: text(recorded, "sha256"),
            is_for_the_model: recorded.get("prompt").is_some(),
        }
        .params(),
        "upload.chunk" => upload_piece(
            text(recorded, "upload_id"),
            recorded["offset"].as_u64().unwrap(),
        ),
        _ => named_upload(text(recorded, "upload_id")),
    };
    json(&params)
}

#[test]
fn every_recorded_operation_is_asked_and_read() {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for Recorded {
        file,
        operation,
        mut params,
        answer,
    } in all()
    {
        if !operation.starts_with("upload.") {
            // A message, or the page that lists it.
            continue;
        }
        *counts.entry(operation.clone()).or_default() += 1;
        let fields = params.as_object_mut().unwrap();
        // How the recorder has written the bytes of a piece down.
        fields.retain(|name, _| name != "payload_hex" && name != "framed_request");
        if operation == "upload.begin" {
            // Without one, the computer finds the harness itself. The app always knows it.
            fields.insert("harness".to_owned(), "opencode2".into());
        }
        assert_eq!(asked(&operation, &params), params, "{file}");

        if let Some(code) = answer.get("code") {
            let detail = answer.get("detail").map(Value::to_string);
            let refused = read_refused_upload(code.as_str().unwrap(), detail.as_deref());
            assert_eq!(refused.code.as_str(), code, "{file}");
            let is_about_the_chat = code == "session_on_other_machine";
            assert_eq!(
                matches!(refused.code, UploadRefusal::Other(_)),
                is_about_the_chat,
                "{file}"
            );
            let detail = answer.get("detail").cloned().unwrap_or_default();
            assert_eq!(value!(refused.committed), detail["committed"], "{file}");
            assert_eq!(value!(refused.max_bytes), detail["max_bytes"], "{file}");
            let cause = refused.cause.as_ref().map(FolderRefusal::as_str);
            assert_eq!(value!(cause), detail["cause"], "{file}");
            continue;
        }
        let body = bytes(&answer);
        let answer = answer.get("result").unwrap_or(&answer);
        match operation.as_str() {
            "upload.begin" => {
                let begun = read_begun_upload(&body).unwrap();
                let destination = begun.destination.as_ref();
                let again = [
                    ("upload_id", value!(begun.id)),
                    ("chunk_bytes", value!(begun.chunk_bytes)),
                    ("expires_at", value!(begun.expires_at)),
                    (
                        "destination",
                        value!(destination.map(UploadDestination::as_str)),
                    ),
                    ("media_only", value!(begun.media_only)),
                    ("max_image_bytes", value!(begun.max_image_bytes)),
                    ("max_image_dimension", value!(begun.max_image_dimension)),
                    (
                        "placement_checks_folder",
                        value!(begun.placement_checks_folder),
                    ),
                ];
                for (name, read) in &again {
                    assert_eq!(answer[*name], *read, "{file}: {name}");
                }
                // Nothing in the answer is left unread.
                for name in answer.as_object().unwrap().keys() {
                    assert!(again.iter().any(|(read, _)| read == name), "{file}: {name}");
                }
            }
            "upload.chunk" | "upload.status" => {
                assert_eq!(value!(read_committed(&body).unwrap()), answer["committed"]);
            }
            "upload.finish" => match read_finished_upload(&body).unwrap() {
                FinishedUpload::Attachment { id, expires_at } => {
                    assert_eq!(value!(id), answer["attachment_id"], "{file}");
                    assert_eq!(value!(expires_at), answer["expires_at"], "{file}");
                }
                FinishedUpload::Placed { path } => assert_eq!(value!(path), answer["path"]),
            },
            "upload.place" => {
                assert_eq!(value!(read_placed_upload(&body).unwrap()), answer["path"]);
            }
            "upload.abort" => {
                assert_eq!(
                    value!(read_aborted_upload(&body).unwrap()),
                    answer["aborted"]
                );
            }
            other => panic!("{file}: {other}"),
        }
    }
    let expected = [
        ("upload.abort", 1),
        ("upload.begin", 16),
        ("upload.chunk", 3),
        ("upload.finish", 11),
        ("upload.place", 6),
        ("upload.status", 3),
    ];
    assert_eq!(
        counts,
        expected
            .map(|(name, count)| (name.to_owned(), count))
            .into()
    );
}

/// The head of a piece is the call as the client library writes it, and behind it are the bytes as they are.
#[test]
fn a_piece_has_the_recorded_head() {
    let framed = include_bytes!("../../fixtures/phone-upload-v2/02-chunk.request.bin");
    let (length, rest) = framed.split_first_chunk::<4>().unwrap();
    let (head, piece) = rest.split_at(u32::from_be_bytes(*length) as usize);
    let head = json(std::str::from_utf8(head).unwrap());
    let recorded = json(sample!("phone-upload-v2/02-chunk.json"));
    let upload = text(&recorded["request"], "upload_id");
    assert_eq!(head["params"], json(&upload_piece(upload, 0)));
    assert_eq!(piece, b"phone upload sample\n");
}

#[test]
fn an_upload_counts_as_begun_as_soon_as_its_id_can_be_read() {
    let only_the_id = |id: &str| BegunUpload {
        id: id.to_owned(),
        chunk_bytes: None,
        expires_at: None,
        destination: None,
        media_only: None,
        max_image_bytes: None,
        max_image_dimension: None,
        placement_checks_folder: false,
    };
    for answer in [
        value!({"upload_id": "up"}),
        value!({"upload_id": "up", "chunk_bytes": "many", "media_only": 7, "max_image_bytes": -1}),
        value!({"result": {"upload_id": "up", "destination": null, "expires_at": []}}),
    ] {
        assert_eq!(read_begun_upload(&bytes(&answer)), Ok(only_the_id("up")));
    }
    for answer in [
        value!({}),
        value!({"upload_id": ""}),
        value!({"upload_id": 7}),
        value!(["up"]),
        value!(null),
    ] {
        assert!(read_begun_upload(&bytes(&answer)).is_err(), "{answer}");
    }
}

#[test]
fn an_answer_that_says_nothing_is_none() {
    for answer in [
        value!({}),
        value!({"committed": -1}),
        value!({"committed": "7"}),
        value!({"attachment_id": ""}),
        value!({"path": null, "attachment_id": "up"}),
        value!({"aborted": 1}),
    ] {
        let answer = bytes(&answer);
        assert!(read_committed(&answer).is_err());
        assert!(read_finished_upload(&answer).is_err());
        assert!(read_placed_upload(&answer).is_err());
        assert!(read_aborted_upload(&answer).is_err());
    }
}

#[test]
fn the_recorded_limits_are_read() {
    let read = |sample: &str| read_attachment_limits(sample.as_bytes()).unwrap();
    let with_a_budget = AttachmentLimits {
        max_images: Some(4),
        max_files: Some(4),
        files_bytes: Some(50_000_000),
        ..AttachmentLimits::default()
    };
    let sample = sample!("phone-attachments-v3/01-details-with-budget.json");
    assert_eq!(read(sample), Some(with_a_budget));
    let without = AttachmentLimits {
        max_images: Some(600),
        max_files: Some(4),
        image_bytes: Some(7_500_000),
        image_long_edge: Some(3000),
        files_bytes: None,
    };
    let sample = sample!("phone-attachments-v3/03-details-without-budget.json");
    assert_eq!(read(sample), Some(without));
    assert_eq!(read(r#"{"result":{"incarnation":"inc-a"}}"#), None);
    let nothing = AttachmentLimits::default();
    assert_eq!(read(r#"{"attachments":{"maxFiles":"4"}}"#), Some(nothing));
    assert!(read_attachment_limits(b"[]").is_err());
}

#[test]
fn a_refusal_is_known_by_its_code_alone() {
    for detail in [
        None,
        Some("nonsense"),
        Some("[]"),
        Some(r#"{"committed":-1,"cause":7}"#),
    ] {
        let refused = read_refused_upload("offset_gap", detail);
        assert_eq!(refused.code, UploadRefusal::OffsetGap);
        assert_eq!((refused.committed, refused.cause), (None, None));
    }
    let refused = read_refused_upload("destination_unsafe", Some(r#"{"cause":"a_new_one"}"#));
    let expected = FolderRefusal::Other("a_new_one".to_owned());
    assert_eq!(refused.cause, Some(expected));
}
