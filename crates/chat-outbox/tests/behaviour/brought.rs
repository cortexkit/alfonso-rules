//! Messages that another store has kept: what they become, and that none is lost and none goes twice.

use chat_outbox::{
    Action, Brought, Command, ComputerId, Door, Event, FileId, FileOrder, FilesSay, ForNow, Kept,
    MessageId, Millis, Offers, Part, Place, Record, Request, SendAgain, Shows, State, To, Turned,
    WaitsFor, Wanted, Was, Why, bring,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, SECOND, at, busy, done, id_in, laptop, replied, room, sent,
    studio, to_mila, to_the_room, words,
};

const NEVER_LEFT: Was = Was::NeverLeft {
    home: None,
    refused: None,
};

fn chat(address: chat_outbox::Address) -> Door {
    Door::Chat(address)
}

fn may_have_left(first_at: Millis) -> Was {
    Was::MayHaveLeft {
        door: chat(studio()),
        first_at,
        given: Vec::new(),
    }
}

fn stopped(why: Why, since: Millis, again: SendAgain) -> Was {
    Was::Stopped {
        why,
        code: None,
        since,
        again,
        left: None,
    }
}

fn photo(upload: &str) -> Part {
    Part::Attachment {
        id: upload.to_owned(),
        name: "photo.jpg".to_owned(),
        mime: "image/jpeg".to_owned(),
    }
}

fn params(request: &Request) -> Value {
    serde_json::from_str(&request.params).expect("JSON")
}

impl App {
    /// A message to Mila in the other store, written an hour ago.
    fn old(&self, id: &str, was: Was) -> Brought {
        Brought {
            id: id.as_id(),
            first_id: None,
            to: to_mila(),
            text: words(id).into(),
            files: Vec::new(),
            written: self.now.real - HOUR,
            was,
        }
    }

    fn refused_ago(&self, id: &str, ago: Millis, not_before: Option<Millis>) -> Brought {
        let refused = Turned {
            by: ForNow::AccountLimit,
            code: "account_limit_exhausted".to_owned(),
            door: chat(studio()),
            first_at: self.now.real - ago,
            not_before,
        };
        let home = Some(ComputerId::new("studio"));
        self.old(
            id,
            Was::NeverLeft {
                home,
                refused: Some(refused),
            },
        )
    }

    fn kept(&self) -> Vec<Kept> {
        let kept = |(id, record): (&MessageId, &Record)| Kept {
            id: id.clone(),
            record: record.clone(),
        };
        self.disk.iter().map(kept).collect()
    }

    /// Takes them over and stores them. Says which are new.
    fn takes_over(&mut self, brought: &[Brought]) -> Vec<MessageId> {
        let new = bring(&self.kept(), brought.to_vec(), self.now);
        let ids = new.iter().map(|kept| kept.id.clone()).collect();
        self.disk
            .extend(new.into_iter().map(|kept| (kept.id, kept.record)));
        ids
    }

    /// Takes them over and starts with them. There's no session with any computer yet.
    fn starts_with(&mut self, brought: &[Brought]) {
        self.takes_over(brought);
        assert_eq!(self.starts_again(0), []);
        self.mila(Place::At(studio()));
    }

    fn order(&self) -> Vec<&str> {
        let messages = self.outbox.all_messages().into_iter();
        messages.map(|message| message.id.as_str()).collect()
    }
}

#[test]
fn one_that_never_left_waits_in_its_line_for_seven_days_from_now() {
    let mut app = App::new();
    // It's older than the seven days, and still nothing stops on the day of the change.
    let written = app.now.real - 20 * DAY;
    let old = Brought {
        first_id: Some("m0".as_id()),
        written,
        ..app.old("m1", NEVER_LEFT)
    };
    app.starts_with(&[old]);
    app.waits(6 * SECOND);
    let message = app.message("m1");
    assert_eq!(message.first_id, "m0".as_id());
    assert_eq!(*message.text, *words("m1"));
    assert_eq!(message.written, written);
    let waiting = State::Waiting {
        causes: None,
        account_reset_at_ms: None,
        what: WaitsFor::Computer(ComputerId::new("studio")),
        since: written,
        may_have_arrived: false,
    };
    assert_eq!(message.state, waiting);
    assert!(message.offers.edit && message.offers.delete);
    app.waits(7 * DAY - 7 * SECOND);
    assert_eq!(app.state("m1"), waiting);
    app.waits(SECOND);
    assert_eq!(app.why("m1"), Why::TooLong);

    let mut app = App::new();
    let old = app.old("m1", NEVER_LEFT);
    app.starts_with(&[old]);
    let request = sent(&app.is_here("studio"));
    let expected = json!({
        "clientMessageId": "m1", "harness": "opencode2", "session": "ses_mila",
        "mode": "steer", "text": words("m1"),
    });
    assert_eq!(params(&request), expected);
    assert_eq!(app.answers(&request, OK), []);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn the_person_is_asked_about_another_computer_than_the_one_in_mind() {
    let mut app = App::that_asks();
    let home = Some(ComputerId::new("laptop"));
    let refused = None;
    let old = app.old("m1", Was::NeverLeft { home, refused });
    app.starts_with(&[old]);
    assert_eq!(app.is_here("studio"), []);
    app.waits(6 * SECOND);
    let agreement = WaitsFor::Agreement(ComputerId::new("studio"));
    assert_eq!(app.waits_for("m1"), agreement);
    let actions = app.does(Event::Agree("m1".as_id()));
    assert_eq!(actions[0], replied("m1", Command::Agree, done("m1")));
    sent(&actions[1..]);
}

#[test]
fn the_ten_minutes_of_a_refused_one_go_on() {
    let mut app = App::new();
    let old = app.refused_ago("m1", 4 * MINUTE, None);
    app.starts_with(&[old]);
    let request = sent(&app.is_here("studio"));
    let limit = busy("account_limit_exhausted", 0);
    app.refuses(&request, "runner_refused", &limit);
    let mut tries = 1;
    for _ in 0..11 {
        let request = sent(&app.waits(30 * SECOND));
        app.refuses(&request, "runner_refused", &limit);
        tries += 1;
    }
    assert_eq!(tries, 12);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    app.waits(30 * SECOND);
    let limit = Why::Refused {
        by: ForNow::AccountLimit,
        until: None,
    };
    assert_eq!(app.why("m1"), limit);
    assert!(app.offers("m1").send_again);
}

#[test]
fn one_whose_ten_minutes_are_over_gets_one_more_try() {
    let mut app = App::new();
    let old = app.refused_ago("m1", 3 * DAY, None);
    app.starts_with(&[old]);
    // The computer is away, so the message hasn't had its try yet.
    app.waits(DAY);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    let request = sent(&app.is_here("studio"));
    app.refuses(
        &request,
        "runner_refused",
        &busy("account_limit_exhausted", 0),
    );
    assert!(matches!(app.why("m1"), Why::Refused { .. }));
}

#[test]
fn a_time_that_the_computer_has_named_is_kept() {
    let mut app = App::new();
    let until = app.now.real + 2 * HOUR;
    let old = app.refused_ago("m1", HOUR, Some(until));
    app.starts_with(&[old]);
    assert_eq!(app.is_here("studio"), []);
    app.waits(6 * SECOND);
    // As always, the ten minutes begin when that time is over.
    let refusal = WaitsFor::Refusal {
        by: ForNow::AccountLimit,
        next: Some(until),
        until: Some(until + 10 * MINUTE),
    };
    assert_eq!(app.waits_for("m1"), refusal);
    assert!(!app.offers("m1").try_now);
    assert_eq!(app.waits(2 * HOUR - 7 * SECOND), []);
    sent(&app.waits(SECOND));
}

/// The clock was a year ahead when the computer has refused the message, and somebody has set it right since.
#[test]
fn a_refusal_from_the_future_counts_from_now() {
    let mut app = App::new();
    let until = app.now.real + 365 * DAY + 2 * HOUR;
    let old = app.refused_ago("m1", -365 * DAY, Some(until));
    app.starts_with(&[old]);
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(2 * HOUR - SECOND), []);
    sent(&app.waits(SECOND));
}

#[test]
fn one_that_may_have_left_goes_again_through_its_door_only() {
    let mut app = App::new();
    let first_at = app.now.real - 46 * HOUR;
    let written = app.now.real - 50 * HOUR;
    let old = Brought {
        written,
        ..app.old("m1", may_have_left(first_at))
    };
    app.starts_with(&[old]);
    // Mila lives on the laptop by now.
    app.mila(Place::At(laptop()));
    assert_eq!(app.is_here("laptop"), []);
    app.waits(6 * SECOND);
    let waiting = State::Waiting {
        causes: None,
        account_reset_at_ms: None,
        what: WaitsFor::Computer(ComputerId::new("studio")),
        since: written,
        may_have_arrived: true,
    };
    assert_eq!(app.state("m1"), waiting);
    assert!(!app.offers("m1").edit);
    let request = sent(&app.is_here("studio"));
    assert_eq!(request.door, chat(studio()));
    assert_eq!(id_in(&request), "m1".as_id());
    app.loses_the_answer(&request);
    // The 47 hours count from the first try in the other store.
    app.is_away("studio");
    app.waits(HOUR - 7 * SECOND);
    assert_eq!(app.state("m1"), waiting);
    app.waits(SECOND);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
}

/// The computer remembers an id for 48 hours. After that a repeat would be a second message.
#[test]
fn one_that_the_computer_may_have_forgotten_stops() {
    // A moment in the future says that the clock was set back since, and nobody knows by how much.
    for ago in [47 * HOUR, 100 * DAY, i64::MAX, -2 * MINUTE, -100 * DAY] {
        let mut app = App::new();
        let first_at = app.now.real.saturating_sub(ago);
        let old = app.old("m1", may_have_left(first_at));
        app.starts_with(&[old]);
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(app.why("m1"), Why::MayHaveArrived);
        let offers = Offers {
            delete: true,
            ..Offers::default()
        };
        assert_eq!(app.offers("m1"), offers);
        assert_eq!(app.waits(DAY), []);
        // Only this chat can still say that it has never seen the message.
        assert_eq!(app.message("m1").went_to, Some(studio()));
        app.shows(&[("m1", Shows::NeverSeen)]);
        assert_eq!(app.why("m1"), Why::NotDelivered(None));
        sent(&app.wants_again("m1", "m2")[1..]);
    }
    for ago in [47 * HOUR - 1, 0, -MINUTE] {
        let mut app = App::new();
        let old = app.old("m1", may_have_left(app.now.real - ago));
        app.starts_with(&[old]);
        sent(&app.is_here("studio"));
    }
}

#[test]
fn one_that_has_stopped_is_as_it_was() {
    let mut app = App::new();
    let since = app.now.real - 3 * DAY;
    let until = app.now.real + HOUR;
    let new_id = |not_before| SendAgain::NewId { not_before };
    let refused = Why::Refused {
        by: ForNow::AccountLimit,
        until: Some(until),
    };
    let not_delivered = Why::NotDelivered(Some("runner_unavailable".to_owned()));
    let all = [
        ("no", Why::HostRefused(None), SendAgain::No, false),
        ("same", Why::NotDelivered(None), SendAgain::SameId, true),
        ("new", not_delivered, new_id(None), false),
        ("over", refused.clone(), new_id(Some(since + HOUR)), false),
        ("pause", refused, new_id(Some(until)), false),
        // It may never go again, so no "Send again" of the other store counts.
        ("doubt", Why::MayHaveArrived, SendAgain::SameId, false),
    ];
    let old = |(id, why, again, _): &(&str, Why, SendAgain, bool)| Brought {
        was: Was::Stopped {
            why: why.clone(),
            code: Some(format!("code_of_{id}")),
            since,
            again: *again,
            left: Some(chat(studio())),
        },
        ..app.old(id, NEVER_LEFT)
    };
    let brought: Vec<_> = all.iter().map(old).collect();
    app.starts_with(&brought);
    assert_eq!(app.is_here("studio"), []);
    for (id, why, _, may_go) in all {
        let stopped = State::Stopped {
            why,
            code: Some(format!("code_of_{id}")),
            since,
            causes: None,
            account_reset_at_ms: None,
        };
        assert_eq!(app.state(id), stopped);
        assert_eq!(app.offers(id).send_again, may_go, "{id}");
        assert_eq!(app.offers(id).edit, id != "doubt");
        assert_eq!(app.message(id).went_to, Some(studio()));
    }
    assert_eq!(app.waits(HOUR - 1), []);
    assert!(!app.offers("pause").send_again);
    app.waits(1);
    assert!(!app.offers("pause").send_again);
    app.mila(Place::At(studio()));
    app.offers_retry_at(studio());

    let actions = app.wants_again("same", "n1");
    let request = sent(&actions[1..]);
    assert_eq!(id_in(&request), "same".as_id());
    app.answers(&request, OK);
    assert_eq!(
        app.wants_again("new", "n2"),
        [crate::support::replied(
            "new",
            chat_outbox::Command::SendAgain,
            chat_outbox::Answer::NotNow
        )]
    );
    app.shows(&[(
        "new",
        Shows::Refused(chat_outbox::Unsent {
            reason: Some("runner_unavailable".into()),
            ..chat_outbox::Unsent::default()
        }),
    )]);
    let request = crate::support::guarded(&app.wants_again("new", "n2"), "new", "n2");
    app.answers(&request, &crate::support::retry_accepted("n2"));
    assert_eq!(app.message("n2").first_id, "new".as_id());
}

/// The clock was a year ahead when the message has stopped.
#[test]
fn a_pause_from_the_future_is_no_longer_than_it_was() {
    let mut app = App::new();
    let since = app.now.real + 365 * DAY;
    let again = SendAgain::NewId {
        not_before: Some(since + HOUR),
    };
    let old = app.old("m1", stopped(Why::NoAccount, since, again));
    app.starts_with(&[old]);
    let State::Stopped { since, .. } = app.state("m1") else {
        panic!("it has stopped");
    };
    assert_eq!(since, app.now.real);
    app.waits(HOUR - 1);
    assert!(!app.offers("m1").send_again);
    app.waits(1);
    assert!(app.offers("m1").send_again);
}

#[test]
fn what_the_chat_says_of_a_stopped_one_still_counts() {
    let mut app = App::new();
    let again = SendAgain::SameId;
    let since = app.now.real - DAY;
    let old = ["m1", "m2"].map(|id| app.old(id, stopped(Why::NotDelivered(None), since, again)));
    app.starts_with(&old);
    let waits = Shows::Waits { awaits: None };
    app.shows(&[("m1", waits), ("m2", Shows::Arrived)]);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
    assert!(!app.is_there("m2"));
}

#[test]
fn they_come_behind_what_is_there_in_the_order_given() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("z-there");
    let letter = app.letter("y-there", to_the_room());
    app.does(Event::Send(letter));
    let worker = at("studio", "broca", "ses_worker");
    let to_worker = To::Chat {
        chat: worker.clone(),
        mode: None,
    };
    let since = app.now.real - HOUR;
    let brought = [
        app.old("x", may_have_left(since)),
        Brought {
            to: to_the_room(),
            ..app.old("w", NEVER_LEFT)
        },
        Brought {
            to: to_worker.clone(),
            ..app.old("v", NEVER_LEFT)
        },
        app.old("u", stopped(Why::Paused, since, SendAgain::SameId)),
        app.old("t", NEVER_LEFT),
        Brought {
            to: to_worker,
            ..app.old("s", NEVER_LEFT)
        },
    ];
    app.starts_with(&brought);
    let order = ["z-there", "y-there", "x", "w", "v", "u", "t", "s"];
    assert_eq!(app.order(), order);

    // Each line sends its own first one, and the others follow in their order.
    let mut left = app.is_here("studio");
    let mut sent = Vec::new();
    while let Some(action) = left.pop() {
        let Action::Send(request) = action else {
            panic!("not a request: {action:?}");
        };
        sent.push((request.door.clone(), id_in(&request)));
        let body = match request.door {
            Door::Chat(_) => OK,
            Door::Room(_) => r#"{"eventId":"ev1","roomId":"rm_release","state":"sending"}"#,
        };
        left.extend(app.answers(&request, body));
    }
    let through = |door: Door| -> Vec<&str> {
        let through = sent.iter().filter(|(its, _)| *its == door);
        through.map(|(_, id)| id.as_str()).collect()
    };
    assert_eq!(through(chat(studio())), ["z-there", "x", "t"]);
    assert_eq!(through(chat(worker)), ["v", "s"]);
    assert_eq!(through(Door::Room(room())), ["y-there", "w"]);

    // What is written from now on comes behind all of them.
    app.writes_to_mila("a-later");
    assert_eq!(app.order().last(), Some(&"a-later"));
}

#[test]
fn nothing_comes_in_a_second_time() {
    let mut app = App::new();
    let since = app.now.real - HOUR;
    let again = SendAgain::NewId { not_before: None };
    let brought = [
        app.old("arrives", NEVER_LEFT),
        app.old("taken", NEVER_LEFT),
        app.old("leaves", may_have_left(since)),
        app.old("waits", NEVER_LEFT),
        app.old("renamed", stopped(Why::NotDelivered(None), since, again)),
        app.old("deleted", stopped(Why::Paused, since, SendAgain::SameId)),
    ];
    let all: Vec<_> = brought.iter().map(|it| it.id.clone()).collect();
    assert_eq!(app.takes_over(&brought), all);
    // The app has ended before it could mark the messages in the other store.
    assert_eq!(app.takes_over(&brought), []);
    assert_eq!(app.starts_again(0), []);
    assert_eq!(app.takes_over(&brought), []);

    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    let request = sent(&app.answers(&request, OK));
    let request = sent(&app.answers(&request, OK));
    assert_eq!(id_in(&request), "leaves".as_id());
    app.shows(&[("arrives", Shows::Arrived)]);
    app.does(Event::Delete("deleted".as_id()));
    app.wants_again("renamed", "n1");
    // Only the bare id is left of some of them.
    app.waits(5 * MINUTE);
    let bare = app.disk[&"arrives".as_id()].bytes();
    assert!(bare.starts_with(b"\x01{\"gone\":"));
    assert_eq!(app.takes_over(&brought), []);
    app.starts_again(HOUR);
    assert_eq!(app.takes_over(&brought), []);
    assert_eq!(app.order(), ["taken", "leaves", "waits", "n1"]);

    // Those two days later the bare ids are gone. The words of this one are here under its new id.
    app.starts_again(3 * DAY);
    app.waits(HOUR);
    assert!(!app.disk.contains_key(&"renamed".as_id()));
    assert_eq!(app.takes_over(&brought[4..5]), []);
}

#[test]
fn an_id_whose_record_cannot_be_read_is_known_too() {
    let mut app = App::new();
    app.disk.insert("m1".as_id(), Record::new(vec![2, 7]));
    let old = app.old("m1", NEVER_LEFT);
    assert_eq!(app.takes_over(&[old]), []);
}

#[test]
fn a_repeat_carries_the_same_files() {
    let mut app = App::new();
    let path = Part::Path("/project/notes.txt".to_owned());
    let old = Brought {
        files: vec![FileId::new("f1"), FileId::new("f2")],
        was: Was::MayHaveLeft {
            door: chat(studio()),
            first_at: app.now.real - HOUR,
            given: vec![photo("up1"), path],
        },
        ..app.old("m1", NEVER_LEFT)
    };
    app.starts_with(&[old]);
    // Nobody is asked for the files.
    let request = sent(&app.is_here("studio"));
    let part = json!({
        "type": "file", "attachment_id": "up1", "filename": "photo.jpg", "mime": "image/jpeg",
    });
    let expected = json!({
        "clientMessageId": "m1", "harness": "opencode2", "session": "ses_mila", "mode": "steer",
        "text": format!("{}\n\nUploaded file: /project/notes.txt", words("m1")),
        "parts": [part],
    });
    assert_eq!(params(&request), expected);
}

#[test]
fn files_that_nobody_has_noted_come_with_the_same_bytes() {
    for is_in_doubt in [true, false] {
        let mut app = App::new();
        let was = if is_in_doubt {
            may_have_left(app.now.real - HOUR)
        } else {
            NEVER_LEFT
        };
        let old = Brought {
            files: vec![FileId::new("f1")],
            ..app.old("m1", was)
        };
        app.starts_with(&[old]);
        let id = "m1".as_id();
        let wanted = Wanted {
            to: studio(),
            files: vec![FileId::new("f1")],
            has_words: true,
            into_project: false,
            same_bytes: is_in_doubt,
            spent: Vec::new(),
        };
        let order = Action::Files(FileOrder::Bring { id, wanted });
        assert_eq!(app.is_here("studio"), [order]);
        let request = sent(&app.does(Event::Files {
            id: "m1".as_id(),
            to: studio(),
            says: FilesSay::Ready(vec![photo("up2")]),
        }));
        assert_eq!(params(&request)["parts"][0]["attachment_id"], "up2");
        app.answers(&request, OK);
        assert_eq!(app.state("m1"), State::Taken { awaits: None });
    }
}

#[test]
fn what_can_never_go_has_stopped_with_its_words() {
    let mut app = App::new();
    let now = app.now.real;
    let files = vec![FileId::new("f1")];
    let left = |door, given| Was::MayHaveLeft {
        door,
        first_at: now - HOUR,
        given,
    };
    let mut refused = app.refused_ago("refused", 0, None);
    if let Was::NeverLeft {
        refused: Some(turned),
        ..
    } = &mut refused.was
    {
        turned.door = Door::Room(room());
    }
    let to_worker = To::Chat {
        chat: at("studio", "broca", "ses_worker"),
        mode: None,
    };
    let (invalid, may_have_arrived) = (Why::Invalid, Why::MayHaveArrived);
    let brought = [
        (
            Brought {
                to: to_the_room(),
                files: files.clone(),
                ..app.old("room", NEVER_LEFT)
            },
            &invalid,
        ),
        (
            Brought {
                to: to_the_room(),
                files: files.clone(),
                ..app.old("post", left(Door::Room(room()), Vec::new()))
            },
            &may_have_arrived,
        ),
        (app.old("", NEVER_LEFT), &invalid),
        (app.old("an id", NEVER_LEFT), &invalid),
        (refused, &invalid),
        (
            app.old("door", left(Door::Room(room()), Vec::new())),
            &may_have_arrived,
        ),
        (
            Brought {
                to: to_worker,
                ..app.old("other", left(chat(studio()), Vec::new()))
            },
            &may_have_arrived,
        ),
        (
            Brought {
                files,
                ..app.old("parts", left(chat(studio()), vec![photo("1"), photo("2")]))
            },
            &may_have_arrived,
        ),
        // One that had stopped keeps its own reason.
        (
            Brought {
                was: Was::Stopped {
                    why: Why::Paused,
                    code: None,
                    since: now,
                    again: SendAgain::SameId,
                    left: Some(Door::Room(room())),
                },
                ..app.old("stopped", NEVER_LEFT)
            },
            &Why::Paused,
        ),
    ];
    let all: Vec<_> = brought.iter().map(|(it, _)| it.clone()).collect();
    assert_eq!(app.takes_over(&all).len(), all.len());
    assert_eq!(app.takes_over(&all), []);
    assert_eq!(app.starts_again(0), []);
    app.mila(Place::At(studio()));
    assert_eq!(app.is_here("studio"), []);
    for (old, why) in brought {
        let id = old.id.as_str();
        assert_eq!(app.why(id), *why, "{id}");
        assert_eq!(app.message(id).text, old.text);
        assert_eq!(app.message(id).files, old.files);
        let offers = Offers {
            edit: *why != Why::MayHaveArrived,
            delete: true,
            ..Offers::default()
        };
        assert_eq!(app.offers(id), offers, "{id}");
        // Nobody's "never seen" would prove anything.
        assert_eq!(app.message(id).went_to, None);
    }
    assert_eq!(app.wants(Event::Delete("".as_id())), done(""));
}

#[test]
fn of_two_with_one_id_neither_is_lost_and_only_one_goes() {
    let mut app = App::new();
    let first = app.old("m1", NEVER_LEFT);
    let second = Brought {
        text: "Other words".into(),
        ..first.clone()
    };
    let third = Brought {
        text: "Lost?".into(),
        was: may_have_left(app.now.real),
        ..first.clone()
    };
    let taken = app.old("m1-p1", NEVER_LEFT);
    let nameless = ["One", "Two"].map(|text| Brought {
        text: text.into(),
        ..app.old("", NEVER_LEFT)
    });
    let mut brought = vec![first.clone(), first, second, third, taken];
    brought.extend(nameless);
    app.takes_over(&brought);
    assert_eq!(app.takes_over(&brought), []);
    assert_eq!(app.starts_again(0), []);
    app.mila(Place::At(studio()));
    let texts = app.outbox.all_messages().into_iter();
    let texts: Vec<_> = texts.map(|message| message.text.to_string()).collect();
    let (one, another) = (words("m1"), words("m1-p1"));
    assert_eq!(
        texts,
        [&one, "Other words", "Lost?", &another, "One", "Two"]
    );
    let request = sent(&app.is_here("studio"));
    assert_eq!(params(&request)["text"], one);
    let request = sent(&app.answers(&request, OK));
    assert_eq!(params(&request)["text"], another);
    assert_eq!(app.answers(&request, OK), []);
    assert_eq!(app.why("m1-p2"), Why::Invalid);
    assert_eq!(app.why("m1-p3"), Why::MayHaveArrived);
}

/// Whatever the clock says, or has said when these moments were noted.
#[test]
fn any_moment_can_be_brought() {
    let moments = [i64::MIN, -1, 0, 1_800_000_000_000, i64::MAX];
    let all = moments.iter().flat_map(|now| {
        let pair = move |first| moments.map(|second| (*now, first, second));
        moments.into_iter().flat_map(pair)
    });
    for (now, first_at, second) in all {
        let mut app = App::new();
        let not_before = Some(second);
        let refused = Some(Turned {
            by: ForNow::Busy,
            code: "store_busy".to_owned(),
            door: chat(studio()),
            first_at,
            not_before,
        });
        let again = SendAgain::NewId { not_before };
        let brought = [
            (
                "m1",
                Was::NeverLeft {
                    home: None,
                    refused,
                },
            ),
            ("m2", may_have_left(first_at)),
            ("m3", stopped(Why::NoAccount, first_at, again)),
        ];
        let brought = brought.map(|(id, was)| Brought {
            written: second,
            ..app.old(id, was)
        });
        app.now.real = now;
        app.takes_over(&brought);
        app.starts_again(0);
        assert_eq!(app.order(), ["m1", "m2", "m3"]);
    }
}
