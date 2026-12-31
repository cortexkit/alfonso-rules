//! When a card is over.

use phone_approval::{Age, By, Came, End, Ending, Event, Outcome, State};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{
    MINUTE, Phone, SECOND, START, answer_of, answered, bytes, card, ended, read_of, sample_card,
    with,
};

const OPEN: State = State::Open { without: None };

/// The card as the computer sends it at this moment of its own clock.
fn served(card: Value, at: i64) -> Value {
    with(card, |card| card["servedAtMs"] = json!(at))
}

#[test]
fn the_computers_clock_counts() {
    for wrong in [-20 * MINUTE, 0, 20 * MINUTE] {
        let mut phone = Phone::new();
        phone.now.real += wrong;
        let asked = phone.age();
        phone.passes(4 * SECOND);
        // The way through the network took four seconds, and they are not added.
        let came = Came {
            age: asked,
            ..phone.came(&served(card(), START))
        };
        phone.does(Event::Open(phone_approval::Opening {
            computer: came.computer.clone(),
            id: "el_1".to_owned(),
            card: Some(came),
            names: crate::support::names(),
            own_device: None,
        }));
        assert_eq!(phone.page().end, End::At(asked.asked + 10 * MINUTE));
        // Somebody sets the clock. That doesn't matter.
        phone.now.real -= 45 * MINUTE;
        phone.waits(MINUTE);
        assert_eq!(phone.page().end, End::At(asked.asked + 10 * MINUTE));
    }
}

#[test]
fn without_it_the_corrected_time_of_day_counts() {
    let mut phone = Phone::new();
    phone.now.real -= 3 * MINUTE;
    let end = |phone: &mut Phone, clock_ahead| {
        phone.does(Event::Close);
        phone.opens(None, "el_1");
        let age = Age {
            clock_ahead,
            ..phone.age()
        };
        let came = Came {
            age,
            ..phone.came(&card())
        };
        phone.does(Event::Came(came));
        match phone.page().end {
            End::At(at) => at - phone.now.steady,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(end(&mut phone, Some(3 * MINUTE)), 10 * MINUTE);
    assert_eq!(end(&mut phone, None), 13 * MINUTE);
}

#[test]
fn nothing_uses_the_length_that_was_filed() {
    let mut phone = Phone::with(&with(card(), |card| card["expiresInMs"] = json!(1)));
    let end = 5_000_000 + 10 * MINUTE;
    assert_eq!(phone.page().end, End::At(end));
    phone.waits(MINUTE);
    assert_eq!(phone.page().end, End::At(end));
}

#[test]
fn when_it_is_over() {
    let mut phone = Phone::with(&served(card(), START));
    let actions = phone.waits(10 * MINUTE);
    assert!(read_of(&actions).is_some());
    assert_eq!(phone.state(), State::Over);
    assert_eq!(phone.offered(), [""; 0]);
    assert_eq!(phone.taps("allow"), []);
    phone.reads(&ended(&card(), "expired"));
    let State::Settled(settled) = phone.state() else {
        panic!("it has ended");
    };
    assert_eq!((settled.how, settled.by), (Ending::Expired, By::Nobody));
}

/// The tap is handled after the end, before anybody has woken the machine.
#[test]
fn a_tap_after_the_end_does_nothing() {
    let mut phone = Phone::with(&card());
    phone.passes(10 * MINUTE);
    assert_eq!(answer_of(&phone.taps("allow")), None);
    assert_eq!(phone.state(), State::Over);
}

/// The end can move later under the same id.
#[test]
fn it_lives_longer() {
    let longer = with(card(), |card| {
        card["expiresAtMs"] = json!(START + 30 * MINUTE)
    });
    let mut phone = Phone::with(&card());
    phone.waits(10 * MINUTE);
    assert_eq!(phone.state(), State::Over);
    phone.reads(&longer);
    assert_eq!(phone.state(), OPEN);
    assert_eq!(phone.taps("allow"), [], "the options are new");
    phone.waits(SECOND);
    assert!(answer_of(&phone.taps("allow")).is_some());

    // Or before it's over.
    let mut phone = Phone::with(&card());
    phone.hears(&longer);
    phone.waits(11 * MINUTE);
    assert_eq!(phone.state(), OPEN);
}

/// By the phone's clock it's over, and the computer says that it still waits. The computer is right.
#[test]
fn the_phones_clock_is_wrong() {
    let mut phone = Phone::new();
    phone.now.real += 60 * MINUTE;
    phone.opens(Some(&card()), "el_1");
    assert_eq!(phone.state(), State::Over);
    phone.reads(&card());
    assert_eq!((phone.state(), phone.page().end), (OPEN, End::NotKnown));
    // It isn't read again and again for that.
    assert_eq!(phone.waits(60 * MINUTE), []);
    phone.lists(&[card()]);
    assert_eq!(phone.state(), OPEN);
    assert!(answer_of(&phone.taps("allow")).is_some());

    // With the computer's own clock the time is there again.
    let mut phone = Phone::new();
    phone.now.real += 60 * MINUTE;
    phone.opens(Some(&card()), "el_1");
    phone.reads(&card());
    let asked = phone.now.steady;
    phone.hears(&served(card(), START));
    assert_eq!(phone.page().end, End::At(asked + 10 * MINUTE));
}

/// By the computer's own clock it's over, and it hasn't noticed yet.
#[test]
fn a_moment_too_early() {
    let mut phone = Phone::with(&served(card(), START));
    phone.waits(10 * MINUTE);
    phone.reads(&served(card(), START + 10 * MINUTE));
    assert_eq!(phone.state(), State::Over);
    assert_eq!(read_of(&phone.waits(1_999)), None);
    assert!(
        read_of(&phone.waits(1)).is_some(),
        "it's read again, but not at once"
    );
    phone.reads(&ended(&card(), "expired"));
    assert!(matches!(phone.state(), State::Settled(_)));
}

#[test]
fn a_card_without_an_end() {
    let mut phone = Phone::with(&with(card(), |card| {
        card.as_object_mut().unwrap().remove("expiresAtMs");
    }));
    assert_eq!(phone.page().end, End::Never);
    assert_eq!(phone.approval.wake_at(), None);
    phone.waits(1_000 * MINUTE);
    assert!(answer_of(&phone.taps("allow")).is_some());
}

#[test]
fn the_asker_waits_for_a_while() {
    let mut phone = Phone::with(&with(served(card(), START), |card| {
        card["blockUntilMs"] = json!(START + 90 * SECOND);
    }));
    let version = phone.page().version;
    assert_eq!(phone.page().continue_until, Some(5_000_000 + 90 * SECOND));
    phone.waits(90 * SECOND);
    assert_eq!(phone.page().continue_until, None);
    assert_eq!(phone.page().version, version);
    // It can't be renewed into the past.
    phone.hears(&with(served(card(), START + 91 * SECOND), |card| {
        card["blockUntilMs"] = json!(START + 90 * SECOND);
    }));
    assert_eq!(phone.page().continue_until, None);
}

/// Most parts never report what became of a yes. For the others the computer says until when a report can come, and nothing new
/// when that's over.
#[test]
fn a_report_is_awaited_for_a_while() {
    let outcome = |phone: &Phone| match phone.state() {
        State::Settled(settled) => settled.outcome,
        other => panic!("{other:?}"),
    };
    let allowed = answered(&served(card(), START), "allow", None);
    let awaits = |at: i64| {
        with(served(allowed.clone(), at), |card| {
            card["awaitsExecutionUntilMs"] = json!(START + 30 * MINUTE);
        })
    };
    assert_eq!(outcome(&Phone::with(&allowed)), None);

    let mut phone = Phone::with(&awaits(START));
    assert_eq!(outcome(&phone), Some(Outcome::Awaited));
    phone.waits(29 * MINUTE);
    assert_eq!(outcome(&phone), Some(Outcome::Awaited));
    assert!(phone.approval.wake_at().is_some());
    phone.waits(MINUTE);
    assert_eq!(outcome(&phone), None);
    phone.hears(&awaits(START + 31 * MINUTE));
    assert_eq!(outcome(&phone), None);
    // A late report still counts, also beside the old member.
    phone.hears(&with(awaits(START + 32 * MINUTE), |card| {
        card["execution"] = json!("executed");
    }));
    assert_eq!(outcome(&phone), Some(Outcome::Done));
}

/// Six recorded cards, each read by one phone from the question to the end. Nothing new comes when the half hour is over.
#[test]
fn recorded_reports_that_come_or_dont() {
    let unknown = || Outcome::NotDone(Some("session_ended".to_owned()));
    let rows: [(&str, &str, Option<Outcome>, Option<Outcome>); 6] = [
        (
            "reported",
            "after_the_report",
            Some(Outcome::Awaited),
            Some(Outcome::Done),
        ),
        (
            "command_outside_the_sandbox",
            "after_the_report",
            Some(Outcome::Awaited),
            Some(Outcome::Done),
        ),
        (
            "session_ended_before_a_report",
            "after_the_session_ended",
            Some(Outcome::Awaited),
            Some(unknown()),
        ),
        (
            "programs_always_allowed",
            "after_the_session_ended",
            None,
            None,
        ),
        ("declined", "after_the_session_ended", None, None),
        (
            "a_service_that_never_reports",
            "after_the_session_ended",
            None,
            None,
        ),
    ];
    let cases = sample("consent-awaits-execution-v1-pretag/cases.json");
    for (name, end, answered, ended) in rows {
        let step = |step: &str| &cases[name][step]["reply"]["result"];
        let outcome = |phone: &Phone| match phone.state() {
            State::Settled(settled) => settled.outcome,
            other => panic!("{name}: {other:?}"),
        };
        let mut phone = Phone::with(step("open"));
        assert_eq!(phone.state(), OPEN, "{name}");
        phone.hears(step("answered"));
        assert_eq!(outcome(&phone), answered, "{name}");
        phone.hears(step(end));
        assert_eq!(outcome(&phone), ended, "{name}");
    }

    let step = |step: &str| &cases["session_ended_before_a_report"][step]["reply"]["result"];
    let mut phone = Phone::with(step("answered"));
    phone.waits(30 * MINUTE);
    let State::Settled(settled) = phone.state() else {
        panic!("it stays answered");
    };
    assert_eq!(settled.outcome, None);
    let late = Phone::with(step("half_an_hour_later"));
    assert!(matches!(late.state(), State::Settled(settled) if settled.outcome.is_none()));
}

/// Recorded by the computer, whose clock goes on between the steps. Each brings its own `servedAtMs`, and the end stays the
/// same moment. The phone's own time of day is decades away from the recorded one, so only that number can be right.
#[test]
fn recorded_by_the_computer() {
    for tagged in [false, true] {
        computer_time(&crate::recording(
            "served-time-v1/phone-consent.json",
            tagged,
        ));
    }
}

fn computer_time(path: &str) {
    let mut phone = Phone::new();
    let mut end = None;
    let mut last = None;
    for (step, card) in [
        ("notice", "/watch_item/card"),
        ("list", "/list/reply/result/records/0"),
        ("reading", "/get/reply/result"),
    ] {
        let card = sample_card(path, card);
        let served = card["servedAtMs"].as_i64().expect("a moment");
        // As much time passes here as there.
        phone.passes(served - last.replace(served).unwrap_or(served));
        match step {
            "notice" => drop(phone.opens(Some(&card), "el_1")),
            "list" => drop(phone.lists(&[card])),
            _ => drop(phone.reads(&card)),
        }
        let left = 610_000 - served;
        let expected = *end.get_or_insert(phone.now.steady + left);
        assert_eq!(phone.now.steady + left, expected);
        assert_eq!(phone.page().end, End::At(expected), "{step}");
        assert_eq!(phone.state(), OPEN, "{step}");
    }

    phone.waits(10 * SECOND);
    let (number, params) = answer_of(&phone.taps("allow_once")).expect("an answer goes out");
    let recorded = &sample(path)["answer"];
    for member in ["choiceId", "elicitationId"] {
        assert_eq!(params[member], recorded["params"][member]);
    }
    phone.is_answered(number, bytes(&recorded["reply"]));
    let State::Settled(settled) = phone.state() else {
        panic!("it's answered: {:?}", phone.state());
    };
    assert!(matches!(settled.how, Ending::Allowed(Some(_))));
    assert_eq!((settled.by, settled.at), (By::ThisPhone, Some(30_000)));
}

/// Numbers at the end of what a number can be.
#[test]
fn absurd_times() {
    for expires in [i64::MIN, -1, 0, i64::MAX] {
        for clock in [i64::MIN, 0, i64::MAX] {
            let mut phone = Phone::new();
            phone.opens(None, "el_1");
            phone.reads(&with(served(card(), clock), |card| {
                card["expiresAtMs"] = json!(expires);
                card["blockUntilMs"] = json!(expires);
            }));
            phone.waits(MINUTE);
            phone.reads(&with(card(), |card| card["expiresAtMs"] = json!(expires)));
        }
    }
}
