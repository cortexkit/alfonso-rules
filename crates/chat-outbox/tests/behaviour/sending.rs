//! The way of a message to its computer: the storage, the order, the tries and what the page shows meanwhile.

use chat_outbox::{
    Action, Answer, Change, Command, ComputerId, Event, FonsoId, Mode, NotRun, Offers, Outcome,
    Place, Shows, State, To, WaitsFor, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, SECOND, at, done, id_in, laptop, replied, room, sent, studio,
    to_mila, to_the_room, words,
};

#[test]
fn nothing_leaves_before_it_is_stored() {
    let mut app = App::at_studio();
    let letter = app.letter("m1", to_mila());
    let actions = app.handles(Event::Send(letter));
    let [Action::Write(write)] = &actions[..] else {
        panic!("only a write: {actions:?}");
    };
    assert!(matches!(&write.changes[..], [Change::Begin { id, .. }] if *id == "m1".as_id()));
    // Nobody sees it yet, and nothing else that happens lets it out.
    assert!(!app.is_there("m1"));
    app.now.steady += MINUTE;
    assert_eq!(app.handles(Event::Tick), []);
    assert_eq!(app.handles(Event::TryNow("m1".as_id())).len(), 1);
    let here = Event::Computer(ComputerId::new("studio"), chat_outbox::Standing::Here);
    assert_eq!(app.handles(here), []);

    let actions = app.handles(Event::Stored(write.number));
    assert_eq!(actions[0], replied("m1", Command::Send, done("m1")));
    let request = sent(&actions[1..2]);
    assert_eq!(actions[2..], [Action::Changed("m1".as_id())]);
    assert_eq!(id_in(&request), "m1".as_id());
    assert_eq!(app.state("m1"), State::OnItsWay);
    // The same answer once more lets nothing out a second time.
    assert_eq!(app.handles(Event::Stored(write.number)), []);
}

/// In the first seconds the page says of all of these that they are on their way.
#[test]
fn a_message_says_whether_somebody_may_have_it() {
    let has_left = |app: &App| {
        assert_eq!(app.state("m1"), State::OnItsWay);
        app.message("m1").has_left_unanswered
    };
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.writes_to_mila("m1");
    assert!(!has_left(&app), "its computer isn't there");
    app.starts_again(SECOND);
    assert!(!has_left(&app), "it waited when the app ended");
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    assert!(has_left(&app));
    app.refuses(&request, "provider_unavailable", "");
    assert!(!has_left(&app), "the computer hasn't taken it");

    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    assert!(has_left(&app));
    app.starts_again(SECOND);
    assert!(has_left(&app));
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    app.answers(&request, OK);
    assert!(!app.message("m1").has_left_unanswered);
}

#[test]
fn a_message_that_cannot_be_stored_never_was_there() {
    let mut app = App::at_studio();
    app.disk_fails = true;
    let letter = app.letter("m1", to_mila());
    assert_eq!(app.wants(Event::Send(letter.clone())), Answer::NotStored);
    assert!(!app.is_there("m1"));
    assert_eq!(app.outbox.wake_at(), None);

    // The person presses again at once, and doesn't have to wait for that.
    app.disk_fails = false;
    let actions = app.does(Event::Send(letter));
    assert_eq!(actions[0], replied("m1", Command::Send, done("m1")));
    sent(&actions[1..]);
}

#[test]
fn a_request_has_everything_the_service_needs() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(request.computer, ComputerId::new("studio"));
    assert_eq!(request.service, "occipital");
    assert_eq!(request.operation, "session.enqueue_user_message");
    // The order of the members isn't part of the promise, so what they say is compared and not the text.
    let says = |params: &str| serde_json::from_str::<Value>(params).unwrap();
    assert_eq!(
        says(&request.params),
        json!({
            "clientMessageId": "m1", "harness": "opencode2", "mode": "steer", "session": "ses_mila",
            "text": "The words of m1",
        })
    );

    // The chat's facts don't name a mode, so none goes along.
    let chat = at("studio", "opencode2", "ses_worker");
    let letter = app.letter("m2", To::Chat { chat, mode: None });
    let request = sent(&app.does(Event::Send(letter))[1..]);
    assert_eq!(
        says(&request.params),
        json!({
            "clientMessageId": "m2", "harness": "opencode2", "session": "ses_worker", "text": "The words of m2",
        })
    );

    let letter = app.letter("p1", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    assert_eq!(
        (request.service, request.operation),
        ("prefrontal", "rooms.post")
    );
    assert_eq!(
        says(&request.params),
        json!({"roomId": "rm_release", "sendId": "p1", "text": "The words of p1"})
    );
}

#[test]
fn a_repeat_has_the_same_id_words_and_mode() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    assert_eq!(app.loses_the_answer(&first), []);
    let second = sent(&app.waits(5 * SECOND));
    assert_ne!(second.number, first.number);
    assert_eq!(second.params, first.params);

    // Also after the app has ended.
    app.starts_again(HOUR);
    let third = sent(&app.is_here("studio"));
    assert_eq!(third.params, first.params);
}

#[test]
fn a_queued_message_age_uses_the_steady_clock_and_is_kept_in_the_usual_write() {
    let mut app = App::at_studio();
    let wakes = || Event::WakesSleeping(ComputerId::new("studio"), true);
    let params =
        |request: &chat_outbox::Request| serde_json::from_str::<Value>(&request.params).unwrap();
    app.is_away("studio");
    app.writes_to_mila("m1");
    assert_eq!(app.writes, 1);
    // The device slept during the wait; the person also turned its wall clock forward.
    app.now.steady += 10 * SECOND;
    app.now.real += 2 * HOUR;
    app.does(wakes());
    let before = app.writes;
    let first = sent(&app.is_here("studio"));
    assert_eq!(params(&first)["ageMs"], 10 * SECOND);
    assert_eq!(app.writes, before + 1);
    assert_eq!(app.loses_the_answer(&first), []);
    app.now.real -= HOUR;
    let second = sent(&app.waits(5 * SECOND));
    assert_eq!(id_in(&second), id_in(&first));
    let second_age = params(&second)["ageMs"].as_i64().unwrap();
    assert!(second_age > 10 * SECOND && second_age <= 15 * SECOND);
    // The durable checkpoint and wall fallback preserve the age when steady time starts at zero again.
    app.starts_again(SECOND);
    app.does(wakes());
    let third = sent(&app.is_here("studio"));
    assert_eq!(id_in(&third), id_in(&first));
    assert!(params(&third)["ageMs"].as_i64().unwrap() >= second_age);
}

#[test]
fn send_again_counts_age_from_now_even_after_a_restart() {
    let mut app = App::at_studio();
    app.does(Event::WakesSleeping(ComputerId::new("studio"), true));
    let first = app.sends("m1");
    assert_eq!(app.refuses(&first, "task_paused", ""), []);
    assert_eq!(app.why("m1"), Why::Paused);
    assert_eq!(app.waits(HOUR), []);

    // An explicit repeat starts a fresh age, even if it cannot leave that time.
    let fresh = sent(&app.wants_again("m1", "unused")[1..]);
    assert_eq!(id_in(&fresh), id_in(&first));
    let params: Value = serde_json::from_str(&fresh.params).unwrap();
    assert!(!params.as_object().unwrap().contains_key("ageMs"));
    assert_eq!(app.did_not_run(&fresh, NotRun::NotReady), []);

    assert_eq!(app.starts_again(MINUTE), []);
    assert_eq!(
        app.does(Event::WakesSleeping(ComputerId::new("studio"), true)),
        []
    );
    assert_eq!(app.mila(Place::At(studio())), []);
    let repeat = sent(&app.is_here("studio"));
    assert_eq!(id_in(&repeat), id_in(&fresh));
    let params: Value = serde_json::from_str(&repeat.params).unwrap();
    assert_eq!(params["ageMs"], MINUTE);
}

#[test]
fn an_ordinary_message_costs_one_write_before_it_goes_and_one_after() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(app.writes, 1);
    app.answers(&request, OK);
    assert_eq!(app.writes, 2);
    // That the words aren't needed any more waits for the next write.
    app.shows(&[("m1", Shows::Arrived)]);
    assert!(!app.is_there("m1"));
    assert_eq!(app.writes, 2);
    let request = app.sends("m2");
    assert_eq!(app.writes, 3);
    assert!(!String::from_utf8_lossy(app.disk[&"m1".as_id()].bytes()).contains("words"));

    // The chat can also be faster than the answer.
    app.shows(&[("m2", Shows::Arrived)]);
    assert_eq!(app.writes, 4);
    assert_eq!(app.answers(&request, OK), []);
    assert_eq!(app.writes, 4);
    assert_eq!(app.waits(HOUR), []);
    assert_eq!(app.writes, 4);
}

#[test]
fn what_nobody_would_miss_is_stored_alone_after_a_while() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.shows(&[("m1", Shows::Arrived)]);
    app.waits(5 * MINUTE);
    assert_eq!(app.writes, 3);
    assert!(!String::from_utf8_lossy(app.disk[&"m1".as_id()].bytes()).contains("words"));
}

#[test]
fn one_chat_goes_in_order_and_others_do_not_wait() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    app.has_waiting("m2");
    app.has_waiting("m3");
    // Another chat, and a room.
    let chat = at("studio", "opencode2", "ses_worker");
    let letter = app.letter("w1", To::Chat { chat, mode: None });
    sent(&app.does(Event::Send(letter))[1..]);
    let letter = app.letter("p1", to_the_room());
    sent(&app.does(Event::Send(letter))[1..]);

    let second = sent(&app.answers(&first, OK));
    assert_eq!(id_in(&second), "m2".as_id());
    assert_eq!(app.waits(MINUTE), []);
    // One that has stopped leaves the line.
    let third = sent(&app.refuses(&second, "enqueue_not_authorized", ""));
    assert_eq!(id_in(&third), "m3".as_id());
    assert_eq!(app.why("m2"), Why::NotAllowed);
}

#[test]
fn the_end_of_one_and_the_start_of_the_next_are_one_write() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    app.has_waiting("m2");
    let writes = app.writes;
    app.answers(&first, OK);
    assert_eq!(app.writes, writes + 1);
}

#[test]
fn without_a_session_nothing_is_tried_and_a_session_is_enough() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    assert_eq!(app.waits(2 * DAY), []);
    let request = sent(&app.is_here("studio"));
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn with_a_session_the_next_try_comes_after_five_seconds() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(app.did_not_run(&request, NotRun::NotReady), []);
    assert_eq!(app.waits(5 * SECOND - 1), []);
    let request = sent(&app.waits(1));

    // Without one there's no timer, and a new one doesn't have to wait.
    app.did_not_run(&request, NotRun::NoConnection);
    app.is_away("studio");
    assert_eq!(app.waits(MINUTE), []);
    let request = sent(&app.is_here("studio"));
    app.did_not_run(&request, NotRun::NotReady);
    // The service itself came back with a new session.
    sent(&app.is_here("studio"));
}

#[test]
fn a_service_that_stays_away_is_tried_less_often_after_a_minute() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    for _ in 0..12 {
        app.did_not_run(&request, NotRun::NotReady);
        // On the way, the page says once that it waits.
        app.passes(5 * SECOND - 1);
        request = sent(&app.waits(1));
    }
    app.did_not_run(&request, NotRun::NotReady);
    assert_eq!(app.waits(30 * SECOND - 1), []);
    request = sent(&app.waits(1));

    // The person doesn't have to wait for that, and neither does a new session, which also begins quickly again.
    app.did_not_run(&request, NotRun::NotReady);
    let actions = app.does(Event::TryNow("m1".as_id()));
    request = sent(&actions[1..]);
    app.did_not_run(&request, NotRun::NotReady);
    request = sent(&app.is_here("studio"));
    app.did_not_run(&request, NotRun::NotReady);
    assert_eq!(app.waits(5 * SECOND - 1), []);
    sent(&app.waits(1));
}

#[test]
fn a_later_certain_no_does_not_unsay_an_unknown_try() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    app.did_not_run(&request, NotRun::NotReady);
    app.waits(4 * SECOND);
    let State::Waiting {
        may_have_arrived, ..
    } = app.state("m1")
    else {
        panic!("it waits");
    };
    assert!(may_have_arrived);

    // The other way round it surely hasn't left.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.did_not_run(&request, NotRun::NotReady);
    app.is_away("studio");
    app.waits(10 * SECOND);
    let State::Waiting {
        may_have_arrived, ..
    } = app.state("m1")
    else {
        panic!("it waits");
    };
    assert!(!may_have_arrived);
}

#[test]
fn a_message_in_doubt_is_repeated_for_47_hours() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.is_away("studio");
    app.waits(47 * HOUR - MINUTE);
    let request = sent(&app.is_here("studio"));
    app.loses_the_answer(&request);
    app.is_away("studio");
    // The second try doesn't make it longer.
    app.waits(MINUTE);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    assert_eq!(app.is_here("studio"), []);
    let only_delete = Offers {
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), only_delete);
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
}

#[test]
fn a_message_that_surely_never_left_waits_for_seven_days() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    app.waits(7 * DAY - 1);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    app.waits(1);
    assert_eq!(app.why("m1"), Why::TooLong);

    // The person begins the seven days anew.
    assert_eq!(
        app.wants_again("m1", "n1"),
        [replied("m1", Command::SendAgain, done("m1"))]
    );
    app.waits(7 * DAY - 1);
    assert_eq!(id_in(&sent(&app.is_here("studio"))), "m1".as_id());
}

#[test]
fn a_request_that_is_never_answered_counts_as_unknown() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    assert_eq!(app.waits(5 * MINUTE - 1), []);
    let second = sent(&app.waits(6 * SECOND));
    assert_eq!(second.params, first.params);
    // The first answer comes after all. Nobody waits for it, and the second one settles it.
    assert_eq!(app.answers(&first, OK), []);
    assert_eq!(app.answers(&second, OK), []);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn two_times_can_be_over_at_once() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    app.refuses(&request, crate::support::MOVING, "");
    // The next request is never answered, and Android stops the app until the move has taken too long as well.
    sent(&app.waits(5 * SECOND));
    app.passes(HOUR);
    app.does(Event::Tick);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
}

#[test]
fn an_answer_in_the_queue_comes_before_the_end_of_the_wait_for_it() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.has_waiting("m2");
    app.passes(HOUR);
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn only_the_loss_warning_changes_when_the_first_try_leaves() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    let mut before = app.message("m1").clone();
    assert!(!before.has_left_unanswered);
    let here = Event::Computer(ComputerId::new("studio"), chat_outbox::Standing::Here);
    let actions = app.handles(here);
    let [Action::Write(write)] = &actions[..] else {
        panic!("{actions:?}")
    };
    app.puts(write.clone());
    let actions = app.handles(Event::Stored(write.number));
    assert!(matches!(&actions[..], [Action::Send(_)]), "{actions:?}");
    before.has_left_unanswered = true;
    assert_eq!(&before, app.message("m1"));
}

#[test]
fn a_short_wait_never_shows() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    let written = app.now.real;
    app.has_waiting("m1");
    app.waits(6 * SECOND - 1);
    assert_eq!(app.state("m1"), State::OnItsWay);
    assert_eq!(app.offers("m1"), Offers::default());

    app.passes(1);
    let actions = app.handles(Event::Tick);
    assert_eq!(actions, [Action::Changed("m1".as_id())]);
    let waits = State::Waiting {
        causes: None,
        account_reset_at_ms: None,
        what: WaitsFor::Computer(ComputerId::new("studio")),
        since: written,
        may_have_arrived: false,
    };
    assert_eq!(app.state("m1"), waits);
    let all_but_send_again = Offers {
        try_now: true,
        edit: true,
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), all_but_send_again);

    // The line stays while the app tries by itself. Only the offers go.
    let request = sent(&app.is_here("studio"));
    assert_eq!(app.state("m1"), waits);
    assert_eq!(app.offers("m1"), Offers::default());
    app.did_not_run(&request, NotRun::NotReady);
    assert_eq!(
        app.waits_for("m1"),
        WaitsFor::Service(ComputerId::new("studio"))
    );
    assert_eq!(app.offers("m1"), all_but_send_again);
}

#[test]
fn it_says_that_a_computer_is_being_brought_back_only_when_that_computer_says_so() {
    let says = |code: &str, detail: &str| {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.refuses(&request, code, detail);
        let request = sent(&app.waits(5 * SECOND));
        app.refuses(&request, code, detail);
        // In the first six seconds, a message is just on its way.
        app.waits(SECOND);
        app.waits_for("m1")
    };
    let restore = WaitsFor::Restore(ComputerId::new("studio"));
    let service = WaitsFor::Service(ComputerId::new("studio"));
    // As the computer says it itself, and as it comes over the connection between two devices.
    let own = r#"{"reason":"restoring","expected_back":true}"#;
    let passed_on = r#"{"host_reason":"restoring","host_refusal":"target_unavailable"}"#;
    assert_eq!(says("target_unavailable", own), restore);
    assert_eq!(says("fed_target_unavailable", passed_on), restore);
    for other in [
        "{}",
        r#"{"host_refusal":"target_unavailable"}"#,
        r#"{"host_refusal":"module_reloading"}"#,
        r#"{"host_reason":"a_later_one"}"#,
    ] {
        assert_eq!(says("fed_target_unavailable", other), service, "{other}");
    }

    // It keeps trying for much longer than ten minutes, and the line changes with what the computer says last.
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    let begun = app.now.steady;
    while app.now.steady - begun < 6 * HOUR {
        app.did_not_run(&request, NotRun::Restoring);
        if app.now.steady - begun > 6 * SECOND {
            assert_eq!(app.waits_for("m1"), restore);
        }
        let mut actions = Vec::new();
        while !actions.iter().any(|one| matches!(one, Action::Send(_))) {
            actions = app.waits(5 * SECOND);
        }
        request = sent(&actions);
        assert_eq!(id_in(&request), "m1".as_id());
    }
    app.did_not_run(&request, NotRun::NotReady);
    assert_eq!(app.waits_for("m1"), service);
}

#[test]
fn behind_another_message_it_shows_what_that_one_waits_for() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.has_waiting("m2");
    app.did_not_run(&request, NotRun::NotReady);
    app.waits(4 * SECOND);
    app.has_waiting("m3");
    let request = sent(&app.waits(SECOND));
    app.did_not_run(&request, NotRun::NotReady);
    let request = sent(&app.waits(5 * SECOND));
    app.did_not_run(&request, NotRun::NotReady);
    let service = WaitsFor::Service(ComputerId::new("studio"));
    for id in ["m1", "m2", "m3"] {
        assert_eq!(app.waits_for(id), service);
        assert!(app.offers(id).try_now);
    }

    // "Try now" on the last one tries the first one.
    let actions = app.does(Event::TryNow("m3".as_id()));
    assert_eq!(actions[0], replied("m3", Command::TryNow, done("m3")));
    assert_eq!(id_in(&sent(&actions[1..])), "m1".as_id());
}

#[test]
fn a_message_that_cannot_be_marked_as_leaving_waits_for_the_storage() {
    let mut app = App::new();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    app.disk_fails = true;
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(MINUTE), []);
    assert_eq!(app.waits_for("m1"), WaitsFor::Storage);
    app.disk_fails = false;
    sent(&app.waits(5 * SECOND));
}

#[test]
fn an_end_that_cannot_be_stored_is_true_all_the_same() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.has_waiting("m2");
    app.disk_fails = true;
    // The next one has to wait, because it can't be marked.
    assert_eq!(app.answers(&request, OK), []);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
    app.disk_fails = false;
    let request = sent(&app.waits(5 * SECOND));
    assert_eq!(id_in(&request), "m2".as_id());
}

fn once(answer: &Action) -> &[Action] {
    std::slice::from_ref(answer)
}

#[test]
fn a_command_that_comes_twice_sends_once() {
    let mut app = App::at_studio();
    let letter = app.letter("m1", to_mila());
    let first = app.handles(Event::Send(letter.clone()));
    assert_eq!(app.handles(Event::Send(letter.clone())), []);
    let Action::Write(write) = &first[0] else {
        panic!("a write");
    };
    let actions = app.handles(Event::Stored(write.number));
    let answer = replied("m1", Command::Send, done("m1"));
    assert_eq!(actions[..2], [answer.clone(), answer.clone()]);
    let request = sent(&actions[2..3]);
    assert_eq!(app.does(Event::Send(letter.clone())), once(&answer));
    app.answers(&request, OK);
    app.shows(&[("m1", Shows::Arrived)]);

    // The words are gone, and the bare id stays for 48 hours, also over an end of the app.
    app.waits(HOUR);
    app.starts_again(46 * HOUR);
    app.is_here("studio");
    app.mila(Place::At(studio()));
    assert_eq!(app.does(Event::Send(letter.clone())), once(&answer));
    app.waits(2 * HOUR);
    assert!(app.disk.is_empty(), "{:?}", app.disk);
    assert_eq!(app.outbox.wake_at(), None);
}

#[test]
fn another_message_under_a_used_id_is_not_swallowed() {
    let mut app = App::at_studio();
    app.sends("m1");
    let mut letter = app.letter("m1", to_mila());
    letter.text = "Other words".into();
    assert_eq!(app.wants(Event::Send(letter)), Answer::IdInUse);
    let letter = app.letter("not an id", to_mila());
    assert_eq!(app.wants(Event::Send(letter)), Answer::BadId);
}

#[test]
fn something_that_changes_while_it_is_being_written_keeps_it_here() {
    let mut app = App::at_studio();
    let letter = app.letter("m1", to_mila());
    let actions = app.handles(Event::Send(letter));
    let Action::Write(write) = actions[0].clone() else {
        panic!("a write");
    };
    app.handles(Event::Fonso(FonsoId::new("mila"), Place::At(laptop())));
    // It goes to the new place, and has never left for the old one.
    let number = write.number;
    app.puts(write);
    let actions = app.does(Event::Stored(number));
    assert_eq!(actions, [replied("m1", Command::Send, done("m1"))]);
    let request = sent(&app.is_here("laptop"));
    assert_eq!(request.computer, ComputerId::new("laptop"));
}

#[test]
fn the_app_learns_what_is_left_to_send_in_the_back() {
    let mut app = App::new();
    app.has_waiting("m1");
    let left = app.outbox.left_to_send().expect("something is left");
    assert_eq!(left.fonsos, app.outbox.fonsos());
    assert_eq!(left.fonsos.len(), 1);
    assert!(left.computers.is_empty());

    app.mila(Place::At(studio()));
    let left = app.outbox.left_to_send().expect("something is left");
    assert!(left.fonsos.is_empty());
    assert_eq!(left.computers, [(ComputerId::new("studio"), 0)].into());

    let request = sent(&app.is_here("studio"));
    app.refuses(
        &request,
        "runner_refused",
        &crate::support::busy("concurrency_full", HOUR),
    );
    let left = app.outbox.left_to_send().expect("something is left");
    assert_eq!(left.computers, [(ComputerId::new("studio"), HOUR)].into());

    // The one behind it can't go before it, either.
    app.has_waiting("m2");
    assert_eq!(app.outbox.left_to_send(), Some(left));
    app.does(Event::Delete("m2".as_id()));
    app.waits(MINUTE);
    assert_eq!(app.wants(Event::Delete("m2".as_id())), done("m2"));

    let request = sent(&app.waits(HOUR));
    app.does(Event::Ended(
        request.number,
        Outcome::Answered(OK.to_owned()),
    ));
    assert_eq!(app.outbox.left_to_send(), None);
}

#[test]
fn a_mode_of_its_own_goes_along() {
    let mut app = App::at_studio();
    let to = To::Fonso {
        fonso: FonsoId::new("mila"),
        mode: Some(Mode::Queue),
    };
    let letter = app.letter("m1", to);
    let request = sent(&app.does(Event::Send(letter))[1..]);
    assert!(request.params.contains(r#""mode":"queue""#));
    assert_eq!(room().computer, request.computer);
}

/// iOS stops an app between asking for a request and sending it, and goes on with it days later.
#[test]
fn a_request_that_was_held_up_may_not_leave_any_more() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    assert!(app.outbox.may_dispatch(&first, app.now));
    app.loses_the_answer(&first);
    app.passes(5 * SECOND);
    let again = sent(&app.does(Event::Tick));
    assert!(app.outbox.may_dispatch(&again, app.now));
    assert!(!app.outbox.may_dispatch(&first, app.now), "it has ended");
    app.passes(5 * MINUTE);
    assert!(!app.outbox.may_dispatch(&again, app.now));
    app.passes(2 * DAY);
    assert!(!app.outbox.may_dispatch(&again, app.now));
}
