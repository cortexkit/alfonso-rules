//! A Fonso that moves, and messages that go along or stay.

use chat_outbox::{
    Action, Command, ComputerId, Event, FonsoId, Offers, Place, Record, Shows, Standing, State, To,
    WaitsFor, Why,
};

use crate::support::{
    App, AsId, DAY, HELD_ELSEWHERE, HOUR, MINUTE, MOVING, OK, SECOND, at, busy, done, id_in,
    laptop, queued, replied, sent, studio, to_mila, words,
};

fn mila_is_old() -> Action {
    Action::PlaceIsOld(FonsoId::new("mila"))
}

#[test]
fn messages_wait_through_a_ten_hour_move_and_two_restarts_and_keep_their_order() {
    let mut app = App::at_studio();
    app.mila(Place::Moving);
    for id in ["m1", "m2", "m3"] {
        app.has_waiting(id);
    }
    assert_eq!(app.waits(3 * HOUR), []);
    assert_eq!(app.starts_again(HOUR), []);
    assert_eq!(app.waits(2 * HOUR), []);
    assert_eq!(app.waits_for("m1"), WaitsFor::Place);
    assert_eq!(app.mila(Place::Moving), []);
    assert_eq!(app.waits(2 * HOUR), []);
    assert_eq!(app.starts_again(HOUR), []);
    assert_eq!(app.mila(Place::Moving), []);
    assert_eq!(app.waits(HOUR), []);
    assert_eq!(app.waits_for("m2"), WaitsFor::Move);
    app.is_here("laptop");
    let mut request = sent(&app.mila(Place::At(laptop())));
    for id in ["m1", "m2", "m3"] {
        assert_eq!(id_in(&request), id.as_id());
        assert_eq!(request.computer, ComputerId::new("laptop"));
        match &app.answers(&request, OK)[..] {
            [] => assert_eq!(id, "m3"),
            actions => request = sent(actions),
        }
    }
    assert_eq!(app.waits(HOUR), []);
}

#[test]
fn a_confirmed_move_still_allows_edit_and_delete_and_the_unsent_week_still_counts() {
    let mut app = App::at_studio();
    app.mila(Place::Moving);
    for id in ["edit", "delete", "leave"] {
        app.has_waiting(id);
    }
    assert_eq!(app.waits(10 * HOUR), []);
    for id in ["edit", "delete"] {
        assert_eq!(app.waits_for(id), WaitsFor::Move);
    }
    assert_eq!(app.wants(Event::Edit("edit".as_id())), done("edit"));
    assert_eq!(app.field, Some(words("edit")));
    assert_eq!(app.wants(Event::Delete("delete".as_id())), done("delete"));
    assert!(!app.is_there("edit") && !app.is_there("delete"));
    assert_eq!(app.waits(7 * DAY - 10 * HOUR), []);
    assert_eq!(app.why("leave"), Why::TooLong);
}

#[test]
fn a_computer_that_says_the_fonso_is_moving_is_asked_again() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, MOVING, "");
    app.has_waiting("m2");
    assert_eq!(app.waits(5 * SECOND - 1), []);
    let request = sent(&app.waits(1));
    app.refuses(&request, MOVING, "");
    app.waits(SECOND);
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);
    // The move is over, and the Fonso lives where it was.
    let request = sent(&app.waits(4 * SECOND));
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

/// The runner refuses a message to a chat that the Fonso has left for another harness, and will always do so.
#[test]
fn a_chat_that_was_left_is_not_asked_for_ever() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    // The app's list is older than the switch, and the news about it was lost.
    assert_eq!(app.refuses(&request, MOVING, ""), [mila_is_old()]);
    let request = sent(&app.waits(5 * SECOND));
    assert_eq!(app.refuses(&request, MOVING, ""), [mila_is_old()]);
    let request = sent(&app.mila(Place::At(at("studio", "claude", "ses_new"))));
    assert_eq!(id_in(&request), "m1".as_id());
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn thirty_minutes_after_a_confirmed_move_leaves_no_address_they_stop_together() {
    let mut app = App::at_studio();
    app.mila(Place::Moving);
    app.has_waiting("m1");
    app.waits(10 * HOUR);
    app.mila(Place::Unknown);
    app.waits(29 * MINUTE);
    app.has_waiting("m2");
    app.waits(MINUTE - 1);
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);
    app.waits(1);
    for id in ["m1", "m2"] {
        assert_eq!(app.why(id), Why::Moved);
        assert!(app.offers(id).send_again);
    }
}

#[test]
fn a_move_refusal_without_confirmation_stops_after_thirty_minutes() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, MOVING, "");
    let start = app.now.steady;
    while app.now.steady - start < 30 * MINUTE - 1 {
        // Not one whole pause at a time, because the first ones are shorter.
        let actions = app.waits(SECOND.min(start + 30 * MINUTE - 1 - app.now.steady));
        if actions.iter().any(|it| matches!(it, Action::Send(_))) {
            app.refuses(&sent(&actions), MOVING, "");
        }
    }
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);
    app.waits(1);
    assert_eq!(app.why("m1"), Why::Moved);
}

#[test]
fn an_unpaired_destination_stops_messages_at_once_even_after_hours_of_moving() {
    for span in [0, 10 * HOUR] {
        let mut app = App::at_studio();
        app.is_away("studio");
        app.mila(Place::Moving);
        app.has_waiting("m1");
        app.waits(span);
        assert_eq!(app.mila(Place::OutOfReach), []);
        app.has_waiting("m2");
        for id in ["m1", "m2"] {
            assert_eq!(app.why(id), Why::Moved);
            let offers = app.offers(id);
            assert!(offers.edit && offers.delete && !offers.send_again);
        }
        // The record remembers that a paired address is needed, even before the lists are read again.
        assert_eq!(app.starts_again(0), []);
        assert_eq!(app.mila(Place::Unknown), []);
        assert!(!app.offers("m1").send_again);
        app.is_here("laptop");
        assert_eq!(app.mila(Place::At(laptop())), []);
        assert_eq!(app.why("m1"), Why::Moved);
        assert!(app.offers("m1").send_again);
        let actions = app.wants_again("m1", "new");
        let request = sent(&actions[1..]);
        assert_eq!(request.computer, ComputerId::new("laptop"));
        assert_eq!(id_in(&request), "m1".as_id());
    }
}

#[test]
fn an_unpaired_destination_stops_an_uncertain_message_without_retrying() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    assert_eq!(app.mila(Place::OutOfReach), []);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let offers = app.offers("m1");
    assert!(offers.delete && !offers.edit && !offers.send_again);
    assert_eq!(app.waits(MINUTE), []);
}

/// Nothing reaches a Fonso in the archive, and that isn't over in half an hour.
#[test]
fn messages_to_an_archived_fonso_stop_at_once_and_their_words_stay() {
    let mut app = App::at_studio();
    app.is_away("studio");
    app.has_waiting("m1");
    app.mila(Place::Archived);
    app.has_waiting("m2");
    for id in ["m1", "m2"] {
        assert_eq!(app.why(id), Why::Archived);
        let offers = app.offers(id);
        assert!(offers.edit && offers.delete && !offers.send_again);
    }
    // One that may have arrived before says that, as long as its computer hasn't told more.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.mila(Place::Archived);
    app.waits(SECOND);
    assert!(matches!(app.state("m1"), State::OnItsWay));
    let request = sent(&app.waits(5 * SECOND));
    app.answers(&request, OK);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
}

#[test]
fn an_old_list_is_read_again_and_the_old_address_left_alone() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let request = app.sends("m1");
    let actions = app.refuses(&request, HELD_ELSEWHERE, r#"{"holder":"628c5a7a"}"#);
    assert_eq!(actions, [mila_is_old()]);
    // The list still says the same.
    assert_eq!(app.mila(Place::At(studio())), []);
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(MINUTE), []);
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);

    let request = sent(&app.mila(Place::At(laptop())));
    assert_eq!(request.computer, ComputerId::new("laptop"));
    // Nobody there has seen the id, so it stays.
    assert_eq!(id_in(&request), "m1".as_id());
}

#[test]
fn a_fonso_that_comes_back_gets_its_messages() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, HELD_ELSEWHERE, "");
    app.mila(Place::Moving);
    let request = sent(&app.mila(Place::At(studio())));
    assert_eq!(request.computer, ComputerId::new("studio"));
}

#[test]
fn a_message_that_may_have_arrived_stays_and_the_others_go_along() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let first = app.sends("m1");
    app.has_waiting("m2");
    // As long as its first answer can come, nothing overtakes it.
    assert_eq!(app.mila(Place::At(laptop())), []);
    let actions = app.loses_the_answer(&first);
    let second = sent(&actions);
    assert_eq!(id_in(&second), "m2".as_id());
    assert_eq!(second.computer, ComputerId::new("laptop"));

    let repeat = sent(&app.waits(5 * SECOND));
    assert_eq!(id_in(&repeat), "m1".as_id());
    assert_eq!(repeat.computer, ComputerId::new("studio"));
    // That the chat is gone says nothing about the first try.
    app.refuses(&repeat, HELD_ELSEWHERE, "");
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    assert!(!app.offers("m1").edit && !app.offers("m1").send_again);
}

#[test]
fn a_first_try_that_surely_did_not_run_goes_along_before_the_others() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let first = app.sends("m1");
    app.has_waiting("m2");
    app.mila(Place::At(laptop()));
    // The list was faster than the answer, so it's no news.
    let request = sent(&app.refuses(&first, HELD_ELSEWHERE, ""));
    assert_eq!(id_in(&request), "m1".as_id());
    assert_eq!(request.computer, ComputerId::new("laptop"));
}

#[test]
fn a_message_that_may_have_arrived_counts_as_arrived_at_the_new_place() {
    for shown in [true, false] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.loses_the_answer(&request);
        app.is_away("studio");
        app.mila(Place::At(laptop()));
        let shows = if shown { Shows::Arrived } else { queued() };
        app.is_shown_by(laptop(), &[("m1", shows)]);
        if shown {
            assert!(!app.is_there("m1"));
        } else {
            assert_eq!(app.state("m1"), State::Taken { awaits: None });
        }
    }
}

#[test]
fn a_refusal_of_the_old_computer_does_not_hold_at_the_new_one() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let request = app.sends("m1");
    let limit = busy("account_limit_exhausted", 3 * HOUR);
    app.refuses(&request, "runner_refused", &limit);
    let request = sent(&app.mila(Place::At(laptop())));
    app.refuses(&request, "runner_refused", &busy("concurrency_full", 0));
    app.waits(9 * SECOND);
    let WaitsFor::Refusal { next, until, .. } = app.waits_for("m1") else {
        panic!("it was refused");
    };
    assert_eq!(next, None);
    assert_eq!(until, Some(app.now.real - 9 * SECOND + 10 * MINUTE));
}

#[test]
fn a_chat_with_a_fixed_address_does_not_wait_for_a_new_one() {
    let mut app = App::at_studio();
    let chat = at("studio", "broca", "ses_worker");
    let letter = app.letter("m1", To::Chat { chat, mode: None });
    let request = sent(&app.does(Event::Send(letter))[1..]);
    assert_eq!(app.refuses(&request, HELD_ELSEWHERE, ""), []);
    assert_eq!(app.why("m1"), Why::Moved);
    let edit_or_delete = Offers {
        edit: true,
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), edit_or_delete);
}

#[test]
fn after_a_start_nothing_stops_before_the_app_knows_the_place() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let request = app.sends("m1");
    app.refuses(&request, MOVING, "");
    app.starts_again(2 * HOUR);
    app.waits(HOUR);
    assert_eq!(app.waits_for("m1"), WaitsFor::Place);
    app.mila(Place::At(laptop()));
    sent(&app.is_here("laptop"));
}

#[test]
fn only_fresh_news_starts_a_count_after_restarting_during_a_confirmed_move() {
    let mut app = App::at_studio();
    app.mila(Place::Moving);
    app.has_waiting("m1");
    app.starts_again(HOUR);
    app.waits(2 * HOUR);
    assert_eq!(app.waits_for("m1"), WaitsFor::Place);
    app.mila(Place::Unknown);
    app.waits(10 * MINUTE);
    app.starts_again(10 * MINUTE);
    app.mila(Place::Unknown);
    app.waits(10 * MINUTE - 1);
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);
    app.waits(1);
    assert_eq!(app.why("m1"), Why::Moved);
}

#[test]
fn a_legacy_record_keeps_its_move_deadline() {
    let mut app = App::new();
    let line = include_str!("../../fixtures/records-1.jsonl")
        .lines()
        .next()
        .unwrap();
    let mut record: serde_json::Value = serde_json::from_str(line).unwrap();
    // The fixture's try may have left. Here only the old move deadline should count.
    record["message"]["step"]["waiting"]["left"] = serde_json::Value::Null;
    let mut bytes = vec![1];
    serde_json::to_writer(&mut bytes, &record).unwrap();
    app.disk.insert("m1".as_id(), Record::new(bytes));
    assert_eq!(app.starts_again(20 * MINUTE), []);
    app.mila(Place::Unknown);
    app.waits(10 * MINUTE - 1);
    assert_eq!(app.waits_for("m1"), WaitsFor::Move);
    app.waits(1);
    assert_eq!(app.why("m1"), Why::Moved);
}

#[test]
fn a_computer_that_is_not_paired_any_more_stops_its_messages() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let request = app.sends("m2");
    app.loses_the_answer(&request);
    app.has_waiting("m3");
    let studio_is_gone = Event::Computer(ComputerId::new("studio"), Standing::NotPaired);
    app.does(studio_is_gone);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
    assert_eq!(app.why("m2"), Why::MayHaveArrived);
    assert_eq!(app.why("m3"), Why::NotPaired);
    assert!(!app.offers("m3").send_again && app.offers("m3").edit);

    // The Fonso is at another computer now, so it could go.
    app.mila(Place::At(laptop()));
    assert!(app.offers("m3").send_again);
    app.is_here("laptop");
    let actions = app.wants_again("m3", "n3");
    assert_eq!(actions[0], replied("m3", Command::SendAgain, done("m3")));
    assert_eq!(sent(&actions[1..]).computer, ComputerId::new("laptop"));
}

#[test]
fn an_app_that_asks_sends_nothing_to_another_computer_by_itself() {
    let mut app = App::that_asks();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    app.has_waiting("m2");
    app.is_here("laptop");
    // Another chat on the same computer needs no yes.
    app.mila(Place::At(at("studio", "claude", "ses_new")));
    app.waits(MINUTE);
    assert_eq!(
        app.waits_for("m1"),
        WaitsFor::Computer(ComputerId::new("studio"))
    );

    assert_eq!(app.mila(Place::At(laptop())), []);
    let asks = WaitsFor::Agreement(ComputerId::new("laptop"));
    for id in ["m1", "m2"] {
        assert_eq!(app.waits_for(id), asks);
        assert!(app.offers(id).agree && !app.offers(id).try_now);
    }
    assert_eq!(app.outbox.left_to_send(), None);

    // Each message has to be agreed to, and the order stays.
    let actions = app.does(Event::Agree("m2".as_id()));
    assert_eq!(actions, [replied("m2", Command::Agree, done("m2"))]);
    let actions = app.does(Event::Agree("m1".as_id()));
    let request = sent(&actions[1..]);
    assert_eq!(id_in(&request), "m1".as_id());
    let request = sent(&app.answers(&request, OK));
    assert_eq!(id_in(&request), "m2".as_id());
}

#[test]
fn an_app_that_asks_counts_send_again_as_a_yes() {
    let mut app = App::that_asks();
    app.mila(Place::At(studio()));
    app.is_here("studio");
    app.is_here("laptop");
    let request = app.sends("m1");
    app.refuses(&request, "not_found", "");
    app.mila(Place::At(laptop()));
    let actions = app.wants_again("m1", "n1");
    assert_eq!(sent(&actions[1..]).computer, ComputerId::new("laptop"));
}

#[test]
fn after_the_end_of_the_app_it_still_knows_what_was_agreed() {
    let mut app = App::that_asks();
    app.mila(Place::At(studio()));
    app.has_waiting("m1");
    app.waits(HOUR);
    app.starts_again(HOUR);
    app.is_here("laptop");
    assert_eq!(app.mila(Place::At(laptop())), []);
    app.waits(MINUTE);
    let asks = WaitsFor::Agreement(ComputerId::new("laptop"));
    assert_eq!(app.waits_for("m1"), asks);
    let letter = app.letter("m2", to_mila());
    // This one was written for the new place, but behind the other one it has to wait.
    assert_eq!(app.does(Event::Send(letter)).len(), 1);
}
