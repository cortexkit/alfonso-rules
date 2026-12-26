//! A message of another device that waits, and that the person deletes here.

use chat_outbox::{Address, ComputerId, MessageId, NotRun, Others, Outcome, Shows, Stays, Unsent};
use serde_json::{Value, json};

const SECOND: i64 = 1_000;

fn chat() -> Address {
    Address {
        computer: ComputerId::new("studio"),
        harness: "claude-code".to_owned(),
        session: "ses_1".to_owned(),
    }
}

fn id(name: &str) -> MessageId {
    MessageId::new(name)
}

/// The person has deleted this one at 0, and the first call is out.
fn asked_for(name: &str) -> Others {
    let mut others = Others::default();
    others.takes_back(id(name), 0);
    assert_eq!(rows(&others), [(name.to_owned(), None)]);
    let call = others.asks(&chat()).expect("a call");
    assert_eq!(call.operation, "session.chat_take_back");
    let params: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(
        params,
        json!({"harness": "claude-code", "session": "ses_1", "ids": [name]})
    );
    assert_eq!(others.asks(&chat()), None, "one call at a time");
    others
}

fn rows(others: &Others) -> Vec<(String, Option<Stays>)> {
    let rows = others.rows();
    rows.map(|(id, stays)| (id.as_str().to_owned(), stays))
        .collect()
}

fn answer(body: Value) -> Outcome {
    Outcome::Answered(body.to_string())
}

/// The recorded answers to such a call.
fn recorded(name: &str) -> Value {
    let path = format!(
        "{}/fixtures/phone-chat-take-back-v1/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    file["result"].clone()
}

#[test]
fn its_row_goes_when_the_computer_has_let_go_of_it() {
    let mut others = asked_for("c-1");
    // The first answer, and the one to the same call once more.
    assert_eq!(recorded("02-gone"), recorded("03-asked-again"));
    assert_eq!(
        others.has_ended(&answer(recorded("02-gone")), SECOND),
        [id("c-1")]
    );
    assert_eq!(rows(&others), []);
    assert_eq!((others.asks(&chat()), others.wake_at()), (None, None));
}

#[test]
fn what_surely_stays_says_why_and_can_be_tried_again() {
    for (name, stays) in [
        ("05-unavailable", Stays::StillWaits),
        ("06-unsupported", Stays::CannotBe),
        ("08-delivered", Stays::HasArrived),
    ] {
        let mut others = asked_for("c-2");
        assert_eq!(others.has_ended(&answer(recorded(name)), SECOND), []);
        assert_eq!(rows(&others), [("c-2".to_owned(), Some(stays))], "{name}");
        assert_eq!((others.asks(&chat()), others.wake_at()), (None, None));
        assert_eq!(others.is_refused(), stays == Stays::CannotBe);
        others.chat_says_anew();
        assert!(!others.is_refused());
        others.takes_back(id("c-2"), 2 * SECOND);
        assert_eq!(rows(&others), [("c-2".to_owned(), None)]);
        assert!(others.asks(&chat()).is_some());
    }
}

/// The second tap on a message that is on its way out changes nothing.
#[test]
fn a_second_tap_asks_for_nothing_more() {
    let mut others = asked_for("c-1");
    others.takes_back(id("c-1"), 5 * SECOND);
    assert_eq!(others.wake_at(), Some(30 * SECOND));
    assert_eq!(others.asks(&chat()), None);
}

/// Then it can have let go of the message all the same. So nobody says that it stays, however long that takes.
#[test]
fn while_nobody_knows_the_same_call_goes_again() {
    let mut others = asked_for("c-2");
    let mut now = 0;
    let mut pauses = Vec::new();
    for unknown in [answer(recorded("07-unknown")), Outcome::Unknown]
        .iter()
        .cycle()
        .take(14)
    {
        assert_eq!(others.has_ended(unknown, now), []);
        let at = others.wake_at().expect("another try");
        assert!(!others.tick(at - 1) && others.asks(&chat()).is_none());
        assert!(!others.tick(at), "nothing new to say");
        assert!(others.asks(&chat()).is_some());
        pauses.push((at - now) / SECOND);
        now = at;
    }
    assert_eq!(pauses, [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 30, 30]);
    assert_eq!(rows(&others), [("c-2".to_owned(), None)]);
    let gone = answer(json!({"gone": ["c-2"], "stays": {}}));
    assert_eq!(others.has_ended(&gone, now), [id("c-2")]);
}

#[test]
fn when_surely_no_call_has_run_for_half_a_minute_the_person_hears_it() {
    let mut others = Others::default();
    others.takes_back(id("c-1"), 0);
    assert_eq!(
        others.wake_at(),
        Some(30 * SECOND),
        "without a connection nobody asks"
    );
    assert!(!others.tick(30 * SECOND - 1));
    assert!(others.tick(30 * SECOND));
    assert_eq!(rows(&others), [("c-1".to_owned(), Some(Stays::StillWaits))]);

    // The same when each call was turned away.
    let mut others = asked_for("c-1");
    let never_ran = Outcome::DidNotRun(NotRun::NotReady);
    let mut now = 0;
    while !others.tick(now) {
        others.has_ended(&never_ran, now);
        now = others.wake_at().expect("it goes on");
        assert!(now <= 30 * SECOND, "{now}");
        if now < 30 * SECOND {
            others.tick(now);
            assert!(others.asks(&chat()).is_some());
        }
    }
    assert_eq!(now, 30 * SECOND);
}

/// The call that is out at that moment may be running.
#[test]
fn nobody_hears_that_it_did_not_work_while_a_call_is_out() {
    let mut others = asked_for("c-1");
    assert!(!others.tick(30 * SECOND));
    assert_eq!(others.wake_at(), Some(31 * SECOND));
    others.has_ended(&Outcome::DidNotRun(NotRun::NotReady), 30 * SECOND);
    assert!(others.tick(31 * SECOND));
    assert_eq!(rows(&others), [("c-1".to_owned(), Some(Stays::StillWaits))]);
}

/// A call whose connection was lost may have run. The next connection asks at once.
#[test]
fn after_a_lost_connection_it_asks_again_and_nothing_is_sure() {
    let mut others = asked_for("c-1");
    others.is_new_session();
    assert_eq!(others.wake_at(), None);
    assert!(!others.tick(40 * SECOND));
    assert_eq!(rows(&others), [("c-1".to_owned(), None)]);
    assert!(others.asks(&chat()).is_some());
}

#[test]
fn the_list_settles_it_before_the_answer() {
    let waits = Shows::Waits { awaits: None };
    let refused = Shows::Refused(Unsent::default());
    for (shows, stays, is_owed) in [
        (Some(&waits), true, false),
        (Some(&Shows::Other), true, false),
        (Some(&Shows::Arrived), false, false),
        (None, false, false),
        // It hasn't reached the Fonso, and its entry stands there until it's taken back.
        (Some(&refused), false, true),
        (Some(&Shows::Unknown), false, true),
    ] {
        let mut others = asked_for("c-1");
        let owed = others.list_shows(|_| shows);
        assert_eq!(!rows(&others).is_empty(), stays, "{shows:?}");
        assert_eq!(!owed.is_empty(), is_owed, "{shows:?}");
        // The answer that comes afterwards says nothing new.
        if !stays {
            assert_eq!(others.has_ended(&Outcome::Unknown, SECOND), []);
            assert_eq!((others.wake_at(), others.asks(&chat())), (None, None));
        }
    }
}

/// A message that the person was told about has to say so until its entry changes.
#[test]
fn a_reason_goes_with_the_entry() {
    let mut others = asked_for("c-1");
    let has_arrived = answer(json!({"gone": [], "stays": {"c-1": "delivered"}}));
    others.has_ended(&has_arrived, SECOND);
    let waits = Shows::Waits { awaits: None };
    others.list_shows(|_| Some(&waits));
    assert_eq!(rows(&others), [("c-1".to_owned(), Some(Stays::HasArrived))]);
    assert_eq!(others.list_shows(|_| Some(&Shows::Unknown)), []);
    assert_eq!(rows(&others), []);
}

#[test]
fn many_go_in_calls_of_a_hundred() {
    let mut others = Others::default();
    for number in 0..150 {
        others.takes_back(id(&format!("c-{number:03}")), 0);
    }
    let mut sizes = Vec::new();
    while let Some(call) = others.asks(&chat()) {
        let params: Value = serde_json::from_str(&call.params).unwrap();
        sizes.push(params["ids"].as_array().unwrap().len());
        others.has_ended(&answer(json!({"gone": params["ids"], "stays": {}})), SECOND);
    }
    assert_eq!(sizes, [100, 50]);
    assert_eq!(rows(&others), []);
}
