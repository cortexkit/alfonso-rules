//! What comes after "taken": the chat shows the message, or says that it never arrived.

use chat_outbox::{
    Action, Awaits, Change, ChatShows, Event, FileId, FileOrder, FilesSay, ForNow, Offers, Outcome,
    Part, PostState, RetryModel, Room, RoomShows, Shows, Standing, State, Unsent, WaitingPost,
    WaitingPosts, Why,
};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, SECOND, done, guarded, id_in, laptop, queued, replied,
    retry_accepted, room, sent, studio, to_mila, to_the_room, words,
};

fn unsent(reason: &str) -> Shows {
    Shows::Refused(Unsent {
        reason: Some(reason.to_owned()),
        ..Unsent::default()
    })
}

#[test]
fn the_words_stay_until_the_fonso_has_the_message() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.shows(&[("another", Shows::Arrived)]);
    app.waits(DAY);
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
    assert_eq!(app.offers("m1"), Offers::default());
    app.shows(&[("m1", queued())]);
    assert!(app.is_there("m1"));
    app.shows(&[("m1", Shows::Arrived)]);
    assert!(!app.is_there("m1"));
}

/// It has run, and its answer is too long for the phone. A second one under the same id would get the same answer.
#[test]
fn a_message_whose_answer_was_left_out_rests_until_the_chat_shows_it() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.does(Event::Ended(request.number, Outcome::LeftOut));
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let only_delete = Offers {
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), only_delete);
    // What comes behind it doesn't wait for it, and nothing goes a second time.
    app.sends("m2");
    app.starts_again(HOUR);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    // The chat is asked for it there.
    assert_eq!(app.message("m1").went_to, Some(studio()));
    app.shows(&[("m1", Shows::Arrived)]);
    assert!(!app.is_there("m1"));

    // It had ended with an error, so the chat has never seen it. Only then can the person send it again.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.does(Event::Ended(request.number, Outcome::LeftOut));
    app.shows(&[("m1", Shows::NeverSeen)]);
    assert_eq!(app.why("m1"), Why::NotDelivered(None));
    assert!(app.offers("m1").send_again);
}

#[test]
fn a_message_that_was_taken_back_goes_wherever_it_stands() {
    let unsent = unsent("runner_unavailable");
    for before in [None, Some(queued()), Some(unsent), Some(Shows::Unknown)] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        if let Some(shows) = before {
            app.shows(&[("m1", shows)]);
        }
        assert!(app.is_there("m1"));
        app.shows(&[("m1", Shows::TakenBack)]);
        assert!(!app.is_there("m1"));
    }
}

#[test]
fn a_refused_message_that_was_taken_back_while_the_app_was_closed_goes_when_it_asks() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    assert_eq!(app.message("m1").went_to, Some(studio()));
    app.shows(&[("m1", unsent("runner_unavailable"))]);
    app.starts_again(DAY);
    // That's what the caller asks for it by.
    assert_eq!(app.message("m1").went_to, Some(studio()));
    app.shows(&[("m1", Shows::NeverSeen)]);
    assert!(app.is_there("m1"), "the words of a refused message stay");
    app.shows(&[("m1", Shows::TakenBack)]);
    assert!(!app.is_there("m1"));

    // One that surely never left is known to nobody.
    let mut app = App::at_studio();
    let request = app.sends("m2");
    assert_eq!(app.message("m2").went_to, None);
    app.refuses(&request, "task_paused", "");
    assert_eq!(app.message("m2").went_to, None);
}

#[test]
fn a_taken_message_that_its_chat_has_never_seen_is_let_go() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    // Another chat can't know what this one was given.
    app.is_shown_by(crate::support::laptop(), &[("m1", Shows::NeverSeen)]);
    assert!(app.is_there("m1"));
    app.shows(&[("m1", Shows::NeverSeen)]);
    assert!(!app.is_there("m1"));
}

/// The old place doesn't have the chat any more, and the new one doesn't know what the old one had taken. So nobody can be asked.
#[test]
fn a_taken_message_whose_fonso_has_moved_may_have_arrived() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let laptop = crate::support::laptop();
    app.mila(chat_outbox::Place::At(laptop.clone()));
    assert_eq!(app.message("m1").went_to, Some(studio()));
    app.is_shown_by(laptop.clone(), &[("m1", Shows::NeverSeen)]);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let offers = app.offers("m1");
    assert!(offers.delete && !offers.send_again && !offers.edit);
    // To hear it once more says no more: it was the old place that had it.
    app.is_shown_by(laptop.clone(), &[("m1", Shows::NeverSeen)]);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    // It has come along after all.
    app.is_shown_by(laptop.clone(), &[("m1", queued())]);
    assert!(matches!(app.state("m1"), State::Taken { .. }));
    app.is_shown_by(laptop, &[("m1", Shows::Arrived)]);
    assert!(!app.is_there("m1"));
}

#[test]
fn a_message_on_its_way_doesnt_care_that_it_was_never_seen() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.shows(&[("m1", Shows::NeverSeen)]);
    assert_eq!(app.state("m1"), State::OnItsWay);
    // The answer gets lost. Within its 47 hours it goes again by itself, whatever the chat says.
    app.loses_the_answer(&request);
    app.shows(&[("m1", Shows::NeverSeen)]);
    let again = sent(&app.waits(5 * SECOND));
    assert_eq!(id_in(&again), "m1".as_id());
}

#[test]
fn one_that_may_have_arrived_goes_again_once_its_computer_has_never_seen_it() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.is_away("studio");
    app.waits(48 * HOUR);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    app.starts_again(HOUR);
    app.is_here("studio");
    app.mila(chat_outbox::Place::At(studio()));

    app.is_shown_by(crate::support::laptop(), &[("m1", Shows::NeverSeen)]);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let actions = app.shows(&[("m1", Shows::NeverSeen)]);
    assert_eq!(app.why("m1"), Why::NotDelivered(None));
    assert_eq!(actions, [], "it doesn't go by itself");
    let offers = app.offers("m1");
    assert!(offers.send_again && offers.edit && offers.delete);
    let actions = app.wants_again("m1", "n1");
    assert_eq!(id_in(&sent(&actions[1..])), "m1".as_id());
}

#[test]
fn without_any_chat_the_words_stay_for_thirty_days() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.waits(30 * DAY - 1);
    assert!(app.is_there("m1"));
    app.waits(MINUTE * 6);
    assert!(!app.is_there("m1"));
    assert!(app.disk.is_empty());
}

#[test]
fn a_taken_message_can_still_stop_and_goes_again_through_the_guard() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let entry = [("m1", unsent("runner_unavailable"))];
    app.shows(&entry);
    app.offers_retry_at(studio());
    let why = Why::NotDelivered(Some("runner_unavailable".to_owned()));
    assert_eq!(app.why("m1"), why);
    let all_but_try_now = Offers {
        send_again: true,
        edit: true,
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), all_but_try_now);
    let writes = app.writes;
    // The list says it for two days, each time it's read.
    app.shows(&entry);
    assert_eq!(app.writes, writes);

    let request = guarded(&app.wants_again("m1", "n1"), "m1", "n1");
    let actions = app.answers(&request, &retry_accepted("n1"));
    assert_eq!(
        actions[0],
        replied("m1", chat_outbox::Command::SendAgain, done("n1"))
    );
    assert!(!app.is_there("m1"));
    assert_eq!(app.message("n1").text.as_ref(), words("m1"));
    // The old id in the list says nothing about the new message.
    app.shows(&entry);
    assert_eq!(app.state("n1"), State::Taken { awaits: None });
    assert_eq!(app.writes, writes + 3);
}

#[test]
fn an_account_counts_its_time_from_the_end_of_the_message() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let ended = app.now.real;
    app.waits(MINUTE);
    let state = Shows::Refused(Unsent {
        reason: Some("error".to_owned()),
        runner_code: Some("account_limit_exhausted".to_owned()),
        retry_after: Some(2 * MINUTE),
        ended_at: Some(ended),
        ..Unsent::default()
    });
    app.shows(&[("m1", state.clone())]);
    let why = Why::Refused {
        by: ForNow::AccountLimit,
        until: Some(ended + 2 * MINUTE),
    };
    assert_eq!(app.why("m1"), why);
    assert!(!app.offers("m1").send_again);
    app.does(Event::RetryOffer {
        chat: studio(),
        model: Some(RetryModel {
            provider: "provider".into(),
            model: "model".into(),
            variant: None,
            service_tier: None,
        }),
    });
    app.waits(MINUTE - 1);
    assert!(!app.offers("m1").send_again && app.offers("m1").edit);
    app.waits(1);
    assert!(app.offers("m1").send_again);

    // The computer's clock is a day ahead. Nobody has to wait for that.
    app.has_taken("m2");
    app.now.real -= DAY;
    app.shows(&[("m2", state)]);
    app.waits(2 * MINUTE);
    assert!(app.offers("m2").send_again);
}

#[test]
fn an_unknown_one_is_never_sent_again_not_even_by_the_person() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.shows(&[("m1", Shows::Unknown)]);
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let only_delete = Offers {
        delete: true,
        ..Offers::default()
    };
    assert_eq!(app.offers("m1"), only_delete);
    assert_eq!(
        app.wants(Event::SendAgain {
            id: "m1".as_id(),
            new_id: "n1".as_id()
        }),
        chat_outbox::Answer::NotNow
    );
    // But the chat can find it after all.
    app.shows(&[("m1", Shows::Arrived)]);
    assert!(!app.is_there("m1"));
}

#[test]
fn a_list_settles_every_doubt() {
    for (state, is_there) in [(queued(), true), (unsent("handover_failed"), true)] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.loses_the_answer(&request);
        app.is_away("studio");
        app.waits(48 * HOUR);
        assert_eq!(app.why("m1"), Why::MayHaveArrived);
        app.shows(&[("m1", state.clone())]);
        assert_eq!(app.is_there("m1"), is_there);
        match state {
            Shows::Waits { .. } => {
                assert_eq!(app.state("m1"), State::Taken { awaits: None });
            }
            _ => {
                assert!(!app.offers("m1").send_again && app.offers("m1").edit);
                app.is_here("studio");
                app.offers_retry_at(studio());
                assert!(app.offers("m1").send_again);
            }
        }
    }
}

#[test]
fn the_list_and_receipt_settle_a_send_only_once() {
    let id = "m1".as_id();
    let file = FileId::new("f1");
    let awaits = Awaits {
        party: "runner".to_owned(),
        reason: "runner_restart".to_owned(),
        since: Some(7),
        ..Awaits::default()
    };
    let waiting = Shows::Waits {
        awaits: Some(awaits.clone()),
    };
    for (list_first, listed) in [
        (true, waiting.clone()),
        (false, waiting),
        (true, Shows::Arrived),
    ] {
        let mut app = App::at_studio();
        let mut letter = app.letter("m1", to_mila());
        letter.files.push(file.clone());
        app.does(Event::Send(letter));
        let request = sent(&app.does(Event::Files {
            id: id.clone(),
            to: studio(),
            says: FilesSay::Ready(vec![Part::Attachment {
                id: "up1".to_owned(),
                name: "photo.jpg".to_owned(),
                mime: "image/jpeg".to_owned(),
            }]),
        }));
        assert_eq!(app.state("m1"), State::OnItsWay);

        let arrived = listed == Shows::Arrived;
        let list = Event::ChatShows(ChatShows {
            chat: studio(),
            messages: vec![(id.clone(), listed)],
        });
        let receipt = Event::Ended(
            request.number,
            Outcome::Answered(r#"{"ok":true,"clientMessageId":"m1"}"#.to_owned()),
        );
        let (first, second) = if list_first {
            (list, receipt)
        } else {
            (receipt, list)
        };
        let actions = app.handles(first);
        let [Action::Write(write), Action::Changed(changed)] = &actions[..] else {
            panic!("the first proof settles the message: {actions:?}");
        };
        assert_eq!(changed, &id);
        if arrived {
            assert!(matches!(&write.changes[..], [Change::Bare { id: bare, .. }] if bare == &id));
            assert!(!app.is_there("m1"));
        } else {
            assert!(matches!(&write.changes[..], [Change::Keep { id: kept, .. }] if kept == &id));
            assert_eq!(
                app.state("m1"),
                State::Taken {
                    awaits: list_first.then(|| awaits.clone())
                }
            );
        }

        // The second proof can add the list's wait, but must not settle or send the letter again.
        let actions = app.handles(second);
        if list_first {
            assert_eq!(actions, []);
        } else {
            assert_eq!(actions, [Action::Changed(id.clone())]);
        }
        app.puts(write.clone());
        let actions = app.does(Event::Stored(write.number));
        if arrived {
            assert_eq!(
                actions,
                [Action::Files(FileOrder::Free {
                    id: id.clone(),
                    may_be_used: true
                })]
            );
            assert!(!app.is_there("m1"));
        } else {
            assert_eq!(actions, []);
            assert_eq!(
                app.state("m1"),
                State::Taken {
                    awaits: Some(awaits.clone())
                }
            );
            assert_eq!(app.message("m1").files, std::slice::from_ref(&file));
        }
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(app.waits(MINUTE), []);
    }
}

#[test]
fn what_the_computer_waits_for_is_shown_and_goes_again() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let awaits = Awaits {
        party: "runner".to_owned(),
        reason: "runner_restart".to_owned(),
        since: Some(7),
        ..Awaits::default()
    };
    let state = Shows::Waits {
        awaits: Some(awaits.clone()),
    };
    let writes = app.writes;
    app.shows(&[("m1", state)]);
    let shown = State::Taken {
        awaits: Some(awaits),
    };
    assert_eq!(app.state("m1"), shown);
    assert_eq!(app.offers("m1"), Offers::default());
    app.shows(&[("m1", queued())]);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
    assert_eq!(app.writes, writes);
}

#[test]
fn a_post_stays_until_its_event_is_shown() {
    let mut app = App::at_studio();
    let letter = app.letter("p1", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    app.answers(
        &request,
        r#"{"result":{"eventId":"ev:1","roomId":"rm_release","state":"committed"}}"#,
    );
    let shows = |events: &[&str], entries: Vec<WaitingPost>| {
        Event::RoomShows(RoomShows {
            room: room(),
            events: events.iter().map(|&event| event.to_owned()).collect(),
            posts: Vec::new(),
            oldest: None,
            waiting: Some(WaitingPosts {
                is_whole: true,
                entries,
            }),
        })
    };
    app.does(shows(&["ev:0"], Vec::new()));
    assert!(app.is_there("p1"));
    app.does(shows(&["ev:0", "ev:1"], Vec::new()));
    assert!(!app.is_there("p1"));

    // The answer was lost, but the room lists it, and so it's known under which event it will come.
    let letter = app.letter("p2", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    app.loses_the_answer(&request);
    let entry = |state| WaitingPost {
        id: "p2".as_id(),
        event: Some("ev:2".to_owned()),
        state,
    };
    let waiting = Some("unreachable".to_owned());
    app.does(shows(&[], vec![entry(PostState::Sending { waiting })]));
    let State::Taken {
        awaits: Some(awaits),
    } = app.state("p2")
    else {
        panic!("it was taken");
    };
    assert_eq!(awaits.party, chat_outbox::ROOMS_HUB);
    assert_eq!(awaits.reason, "unreachable");
    app.does(shows(
        &["ev:2"],
        vec![entry(PostState::Sending { waiting: None })],
    ));
    assert!(!app.is_there("p2"));
}

/// The room is shared, and the computer that has got the post can't be reached any more.
#[test]
fn another_computer_of_the_room_shows_what_became_of_a_post() {
    let shows = |of: Room, posts: &[&str]| {
        Event::RoomShows(RoomShows {
            room: of,
            events: vec!["ev:7".to_owned()],
            posts: posts.iter().map(|post| post.as_id()).collect(),
            oldest: None,
            waiting: None,
        })
    };
    let on_laptop = |room: &str| Room {
        computer: laptop().computer,
        room: room.to_owned(),
    };
    for (standing, why) in [
        (Standing::Away, None),
        (Standing::NotPaired, Some(Why::MayHaveArrived)),
    ] {
        let mut app = App::at_studio();
        app.is_here("laptop");
        let letter = app.letter("p1", to_the_room());
        let request = sent(&app.does(Event::Send(letter))[1..]);
        app.loses_the_answer(&request);
        app.does(Event::Computer(studio().computer, standing));
        assert_eq!(
            why.is_some(),
            matches!(app.state("p1"), State::Stopped { .. })
        );
        // The posts of others, and the same id in another room, say nothing about it.
        app.does(shows(on_laptop("rm_release"), &["p0"]));
        app.does(shows(on_laptop("rm_other"), &["p1"]));
        assert!(app.is_there("p1"));
        app.does(shows(on_laptop("rm_release"), &["p0", "p1"]));
        assert!(!app.is_there("p1"));
        // It isn't there after a new start either, and never goes again.
        app.starts_again(MINUTE);
        app.is_here("studio");
        app.is_here("laptop");
        let actions = app.waits(HOUR);
        assert!(
            !actions
                .iter()
                .any(|action| matches!(action, Action::Send(_)))
        );
        assert!(!app.is_there("p1"));
    }
}

#[test]
fn a_post_that_the_room_refuses_later_goes_again_as_a_new_one() {
    let mut app = App::at_studio();
    let letter = app.letter("p1", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    app.answers(
        &request,
        r#"{"eventId":"ev:1","roomId":"rm_release","state":"sending"}"#,
    );
    let reason = Some("rate_limited".to_owned());
    app.does(Event::RoomShows(RoomShows {
        room: room(),
        events: Vec::new(),
        posts: Vec::new(),
        oldest: None,
        waiting: Some(WaitingPosts {
            is_whole: true,
            entries: vec![WaitingPost {
                id: "p1".as_id(),
                event: Some("ev:1".to_owned()),
                state: PostState::Rejected {
                    reason: reason.clone(),
                },
            }],
        }),
    }));
    assert_eq!(app.why("p1"), Why::NotDelivered(reason));
    let actions = app.wants_again("p1", "p2");
    assert_eq!(id_in(&sent(&actions[1..])), "p2".as_id());
}

#[test]
fn an_entry_says_how_its_message_stands() {
    let read = |state: &str, content: serde_json::Value| {
        Shows::read(state, content.as_object().expect("an object"))
    };
    let nothing = || serde_json::json!({});
    assert_eq!(read("", nothing()), Shows::Arrived);
    assert_eq!(read("settled", nothing()), Shows::Arrived);
    assert_eq!(read("unknown", nothing()), Shows::Unknown);
    assert_eq!(read("withdrawn", nothing()), Shows::TakenBack);
    // What can't be read costs only itself.
    assert_eq!(read("waiting", serde_json::json!({"awaits": 7})), queued());
    let refused = serde_json::json!({
        "state": "unsent", "reason": "error", "runnerCode": "account_limit_exhausted", "retryAfterMs": 5, "endedAtMs": "soon",
    });
    let unsent = Unsent {
        reason: Some("error".into()),
        runner_code: Some("account_limit_exhausted".into()),
        retry_after: Some(5),
        ..Unsent::default()
    };
    assert_eq!(read("refused", refused), Shows::Refused(unsent));

    // A later word for how it stands still says that the computer has it.
    let mut app = App::at_studio();
    let request = app.sends("m2");
    app.loses_the_answer(&request);
    app.shows(&[("m2", read("a later word", nothing()))]);
    assert_eq!(app.state("m2"), State::Taken { awaits: None });
    assert_eq!(app.waits(MINUTE), []);
}
