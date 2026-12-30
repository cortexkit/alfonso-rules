//! The way of a file, step by step: breaks, starts of the app, smaller photos, the project, and other chats.

use chat_files::{Action, Event, Files, OwnerId, Progress, Record};
use chat_outbox::{FileId, FileTrouble, FilesSay, NotRun, Part, Standing, Wanted};
use serde_json::{Value, json};

use crate::support::*;

fn params(call: &chat_files::Call) -> Value {
    serde_json::from_str(&call.params).expect("JSON")
}

#[test]
fn a_photo_comes_piece_by_piece_and_a_break_costs_one_piece() {
    let mut app = App::at_studio();
    let photo = photo("f1", 300 * KIB);
    app.has("m1", vec![photo.clone()]);
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(
        (begin.service, begin.operation),
        ("occipital", "upload.begin")
    );
    let expected = json!({
        "session": "ses_mila", "harness": "opencode2", "name": "photo f1.jpg", "mime": "image/jpeg",
        "size": 300 * KIB, "sha256": photo.sha256, "prompt": true,
    });
    assert_eq!(params(&begin), expected);

    // The upload's id is on the storage before the first piece.
    app.disk_fails = true;
    assert_eq!(app.answers(&begin, begun("up1")), []);
    app.disk_fails = false;
    let first = called(&app.waits(5 * SECOND));
    assert!(app.record("f1").is_some());
    let piece = first.piece.clone().expect("a piece");
    assert_eq!(
        (piece.stored_as.as_str(), piece.offset, piece.length),
        ("f1.jpg", 0, 128 * KIB)
    );
    assert_eq!(params(&first), json!({ "upload_id": "up1", "offset": 0 }));

    app.now += 2 * SECOND;
    let second = called(&app.takes(&first));
    let writes = app.writes;
    // The network breaks. Nobody knows whether the piece got there.
    app.stands("studio", Standing::Away);
    assert_eq!(app.loses(&second), []);
    let status = app.is_here("studio");
    assert_eq!(step(&status), ("upload.status", None));
    // It did, and it isn't sent once more.
    let third = app.answers(&called(&status), json!({ "committed": 256 * KIB }));
    assert_eq!(step(&third), ("upload.chunk", Some((256 * KIB, 44 * KIB))));
    assert_eq!(app.writes, writes, "pieces cost no write");
    let finish = called(&app.takes(&called(&third)));
    assert_eq!(finish.operation, "upload.finish");
    let ready = app.answers(
        &finish,
        json!({ "attachment_id": "up1", "size": 300 * KIB }),
    );
    assert_eq!(
        said(&ready),
        FilesSay::Ready(vec![attachment(&photo, "up1")])
    );
}

#[test]
fn after_a_start_it_goes_on_from_where_it_was() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 300 * KIB));
    app.takes(&first);
    app.starts_again();
    let status = called(&app.brings("m1", to_mila()));
    assert_eq!(status.operation, "upload.status");
    assert_eq!(params(&status), json!({ "upload_id": "up1" }));
    let next = app.answers(&status, json!({ "committed": 128 * KIB }));
    assert_eq!(step(&next).1, Some((128 * KIB, 128 * KIB)));

    // One that was finished has nothing to do any more.
    let mut app = App::at_studio();
    let photo = photo("f1", 7);
    let piece = app.has_begun(photo.clone());
    let finish = called(&app.takes(&piece));
    app.answers(&finish, json!({ "attachment_id": "up1" }));
    app.starts_again();
    let ready = app.brings("m1", to_mila());
    assert_eq!(
        said(&ready),
        FilesSay::Ready(vec![attachment(&photo, "up1")])
    );
}

#[test]
fn a_lost_answer_to_a_beginning_makes_a_new_upload() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 7)]);
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(app.loses(&begin), []);
    assert_eq!(app.waits(5 * SECOND - 1), []);
    let again = called(&app.waits(1));
    assert_eq!(again.params, begin.params);
    // Finishing is asked once more, and it says the same.
    let piece = called(&app.answers(&again, begun("up2")));
    let finish = called(&app.takes(&piece));
    app.loses(&finish);
    let finish = called(&app.waits(5 * SECOND));
    assert_eq!(finish.operation, "upload.finish");
    let ready = said(&app.answers(&finish, json!({ "attachment_id": "up2" })));
    assert!(matches!(ready, FilesSay::Ready(_)));
}

#[test]
fn a_piece_that_surely_did_not_run_needs_no_question() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 300 * KIB));
    for why in [NotRun::NoConnection, NotRun::NotReady] {
        assert_eq!(app.did_not_run(&first, why), []);
        let again = app.is_here("studio");
        assert_eq!(step(&again), ("upload.chunk", Some((0, 128 * KIB))));
        app.did_not_run(&called(&again), why);
        // With the same session it's tried after five seconds.
        let again = called(&app.waits(5 * SECOND));
        app.did_not_run(&again, why);
        app.is_here("studio");
        app = App::at_studio();
        assert_eq!(app.has_begun(photo("f1", 300 * KIB)), first);
    }
}

#[test]
fn an_upload_that_gets_no_further_twice_in_a_row_begins_anew() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 300 * KIB));
    app.loses(&piece);
    let status = called(&app.waits(5 * SECOND));
    let piece = called(&app.answers(&status, json!({ "committed": 0 })));
    app.loses(&piece);
    let status = called(&app.waits(5 * SECOND));
    let begin = called(&app.answers(&status, json!({ "committed": 0 })));
    assert_eq!(begin.operation, "upload.begin");

    // Without a connection nothing was tried, so that doesn't count.
    let mut app = App::at_studio();
    let mut piece = app.has_begun(photo("f1", 300 * KIB));
    for _ in 0..5 {
        app.did_not_run(&piece, NotRun::NoConnection);
        piece = called(&app.is_here("studio"));
        assert_eq!(piece.operation, "upload.chunk");
    }
}

#[test]
fn a_photo_that_is_too_large_for_the_model_is_made_smaller_once() {
    let limits = |upload: &str, bytes: u64, side: u64| {
        let mut begun = begun(upload);
        begun["max_image_bytes"] = bytes.into();
        begun["max_image_dimension"] = side.into();
        begun
    };
    for (bytes, side) in [(100 * KIB, 8000), (9000 * KIB, 1000)] {
        let mut app = App::at_studio();
        let photo = photo("f1", 300 * KIB);
        app.has("m1", vec![photo.clone()]);
        let begin = called(&app.brings("m1", to_mila()));
        let asked = app.answers(&begin, limits("up1", bytes, side));
        let ask = Action::MakeSmaller {
            file: photo.clone(),
            max_bytes: Some(bytes),
            max_side: Some(side),
        };
        assert_eq!(asked, std::slice::from_ref(&ask));
        // If the app ends while it's made, it's asked for once more.
        app.starts_again();
        assert_eq!(app.brings("m1", to_mila()), [ask]);

        let made = chat_files::File {
            stored_as: "f1-2.jpg".to_owned(),
            size: 90 * KIB,
            long_side: Some(1000),
            ..photo.clone()
        };
        let actions = app.does(Event::Smaller {
            file: FileId::new("f1"),
            made: Some(made.clone()),
        });
        assert_eq!(app.lines[0].file, made, "the line names the new one first");
        let begin = called(&actions);
        assert_eq!(params(&begin)["size"], 90 * KIB);
        // Whatever the computer names now, it's not made smaller again.
        let piece = app.answers(&begin, limits("up2", 10, 10));
        assert_eq!(step(&piece), ("upload.chunk", Some((0, 90 * KIB))));
        let finish = called(&app.takes(&called(&piece)));
        let actions = app.answers(&finish, json!({ "attachment_id": "up2" }));
        let [Action::Say { says, .. }, Action::Call(abort)] = &actions[..] else {
            panic!("{actions:?}");
        };
        assert_eq!(*says, FilesSay::Ready(vec![attachment(&made, "up2")]));
        // The first upload is given up, after everything else.
        assert_eq!(abort.operation, "upload.abort");
        assert_eq!(params(abort), json!({ "upload_id": "up1" }));
        assert_eq!(app.answers(abort, json!({ "aborted": true })), []);
    }
}

#[test]
fn a_photo_that_cannot_be_made_smaller_goes_as_it_is() {
    let mut limited = begun("up1");
    limited["max_image_bytes"] = 100.into();
    let ask = |app: &mut App| {
        app.has("m1", vec![photo("f1", 300)]);
        let begin = called(&app.brings("m1", to_mila()));
        let actions = app.answers(&begin, limited.clone());
        assert!(matches!(actions[..], [Action::MakeSmaller { .. }]));
    };
    let mut app = App::at_studio();
    ask(&mut app);
    let none = Event::Smaller {
        file: FileId::new("f1"),
        made: None,
    };
    assert_eq!(step(&app.does(none)), ("upload.chunk", Some((0, 300))));

    // Nobody waits for ever for it.
    let mut app = App::at_studio();
    ask(&mut app);
    assert_eq!(
        step(&app.waits(5 * MINUTE)),
        ("upload.chunk", Some((0, 300)))
    );

    // Files that aren't pictures and tries that may have arrived already stay as they are.
    let mut app = App::at_studio();
    let text = chat_files::File {
        mime: "text/plain".to_owned(),
        ..photo("f1", 300)
    };
    app.has("m1", vec![text]);
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(
        step(&app.answers(&begin, limited.clone())).0,
        "upload.chunk"
    );
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 300)]);
    let same = Wanted {
        same_bytes: true,
        ..to_mila()
    };
    let begin = called(&app.brings("m1", same));
    assert_eq!(step(&app.answers(&begin, limited)).0, "upload.chunk");
}

#[test]
fn a_file_for_the_project_ends_with_its_path() {
    let folder = json!({ "upload_id": "up1", "destination": "folder" });
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 7)]);
    let begin = called(&app.brings("m1", to_mila()));
    let piece = called(&app.answers(&begin, folder));
    let finish = called(&app.takes(&piece));
    let ready = said(&app.answers(&finish, json!({ "path": "/project/a.jpg", "size": 7 })));
    let there = FilesSay::Ready(vec![Part::Path("/project/a.jpg".to_owned())]);
    assert_eq!(ready, there);
    // It lies there for good, so the message can go again as a new one without another upload.
    let anew = Wanted {
        spent: vec!["up1".to_owned()],
        ..to_mila()
    };
    assert_eq!(said(&app.brings("m1", anew)), there);
}

#[test]
fn a_file_that_the_message_may_not_carry_is_placed_without_another_upload() {
    // Either the refusal of the message says so, or already the beginning, for a message without words.
    for is_known_before in [false, true] {
        let mut app = App::at_studio();
        app.has("m1", vec![photo("f1", 7)]);
        let wanted = Wanted {
            has_words: !is_known_before,
            ..to_mila()
        };
        let begin = called(&app.brings("m1", wanted));
        let mut answer = begun("up1");
        answer["media_only"] = false.into();
        let piece = called(&app.answers(&begin, answer));
        let finish = called(&app.takes(&piece));
        let mut actions = app.answers(&finish, json!({ "attachment_id": "up1" }));
        if !is_known_before {
            assert!(matches!(said(&actions), FilesSay::Ready(_)));
            let into_project = Wanted {
                into_project: true,
                ..to_mila()
            };
            actions = app.brings("m1", into_project);
        }
        let place = called(&actions);
        assert_eq!(place.operation, "upload.place");
        // A lost answer is asked for once more.
        app.loses(&place);
        let place = called(&app.waits(5 * SECOND));
        assert_eq!(params(&place), json!({ "upload_id": "up1" }));
        let ready = said(&app.answers(&place, json!({ "path": "/project/a.jpg" })));
        assert_eq!(
            ready,
            FilesSay::Ready(vec![Part::Path("/project/a.jpg".to_owned())])
        );
    }
}

#[test]
fn a_file_for_the_project_from_the_beginning_is_not_offered_to_the_model() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 7)]);
    let into_project = Wanted {
        into_project: true,
        ..to_mila()
    };
    let begin = called(&app.brings("m1", into_project));
    assert_eq!(params(&begin).get("prompt"), None);
}

#[test]
fn an_upload_is_worth_nothing_in_another_chat() {
    let another_harness = chat_outbox::Address {
        harness: "broca".to_owned(),
        ..studio()
    };
    for (to, is_finished) in [
        (laptop(), false),
        (laptop(), true),
        (another_harness.clone(), false),
        (another_harness, true),
    ] {
        let mut app = App::at_studio();
        app.is_here("laptop");
        let piece = app.has_begun(photo("f1", 7));
        let finish = called(&app.takes(&piece));
        if is_finished {
            app.answers(&finish, json!({ "attachment_id": "up1" }));
        } else {
            app.did_not_run(&finish, NotRun::NoConnection);
        }
        let computer = to.computer.clone();
        let wanted = Wanted {
            to: to.clone(),
            ..to_mila()
        };
        let actions = app.brings("m1", wanted);
        let calls: Vec<_> = actions
            .iter()
            .map(|action| match action {
                Action::Call(call) => (call.computer.as_str(), call.operation),
                other => panic!("{other:?}"),
            })
            .collect();
        // The old one is given up as soon as its computer has nothing else to do.
        if computer.as_str() == "studio" {
            assert_eq!(calls, [("studio", "upload.begin")]);
        } else {
            let expected = [("studio", "upload.abort"), ("laptop", "upload.begin")];
            assert_eq!(calls, expected);
        }
    }
}

#[test]
fn an_upload_that_was_used_comes_anew_and_is_not_given_up() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    let finish = called(&app.takes(&piece));
    app.answers(&finish, json!({ "attachment_id": "up1" }));
    let anew = Wanted {
        spent: vec!["up1".to_owned()],
        ..to_mila()
    };
    let begin = called(&app.brings("m1", anew.clone()));
    assert_eq!(begin.operation, "upload.begin");
    let piece = called(&app.answers(&begin, begun("up2")));
    let finish = called(&app.takes(&piece));
    let ready = said(&app.answers(&finish, json!({ "attachment_id": "up2" })));
    assert!(matches!(ready, FilesSay::Ready(_)));
    // Whoever says the same once more doesn't make it come once more.
    assert_eq!(said(&app.brings("m1", anew)), ready);
}

#[test]
fn files_that_are_not_needed_any_more_are_given_up() {
    let free = |may_be_used| Event::Free {
        owner: OwnerId::new("m1"),
        may_be_used,
    };
    // While a piece is under way, its answer comes first.
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    assert_eq!(app.does(free(false)), []);
    let abort = called(&app.takes(&piece));
    assert_eq!(abort.operation, "upload.abort");
    // It's asked for until the computer has answered, and for a day.
    app.loses(&abort);
    let abort = called(&app.waits(5 * SECOND));
    app.did_not_run(&abort, NotRun::NoConnection);
    app.stands("studio", Standing::Away);
    assert_eq!(app.waits(DAY), []);
    assert_eq!(app.is_here("studio"), []);

    // An upload that begins only now is one, too.
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 7)]);
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(app.does(free(false)), []);
    let abort = called(&app.answers(&begin, begun("up1")));
    assert_eq!(params(&abort), json!({ "upload_id": "up1" }));

    for may_be_used in [false, true] {
        let mut app = App::at_studio();
        let piece = app.has_begun(photo("f1", 7));
        let finish = called(&app.takes(&piece));
        app.answers(&finish, json!({ "attachment_id": "up1" }));
        assert_eq!(app.does(free(may_be_used)).is_empty(), may_be_used);
    }
}

#[test]
fn the_files_of_a_message_go_on_under_its_new_id() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    app.does(Event::Renamed {
        old: OwnerId::new("m1"),
        new: OwnerId::new("m2"),
    });
    let finish = called(&app.takes(&piece));
    let actions = app.answers(&finish, json!({ "attachment_id": "up1" }));
    let [Action::Say { owner, .. }] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(owner.as_str(), "m2");
}

#[test]
fn only_exactly_the_files_that_are_wanted_come() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 7), photo("f2", 8)]);
    let ids = |ids: &[&str]| ids.iter().map(|id| FileId::new(*id)).collect::<Vec<_>>();
    let stopped = FilesSay::Stopped {
        why: FileTrouble::NotOnThisDevice,
        code: None,
    };
    for (owner, files) in [
        ("m1", ids(&["f1"])),
        ("m1", ids(&["f2", "f1"])),
        ("m1", ids(&["f1", "f2", "f3"])),
        ("m9", ids(&["f1", "f2"])),
    ] {
        let wanted = Wanted { files, ..to_mila() };
        let owner = OwnerId::new(owner);
        assert_eq!(said(&app.does(Event::Bring { owner, wanted })), stopped);
    }
}

#[test]
fn a_file_that_is_gone_from_the_phone_stops_its_message() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    let actions = app.does(Event::NotReadable(piece.number));
    let [Action::Say { says, .. }, Action::Call(abort)] = &actions[..] else {
        panic!("{actions:?}");
    };
    let why = FileTrouble::NotOnThisDevice;
    assert_eq!(*says, FilesSay::Stopped { why, code: None });
    assert_eq!(abort.operation, "upload.abort");
}

#[test]
fn the_line_of_a_message_says_how_many_and_how_much() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 100), photo("f2", 300 * KIB)]);
    assert_eq!(app.progress("m1"), None);
    let progress = |number, percent| {
        let of = 2;
        Some(Progress {
            number,
            of,
            percent,
        })
    };
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(app.progress("m1"), progress(1, 0));
    let piece = called(&app.answers(&begin, begun("up1")));
    let finish = called(&app.takes(&piece));
    let begin = called(&app.answers(&finish, json!({ "attachment_id": "up1" })));
    assert_eq!(app.progress("m1"), progress(2, 0));
    let piece = called(&app.answers(&begin, begun("up2")));
    let piece = called(&app.takes(&piece));
    assert_eq!(app.progress("m1"), progress(2, 42));
    // It rests, and goes on where it was.
    app.does(Event::Rest(OwnerId::new("m1")));
    assert_eq!(app.progress("m1"), None);
    assert_eq!(app.takes(&piece), []);
    app.brings("m1", to_mila());
    assert_eq!(app.progress("m1"), progress(2, 100));
}

#[test]
fn progress_starts_at_zero_for_a_new_upload_and_ignores_the_old_reply() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 10)]);
    let percent = |app: &App| app.progress("m1").expect("upload in progress").percent;
    let begin = called(&app.brings("m1", to_mila()));
    let mut answer = begun("up1");
    answer["chunk_bytes"] = 4.into();
    let first = called(&app.answers(&begin, answer));
    assert_eq!(percent(&app), 0);
    let old = called(&app.takes(&first));
    assert_eq!(percent(&app), 40);
    assert_eq!(params(&old), json!({"upload_id": "up1", "offset": 4}));

    let begin = called(&app.refuses(&old, "upload_unknown", Value::Null));
    assert_eq!(begin.operation, "upload.begin");
    let mut answer = begun("up2");
    answer["chunk_bytes"] = 3.into();
    let first = called(&app.answers(&begin, answer));
    assert_eq!(params(&first), json!({"upload_id": "up2", "offset": 0}));
    assert_eq!(percent(&app), 0);

    // A reply from the old upload cannot count as bytes of the new one.
    assert_eq!(app.takes(&old), []);
    assert_eq!(percent(&app), 0);
    let next = called(&app.takes(&first));
    assert_eq!(percent(&app), 30);
    assert_eq!(params(&next), json!({"upload_id": "up2", "offset": 3}));
}

/// A row on the page is drawn anew only when it looks different.
#[test]
fn only_another_percent_is_news() {
    let mut app = App::at_studio();
    let mut piece = app.has_begun(photo("f1", 200 * 1024 * KIB));
    let mut news = 0;
    let mut pieces = 0;
    while piece.operation == "upload.chunk" {
        app.now += 2 * SECOND;
        let it = piece.piece.as_ref().expect("a piece");
        let answer = json!({ "committed": it.offset + it.length }).to_string();
        let ended = Event::Ended(piece.number, chat_outbox::Outcome::Answered(answer));
        let mut actions = app.files.handle(ended, app.now);
        actions.retain(|action| {
            let is_news = matches!(action, Action::Progress(_));
            news += usize::from(is_news);
            !is_news
        });
        piece = called(&actions);
        pieces += 1;
    }
    assert_eq!((pieces, news), (1600, 100));
}

#[test]
fn an_empty_file_has_no_piece() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 0)]);
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(step(&app.answers(&begin, begun("up1"))).0, "upload.finish");
    assert_eq!(app.progress("m1").expect("it's under way").percent, 100);
}

/// A record that can't be read costs one upload and nothing else: the file is there.
#[test]
fn any_bytes_can_be_a_record() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 7));
    let finish = called(&app.takes(&piece));
    app.answers(&finish, json!({ "attachment_id": "up1" }));
    let record = app.record("f1").expect("a record").bytes().to_vec();
    cases("any_bytes_can_be_a_record", 5_000, |case| {
        let mut random = Random::new(case);
        let mut bytes = record.clone();
        for _ in 0..=random.below(3) {
            let place = random.below(bytes.len());
            match random.below(3) {
                0 => bytes[place] = random.below(256) as u8,
                1 => bytes.truncate(place + 1),
                _ => bytes[place] = b"0123456789-"[random.below(11)],
            }
        }
        let mut lines = app.lines.clone();
        lines[0].record = Some(Record::new(bytes));
        let mut files = Files::start(lines, 0);
        let computer = studio().computer;
        files.handle(Event::Computer(computer, Standing::Here), 0);
        let wanted = Wanted {
            files: vec![FileId::new("f1")],
            ..to_mila()
        };
        let owner = OwnerId::new("m1");
        let actions = files.handle(Event::Bring { owner, wanted }, 0);
        assert!(!actions.is_empty());
    });
}
