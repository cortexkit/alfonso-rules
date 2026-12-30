//! What is kept over an end of the app, and what a clock that jumps does to it.

use std::collections::BTreeSet;

use chat_outbox::{
    Action, Answer, Command, ComputerId, Event, Found, Kept, MessageId, Now, Outbox, Place,
    PostState, Record, RoomShows, Shows, State, To, WaitingPost, WaitingPosts, WaitsFor, Why,
};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, Random, SECOND, at, busy, cases, done, id_in, laptop,
    refused, replied, room, sent, studio, to_mila, to_the_room, words,
};

#[test]
fn a_message_that_may_have_left_counts_as_unknown() {
    let mut app = App::at_studio();
    app.sends("m1");
    app.starts_again(MINUTE);
    app.mila(Place::At(laptop()));
    app.is_here("laptop");
    app.waits(10 * SECOND);
    // So it stays with the computer that it may have reached.
    let State::Waiting {
        what,
        may_have_arrived,
        ..
    } = app.state("m1")
    else {
        panic!("it waits");
    };
    assert_eq!(what, WaitsFor::Computer(ComputerId::new("studio")));
    assert!(may_have_arrived);
    let request = sent(&app.is_here("studio"));
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn an_end_between_the_store_and_its_answer_is_no_new_message() {
    let mut app = App::at_studio();
    let letter = app.letter("m1", to_mila());
    let actions = app.handles(Event::Send(letter.clone()));
    let Action::Write(write) = actions[0].clone() else {
        panic!("a write");
    };
    app.puts(write);
    app.starts_again(SECOND);
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    assert_eq!(id_in(&request), "m1".as_id());
    // The page has never got an answer, so it sends the command again.
    let answer = replied("m1", Command::Send, done("m1"));
    assert_eq!(app.does(Event::Send(letter)), [answer]);
}

/// Nothing is lost by it, and nothing arrives twice. Only the order is another one. If each later message waited until the
/// stop is stored, everybody would pay for a storage that fails right before the app ends.
#[test]
fn a_stop_that_was_never_stored_puts_a_message_behind_a_later_one() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    let written = |actions: Vec<Action>| match actions.into_iter().next() {
        Some(Action::Write(write)) => write,
        other => panic!("not a write: {other:?}"),
    };
    // The computer refuses the first one for good, and the second one is on its way to the storage, too.
    let refusal = Event::Ended(first.number, refused("a_later_code", ""));
    let stop = written(app.handles(refusal));
    let letter = app.letter("m2", to_mila());
    let begin = written(app.handles(Event::Send(letter)));
    app.handles(Event::NotStored(stop.number));
    let number = begin.number;
    app.puts(begin);
    let actions = app.handles(Event::Stored(number));
    // The first one has stopped, so the second one leaves.
    let leaves =
        |action: &Action| matches!(action, Action::Send(request) if id_in(request) == "m2".as_id());
    assert!(actions.iter().any(leaves));
    assert_eq!(app.why("m1"), Why::Unknown);

    // The app ends before the stop could be stored once more. So all that is known is that the first one may have left.
    assert_eq!(app.starts_again(SECOND), []);
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    assert_eq!(id_in(&request), "m1".as_id());
}

#[test]
fn everything_is_there_again_after_a_start() {
    let mut app = App::at_studio();
    app.has_taken("taken");
    let request = app.sends("stopped");
    app.refuses(
        &request,
        "session_released",
        r#"{"deleteAfterMs":1795394242735}"#,
    );
    let request = app.sends("refused");
    app.refuses(
        &request,
        "runner_refused",
        &busy("concurrency_full", 3 * HOUR),
    );
    app.has_waiting("behind");
    app.waits(MINUTE);
    let before: Vec<_> = app.outbox.all_messages().into_iter().cloned().collect();
    assert_eq!(app.starts_again(MINUTE), []);
    app.mila(Place::At(studio()));
    app.is_here("studio");
    // The six seconds begin anew, but it has waited since the same moment.
    assert_eq!(app.state("refused"), State::OnItsWay);
    app.waits(6 * SECOND);
    let after: Vec<_> = app.outbox.all_messages().into_iter().cloned().collect();
    assert_eq!(after[..3], before[..3]);
    let released = Why::Released {
        deleted_at: Some(1_795_394_242_735),
    };
    assert_eq!(app.why("stopped"), released);
    let request = sent(&app.waits(3 * HOUR));
    assert_eq!(id_in(&request), "refused".as_id());
}

/// Records as the first version of the crate has written them. Every later one has to read them, because they hold
/// somebody's words.
#[test]
fn records_of_the_first_version_can_still_be_read() {
    let records = include_str!("../../fixtures/records-1.jsonl");
    let mut app = App::new();
    app.now.real = 1_800_000_000_000;
    for (number, line) in records.lines().enumerate() {
        let mut bytes = vec![1];
        bytes.extend_from_slice(line.as_bytes());
        let id = MessageId::new(format!("m{number}"));
        app.disk.insert(id, Record::new(bytes));
    }
    assert_eq!(app.starts_again(0), []);
    let texts: Vec<_> = app.outbox.all_messages();
    let texts: BTreeSet<_> = texts.iter().map(|it| it.text.to_string()).collect();
    // The last one is only an id.
    let last = records.lines().count() - 1;
    assert_eq!(texts.len(), last);
    let not_delivered = Why::NotDelivered(Some("handover_failed".to_owned()));
    assert_eq!(app.why("m3"), not_delivered);
    assert!(app.offers("m3").send_again);
    assert_eq!(app.state("m2"), State::Taken { awaits: None });
    let last = format!("m{last}");
    let letter = app.letter(&last, to_mila());
    assert_eq!(app.wants(Event::Send(letter)), done(&last));
}

#[test]
fn a_record_that_cannot_be_read_is_reported_and_left_alone() {
    let mut app = App::at_studio();
    app.has_taken("good");
    let good = app.disk[&"good".as_id()].bytes().to_vec();
    let mut newer = good.clone();
    newer[0] = 2;
    let bad: [(&str, Vec<u8>); 5] = [
        ("empty", Vec::new()),
        ("newer", newer),
        ("cut", good[..good.len() / 2].to_vec()),
        ("noise", vec![1, 0xff, 0, 7]),
        ("other", br#"{"message":{}}"#.to_vec()),
    ];
    for (id, bytes) in &bad {
        app.disk.insert(id.as_id(), Record::new(bytes.clone()));
    }
    let disk = app.disk.clone();
    let actions = app.starts_again(HOUR);
    let mut reported: Vec<_> = bad.iter().map(|(id, _)| id.as_id()).collect();
    reported.sort();
    let reported: Vec<_> = reported.into_iter().map(Action::Unreadable).collect();
    assert_eq!(actions, reported);
    assert!(app.is_there("good"));
    app.waits(HOUR);
    assert_eq!(app.disk, disk);

    // Its id is used, and only the person deletes it.
    let letter = app.letter("cut", to_mila());
    assert_eq!(app.wants(Event::Send(letter)), Answer::IdInUse);
    assert_eq!(app.wants(Event::Edit("cut".as_id())), Answer::NotNow);
    assert_eq!(app.wants(Event::Delete("cut".as_id())), done("cut"));
    assert!(!app.disk.contains_key(&"cut".as_id()));
    app.disk_fails = true;
    assert_eq!(app.wants(Event::Delete("noise".as_id())), Answer::NotStored);
    assert!(app.disk.contains_key(&"noise".as_id()));
}

/// Damage in any place is either not noticed, because the bytes still make sense, or reported. It never ends the app.
#[test]
fn any_bytes_can_be_read() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    app.refuses(&request, "runner_refused", &busy("catalog_withdrawn", HOUR));
    app.has_waiting("m2");
    app.mila(Place::Moving);
    app.waits(10 * MINUTE);
    let records: Vec<_> = app.disk.values().map(|it| it.bytes().to_vec()).collect();
    let app_now = app.now;
    cases("any_bytes_can_be_read", 20_000, |case| {
        let mut random = Random::new(case);
        let mut bytes = random.one_of(&records);
        for _ in 0..=random.below(4) {
            let place = random.below(bytes.len());
            match random.below(4) {
                0 => bytes[place] = random.below(256) as u8,
                1 => bytes[place] = b"0123456789-"[random.below(11)],
                2 => bytes.truncate(place + 1),
                _ => {
                    let digits = b"9223372036854775807";
                    if bytes[place].is_ascii_digit() {
                        bytes.splice(place..=place, digits.iter().copied());
                    }
                }
            }
        }
        let now = Now {
            steady: random.between(0, HOUR),
            real: app_now.real + random.between(-DAY, DAY),
        };
        let found = Found {
            kept: vec![Kept {
                id: "m1".as_id(),
                record: Record::new(bytes),
            }],
            follow: true,
        };
        let (mut outbox, actions) = Outbox::start(found, now);
        let is_reported = actions.contains(&Action::Unreadable("m1".as_id()));
        let is_known = outbox.message(&"m1".as_id()).is_some();
        assert_ne!(is_reported, is_known);
        for span in [0, HOUR, 100 * DAY, i64::MAX / 2, i64::MAX] {
            let now = Now {
                steady: span,
                real: span,
            };
            let studio_is_here =
                Event::Computer(ComputerId::new("studio"), chat_outbox::Standing::Here);
            outbox.handle(studio_is_here, now);
            outbox.handle(Event::Tick, now);
            let _ = outbox.left_to_send();
        }
    });
}

#[test]
fn a_clock_that_jumps_while_the_app_runs_changes_nothing() {
    for jump in [-1000 * DAY, -HOUR, HOUR, 1000 * DAY] {
        let mut app = App::new();
        app.mila(Place::At(studio()));
        app.has_waiting("m1");
        app.waits(DAY);
        app.now.real += jump;
        app.waits(6 * DAY - 1);
        assert!(matches!(app.state("m1"), State::Waiting { .. }), "{jump}");
        app.waits(1);
        assert_eq!(app.why("m1"), Why::TooLong, "{jump}");
    }
}

#[test]
fn a_clock_that_was_set_while_the_app_ran_is_right_after_the_next_start() {
    for jump in [-1000 * DAY, 1000 * DAY] {
        let mut app = App::new();
        app.mila(Place::At(studio()));
        app.has_waiting("m1");
        app.now.real += jump;
        app.does(Event::Tick);
        app.starts_again(DAY);
        app.waits(6 * DAY - 1);
        assert!(matches!(app.state("m1"), State::Waiting { .. }), "{jump}");
        app.waits(1);
        assert_eq!(app.why("m1"), Why::TooLong, "{jump}");
    }
}

#[test]
fn a_clock_that_was_set_back_while_the_app_was_closed_makes_nothing_wait_for_ever() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    app.starts_again(-1000 * DAY);
    // It gets the whole time once more, but only once, however often the app ends.
    let mut days = 0;
    while matches!(app.state("m1"), State::OnItsWay | State::Waiting { .. }) {
        app.starts_again(DAY);
        app.does(Event::Tick);
        days += 1;
        assert!(days <= 7);
    }
    assert_eq!(app.why("m1"), Why::TooLong);

    // A named time is no longer than it was, either.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let limit = busy("account_limit_exhausted", 2 * HOUR);
    app.refuses(&request, "runner_refused", &limit);
    app.starts_again(-1000 * DAY);
    app.mila(Place::At(studio()));
    app.is_here("studio");
    sent(&app.waits(2 * HOUR));
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
}

/// The computer remembers an id for 48 hours, and nobody knows how many of them have passed.
#[test]
fn a_clock_that_was_set_back_while_the_app_was_closed_stops_what_may_have_arrived() {
    for back in [2 * MINUTE, 1000 * DAY] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.loses_the_answer(&request);
        assert_eq!(app.starts_again(-back), []);
        app.mila(Place::At(studio()));
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(app.why("m1"), Why::MayHaveArrived);
        assert!(!app.offers("m1").send_again && !app.offers("m1").edit);
        // Its stop is on the storage, so a clock that is right again changes nothing.
        assert_eq!(app.starts_again(back), []);
        app.mila(Place::At(studio()));
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(app.message("m1").went_to, Some(studio()));
        app.shows(&[("m1", Shows::NeverSeen)]);
        assert_eq!(app.why("m1"), Why::NotDelivered(None));
        assert!(app.offers("m1").send_again);
    }
    // Clocks correct themselves by a little.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.starts_again(-MINUTE);
    sent(&app.is_here("studio"));
}

/// The start has to believe a clock that is behind by less than the message's age. When it's set right while the app runs,
/// the time that had seemed to be left goes.
#[test]
fn a_clock_that_is_set_right_after_the_start_makes_no_doubt_last_longer() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    // 40 hours pass, and the clock is 30 hours behind.
    app.starts_again(10 * HOUR);
    app.waits(MINUTE);
    app.now.real += 30 * HOUR;
    app.does(Event::Tick);
    app.waits(7 * HOUR - MINUTE - 1);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    app.waits(1);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);

    // What this run has sent itself is counted by the clock that only runs forward.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.is_away("studio");
    app.now.real += 1000 * DAY;
    app.does(Event::Tick);
    app.waits(47 * HOUR - 1);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    app.waits(1);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
}

fn room_lists(ids: &[&str]) -> Event {
    let entry = |id: &&str| WaitingPost {
        id: id.as_id(),
        event: Some(format!("ev-{id}")),
        state: PostState::Sending { waiting: None },
    };
    Event::RoomShows(RoomShows {
        room: room(),
        events: Vec::new(),
        posts: Vec::new(),
        oldest: None,
        waiting: Some(WaitingPosts {
            is_whole: true,
            entries: ids.iter().map(entry).collect(),
        }),
    })
}

/// A room lists a refused post for a day. When more time has passed than the clock says, a post that isn't in the list any
/// more can be one of those.
#[test]
fn a_post_does_not_count_as_arrived_by_a_clock_that_was_wrong() {
    // The clock is so far behind at the start, and is set right while the app runs or not.
    for (behind, is_set_right) in [(100 * DAY, false), (100 * DAY, true), (20 * HOUR, true)] {
        let mut app = App::at_studio();
        let letter = app.letter("p1", to_the_room());
        let request = sent(&app.does(Event::Send(letter))[1..]);
        let taken = r#"{"eventId":"ev-p1","roomId":"rm_release","state":"sending"}"#;
        app.answers(&request, taken);
        app.does(room_lists(&["p1"]));
        // That it was listed is stored only after a while.
        app.waits(HOUR);
        app.starts_again(30 * HOUR - behind);
        if is_set_right {
            app.now.real += behind;
            app.does(Event::Tick);
        }
        app.does(room_lists(&[]));
        assert_eq!(app.state("p1"), State::Taken { awaits: None });
        // Once the room has listed it again, the hours are right.
        app.does(room_lists(&["p1"]));
        app.does(room_lists(&[]));
        assert!(!app.is_there("p1"));
    }
}

/// A phone whose battery was empty starts with a clock that is years behind, and hears the right time a minute later.
#[test]
fn a_phone_that_starts_years_behind_repeats_nothing_and_sends_the_rest() {
    let worker = |session: &str| To::Chat {
        chat: at("studio", "broca", session),
        mode: None,
    };
    let mut app = App::at_studio();
    app.is_here("studio");
    let to = [
        ("arrived", worker("ses_1")),
        ("waits", worker("ses_2")),
        ("lost", worker("ses_3")),
        ("post", to_the_room()),
    ];
    for (id, to) in &to {
        let letter = app.letter(id, to.clone());
        let request = sent(&app.does(Event::Send(letter))[1..]);
        app.loses_the_answer(&request);
    }
    app.is_away("studio");
    // They surely never left: one behind a message in doubt, and two for Mila.
    let letter = app.letter("behind", worker("ses_3"));
    app.does(Event::Send(letter));
    app.has_waiting("m1");
    app.has_waiting("m2");
    app.passes(5 * MINUTE);

    let behind = 6 * 365 * DAY;
    assert_eq!(app.starts_again(-behind), []);
    app.mila(Place::At(studio()));
    let requests = app.is_here("studio");
    let ids = |actions: &[Action]| -> BTreeSet<MessageId> {
        let id = |action: &Action| match action {
            Action::Send(request) => id_in(request),
            other => panic!("not a request: {other:?}"),
        };
        actions.iter().map(id).collect()
    };
    assert_eq!(ids(&requests), ["behind", "m1"].map(|id| id.as_id()).into());
    app.waits(MINUTE);
    app.now.real += behind;
    assert_eq!(app.does(Event::Tick), []);
    let mut left = Vec::new();
    for action in &requests {
        if let Action::Send(request) = action {
            left.extend(app.answers(request, OK));
        }
    }
    let request = sent(&left);
    assert_eq!(id_in(&request), "m2".as_id());
    app.answers(&request, OK);
    for id in ["behind", "m1", "m2"] {
        assert_eq!(app.state(id), State::Taken { awaits: None });
    }

    // Those in doubt don't go by themselves, neither now nor after another start.
    assert_eq!(app.waits(HOUR), []);
    app.starts_again(HOUR);
    app.mila(Place::At(studio()));
    assert_eq!(app.is_here("studio"), []);
    for (id, _) in &to {
        assert_eq!(app.why(id), Why::MayHaveArrived);
        assert!(!app.offers(id).send_again);
    }
    // What their chats say settles them.
    let chat = |session| at("studio", "broca", session);
    app.is_shown_by(chat("ses_1"), &[("arrived", Shows::Arrived)]);
    assert!(!app.is_there("arrived"));
    app.is_shown_by(chat("ses_2"), &[("waits", Shows::Waits { awaits: None })]);
    assert_eq!(app.state("waits"), State::Taken { awaits: None });
    app.is_shown_by(chat("ses_3"), &[("lost", Shows::NeverSeen)]);
    assert_eq!(app.why("lost"), Why::NotDelivered(None));
    let request = sent(&app.wants_again("lost", "n1")[1..]);
    assert_eq!(id_in(&request), "lost".as_id());
    app.does(room_lists(&["post"]));
    assert_eq!(app.state("post"), State::Taken { awaits: None });
}
