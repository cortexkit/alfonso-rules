use chat_outbox::{
    Action, Answer, Brought, Change, Command, Door, Event, FileId, FileOrder, FilesSay, Part,
    Place, Record, SendAgain, Shows, State, WaitsFor, Was, Why, Write,
};
use serde_json::Value;

use crate::support::{
    App, AsId, HOUR, OK, SECOND, done, id_in, laptop, replied, sent, studio, to_mila, to_the_room,
    words,
};

const NEVER_LEFT: Was = Was::NeverLeft {
    home: None,
    refused: None,
};

fn brought(app: &App, id: &str, was: Was) -> Brought {
    Brought {
        id: id.as_id(),
        first_id: None,
        to: to_mila(),
        text: words(id).into(),
        files: Vec::new(),
        written: app.now.real - HOUR,
        was,
    }
}

fn intake_write(actions: Vec<Action>) -> Write {
    let [Action::Write(write)] = &actions[..] else {
        panic!("expected only a write, got {actions:?}");
    };
    assert!(matches!(&write.changes[..], [Change::TakeIn { .. }]));
    write.clone()
}

fn photo(upload: &str) -> Part {
    Part::Attachment {
        id: upload.to_owned(),
        name: "photo.jpg".to_owned(),
        mime: "image/jpeg".to_owned(),
    }
}

#[test]
fn a_new_intake_is_invisible_and_does_not_leave_until_stored() {
    let mut app = App::at_studio();
    let outside = brought(&app, "outside", NEVER_LEFT);
    let write = intake_write(app.handles(Event::TakeIn(outside)));
    assert_eq!(write.changes[0].id(), &"outside".as_id());
    assert!(!app.is_there("outside"));
    assert!(app.outbox.all_messages().is_empty());
    assert!(app.outbox.fonsos().is_empty());
    assert_eq!(app.outbox.left_to_send(), None);
    assert_eq!(app.handles(Event::Opened), []);
    let number = write.number;
    app.puts(write);
    let actions = app.does(Event::Stored(number));
    assert_eq!(
        actions[0],
        replied("outside", Command::TakeIn, done("outside"))
    );
    assert_eq!(id_in(&sent(&actions[1..])), "outside".as_id());
    assert_eq!(&*app.message("outside").text, &words("outside"));
    assert_eq!(app.does(Event::Stored(number)), []);
}

#[test]
fn an_intake_joins_the_end_of_its_line_even_if_it_was_written_first() {
    let mut app = App::at_studio();
    let first = app.sends("z-first");
    let outside = brought(&app, "a-second", NEVER_LEFT);
    let actions = app.does(Event::TakeIn(outside));
    assert_eq!(
        actions,
        [replied("a-second", Command::TakeIn, done("a-second"))]
    );
    let messages = app.outbox.all_messages();
    let ids: Vec<_> = messages.iter().map(|message| message.id.as_str()).collect();
    assert_eq!(ids, ["z-first", "a-second"]);
    assert_eq!(id_in(&sent(&app.answers(&first, OK))), "a-second".as_id());
}

#[test]
fn every_intake_waiting_for_the_same_write_gets_one_reply_at_its_end() {
    for stored in [true, false] {
        let mut app = App::new();
        let outside = brought(&app, "outside", NEVER_LEFT);
        let write = intake_write(app.handles(Event::TakeIn(outside.clone())));
        assert_eq!(app.handles(Event::TakeIn(outside.clone())), []);
        assert_eq!(app.handles(Event::TakeIn(outside.clone())), []);
        let number = write.number;
        let (event, answer) = if stored {
            app.puts(write);
            (Event::Stored(number), done("outside"))
        } else {
            (Event::NotStored(number), Answer::NotStored)
        };
        let reply = replied("outside", Command::TakeIn, answer);
        assert_eq!(
            app.does(event.clone()),
            [reply.clone(), reply.clone(), reply]
        );
        assert_eq!(app.does(event), []);
        if !stored {
            assert!(!app.is_there("outside"));
            assert!(app.disk.is_empty());
            let retry = app.does(Event::TakeIn(outside));
            assert_eq!(
                retry,
                [replied("outside", Command::TakeIn, done("outside"))]
            );
        }
    }
}

#[test]
fn known_ids_are_done_without_a_write_even_after_the_message_is_gone() {
    let mut app = App::at_studio();
    let outside = brought(&app, "outside", NEVER_LEFT);
    let actions = app.does(Event::TakeIn(outside.clone()));
    let request = sent(&actions[1..]);
    for state in [State::OnItsWay, State::Taken { awaits: None }] {
        assert_eq!(app.state("outside"), state);
        let mut other_words = outside.clone();
        other_words.text = "Not these words".into();
        assert_eq!(
            app.handles(Event::TakeIn(other_words)),
            [replied("outside", Command::TakeIn, done("outside"))]
        );
        assert_eq!(&*app.message("outside").text, &words("outside"));
        app.answers(&request, OK);
    }
    app.shows(&[("outside", Shows::Arrived)]);
    assert!(!app.is_there("outside"));
    assert_eq!(
        app.handles(Event::TakeIn(outside)),
        [replied("outside", Command::TakeIn, done("outside"))]
    );
}

#[test]
fn the_first_id_of_a_message_with_another_id_is_also_known() {
    let mut app = App::new();
    let mut outside = brought(&app, "current", NEVER_LEFT);
    outside.first_id = Some("first".as_id());
    let first = brought(&app, "first", NEVER_LEFT);
    let write = intake_write(app.handles(Event::TakeIn(outside)));
    assert_eq!(app.handles(Event::TakeIn(first.clone())), []);
    let number = write.number;
    app.puts(write);
    assert_eq!(
        app.does(Event::Stored(number)),
        [
            replied("current", Command::TakeIn, done("current")),
            replied("first", Command::TakeIn, done("current")),
        ]
    );
    assert_eq!(
        app.handles(Event::TakeIn(first)),
        [replied("first", Command::TakeIn, done("current"))]
    );
    assert_eq!(app.outbox.all_messages().len(), 1);
}

#[test]
fn unreadable_id_gets_a_new_stopped_record_and_the_same_reply_after_a_crash() {
    let mut app = App::at_studio();
    let unreadable = Record::new(vec![255]);
    app.disk.insert("outside".as_id(), unreadable.clone());
    assert_eq!(app.starts_again(0), [Action::Unreadable("outside".as_id())]);
    app.has_waiting("outside-p1");
    let outside = brought(&app, "outside", NEVER_LEFT);
    let write = intake_write(app.handles(Event::TakeIn(outside.clone())));
    assert_eq!(write.changes[0].id(), &"outside-p2".as_id());
    assert_eq!(app.handles(Event::TakeIn(outside.clone())), []);
    // The disk has it, but the app ends before either caller hears Done.
    app.puts(write);
    assert_eq!(app.starts_again(0), [Action::Unreadable("outside".as_id())]);
    assert_eq!(
        app.handles(Event::TakeIn(outside.clone())),
        [replied("outside", Command::TakeIn, done("outside-p2"))]
    );
    assert_eq!(app.disk[&"outside".as_id()], unreadable);
    assert_eq!(app.disk.len(), 3);
    let recovered = app.message("outside-p2");
    assert_eq!(recovered.first_id, "outside-p2".as_id());
    assert_eq!(&*recovered.text, &words("outside"));
    assert_eq!(app.why("outside-p2"), Why::Invalid);
    assert!(!app.offers("outside-p2").send_again);

    assert_eq!(
        app.wants(Event::Delete("outside-p2".as_id())),
        done("outside-p2")
    );
    app.starts_again(0);
    assert!(!app.is_there("outside-p2"));
    assert_eq!(
        app.handles(Event::TakeIn(outside)),
        [replied("outside", Command::TakeIn, done("outside-p2"))]
    );
}

#[test]
fn a_collision_at_the_last_number_can_still_take_in_the_words() {
    let mut app = App::new();
    let outside = brought(&app, "outside-p4294967295", NEVER_LEFT);
    app.disk.insert(outside.id.clone(), Record::new(vec![255]));
    app.starts_again(0);
    let actions = app.does(Event::TakeIn(outside));
    assert_eq!(
        actions,
        [replied(
            "outside-p4294967295",
            Command::TakeIn,
            done("outside-p1")
        )]
    );
    assert_eq!(app.why("outside-p1"), Why::Invalid);
}

#[test]
fn invalid_intakes_stop_with_their_words_instead_of_being_refused() {
    let mut app = App::at_studio();
    let file = FileId::new("photo");
    app.outside_files.insert(file.clone(), vec![1, 2, 3]);
    let age = app.now.real - HOUR;
    let incoming = [
        (brought(&app, "invalid id", NEVER_LEFT), Why::Invalid),
        (
            Brought {
                to: to_the_room(),
                files: vec![file.clone()],
                ..brought(&app, "room-with-file", NEVER_LEFT)
            },
            Why::Invalid,
        ),
        (
            Brought {
                to: to_the_room(),
                ..brought(
                    &app,
                    "wrong-door",
                    Was::MayHaveLeft {
                        door: Door::Chat(studio()),
                        first_at: age,
                        given: Vec::new(),
                    },
                )
            },
            Why::MayHaveArrived,
        ),
        (
            Brought {
                files: vec![file],
                ..brought(
                    &app,
                    "wrong-count",
                    Was::MayHaveLeft {
                        door: Door::Chat(studio()),
                        first_at: age,
                        given: vec![photo("one"), photo("two")],
                    },
                )
            },
            Why::MayHaveArrived,
        ),
    ];
    for (outside, why) in incoming {
        let id = outside.id.as_str().to_owned();
        assert_eq!(
            app.does(Event::TakeIn(outside)),
            [replied(&id, Command::TakeIn, done(&id))]
        );
        assert_eq!(app.why(&id), why);
        assert_eq!(&*app.message(&id).text, &words(&id));
        assert!(!app.offers(&id).send_again);
    }
}

#[test]
fn intake_files_and_record_are_one_write_and_no_draft_ends() {
    let mut app = App::new();
    app.field = Some("A different draft".to_owned());
    let one = FileId::new("one");
    let two = FileId::new("two");
    let outside = Brought {
        files: vec![two.clone(), one.clone()],
        ..brought(&app, "outside", NEVER_LEFT)
    };
    app.outside_files.insert(one, vec![1, 2, 3]);
    assert_eq!(
        app.does(Event::TakeIn(outside.clone())),
        [replied("outside", Command::TakeIn, Answer::NotStored)]
    );
    assert!(app.disk.is_empty() && app.taken_in_files.is_empty());
    assert!(!app.is_there("outside"));
    app.outside_files.insert(two, vec![4, 5]);
    assert_eq!(
        app.does(Event::TakeIn(outside)),
        [replied("outside", Command::TakeIn, done("outside"))]
    );
    assert_eq!(app.field.as_deref(), Some("A different draft"));
    assert_eq!(
        app.taken_in_files[&"outside".as_id()],
        [vec![4, 5], vec![1, 2, 3]]
    );
    assert_eq!(app.outside_files.len(), 2);
    assert!(app.disk.contains_key(&"outside".as_id()));
}

#[test]
fn a_young_intake_in_doubt_repeats_under_its_id_through_only_the_old_door() {
    let mut app = App::new();
    app.mila(Place::At(laptop()));
    app.is_here("laptop");
    let door = Door::Chat(studio());
    let outside = brought(
        &app,
        "outside",
        Was::MayHaveLeft {
            door: door.clone(),
            first_at: app.now.real - 47 * HOUR + 10 * SECOND,
            given: Vec::new(),
        },
    );
    let write = intake_write(app.handles(Event::TakeIn(outside)));
    assert!(!app.outbox.is_unsure(&"outside".as_id()));
    let number = write.number;
    app.puts(write);
    assert_eq!(
        app.does(Event::Stored(number)),
        [replied("outside", Command::TakeIn, done("outside"))]
    );
    assert!(app.outbox.is_unsure(&"outside".as_id()));
    let request = sent(&app.is_here("studio"));
    assert_eq!(request.door, door);
    assert_eq!(id_in(&request), "outside".as_id());
    assert_eq!(request.first_try, None);
}

#[test]
fn an_intake_in_doubt_at_the_limit_never_goes_again_by_itself() {
    let mut app = App::at_studio();
    let outside = brought(
        &app,
        "outside",
        Was::MayHaveLeft {
            door: Door::Chat(studio()),
            first_at: app.now.real - 47 * HOUR,
            given: Vec::new(),
        },
    );
    assert_eq!(
        app.does(Event::TakeIn(outside)),
        [replied("outside", Command::TakeIn, done("outside"))]
    );
    assert_eq!(app.why("outside"), Why::MayHaveArrived);
    assert_eq!(app.waits(HOUR), []);
}

#[test]
fn a_stopped_intake_never_repeats_but_its_chat_can_say_it_arrived() {
    let mut app = App::at_studio();
    let outside = brought(
        &app,
        "outside",
        Was::Stopped {
            why: Why::MayHaveArrived,
            code: Some("lost_answer".into()),
            since: app.now.real - HOUR,
            again: SendAgain::NewId { not_before: None },
            left: Some(Door::Chat(studio())),
        },
    );
    assert_eq!(
        app.does(Event::TakeIn(outside)),
        [replied("outside", Command::TakeIn, done("outside"))]
    );
    assert_eq!(app.why("outside"), Why::MayHaveArrived);
    assert_eq!(app.message("outside").went_to, Some(studio()));
    assert!(!app.offers("outside").send_again);
    assert_eq!(app.waits(HOUR), []);
    app.shows(&[("outside", Shows::Arrived)]);
    assert!(!app.is_there("outside"));
}

fn refreshes_the_share_sheet_upload(duplicate: bool) {
    let mut app = App::at_studio();
    let file = FileId::new("photo");
    let bytes = vec![1, 2, 3];
    app.outside_files.insert(file.clone(), bytes.clone());
    let outside = Brought {
        files: vec![file.clone()],
        ..brought(
            &app,
            "outside",
            Was::MayHaveLeft {
                door: Door::Chat(studio()),
                first_at: app.now.real - HOUR,
                given: vec![photo("share-sheet-upload")],
            },
        )
    };
    let actions = app.does(Event::TakeIn(outside));
    assert_eq!(
        actions[0],
        replied("outside", Command::TakeIn, done("outside"))
    );
    let first = sent(&actions[1..]);
    let mut first_params: Value = serde_json::from_str(&first.params).unwrap();
    assert_eq!(
        first_params["parts"][0]["attachment_id"],
        "share-sheet-upload"
    );
    assert!(app.outbox.is_unsure(&"outside".as_id()));
    app.outside_files.clear();

    let actions = app.refuses(&first, "upload_not_yours", "");
    let [Action::Files(FileOrder::Bring { id, wanted })] = &actions[..] else {
        panic!("expected a fresh upload: {actions:?}");
    };
    assert_eq!(id, &"outside".as_id());
    assert_eq!(wanted.to, studio());
    assert_eq!(wanted.files, [file]);
    assert_eq!(wanted.spent, ["share-sheet-upload"]);
    assert!(wanted.same_bytes);
    assert!(!wanted.into_project);
    assert_eq!(app.taken_in_files[id], [bytes]);
    app.waits(6 * SECOND);
    assert!(matches!(
        app.state("outside"),
        State::Waiting {
            what: WaitsFor::Files,
            may_have_arrived: true,
            ..
        }
    ));
    assert!(app.outbox.is_unsure(id));
    assert!(!app.offers("outside").send_again);
    assert_eq!(
        app.wants(Event::SendAgain {
            id: id.clone(),
            new_id: "not-used".as_id()
        }),
        done("outside")
    );
    assert!(!app.disk.contains_key(&"not-used".as_id()));

    let again = sent(&app.does(Event::Files {
        id: id.clone(),
        to: wanted.to.clone(),
        says: FilesSay::Ready(vec![photo("app-upload")]),
    }));
    assert!(app.outbox.is_unsure(id));
    assert_eq!(again.door, first.door);
    assert_eq!(again.first_try, None);
    first_params["parts"][0]["attachment_id"] = "app-upload".into();
    assert_eq!(
        serde_json::from_str::<Value>(&again.params).unwrap(),
        first_params
    );

    let answer = format!(
        r#"{{"clientMessageId":"outside","duplicate":{duplicate},"effectId":"app-1","ok":true}}"#
    );
    assert_eq!(app.answers(&again, &answer), []);
    assert!(!app.outbox.is_unsure(id));
    assert_eq!(app.state("outside"), State::Taken { awaits: None });
    app.shows(&[("outside", Shows::Arrived)]);
    assert!(!app.is_there("outside"));
}

#[test]
fn a_foreign_upload_is_replaced_under_the_same_id_when_the_chat_knows_it() {
    refreshes_the_share_sheet_upload(true);
}

#[test]
fn a_foreign_upload_is_replaced_under_the_same_id_when_the_chat_has_never_seen_it() {
    refreshes_the_share_sheet_upload(false);
}
