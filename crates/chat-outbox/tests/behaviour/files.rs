//! Messages with files: what they wait for, how they go, and what a refusal of them leads to.

use chat_outbox::{
    Action, Address, Answer, Change, Command, Event, FileId, FileOrder, FileTrouble, FilesSay,
    Letter, Outcome, Part, Place, Record, Request, Shows, State, Unsent, WaitsFor, Wanted, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, SECOND, done, guarded, id_in, laptop, refused, replied,
    retry_accepted, sent, studio, to_mila, to_the_room, words,
};

fn photo(upload: &str) -> Part {
    Part::Attachment {
        id: upload.to_owned(),
        name: "photo.jpg".to_owned(),
        mime: "image/jpeg".to_owned(),
    }
}

fn path(name: &str) -> Part {
    Part::Path(format!("/project/{name}"))
}

fn wanted(to: Address) -> Wanted {
    Wanted {
        to,
        files: vec![FileId::new("f1")],
        has_words: true,
        into_project: false,
        same_bytes: false,
        spent: Vec::new(),
    }
}

fn bring(id: &str, wanted: Wanted) -> Action {
    let id = id.as_id();
    Action::Files(FileOrder::Bring { id, wanted })
}

fn params(request: &Request) -> Value {
    serde_json::from_str(&request.params).expect("JSON")
}

impl App {
    fn letter_with_files(&self, id: &str, files: &[&str]) -> Letter {
        Letter {
            files: files.iter().map(|file| FileId::new(*file)).collect(),
            ..self.letter(id, to_mila())
        }
    }

    /// The person writes to Mila, with one photo.
    fn writes_with_photo(&mut self, id: &str) {
        let letter = self.letter_with_files(id, &["f1"]);
        let actions = self.does(Event::Send(letter));
        let reply = replied(id, Command::Send, done(id));
        assert_eq!(actions, [reply, bring(id, wanted(studio()))]);
    }

    fn files(&mut self, id: &str, to: Address, says: FilesSay) -> Vec<Action> {
        let id = id.as_id();
        self.does(Event::Files { id, to, says })
    }

    fn are_ready(&mut self, id: &str, parts: &[Part]) -> Vec<Action> {
        self.files(id, studio(), FilesSay::Ready(parts.to_vec()))
    }

    /// The person writes to Mila with one photo, it comes to studio, and the request leaves.
    fn sends_with_photo(&mut self, id: &str) -> Request {
        self.writes_with_photo(id);
        sent(&self.are_ready(id, &[photo("up1")]))
    }
}

#[test]
fn a_message_waits_for_its_files_as_the_first_in_its_line() {
    let mut app = App::at_studio();
    app.writes_with_photo("m1");
    app.has_waiting("m2");
    app.waits(6 * SECOND);
    assert_eq!(app.waits_for("m1"), WaitsFor::Files);
    let offers = app.offers("m1");
    assert!(offers.delete && !offers.edit && !offers.try_now);
    // The chats of others go on.
    let letter = app.letter("p1", to_the_room());
    sent(&app.does(Event::Send(letter))[1..]);

    let request = sent(&app.are_ready("m1", &[photo("up1")]));
    let part = json!({
        "type": "file", "attachment_id": "up1", "filename": "photo.jpg", "mime": "image/jpeg",
    });
    let expected = json!({
        "clientMessageId": "m1", "harness": "opencode2", "session": "ses_mila",
        "mode": "steer", "text": words("m1"), "parts": [part],
    });
    assert_eq!(params(&request), expected);
    let next = sent(&app.answers(&request, OK));
    assert_eq!(params(&next)["clientMessageId"], "m2");
}

#[test]
fn nothing_is_brought_for_a_message_that_is_not_stored() {
    let mut app = App::at_studio();
    app.disk_fails = true;
    let letter = app.letter_with_files("m1", &["f1"]);
    let actions = app.does(Event::Send(letter));
    let reply = replied("m1", Command::Send, Answer::NotStored);
    assert_eq!(actions, [reply]);
}

#[test]
fn files_come_only_when_nothing_else_is_in_the_way() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    let letter = app.letter_with_files("m1", &["f1"]);
    app.does(Event::Send(letter));
    app.waits(MINUTE);
    assert!(app.offers("m1").edit, "nothing is under way");
    assert_eq!(app.is_here("studio"), [bring("m1", wanted(studio()))]);
    let rest = Action::Files(FileOrder::Rest { id: "m1".as_id() });
    assert_eq!(app.is_away("studio"), [rest]);
    // Its Fonso lives somewhere else now, so whatever was brought is worth nothing.
    app.is_here("laptop");
    assert_eq!(
        app.mila(Place::At(laptop())),
        [bring("m1", wanted(laptop()))]
    );
    assert_eq!(app.are_ready("m1", &[photo("up1")]), [], "the old chat");
    let request = app.files("m1", laptop(), FilesSay::Ready(vec![photo("up2")]));
    assert_eq!(params(&sent(&request))["parts"][0]["attachment_id"], "up2");
}

#[test]
fn files_in_the_project_are_named_in_the_text() {
    for (text, parts, expected) in [
        (
            "Look",
            vec![path("a.txt")],
            "Look\n\nUploaded file: /project/a.txt",
        ),
        (
            "Look",
            vec![path("a.txt"), photo("up1"), path("b.txt")],
            "Look\n\nUploaded file: /project/a.txt\nUploaded file: /project/b.txt",
        ),
        ("", vec![path("a.txt")], "Uploaded file: /project/a.txt"),
        ("", vec![photo("up1")], ""),
    ] {
        let mut app = App::at_studio();
        let files = ["f1", "f2", "f3"];
        let mut letter = app.letter_with_files("m1", &files[..parts.len()]);
        letter.text = text.into();
        app.does(Event::Send(letter));
        let request = sent(&app.are_ready("m1", &parts));
        assert_eq!(params(&request)["text"], expected);
        // The page shows what the person has written.
        assert_eq!(app.message("m1").text.as_ref(), text);
    }
}

#[test]
fn the_same_id_keeps_exact_text_with_or_without_project_paths() {
    for (text, parts, expected) in [
        ("typed\r\n", vec![], "typed\r\n"),
        (
            "typed",
            vec![path("a.txt")],
            "typed\n\nUploaded file: /project/a.txt",
        ),
        (
            "typed",
            vec![path("b.txt"), path("a.txt")],
            "typed\n\nUploaded file: /project/b.txt\nUploaded file: /project/a.txt",
        ),
    ] {
        let mut app = App::at_studio();
        let mut letter = app.letter_with_files("m1", &["f1", "f2"][..parts.len()]);
        letter.text = text.into();
        let actions = app.does(Event::Send(letter));
        let first = if parts.is_empty() {
            sent(&actions[1..])
        } else {
            sent(&app.are_ready("m1", &parts))
        };
        assert_eq!(
            params(&first)["text"].as_str().unwrap().as_bytes(),
            expected.as_bytes()
        );

        // The computer can recognize a repeat only if the original payload is unchanged.
        assert_eq!(app.loses_the_answer(&first), []);
        let repeat = sent(&app.waits(5 * SECOND));
        assert_eq!(id_in(&repeat), id_in(&first));
        assert_eq!(
            params(&repeat)["text"].as_str().unwrap().as_bytes(),
            expected.as_bytes()
        );
    }
}

/// The computer recognizes the repeat by the files' bytes, so another upload of the same file changes nothing.
#[test]
fn uploads_that_are_gone_come_anew_under_the_same_id() {
    for code in [
        "upload_gone",
        "upload_unknown",
        "upload_expired",
        "upload_not_yours",
        "upload_not_finished",
        "upload_not_for_prompt",
    ] {
        let mut app = App::at_studio();
        let request = app.sends_with_photo("m1");
        let mut actions = app.refuses(&request, code, "");
        let is_ours = matches!(code, "upload_not_finished" | "upload_not_for_prompt");
        if is_ours {
            let Action::OurMistake { code: noted, .. } = actions.remove(0) else {
                panic!("for the log");
            };
            assert_eq!(noted, code);
        }
        let mut anew = wanted(studio());
        anew.spent = vec!["up1".to_owned()];
        assert_eq!(actions, [bring("m1", anew)], "{code}");
        let request = sent(&app.are_ready("m1", &[photo("up2")]));
        assert_eq!(params(&request)["clientMessageId"], "m1");
        assert_eq!(params(&request)["parts"][0]["attachment_id"], "up2");
    }
}

#[test]
fn uploads_that_always_get_lost_stop_the_message() {
    let mut app = App::at_studio();
    let mut request = app.sends_with_photo("m1");
    for round in 0..3 {
        app.refuses(&request, "upload_gone", "");
        let part = photo(&format!("again-{round}"));
        request = sent(&app.are_ready("m1", &[part]));
    }
    app.refuses(&request, "upload_gone", "");
    assert_eq!(app.why("m1"), Why::File(FileTrouble::Lost));
    // It may go again under its id, and those uploads aren't used any more.
    let actions = app.wants_again("m1", "n1");
    let Action::Files(FileOrder::Bring { id, wanted }) = &actions[1] else {
        panic!("{actions:?}");
    };
    assert_eq!((id, wanted.spent.len()), (&"m1".as_id(), 1));
}

#[test]
fn while_it_may_have_arrived_only_the_same_goes_again() {
    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    app.loses_the_answer(&request);
    // Its uploads stand in the record, so nobody has to be asked, also after a start.
    app.starts_again(SECOND);
    app.mila(Place::At(studio()));
    let again = sent(&app.is_here("studio"));
    assert_eq!(again.params, request.params);

    // A day later the computer doesn't have them any more, and that says nothing about the first try.
    let actions = app.refuses(&again, "upload_expired", "");
    let mut anew = wanted(studio());
    anew.spent = vec!["up1".to_owned()];
    anew.same_bytes = true;
    assert_eq!(actions, [bring("m1", anew)]);
    let again = sent(&app.are_ready("m1", &[photo("up2")]));
    assert_eq!(params(&again)["clientMessageId"], "m1");
    app.loses_the_answer(&again);
    let again = sent(&app.waits(5 * SECOND));

    // With a path in the text it would be another message.
    app.refuses(&again, "upload_expired", "");
    assert_eq!(app.are_ready("m1", &[path("photo.jpg")]), []);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
}

#[test]
fn what_the_model_does_not_take_goes_into_the_project_under_a_new_id() {
    for code in ["media_unsupported", "media_too_large", "files_need_text"] {
        let mut app = App::at_studio();
        let request = app.sends_with_photo("m1");
        app.has_waiting("m2");
        let outcome = refused(code, "");
        let actions = app.handles(Event::Ended(request.number, outcome));
        // Both are in one write. Otherwise an end of the app in between would lose the message or double it.
        let Action::Write(write) = actions[0].clone() else {
            panic!("{actions:?}");
        };
        let [
            Change::Keep { id: old, .. },
            Change::Begin {
                id, files, from, ..
            },
        ] = &write.changes[..]
        else {
            panic!("{write:?}");
        };
        assert_eq!((old, id), (&"m1".as_id(), &"m1-p1".as_id()));
        assert_eq!(
            (&files[..], from),
            (&[FileId::new("f1")][..], &Some("m1".as_id()))
        );
        assert!(app.is_there("m1") && !app.is_there("m1-p1"));

        let number = write.number;
        app.puts(write);
        let actions = app.does(Event::Stored(number));
        let (old, new) = ("m1".as_id(), "m1-p1".as_id());
        let renamed = Action::Files(FileOrder::Renamed { old, new });
        let mut into_project = wanted(studio());
        into_project.into_project = true;
        assert_eq!(actions, [renamed, bring("m1-p1", into_project)], "{code}");
        assert!(!app.is_there("m1"));
        // It's still the first.
        let request = sent(&app.are_ready("m1-p1", &[path("photo.jpg")]));
        let params = params(&request);
        assert_eq!(params["clientMessageId"], "m1-p1");
        assert_eq!(params.get("parts"), None);
        let text = format!("{}\n\nUploaded file: /project/photo.jpg", words("m1"));
        assert_eq!(params["text"], text);

        // The person's command is still known under its first id.
        let letter = app.letter_with_files("m1", &["f1"]);
        assert_eq!(app.wants(Event::Send(letter)), done("m1"));
    }
}

#[test]
fn a_new_id_that_cannot_be_stored_waits_for_the_storage() {
    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    app.disk_fails = true;
    assert_eq!(app.refuses(&request, "media_unsupported", ""), []);
    assert!(app.is_there("m1") && !app.is_there("m1-p1"));
    app.waits(MINUTE);
    assert_eq!(app.waits_for("m1"), WaitsFor::Storage);
    app.disk_fails = false;
    let actions = app.waits(5 * SECOND);
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert!(!app.is_there("m1") && app.is_there("m1-p1"));
}

/// Nobody can say what became of the first try, and a new id would hide it from the computer.
#[test]
fn a_message_in_doubt_gets_no_new_id() {
    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    app.refuses(&request, "media_unsupported", "");
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
}

#[test]
fn a_listed_file_refusal_retries_without_bringing_the_files_anew() {
    let unsent = |reason: &str| {
        Shows::Refused(Unsent {
            reason: Some(reason.to_owned()),
            ..Unsent::default()
        })
    };
    for reason in ["handover_failed", "media_unsupported"] {
        let mut app = App::at_studio();
        let request = app.sends_with_photo("m1");
        app.answers(&request, OK);
        app.shows(&[("m1", unsent(reason))]);
        // Which uploads the first message has used is on the storage, so an end of the app doesn't lose it.
        app.starts_again(HOUR);
        app.mila(Place::At(studio()));
        app.is_here("studio");
        let (old, new) = ("m1".as_id(), "n1".as_id());
        assert_eq!(
            app.wants_again("m1", "n1"),
            [replied("m1", Command::SendAgain, Answer::NotNow)]
        );
        app.offers_retry_at(studio());
        let request = guarded(&app.wants_again("m1", "n1"), "m1", "n1");
        assert_eq!(app.message("m1").files, [FileId::new("f1")]);
        assert_eq!(
            app.answers(&request, &retry_accepted("n1")),
            [
                replied("m1", Command::SendAgain, done("n1")),
                Action::ReadRetry {
                    chat: studio(),
                    previous_id: old.clone(),
                    new_id: new.clone()
                },
                Action::Files(FileOrder::Renamed { old, new }),
            ]
        );
        assert_eq!(app.message("n1").files, [FileId::new("f1")]);
    }
}

fn free(id: &str, may_be_used: bool) -> Action {
    let id = id.as_id();
    Action::Files(FileOrder::Free { id, may_be_used })
}

#[test]
fn files_are_free_only_when_their_message_is() {
    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    assert_eq!(app.answers(&request, OK), []);
    assert_eq!(app.waits(DAY), [], "taken isn't the end");
    // That the words aren't needed any more waits for another write, and the files wait with them.
    assert_eq!(app.shows(&[("m1", Shows::Arrived)]), []);
    assert_eq!(app.waits(5 * MINUTE), [free("m1", true)]);

    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    app.answers(&request, OK);
    assert_eq!(app.waits(30 * DAY + 5 * MINUTE), [free("m1", true)]);
}

#[test]
fn a_message_that_ends_gives_its_files_back_in_the_same_write() {
    for command in [Command::Edit, Command::Delete] {
        let mut app = App::at_studio();
        app.writes_with_photo("m1");
        app.waits(MINUTE);
        app.is_away("studio");
        let event = match command {
            Command::Edit => Event::Edit("m1".as_id()),
            _ => Event::Delete("m1".as_id()),
        };
        app.disk_fails = true;
        assert_eq!(
            app.does(event.clone()),
            [replied("m1", command, Answer::NotStored)]
        );
        app.disk_fails = false;
        let actions = app.handles(event);
        let Action::Write(write) = actions[0].clone() else {
            panic!("{actions:?}");
        };
        match (&write.changes[..], command) {
            ([Change::HandBack { .. }], Command::Edit) => {}
            ([Change::Bare { .. }], Command::Delete) => {}
            other => panic!("{other:?}"),
        }
        let number = write.number;
        app.puts(write);
        let actions = app.does(Event::Stored(number));
        assert_eq!(
            actions,
            [free("m1", false), replied("m1", command, done("m1"))]
        );
    }
}

/// The computer has given the uploads to the first message, and that one has ended without arriving. Sent again it has
/// another id, but until its files are brought anew it still knows only the old uploads. They aren't its own to give up.
#[test]
fn a_message_that_was_sent_again_does_not_give_up_what_the_first_one_has() {
    let mut app = App::at_studio();
    let request = app.sends_with_photo("m1");
    app.answers(&request, OK);
    let unsent = Shows::Refused(Unsent {
        reason: Some("runner_unavailable".to_owned()),
        ..Unsent::default()
    });
    app.shows(&[("m1", unsent.clone())]);
    app.offers_retry_at(studio());
    let request = guarded(&app.wants_again("m1", "n1"), "m1", "n1");
    app.answers(&request, &retry_accepted("n1"));
    app.shows(&[("n1", unsent)]);
    let actions = app.does(Event::Edit("n1".as_id()));
    let edited = replied("n1", Command::Edit, done("n1"));
    assert_eq!(actions, [free("n1", true), edited]);
}

#[test]
fn a_message_can_be_deleted_while_its_files_are_on_their_way() {
    let mut app = App::at_studio();
    app.writes_with_photo("m1");
    app.waits(MINUTE);
    let actions = app.handles(Event::Delete("m1".as_id()));
    let Action::Write(write) = actions[0].clone() else {
        panic!("{actions:?}");
    };
    // They are ready before the end is stored. Nothing goes any more, unless it can't be stored.
    assert_eq!(app.are_ready("m1", &[photo("up1")]), []);
    let actions = app.does(Event::NotStored(write.number));
    assert_eq!(actions, [replied("m1", Command::Delete, Answer::NotStored)]);
    let request = sent(&app.waits(5 * SECOND));
    assert_eq!(params(&request)["parts"][0]["attachment_id"], "up1");
}

/// The files must not go for an end that can still fail.
#[test]
fn an_older_write_does_not_free_the_files() {
    let mut app = App::at_studio();
    app.writes_with_photo("m1");
    app.waits(MINUTE);
    // Something about the message is still being written when the person deletes it.
    let why = FileTrouble::NoSpace;
    let stopped = Event::Files {
        id: "m1".as_id(),
        to: studio(),
        says: FilesSay::Stopped { why, code: None },
    };
    let actions = app.handles(stopped);
    let Action::Write(older) = actions[0].clone() else {
        panic!("{actions:?}");
    };
    app.handles(Event::Delete("m1".as_id()));
    let number = older.number;
    app.puts(older);
    let actions = app.handles(Event::Stored(number));
    let [Action::Write(end)] = &actions[..] else {
        panic!("only the end: {actions:?}");
    };
    let actions = app.does(Event::NotStored(end.number));
    assert_eq!(actions, [replied("m1", Command::Delete, Answer::NotStored)]);
    assert_eq!(app.why("m1"), Why::File(why));
}

#[test]
fn a_file_that_cannot_be_brought_stops_the_message() {
    for (why, can_go_again) in [
        (FileTrouble::TooLarge { limit: Some(7) }, false),
        (FileTrouble::NoSpace, true),
        (FileTrouble::NotTaken, false),
        (FileTrouble::Damaged, true),
        (FileTrouble::NotPermitted, true),
        (FileTrouble::FolderChanged, false),
        (FileTrouble::FolderUnsafe, false),
        (FileTrouble::NotOnThisDevice, false),
    ] {
        let mut app = App::at_studio();
        app.writes_with_photo("m1");
        app.has_waiting("m2");
        let code = Some("a_code".to_owned());
        let actions = app.files("m1", studio(), FilesSay::Stopped { why, code });
        // The next one goes on.
        assert_eq!(params(&sent(&actions))["clientMessageId"], "m2");
        assert_eq!(app.why("m1"), Why::File(why));
        let offers = app.offers("m1");
        assert!(offers.edit && offers.delete);
        assert_eq!(offers.send_again, can_go_again, "{why:?}");
        // The reason is there after a start, too.
        app.starts_again(MINUTE);
        assert_eq!(app.why("m1"), Why::File(why));
    }
}

#[test]
fn what_an_upload_hears_about_the_chat_counts_for_the_message() {
    for (code, waits) in [
        ("session_on_other_machine", Some(WaitsFor::Move)),
        ("session_moving", Some(WaitsFor::Move)),
        ("not_found", None),
        ("a_later_code", None),
    ] {
        let mut app = App::at_studio();
        app.writes_with_photo("m1");
        let says = FilesSay::Refused {
            operation: "upload.begin",
            outcome: refused(code, ""),
        };
        let actions = app.files("m1", studio(), says);
        if waits.is_some() {
            assert!(matches!(actions[0], Action::PlaceIsOld(_)), "{code}");
        }
        if code == "a_later_code" {
            let Action::UnknownCode { operation, .. } = actions[0] else {
                panic!("for the log");
            };
            assert_eq!(operation, "upload.begin");
        }
        app.waits(3 * SECOND);
        app.is_away("laptop");
        app.waits(3 * SECOND);
        match (app.state("m1"), waits) {
            (State::Waiting { what, .. }, Some(waits)) if code == "session_on_other_machine" => {
                assert_eq!(what, waits);
            }
            (State::Waiting { .. } | State::OnItsWay, Some(_)) => {}
            (State::Stopped { .. }, None) => {}
            (state, _) => panic!("{code}: {state:?}"),
        }
    }
}

#[test]
fn too_many_files_and_too_large_ones_are_for_the_person_to_change() {
    for (code, detail, why) in [
        ("too_many_files", "", FileTrouble::TooMany),
        (
            "files_too_large",
            r#"{"bytes":50000002,"filesBytes":50000000}"#,
            FileTrouble::TooLargeTogether {
                limit: Some(50_000_000),
            },
        ),
    ] {
        let mut app = App::at_studio();
        let request = app.sends_with_photo("m1");
        app.refuses(&request, code, detail);
        assert_eq!(app.why("m1"), Why::File(why));
        assert!(!app.offers("m1").send_again && app.offers("m1").edit);
    }
}

#[test]
fn a_message_never_goes_with_some_of_its_files() {
    let mut app = App::at_studio();
    let letter = app.letter_with_files("m1", &["f1", "f2"]);
    app.does(Event::Send(letter));
    assert_eq!(app.are_ready("m1", &[photo("up1")]), []);
    let why = Why::File(FileTrouble::NotOnThisDevice);
    assert_eq!(app.why("m1"), why);
}

#[test]
fn a_room_takes_no_files() {
    let mut app = App::at_studio();
    let letter = Letter {
        files: vec![FileId::new("f1")],
        ..app.letter("p1", to_the_room())
    };
    assert_eq!(app.wants(Event::Send(letter)), Answer::NoFilesHere);
    assert!(app.disk.is_empty());
}

#[test]
fn the_same_id_with_other_files_is_another_message() {
    let mut app = App::at_studio();
    app.writes_with_photo("m1");
    let letter = app.letter_with_files("m1", &["f2"]);
    assert_eq!(app.wants(Event::Send(letter)), Answer::IdInUse);
}

/// Everything that a record knows of files, read once more. The bytes are those of the first version with files.
#[test]
fn a_record_with_files_can_be_read() {
    let line = include_str!("../../fixtures/record-with-files-1.json");
    let mut bytes = vec![1];
    bytes.extend_from_slice(line.trim_end().as_bytes());
    let mut app = App::new();
    app.disk.insert("m1".as_id(), Record::new(bytes));
    assert_eq!(app.starts_again(0), []);
    assert_eq!(
        app.message("m1").files,
        [FileId::new("f1"), FileId::new("f2")]
    );
    let request = sent(&app.is_here("studio"));
    let params = params(&request);
    assert_eq!(params["parts"][0]["attachment_id"], "up1");
    assert_eq!(
        params["text"],
        format!("{}\n\nUploaded file: /project/b.txt", words("m1"))
    );
}

#[test]
fn recorded_sends_with_files_look_the_same() {
    fn recorded(name: &str) -> Value {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let text = std::fs::read_to_string(folder.join(name)).expect("the sample");
        serde_json::from_str(&text).expect("JSON")
    }
    let folder = "phone-uploads-prompt-v4";
    for name in ["04-send", "05-send-repeat", "11-send-photo-alone"] {
        let file = recorded(&format!("{folder}/{name}.request.json"));
        let expected = &file["params"];
        let part = &expected["parts"][0];
        let text = |name: &str| part[name].as_str().expect("text").to_owned();
        let part = Part::Attachment {
            id: text("attachment_id"),
            name: text("filename"),
            mime: text("mime"),
        };
        let id = expected["clientMessageId"].as_str().expect("an id");
        let mut app = App::at_studio();
        let mut letter = app.letter_with_files(id, &["f1"]);
        letter.text = expected["text"].as_str().expect("words").into();
        app.does(Event::Send(letter));
        let request = sent(&app.are_ready(id, &[part]));
        let mut sent = params(&request);
        for own in ["harness", "mode", "session"] {
            sent.as_object_mut().expect("an object").remove(own);
        }
        let mut expected = expected.clone();
        expected
            .as_object_mut()
            .expect("an object")
            .remove("session");
        assert_eq!(sent, expected, "{name}");
        let answer = recorded(&format!("{folder}/{name}.json"));
        app.does(Event::Ended(
            request.number,
            Outcome::Answered(answer.to_string()),
        ));
        assert_eq!(app.state(id), State::Taken { awaits: None });
    }
}

#[test]
fn ids_that_the_outbox_makes_itself_are_good_and_new() {
    let long = "x".repeat(64);
    for (id, next) in [
        ("m1", "m1-p1".to_owned()),
        ("m1-p1", "m1-p2".to_owned()),
        ("m-p", "m-p-p1".to_owned()),
        (&long, format!("{}-p1", "x".repeat(61))),
    ] {
        let mut app = App::at_studio();
        let request = app.sends_with_photo(id);
        app.refuses(&request, "media_unsupported", "");
        assert!(app.is_there(&next), "{next}");
        // Studio shows it, and it's gone.
        app.shows(&[(&next, Shows::Arrived)]);
        assert!(!app.is_there(&next));
    }
}
