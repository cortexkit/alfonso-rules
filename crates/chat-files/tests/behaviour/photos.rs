//! The way of a photo for an answer to a question, step by step: pieces of one size, going on, the same photo for two answers,
//! and what a computer that is older takes.

use chat_files::{Action, Call, Event, File, OwnerId, PhotosSay, PieceForm};
use chat_files_fakes::Photos;
use chat_outbox::{ComputerId, FileId, FileTrouble, NotRun, Outcome, Standing};
use serde_json::{Value, json};

use crate::support::*;

const LEAST: u64 = 47_613;
const MIB: u64 = 1024 * KIB;

fn params(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("JSON")
}

fn carries(app: &mut App, computer: &str, max_bytes: Option<u64>) -> Vec<Action> {
    app.does(Event::CarriesPhotos {
        computer: ComputerId::new(computer),
        max_bytes,
    })
}

/// Studio is there and takes pieces as they are.
fn at_studio() -> App {
    let mut app = App::at_studio();
    assert_eq!(carries(&mut app, "studio", Some(MIB)), []);
    app
}

fn brings(app: &mut App, owner: &str, computer: &str) -> Vec<Action> {
    let owner = OwnerId::new(owner);
    let its = app.lines.iter().filter(|line| line.owner == owner);
    let photos = its.map(|line| line.file.id.clone()).collect();
    app.does(Event::BringPhotos {
        owner,
        computer: ComputerId::new(computer),
        photos,
    })
}

fn begun(id: &str, piece: u64) -> Value {
    json!({"attachment_id": id, "chunk_bytes": piece, "max_bytes": 20 * MIB})
}

fn landed(call: &Call) -> Value {
    let offset = call.piece.as_ref().expect("a piece").offset;
    json!({"landed_offset": offset, "landed_count": 1})
}

fn whole() -> Value {
    json!({"committed": true, "size": 1, "sha256": "c3"})
}

/// What the owner hears, and perhaps the call that comes after it.
fn says(actions: &[Action]) -> PhotosSay {
    let mut says = actions.iter().filter_map(|action| match action {
        Action::PhotosSay { says, .. } => Some(says.clone()),
        _ => None,
    });
    let first = says.next().expect("an answer");
    assert_eq!(says.next(), None);
    first
}

fn there(ids: &[&str]) -> PhotosSay {
    PhotosSay::There(ids.iter().map(|id| (*id).to_owned()).collect())
}

/// Brings the photos of an owner to the end, with this service. Each call takes this long.
fn serves(app: &mut App, photos: &mut Photos, mut actions: Vec<Action>, took: i64) -> PhotosSay {
    loop {
        if actions
            .iter()
            .any(|it| matches!(it, Action::PhotosSay { .. }))
        {
            return says(&actions);
        }
        let call = called(&actions);
        app.now += took;
        let bytes = call.piece.as_ref().map(|piece| {
            let file = app
                .lines
                .iter()
                .find(|line| line.file.stored_as == piece.stored_as);
            let whole = content(&file.expect("a line").file);
            let to = piece.offset + piece.length;
            whole[piece.offset as usize..to as usize].to_vec()
        });
        let bytes = bytes.as_deref();
        let both = match call.piece.as_ref().map(|piece| piece.form) {
            Some(PieceForm::Raw) => (bytes, None),
            _ => (None, bytes),
        };
        let computer = call.computer.as_str().to_owned();
        let outcome = photos.answer(&computer, call.operation, &params(&call), both, app.now);
        actions = app.ends(&call, outcome);
    }
}

fn content(file: &File) -> Vec<u8> {
    (0..file.size).map(|place| (place % 251) as u8).collect()
}

/// A photo whose digest is the one of its content.
fn real(id: &str, size: u64) -> File {
    let mut file = photo(id, size);
    file.sha256 = chat_files_fakes::digest(&content(&file));
    file
}

#[test]
fn a_photo_goes_in_pieces_of_the_size_that_the_computer_names() {
    let mut app = at_studio();
    let one = photo("p1", 300 * KIB);
    app.has("ask-1", vec![one.clone()]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(
        (begin.service, begin.operation),
        ("prefrontal", "attachment.begin")
    );
    let expected = json!({
        "mime": "image/jpeg", "size": 300 * KIB, "sha256": one.sha256, "max_chunk_bytes": 128 * KIB,
    });
    assert_eq!(params(&begin), expected);
    // It goes on with an earlier one, whose pieces are smaller.
    let mut answer = begun("a", 100 * KIB);
    answer["resumed"] = true.into();
    let status = called(&app.answers(&begin, answer));
    assert_eq!(status.operation, "attachment.status");
    assert_eq!(params(&status), json!({"attachment_id": "a"}));
    // The first piece is there already.
    let answer = json!({"state": "staging", "landed_offsets": [0], "next_offset": 102_400});
    let second = called(&app.answers(&status, answer));
    assert_eq!(second.operation, "attachment.append");
    assert_eq!(
        params(&second),
        json!({"attachment_id": "a", "offset": 100 * KIB})
    );
    let piece = second.piece.clone().expect("a piece");
    assert_eq!((piece.offset, piece.length), (100 * KIB, 100 * KIB));
    assert_eq!(piece.form, PieceForm::Raw);
    let third = called(&app.answers(&second, landed(&second)));
    let last = called(&app.answers(&third, landed(&third)));
    assert_eq!(last.operation, "attachment.commit");
    assert_eq!(says(&app.answers(&last, whole())), there(&["a"]));
    assert_eq!(app.writes, 2, "the id and the end, and nothing for a piece");
}

#[test]
fn an_older_computer_gets_small_pieces_as_a_text() {
    let mut app = App::at_studio();
    assert_eq!(carries(&mut app, "studio", None), []);
    app.has("ask-1", vec![photo("p1", 50_000)]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(params(&begin).get("max_chunk_bytes"), None);
    let first = called(&app.answers(&begin, begun("a", LEAST)));
    let piece = first.piece.clone().expect("a piece");
    assert_eq!((piece.offset, piece.length), (0, LEAST));
    assert_eq!(piece.form, PieceForm::Base64("bytes_b64"));
    let second = called(&app.answers(&first, landed(&first)));
    let piece = second.piece.expect("a piece");
    assert_eq!((piece.offset, piece.length), (LEAST, 50_000 - LEAST));
}

/// The word how pieces go comes with the session or some seconds later. Begun before it, a photo would keep the small pieces.
#[test]
fn a_photo_waits_a_while_for_the_word_how_it_goes() {
    let mut app = App::at_studio();
    app.has("ask-1", vec![photo("p1", 50_000)]);
    assert_eq!(brings(&mut app, "ask-1", "studio"), []);
    assert_eq!(app.waits(5 * SECOND), []);
    let begin = called(&carries(&mut app, "studio", Some(MIB)));
    assert_eq!(params(&begin)["max_chunk_bytes"], 128 * KIB);

    let mut app = App::at_studio();
    app.has("ask-1", vec![photo("p1", 50_000)]);
    assert_eq!(brings(&mut app, "ask-1", "studio"), []);
    let begin = called(&app.waits(10 * SECOND));
    assert_eq!(params(&begin).get("max_chunk_bytes"), None);
}

#[test]
fn after_a_lost_answer_the_computer_says_what_it_has() {
    let mut app = at_studio();
    app.has("ask-1", vec![photo("p1", 200 * KIB)]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    // `begin` can be repeated, because the computer gives the same one again.
    assert_eq!(app.loses(&begin), []);
    let begin = called(&app.waits(5 * SECOND));
    let first = called(&app.answers(&begin, begun("a", 128 * KIB)));
    assert_eq!(app.loses(&first), []);
    let status = called(&app.waits(5 * SECOND));
    assert_eq!(status.operation, "attachment.status");
    let answer = json!({"state": "staging", "landed_offsets": [0]});
    let second = called(&app.answers(&status, answer));
    assert_eq!(second.piece.as_ref().expect("a piece").offset, 128 * KIB);
    let commit = called(&app.answers(&second, landed(&second)));
    assert_eq!(app.loses(&commit), []);
    let commit = called(&app.waits(5 * SECOND));
    assert_eq!(commit.operation, "attachment.commit");
    // The computer names what it lacks, and only that goes again.
    let answer = json!({
        "committed": false, "code": "attachment_incomplete", "missing_offsets": [131_072],
        "next_offset": 131_072,
    });
    let again = called(&app.answers(&commit, answer));
    let piece = again.piece.clone().expect("a piece");
    assert_eq!((piece.offset, piece.length), (128 * KIB, 72 * KIB));
    let commit = called(&app.answers(&again, landed(&again)));
    assert_eq!(says(&app.answers(&commit, whole())), there(&["a"]));
}

/// Two answers can't share an upload: the first one uses it up.
#[test]
fn the_same_photo_for_two_questions_comes_twice_one_after_the_other() {
    let mut app = at_studio();
    let mut service = Photos::default();
    app.has("ask-1", vec![real("p1", 300 * KIB)]);
    app.has("ask-2", vec![real("p2", 300 * KIB)]);
    let first = brings(&mut app, "ask-1", "studio");
    assert_eq!(brings(&mut app, "ask-2", "studio"), []);
    // The first one is whole before the second one begins.
    let mut said = Vec::new();
    let mut actions = first;
    while said.len() < 2 {
        let call = called(
            &actions
                .iter()
                .filter(|it| matches!(it, Action::Call(_)))
                .cloned()
                .collect::<Vec<_>>(),
        );
        let bytes = call.piece.as_ref().map(|piece| {
            let to = piece.offset + piece.length;
            content(&real("p1", 300 * KIB))[piece.offset as usize..to as usize].to_vec()
        });
        let outcome = service.answer(
            "studio",
            call.operation,
            &params(&call),
            (bytes.as_deref(), None),
            app.now,
        );
        actions = app.ends(&call, outcome);
        said.extend(actions.iter().filter_map(|it| match it {
            Action::PhotosSay { says, .. } => Some(says.clone()),
            _ => None,
        }));
    }
    assert_eq!(said, [there(&["att1"]), there(&["att2"])]);
    for id in ["att1", "att2"] {
        let taken = service.take("studio", &[id], app.now).expect("it's whole");
        assert_eq!(taken, [content(&real("p1", 300 * KIB))]);
    }
}

#[test]
fn the_same_photo_twice_in_one_answer_has_two_ids() {
    let mut app = at_studio();
    let mut service = Photos::default();
    app.has("ask-1", vec![real("p1", 300 * KIB), real("p2", 300 * KIB)]);
    let begin = brings(&mut app, "ask-1", "studio");
    let said = serves(&mut app, &mut service, begin, 100);
    assert_eq!(said, there(&["att1", "att2"]));
}

/// The app has ended when the second photo had begun, and the computer has lost the first one. For the same bytes it names the
/// second one's upload, so that one loses it.
#[test]
fn an_upload_never_belongs_to_two_photos() {
    let mut app = at_studio();
    app.has(
        "ask-1",
        vec![photo("p1", 300 * KIB), photo("p2", 300 * KIB)],
    );
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    let mut call = called(&app.answers(&begin, begun("a", MIB)));
    call = called(&app.answers(&call, landed(&call)));
    call = called(&app.answers(&call, whole()));
    assert_eq!(call.operation, "attachment.begin");
    assert_eq!(
        step(&app.answers(&call, begun("b", MIB))).0,
        "attachment.append"
    );
    app.starts_again();
    assert_eq!(carries(&mut app, "studio", Some(MIB)), []);
    let status = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(params(&status), json!({"attachment_id": "a"}));
    let begin = called(&app.refuses(&status, "attachment_unknown", Value::Null));
    let mut answer = begun("b", MIB);
    answer["resumed"] = true.into();
    call = called(&app.answers(&begin, answer));
    call = called(&app.answers(&call, json!({"state": "staging", "landed_offsets": [0]})));
    assert_eq!(call.operation, "attachment.commit");
    // The second photo begins once more.
    call = called(&app.answers(&call, whole()));
    assert_eq!(call.operation, "attachment.begin");
}

#[test]
fn asked_for_once_more_only_what_is_gone_comes_anew() {
    let mut app = at_studio();
    let mut service = Photos::default();
    app.has("ask-1", vec![real("p1", 90 * KIB), real("p2", 80 * KIB)]);
    let begin = brings(&mut app, "ask-1", "studio");
    assert_eq!(
        serves(&mut app, &mut service, begin, 100),
        there(&["att1", "att2"])
    );
    // An answer from another device has used up the first one.
    service
        .take("studio", &["att1"], app.now)
        .expect("it's whole");
    let calls = service.calls;
    let again = brings(&mut app, "ask-1", "studio");
    assert_eq!(
        serves(&mut app, &mut service, again, 100),
        there(&["att3", "att2"])
    );
    assert_eq!(service.calls - calls, 5, "asked twice, and brought once");
}

/// The person takes the answer back, takes a photo out, and sends it again after the app has ended.
#[test]
fn what_is_there_stays_good_for_the_next_try() {
    let mut app = at_studio();
    app.has(
        "ask-1",
        vec![photo("p1", 300 * KIB), photo("p2", 200 * KIB)],
    );
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    let first = called(&app.answers(&begin, begun("a", 128 * KIB)));
    assert_eq!(app.does(Event::Rest(OwnerId::new("ask-1"))), []);
    assert_eq!(app.answers(&first, landed(&first)), []);
    let ended = app.lines.remove(1);
    let one = app.lines[0].file.clone();
    let owner = OwnerId::new("ask-1");
    assert_eq!(
        app.does(Event::Has {
            owner,
            files: vec![one]
        }),
        []
    );
    let second = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(second.piece.expect("a piece").offset, 128 * KIB);
    app.starts_again();
    assert_eq!(carries(&mut app, "studio", Some(MIB)), []);
    let status = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(params(&status), json!({"attachment_id": "a"}));
    assert_eq!(ended.record, None);
}

#[test]
fn at_the_next_computer_a_photo_begins_anew_and_nothing_is_thrown_away() {
    let mut app = at_studio();
    app.has("ask-1", vec![photo("p1", 100 * KIB)]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    let first = called(&app.answers(&begin, begun("a", 128 * KIB)));
    assert_eq!(app.is_here("laptop"), []);
    assert_eq!(carries(&mut app, "laptop", Some(MIB)), []);
    let begin = called(&brings(&mut app, "ask-1", "laptop"));
    assert_eq!(
        (begin.computer.as_str(), begin.operation),
        ("laptop", "attachment.begin")
    );
    // There's no operation to throw away what lies at the first one.
    assert_eq!(app.answers(&first, landed(&first)), []);
}

/// A piece of 1 MiB needs a minute on this network, and no call may take so long.
#[test]
fn pieces_that_never_arrive_become_smaller_with_a_new_upload() {
    let mut app = at_studio();
    let mut service = Photos::default();
    // A quick network has made the pieces large.
    app.has(
        "ask-1",
        vec![real("p1", 1800 * KIB), real("p2", 1900 * KIB)],
    );
    let begin = brings(&mut app, "ask-1", "studio");
    serves(&mut app, &mut service, begin, 100);
    app.has("ask-2", vec![photo("p3", 2000 * KIB)]);
    let begin = called(&brings(&mut app, "ask-2", "studio"));
    assert_eq!(params(&begin)["max_chunk_bytes"], MIB);
    let nothing = json!({"state": "staging", "landed_offsets": []});
    let mut call = called(&app.answers(&begin, begun("a", MIB)));
    assert_eq!(app.loses(&call), []);
    call = called(&app.waits(5 * SECOND));
    call = called(&app.answers(&call, nothing.clone()));
    assert_eq!(app.loses(&call), []);
    call = called(&app.waits(5 * SECOND));
    let begin = called(&app.answers(&call, nothing));
    assert_eq!(begin.operation, "attachment.begin");
    assert_eq!(params(&begin)["max_chunk_bytes"], 256 * KIB);
}

#[test]
fn a_session_that_carries_less_asks_for_smaller_pieces() {
    let mut app = at_studio();
    app.has("ask-1", vec![photo("p1", 300 * KIB)]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    let first = called(&app.answers(&begin, begun("a", 128 * KIB)));
    app.stands("studio", Standing::Away);
    assert_eq!(app.did_not_run(&first, NotRun::NoConnection), []);
    // The computer runs an older version again.
    assert_eq!(app.is_here("studio"), []);
    let begin = called(&carries(&mut app, "studio", None));
    assert_eq!(begin.operation, "attachment.begin");
    assert_eq!(params(&begin).get("max_chunk_bytes"), None);
}

#[test]
fn a_photo_that_arrives_damaged_is_made_anew_twice_and_then_named() {
    let mut app = at_studio();
    app.has("ask-1", vec![photo("p1", 20 * KIB), photo("p2", 10 * KIB)]);
    let mut call = called(&brings(&mut app, "ask-1", "studio"));
    call = called(&app.answers(&call, begun("a", MIB)));
    call = called(&app.answers(&call, landed(&call)));
    call = called(&app.answers(&call, whole()));
    for _ in 0..2 {
        call = called(&app.answers(&call, begun("b", MIB)));
        call = called(&app.answers(&call, landed(&call)));
        let mut again = app.refuses(&call, "attachment_digest_mismatch", Value::Null);
        if again.is_empty() {
            again = app.waits(MINUTE);
        }
        call = called(&again);
        assert_eq!(call.operation, "attachment.begin");
    }
    call = called(&app.answers(&call, begun("b", MIB)));
    call = called(&app.answers(&call, landed(&call)));
    let actions = app.refuses(&call, "attachment_digest_mismatch", Value::Null);
    let expected = PhotosSay::Stopped {
        photo: FileId::new("p2"),
        why: FileTrouble::Damaged,
        code: Some("attachment_digest_mismatch".to_owned()),
    };
    assert_eq!(says(&actions), expected);
    // The other one is still good.
    let status = called(&brings(&mut app, "ask-1", "studio"));
    assert_eq!(params(&status), json!({"attachment_id": "a"}));
}

#[test]
fn a_photo_that_cannot_go_is_named() {
    let one = |end: &dyn Fn(&mut App, &Call) -> Vec<Action>| {
        let mut app = at_studio();
        app.has("ask-1", vec![photo("p1", 20 * KIB)]);
        let begin = called(&brings(&mut app, "ask-1", "studio"));
        let first = called(&app.answers(&begin, begun("a", MIB)));
        let actions = end(&mut app, &first);
        says(&actions)
    };
    let said = one(&|app, call| app.does(Event::NotReadable(call.number)));
    let expected = |why, code: Option<&str>| PhotosSay::Stopped {
        photo: FileId::new("p1"),
        why,
        code: code.map(Into::into),
    };
    assert_eq!(said, expected(FileTrouble::NotOnThisDevice, None));
    // What isn't about the photo is said as it came.
    let said = one(&|app, call| app.refuses(call, "store_error", Value::Null));
    let outcome = Outcome::Refused {
        code: "store_error".to_owned(),
        detail: None,
    };
    let operation = "attachment.append";
    assert_eq!(said, PhotosSay::Refused { operation, outcome });

    let mut app = at_studio();
    app.has("ask-1", vec![photo("p1", 20 * KIB)]);
    let begin = called(&brings(&mut app, "ask-1", "studio"));
    let said = says(&app.refuses(&begin, "attachment_too_large", Value::Null));
    let why = FileTrouble::TooLarge { limit: None };
    assert_eq!(said, expected(why, Some("attachment_too_large")));
    // Somebody asks for a photo that nobody has told of.
    let actions = app.does(Event::BringPhotos {
        owner: OwnerId::new("ask-1"),
        computer: ComputerId::new("studio"),
        photos: vec![FileId::new("p1"), FileId::new("p9")],
    });
    let expected = PhotosSay::Stopped {
        photo: FileId::new("p9"),
        why: FileTrouble::NotOnThisDevice,
        code: None,
    };
    assert_eq!(says(&actions), expected);
}

/// Calls and bytes for four photos of 800 KB on a good network, for a new computer and for an older one.
#[test]
fn four_photos_cost_so_much() {
    let four = || {
        (1..=4)
            .map(|number| real(&format!("p{number}"), 800_000 + number))
            .collect()
    };
    let mut costs = Vec::new();
    for is_old in [false, true] {
        let mut service = Photos::default();
        if is_old {
            service.old.insert("studio".to_owned());
        }
        let mut app = App::at_studio();
        carries(&mut app, "studio", service.carries("studio"));
        app.has("ask-1", four());
        let begin = brings(&mut app, "ask-1", "studio");
        let said = serves(&mut app, &mut service, begin, 100);
        assert_eq!(said, there(&["att1", "att2", "att3", "att4"]));
        costs.push((service.calls, service.bytes, app.writes));
    }
    // Begin and commit are 8 calls. The first photo goes in 7 pieces of 128 KiB, and each other one in one piece. As base64 it's
    // 17 pieces for each photo, and a third more bytes.
    let bytes = 4 * 800_000 + 10;
    assert_eq!(costs[0], (8 + 7 + 3, bytes, 8));
    assert_eq!((costs[1].0, costs[1].2), (8 + 4 * 17, 8));
    let as_text = costs[1].1;
    assert!(
        (bytes * 4 / 3..bytes * 4 / 3 + 300).contains(&as_text),
        "{as_text}"
    );
}
