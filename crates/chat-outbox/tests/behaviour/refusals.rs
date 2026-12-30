//! Refusals that pass: the ten minutes, the times that a computer names, and what isn't offered meanwhile.

use chat_outbox::{ComputerId, Event, ForNow, NotRun, Place, Request, Shows, State, WaitsFor, Why};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, Random, SECOND, busy, done, id_in, laptop, replied, sent, studio,
    to_the_room,
};

const LIMIT: &str = "account_limit_exhausted";

impl App {
    fn is_busy(&mut self, request: &Request, wait: i64) -> Vec<chat_outbox::Action> {
        self.refuses(request, "runner_refused", &busy(LIMIT, wait))
    }

    /// The runner refuses each try, naming this wait. Says after how long the message has stopped.
    fn is_refused_until_it_stops(&mut self, id: &str, wait: i64) -> i64 {
        let start = self.now.steady;
        let mut request = self.sends(id);
        loop {
            // The answer comes a moment after its try.
            self.passes(50);
            self.is_busy(&request, wait);
            match next_try(self, HOUR) {
                Some((next, _)) => request = next,
                None => break,
            }
        }
        assert!(matches!(self.why(id), Why::Refused { .. }));
        self.now.steady - start - HOUR
    }
}

/// Goes on in small steps, so that a try is seen at its moment.
fn next_try(app: &mut App, within: i64) -> Option<(Request, i64)> {
    let start = app.now.steady;
    while app.now.steady - start < within {
        let actions = app.waits(SECOND);
        if !actions.is_empty() {
            return Some((sent(&actions), app.now.steady - start));
        }
    }
    None
}

#[test]
fn after_a_refusal_without_a_time_it_goes_again_after_half_a_minute() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let refused = app.now.real;
    app.is_busy(&request, 0);
    // A new session doesn't make it faster.
    assert_eq!(app.is_here("studio"), []);
    app.waits(10 * SECOND);
    let what = WaitsFor::Refusal {
        by: ForNow::AccountLimit,
        next: None,
        until: Some(refused + 10 * MINUTE),
    };
    assert_eq!(app.waits_for("m1"), what);
    assert_eq!(app.waits(20 * SECOND - 1), []);
    let request = sent(&app.waits(1));
    app.is_busy(&request, 0);

    // The person may go before it, because the computer has named no time.
    let actions = app.does(Event::TryNow("m1".as_id()));
    sent(&actions[1..]);
}

#[test]
fn a_named_time_is_respected_also_by_the_person() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let refused = app.now.real;
    app.is_busy(&request, 2 * MINUTE);
    app.waits(MINUTE);
    let what = WaitsFor::Refusal {
        by: ForNow::AccountLimit,
        next: Some(refused + 2 * MINUTE),
        until: Some(refused + 12 * MINUTE),
    };
    assert_eq!(app.waits_for("m1"), what);
    let offers = app.offers("m1");
    assert!(!offers.try_now && offers.edit && offers.delete);
    assert_eq!(app.waits(MINUTE - 1), []);
    sent(&app.waits(1));
}

#[test]
fn a_shorter_time_than_half_a_minute_is_half_a_minute() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.is_busy(&request, SECOND);
    assert_eq!(app.waits(30 * SECOND - 1), []);
    sent(&app.waits(1));
}

#[test]
fn ten_minutes_after_the_first_refusal_it_stops() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    let mut tries = 1;
    let start = app.now.steady;
    loop {
        app.is_busy(&request, 0);
        let Some((next, _)) = next_try(&mut app, MINUTE) else {
            break;
        };
        tries += 1;
        request = next;
    }
    assert_eq!(tries, 20);
    assert!(app.now.steady - start < 11 * MINUTE);
    let why = Why::Refused {
        by: ForNow::AccountLimit,
        until: None,
    };
    assert_eq!(app.why("m1"), why);
    // The next one in line may go, and this one goes again under its own id.
    sent(&app.writes_to_mila("m2")[1..]);
    assert_eq!(
        app.wants_again("m1", "n1"),
        [replied("m1", chat_outbox::Command::SendAgain, done("m1"))]
    );
}

#[test]
fn spend_check_direct_refusals_try_automatically_and_keep_the_id() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    let first = app.now.real;
    assert_eq!(app.refuses(&request, "spend_check_unavailable", ""), []);
    assert_eq!(app.waits(10 * SECOND), []);
    assert_eq!(
        app.waits_for("m1"),
        WaitsFor::Refusal {
            by: ForNow::SpendCheck,
            next: None,
            until: Some(first + 10 * MINUTE),
        }
    );
    let mut tries = 1;
    while let Some((next, _)) = next_try(&mut app, MINUTE) {
        request = next;
        assert_eq!(id_in(&request), "m1".as_id());
        assert_eq!(
            app.refuses(
                &request,
                "runner_refused",
                r#"{"class":"transient","runnerCode":"spend_check_unavailable"}"#
            ),
            []
        );
        tries += 1;
        assert!(tries <= 20, "should stop after the short refusal window");
    }
    assert_eq!(tries, 20);
    assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
    assert!(app.offers("m1").send_again);
    assert_eq!(app.waits(MINUTE), []);
    let actions = app.wants_again("m1", "unused");
    assert_eq!(id_in(&sent(&actions[1..])), "m1".as_id());
}

#[test]
fn spend_check_refusal_with_a_retry_time_outside_the_window_is_still_unsent() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let detail = format!(r#"{{"retryAfterMs":{}}}"#, 8 * DAY);
    assert_eq!(
        app.refuses(&request, "spend_check_unavailable", &detail),
        []
    );
    assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
    assert!(app.offers("m1").send_again);
}

#[test]
fn a_chain_of_short_named_times_does_not_move_the_end_for_ever() {
    for wait in [20 * SECOND, 45 * SECOND, 2 * MINUTE, 9 * MINUTE] {
        let mut app = App::at_studio();
        let waited = app.is_refused_until_it_stops("m1", wait);
        // The ten minutes begin at the first time that was named.
        assert!(
            waited <= wait.max(30 * SECOND) + 10 * MINUTE,
            "{wait}: {waited}"
        );
    }
}

#[test]
fn only_a_time_further_away_than_the_ten_minutes_moves_the_end() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.is_busy(&request, 0);
    let (request, _) = next_try(&mut app, MINUTE).expect("another try");
    // Now the account is at a limit that ends in three hours.
    app.is_busy(&request, 3 * HOUR);
    assert_eq!(app.waits(3 * HOUR - 1), []);
    let request = sent(&app.waits(1));
    app.is_busy(&request, 30 * SECOND);
    let State::Waiting {
        what: WaitsFor::Refusal { until, .. },
        ..
    } = app.state("m1")
    else {
        panic!("it goes on");
    };
    assert_eq!(until, Some(app.now.real + 10 * MINUTE));
}

#[test]
fn a_time_past_the_seven_days_stops_it_at_once() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let now = app.now.real;
    app.is_busy(&request, 6 * DAY);
    assert!(matches!(app.state("m1"), State::OnItsWay));
    let request = sent(&app.waits(6 * DAY));
    app.is_busy(&request, 2 * DAY);
    let why = Why::Refused {
        by: ForNow::AccountLimit,
        until: Some(now + 8 * DAY),
    };
    assert_eq!(app.why("m1"), why);
    assert!(app.offers("m1").send_again);
}

#[test]
fn the_ten_minutes_go_on_while_the_app_is_closed() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.is_busy(&request, 0);
    app.starts_again(HOUR);
    app.mila(chat_outbox::Place::At(crate::support::studio()));
    // They're over, but it isn't stopped without another try.
    assert_eq!(app.waits(MINUTE), []);
    assert!(matches!(app.state("m1"), State::Waiting { .. }));
    let request = sent(&app.is_here("studio"));
    app.is_busy(&request, 30 * SECOND);
    assert!(matches!(app.why("m1"), Why::Refused { .. }));

    // After a short end of the app, the end is where it was.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let refused = app.now.real;
    app.is_busy(&request, 0);
    app.starts_again(9 * MINUTE);
    app.mila(chat_outbox::Place::At(crate::support::studio()));
    let request = sent(&app.is_here("studio"));
    app.is_busy(&request, 0);
    app.waits(SECOND * 10);
    let what = WaitsFor::Refusal {
        by: ForNow::AccountLimit,
        next: None,
        until: Some(refused + 10 * MINUTE),
    };
    assert_eq!(app.waits_for("m1"), what);
}

#[test]
fn it_stops_only_while_the_computer_is_there() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.is_busy(&request, 0);
    app.is_away("studio");
    app.waits(DAY);
    let studio = ComputerId::new("studio");
    assert_eq!(app.waits_for("m1"), WaitsFor::Computer(studio));
    let request = sent(&app.is_here("studio"));
    app.is_busy(&request, 0);
    assert!(matches!(app.why("m1"), Why::Refused { .. }));
}

#[test]
fn something_else_that_goes_wrong_is_no_refusal() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    app.is_busy(&request, 0);
    for _ in 0..200 {
        request = sent(&app.waits(30 * SECOND)[..1]);
        app.did_not_run(&request, NotRun::NotReady);
    }
    let studio = ComputerId::new("studio");
    assert_eq!(app.waits_for("m1"), WaitsFor::Service(studio));
}

#[test]
fn a_message_in_doubt_has_no_ten_minutes() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let (mut request, _) = next_try(&mut app, MINUTE).expect("another try");
    for _ in 0..100 {
        app.is_busy(&request, 0);
        (request, _) = next_try(&mut app, MINUTE).expect("another try");
    }
    // A final refusal can't say that it never arrived.
    app.refuses(&request, "enqueue_not_authorized", "");
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    let State::Stopped { code, .. } = app.state("m1") else {
        panic!("it has stopped");
    };
    assert_eq!(code.as_deref(), Some("enqueue_not_authorized"));
}

#[test]
fn a_room_that_is_busy_gets_at_least_half_a_minute() {
    let mut app = App::at_studio();
    let letter = app.letter("p1", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    app.refuses(&request, "store_busy", r#"{"retry_after_ms":2000}"#);
    assert_eq!(app.waits(30 * SECOND - 1), []);
    let request = sent(&app.waits(1));
    app.refuses(&request, "store_busy", r#"{"retry_after_ms":60000}"#);
    assert_eq!(app.waits(MINUTE - 1), []);
    let request = sent(&app.waits(1));
    app.refuses(&request, "store_busy", "");
    sent(&app.waits(30 * SECOND));

    // From any other service it's a refusal like any that this version doesn't know.
    let request = app.sends("m1");
    app.refuses(&request, "store_busy", r#"{"retry_after_ms":2000}"#);
    assert_eq!(app.why("m1"), Why::Unknown);
}

/// Whatever the runner names, a message that is refused each time stops.
#[test]
fn a_message_that_is_always_refused_stops() {
    crate::support::cases("a_message_that_is_always_refused_stops", 300, |case| {
        let mut random = Random::new(case);
        let mut app = App::at_studio();
        let start = app.now.steady;
        let mut request = app.sends("m1");
        loop {
            let wait = match random.below(4) {
                0 => 0,
                1 => random.between(0, MINUTE),
                2 => random.between(0, HOUR),
                _ => random.between(0, 2 * DAY),
            };
            app.is_busy(&request, wait);
            let actions = loop {
                if matches!(app.state("m1"), State::Stopped { .. }) {
                    break Vec::new();
                }
                let actions = app.waits(5 * MINUTE);
                if !actions.is_empty() {
                    break actions;
                }
            };
            match actions.last() {
                None => break,
                Some(_) => request = sent(&actions),
            }
        }
        assert!(app.now.steady - start <= 7 * DAY);
    });
}

/// What is missing is missing on the computer that has refused the message, and the button that installs it has to go there.
#[test]
fn a_refused_message_names_the_chat_that_refused_it_also_after_a_move() {
    let missing = r#"{"runnerCode":"harness_not_installed","subject":{"harness":"claude-code"}}"#;
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(app.message("m1").refused_by, None);
    app.refuses(&request, "runner_refused", missing);
    assert_eq!(app.message("m1").went_to, None, "it surely never ran");
    assert_eq!(app.message("m1").refused_by, Some(studio()));
    app.mila(Place::At(laptop()));
    assert_eq!(app.message("m1").refused_by, Some(studio()));
    app.starts_again(MINUTE);
    assert_eq!(app.message("m1").refused_by, Some(studio()));
    app.is_here("laptop");
    app.wants_again("m1", "n1");
    let refused_by = |id| app.is_there(id).then(|| app.message(id).refused_by.clone());
    assert_eq!(refused_by("m1").or(refused_by("n1")), Some(None));

    // Its chat had taken it, and then says that it couldn't begin.
    let mut app = App::at_studio();
    app.has_taken("m1");
    let entry = serde_json::json!({"state": "unsent", "reason": "start_refused", "runnerCode": "model_unknown"});
    let ended = Shows::read("refused", entry.as_object().unwrap());
    app.shows(&[("m1", ended)]);
    assert_eq!(app.message("m1").refused_by, Some(studio()));

    // Nobody has refused a message that may have arrived.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    app.refuses(&request, "runner_refused", missing);
    app.passes(DAY);
    assert_eq!(app.message("m1").refused_by, None);
}
