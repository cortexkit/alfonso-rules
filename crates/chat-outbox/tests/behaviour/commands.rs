//! What the person does with a message: each command has one answer, and is done only when it's stored.

use chat_outbox::{Action, Answer, Change, Command, Event, NotRun, Place, State, Why};

use crate::support::{
    App, AsId, HELD_ELSEWHERE, HOUR, MINUTE, SECOND, done, id_in, replied, sent, studio,
    to_a_post_of_the_room, words,
};

const NOT_DELIVERED: &str =
    r#"{"code":"not_delivered","ok":false,"reason":"handover_failed","terminal":true}"#;

impl App {
    /// A message that waits for its computer, with its line under it.
    fn shows_waiting(id: &str) -> Self {
        let mut app = Self::new();
        app.mila(Place::At(studio()));
        app.has_waiting(id);
        app.waits(MINUTE);
        app
    }

    /// A message that has stopped, and that keeps its id or not.
    fn has_stopped(&mut self, id: &str, keeps_its_id: bool) {
        let request = self.sends(id);
        if keeps_its_id {
            self.refuses(&request, "task_paused", "");
        } else {
            self.answers(&request, NOT_DELIVERED);
        }
        assert!(self.offers(id).send_again);
    }

    fn written(&mut self, event: Event) -> chat_outbox::Write {
        match &self.handles(event)[..] {
            [Action::Write(write), rest @ ..] => {
                let is_change = |action: &Action| matches!(action, Action::Changed(_));
                assert!(rest.iter().all(is_change), "{rest:?}");
                write.clone()
            }
            other => panic!("it doesn't write first: {other:?}"),
        }
    }
}

#[test]
fn edit_gives_the_words_back_in_the_same_write() {
    let mut app = App::shows_waiting("m1");
    let write = app.written(Event::Edit("m1".as_id()));
    let [Change::HandBack { id, text, .. }] = &write.changes[..] else {
        panic!("the words: {write:?}");
    };
    assert_eq!((id, text.as_ref()), (&"m1".as_id(), &words("m1")[..]));
    // Until it's stored, the message is there, and nothing is offered. It doesn't go either.
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    assert_eq!(app.offers("m1"), chat_outbox::Offers::default());
    assert_eq!(app.is_here("studio"), []);
    let number = write.number;
    app.puts(write);
    let actions = app.does(Event::Stored(number));
    assert_eq!(actions, [replied("m1", Command::Edit, done("m1"))]);
    assert!(!app.is_there("m1"));
    // The words are in the field now, and nowhere else.
    assert_eq!(app.wants(Event::Edit("m1".as_id())), Answer::Gone);
}

/// The person has chosen whom they answer and that it's urgent for these words. In the field they'd have to do it once more, and wouldn't
/// know that.
#[test]
fn edit_gives_back_what_was_chosen_for_a_post() {
    let mut app = App::new();
    let letter = app.letter("p1", to_a_post_of_the_room());
    assert_eq!(
        app.does(Event::Send(letter)),
        [replied("p1", Command::Send, done("p1"))]
    );
    app.waits(MINUTE);
    let write = app.written(Event::Edit("p1".as_id()));
    let [Change::HandBack { to, .. }] = &write.changes[..] else {
        panic!("the words: {write:?}");
    };
    assert_eq!(*to, to_a_post_of_the_room());
}

#[test]
fn a_command_that_cannot_be_stored_changes_nothing() {
    let mut app = App::shows_waiting("m1");
    let before = app.message("m1").clone();
    app.disk_fails = true;
    assert_eq!(app.wants(Event::Delete("m1".as_id())), Answer::NotStored);
    assert_eq!(app.message("m1"), &before);
    assert_eq!(app.wants(Event::Edit("m1".as_id())), Answer::NotStored);
    assert_eq!(app.message("m1"), &before);
    app.disk_fails = false;
    app.waits(5 * SECOND);
    let request = sent(&app.is_here("studio"));
    assert_eq!(id_in(&request), "m1".as_id());

    for keeps_its_id in [true, false] {
        let mut app = App::at_studio();
        app.has_stopped("m1", keeps_its_id);
        let before = app.message("m1").clone();
        app.disk_fails = true;
        let again = Event::SendAgain {
            id: "m1".as_id(),
            new_id: "n1".as_id(),
        };
        assert_eq!(app.wants(again.clone()), Answer::NotStored);
        assert_eq!(app.message("m1"), &before);
        assert!(!app.is_there("n1"));
        app.disk_fails = false;
        sent(&app.does(again)[1..]);
    }
}

#[test]
fn while_a_message_is_being_deleted_the_next_one_waits() {
    let mut app = App::shows_waiting("m1");
    app.has_waiting("m2");
    let write = app.written(Event::Delete("m1".as_id()));
    // If the storage fails now, the first one is still the first.
    assert_eq!(app.is_here("studio"), []);
    let actions = app.does(Event::NotStored(write.number));
    assert_eq!(actions, [replied("m1", Command::Delete, Answer::NotStored)]);
    let request = sent(&app.waits(5 * SECOND));
    assert_eq!(id_in(&request), "m1".as_id());
}

#[test]
fn nothing_can_be_done_with_a_message_on_its_way() {
    let mut app = App::at_studio();
    app.sends("m1");
    app.waits(MINUTE);
    let id = || "m1".as_id();
    for event in [
        Event::Edit(id()),
        Event::Delete(id()),
        Event::TryNow(id()),
        Event::Agree(id()),
    ] {
        assert_eq!(app.wants(event), Answer::NotNow);
    }
    assert_eq!(app.wants(Event::Edit("m9".as_id())), Answer::Gone);
    assert_eq!(app.wants(Event::TryNow("m9".as_id())), Answer::Gone);
    // Whoever deletes something that isn't there has what they want.
    assert_eq!(app.wants(Event::Delete("m9".as_id())), done("m9"));
}

#[test]
fn edit_is_not_offered_while_a_try_may_have_arrived() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.is_away("studio");
    app.waits(MINUTE);
    let offers = app.offers("m1");
    assert!(!offers.edit && offers.try_now && offers.delete);
    assert_eq!(app.wants(Event::Edit("m1".as_id())), Answer::NotNow);
}

#[test]
fn send_again_goes_to_the_end_of_the_line() {
    let mut app = App::at_studio();
    app.has_stopped("m1", true);
    let second = app.sends("m2");
    app.has_waiting("m3");
    let actions = app.wants_again("m1", "n1");
    assert_eq!(actions, [replied("m1", Command::SendAgain, done("m1"))]);
    let third = sent(&app.answers(&second, crate::support::OK));
    assert_eq!(id_in(&third), "m3".as_id());
    let last = sent(&app.answers(&third, crate::support::OK));
    assert_eq!(id_in(&last), "m1".as_id());
}

#[test]
fn a_new_id_and_the_end_of_the_old_one_are_one_write() {
    let mut app = App::at_studio();
    app.has_stopped("m1", false);
    let event = Event::SendAgain {
        id: "m1".as_id(),
        new_id: "n1".as_id(),
    };
    let write = app.written(event.clone());
    let changes: Vec<_> = write.changes.iter().map(Change::id).collect();
    assert_eq!(changes, [&"m1".as_id(), &"n1".as_id()]);
    assert!(!app.is_there("n1"));
    // The same command once more gets the same answer, now and later.
    assert_eq!(app.handles(event.clone()), []);
    let number = write.number;
    app.puts(write);
    let actions = app.does(Event::Stored(number));
    let answer = replied("m1", Command::SendAgain, done("n1"));
    assert_eq!(actions[..2], [answer.clone(), answer.clone()]);
    sent(&actions[2..]);
    assert_eq!(app.does(event), [answer]);
}

#[test]
fn the_end_of_an_id_waits_for_a_write_that_is_still_open() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    // The end of the message is still being written when the person presses.
    let body = chat_outbox::Outcome::Answered(NOT_DELIVERED.to_owned());
    let open = app.written(Event::Ended(request.number, body));
    let event = Event::SendAgain {
        id: "m1".as_id(),
        new_id: "n1".as_id(),
    };
    let is_write = |action: &Action| matches!(action, Action::Write(_));
    assert!(!app.handles(event).iter().any(is_write));
    let number = open.number;
    app.puts(open);
    let write = app.written(Event::Stored(number));
    assert_eq!(write.changes.len(), 2);
}

#[test]
fn a_new_id_has_to_be_new() {
    let mut app = App::at_studio();
    app.has_taken("m0");
    app.has_stopped("m1", false);
    let again = |new_id: &str| Event::SendAgain {
        id: "m1".as_id(),
        new_id: new_id.as_id(),
    };
    assert_eq!(app.wants(again("m0")), Answer::IdInUse);
    assert_eq!(app.wants(again("m1")), Answer::IdInUse);
    assert_eq!(app.wants(again("")), Answer::BadId);
    assert!(matches!(app.why("m1"), Why::NotDelivered(_)));
}

#[test]
fn a_code_that_is_not_known_stops_the_message_and_goes_to_the_log() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let actions = app.refuses(&request, "a_later_code", "");
    let Action::UnknownCode { code, service, .. } = &actions[0] else {
        panic!("for the log: {actions:?}");
    };
    assert_eq!((&code[..], *service), ("a_later_code", "occipital"));
    assert_eq!(app.why("m1"), Why::Unknown);
    let offers = app.offers("m1");
    assert!(!offers.send_again && offers.edit && offers.delete);
}

#[test]
fn try_now_does_not_wait_for_the_five_seconds() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    for _ in 0..3 {
        app.did_not_run(&request, NotRun::NotReady);
        request = sent(&app.waits(5 * SECOND));
    }
    app.did_not_run(&request, NotRun::NotReady);
    let actions = app.does(Event::TryNow("m1".as_id()));
    assert_eq!(actions[0], replied("m1", Command::TryNow, done("m1")));
    sent(&actions[1..]);
}

#[test]
fn the_same_id_is_still_good_after_a_refusal_that_came_as_an_error() {
    for (code, why) in [
        ("not_found", Why::ChatNotRunning),
        ("task_paused", Why::Paused),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.refuses(&request, code, "");
        assert_eq!(app.why("m1"), why);
        let actions = app.wants_again("m1", "n1");
        assert_eq!(id_in(&sent(&actions[1..])), "m1".as_id());
    }
}

#[test]
fn a_stopped_message_can_be_deleted_and_is_gone_for_good() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, HELD_ELSEWHERE, r#"{"archive":"1111"}"#);
    assert_eq!(app.why("m1"), Why::Archived);
    assert_eq!(app.wants(Event::Delete("m1".as_id())), done("m1"));
    app.starts_again(HOUR);
    assert!(!app.is_there("m1"));
}

#[test]
fn a_message_keeps_the_id_that_it_began_with() {
    for (keeps_its_id, id) in [(true, "m1"), (false, "n1")] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        if keeps_its_id {
            app.refuses(&request, "task_paused", "");
        } else {
            app.answers(&request, NOT_DELIVERED);
        }
        app.wants_again("m1", "n1");
        app.starts_again(MINUTE);
        let message = app.message(id);
        assert_eq!(message.first_id, "m1".as_id(), "the same row of the page");
    }
}
