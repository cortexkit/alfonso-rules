use chat_outbox::{Event, ForNow, Outcome, Place, Shows, State, WaitsFor, Why};
use serde_json::{Value, json};

use crate::support::{App, AsId, DAY, MINUTE, OK, SECOND, id_in, laptop, sent, studio};

fn pool(at_ms: i64) -> Value {
    json!({"accounts": 3, "resetsAtMs": at_ms, "limitWindow": "seven_day"})
}

fn detail(code: &str, reset: Value) -> Value {
    json!({"class":"transient", "runnerCode":code, "retryAfterMs":2 * MINUTE,
           "resetsAtMs":1_900_000_000_000_i64, "poolReset":reset})
}

fn shows(state: &str, content: Value) -> Shows {
    Shows::read(state, content.as_object().unwrap())
}

#[test]
fn direct_pool_reset_survives_restart_without_moving_the_send_clock() {
    let mut app = App::at_studio();
    let request = app.sends("first");
    let refused = app.now.real;
    let reset = refused + 30 * SECOND;
    let body = detail("account_selection_refused", pool(reset)).to_string();
    app.refuses(&request, "runner_refused", &body);
    assert_eq!(app.waits(10 * SECOND), []);
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    app.has_waiting("second");
    assert_eq!(app.waits(10 * SECOND), []);
    assert_eq!(app.state("second").account_reset_at_ms(), None);

    assert_eq!(app.starts_again(SECOND), []);
    app.mila(Place::At(studio()));
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(10 * SECOND), []);
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    let next = refused + 2 * MINUTE;
    assert_eq!(
        app.waits_for("first"),
        WaitsFor::Refusal {
            by: ForNow::NoAccountNow,
            next: Some(next),
            until: Some(next + 10 * MINUTE),
        }
    );
    assert!(!app.offers("first").try_now);
    assert_eq!(app.waits(next - app.now.real - 1), []);
    let request = sent(&app.waits(1));
    assert_eq!(id_in(&request), "first".as_id());
    // The next refusal gives no published reset time, but the retry schedule still applies.
    app.refuses(
        &request,
        "runner_refused",
        &detail("account_selection_refused", json!({"accounts": 3})).to_string(),
    );
    assert_eq!(app.state("first").account_reset_at_ms(), None);
}

#[test]
fn a_direct_refusal_can_stop_with_a_pool_reset_but_not_use_it_as_until() {
    let mut app = App::at_studio();
    let request = app.sends("first");
    let reset = app.now.real + MINUTE;
    let delay = 8 * DAY;
    let until = app.now.real + delay;
    let mut body = detail("account_limit_exhausted", pool(reset));
    body["retryAfterMs"] = json!(delay);
    app.refuses(&request, "runner_refused", &body.to_string());
    assert_eq!(
        app.why("first"),
        Why::Refused {
            by: ForNow::AccountLimit,
            until: Some(until)
        }
    );
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
}

#[test]
fn a_new_reason_and_doubtful_delivery_clear_the_direct_reset() {
    for (outcome, doubt) in [
        (Outcome::Unknown, true),
        (
            Outcome::Refused {
                code: "runner_refused".into(),
                detail: Some(detail("concurrency_full", pool(1_900_000_300_000)).to_string()),
            },
            false,
        ),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("first");
        let reset = app.now.real + MINUTE;
        app.refuses(
            &request,
            "runner_refused",
            &detail("account_limit_exhausted", pool(reset)).to_string(),
        );
        assert_eq!(app.waits(2 * MINUTE - 1), []);
        assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
        let again = sent(&app.waits(1));
        app.does(Event::Ended(again.number, outcome));
        assert_eq!(app.state("first").account_reset_at_ms(), None);
        assert_eq!(app.message("first").has_left_unanswered, doubt);
    }
}

#[test]
fn repeated_terminal_receipts_project_the_pool_reset_without_starting_a_delay() {
    for (wrapped, code) in [
        (false, "account_selection_refused"),
        (true, "account_limit_exhausted"),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("first");
        let reset = app.now.real + 10 * MINUTE;
        let result = json!({"ok":false, "terminal":true, "code":"not_delivered", "reason":"error",
                            "runnerCode":code, "retryAfterMs":2 * MINUTE, "poolReset":pool(reset)});
        let body = if wrapped {
            json!({"result":result})
        } else {
            result
        };
        assert_eq!(app.answers(&request, &body.to_string()), []);
        assert!(matches!(
            app.state("first"),
            State::Stopped {
                why: Why::Refused {
                    by: ForNow::AccountLimit | ForNow::NoAccountNow,
                    until: None
                },
                ..
            }
        ));
        assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
        assert!(!app.offers("first").send_again);
        assert_eq!(app.starts_again(SECOND), []);
        assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
        assert!(!app.offers("first").send_again);
        app.mila(Place::At(studio()));
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(id_in(&app.sends("second")), "second".as_id());
    }
}

#[test]
fn only_eligible_terminal_receipts_carry_the_reset() {
    for (ok, terminal, code, runner_code, snapshot) in [
        (
            false,
            true,
            "not_delivered",
            "account_limit_exhausted",
            None,
        ),
        (
            false,
            true,
            "not_delivered",
            "account_limit_exhausted",
            Some(Value::Null),
        ),
        (
            false,
            true,
            "not_delivered",
            "account_limit_exhausted",
            Some(json!({"accounts":3})),
        ),
        (
            false,
            true,
            "not_delivered",
            "account_limit_exhausted",
            Some(json!({"accounts":3,"resetsAtMs":"later","limitWindow":"weekly"})),
        ),
        (
            false,
            false,
            "not_delivered",
            "account_limit_exhausted",
            Some(pool(123)),
        ),
        (
            false,
            true,
            "not_sent",
            "account_limit_exhausted",
            Some(pool(123)),
        ),
        (
            false,
            true,
            "not_delivered",
            "concurrency_full",
            Some(pool(123)),
        ),
        (
            true,
            true,
            "not_delivered",
            "account_limit_exhausted",
            Some(pool(123)),
        ),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("first");
        let mut body = json!({"ok":ok, "terminal":terminal, "code":code,
                              "runnerCode":runner_code, "retryAfterMs":30_000, "resetsAtMs":123});
        if let Some(snapshot) = snapshot {
            body["poolReset"] = snapshot;
        }
        app.answers(&request, &body.to_string());
        assert_eq!(app.state("first").account_reset_at_ms(), None, "{body}");
    }
}

fn waiting(reset: Value, party: &str, reason: &str, held: Value) -> Shows {
    shows(
        "waiting",
        json!({"held":held, "awaits": {
            "party":party, "reason":reason, "sinceMs":0, "nextMs":123,
            "deadlineMs":456, "poolReset":reset,
        }}),
    )
}

#[test]
fn watched_waits_project_only_their_own_current_pool_reset() {
    let mut app = App::at_studio();
    let request = app.sends("first");
    app.answers(&request, OK);
    let request = app.sends("second");
    app.answers(&request, OK);
    let first_reset = app.now.real + MINUTE;
    let second_reset = first_reset + SECOND;
    let first = waiting(pool(first_reset), "runner", "account_free", Value::Null);
    let second = waiting(pool(second_reset), "runner", "account_limit", Value::Null);
    assert_eq!(
        app.is_shown_by(
            studio(),
            &[("first", first.clone()), ("second", second.clone())]
        ),
        []
    );
    let State::Taken {
        awaits: Some(awaits),
    } = app.state("first")
    else {
        panic!("the list still has the first message queued");
    };
    assert_eq!(awaits.account_reset_at_ms, Some(first_reset));
    assert_eq!(awaits.next, Some(123));
    assert_eq!(awaits.deadline, Some(456));
    assert_eq!(app.state("first").account_reset_at_ms(), Some(first_reset));
    for changed in [
        waiting(pool(first_reset), "runner", "provider_retry", Value::Null),
        waiting(pool(first_reset), "caller", "account_limit", Value::Null),
        waiting(
            pool(first_reset),
            "runner",
            "account_limit",
            json!({"sinceMs":1,"untilMs":2}),
        ),
        waiting(Value::Null, "runner", "account_limit", Value::Null),
        Shows::Other,
    ] {
        app.is_shown_by(studio(), &[("first", first.clone())]);
        app.is_shown_by(studio(), &[("first", changed)]);
        assert_eq!(app.state("first").account_reset_at_ms(), None);
        assert_eq!(
            app.state("second").account_reset_at_ms(),
            Some(second_reset)
        );
    }
    app.is_shown_by(studio(), &[("first", first.clone())]);
    assert_eq!(app.starts_again(SECOND), []);
    assert_eq!(app.state("first"), State::Taken { awaits: None });
    assert_eq!(app.state("second"), State::Taken { awaits: None });
    app.is_shown_by(studio(), &[("first", first), ("second", second)]);
    assert_eq!(app.state("first").account_reset_at_ms(), Some(first_reset));
    assert_eq!(
        app.state("second").account_reset_at_ms(),
        Some(second_reset)
    );
}

#[test]
fn terminal_list_updates_change_only_the_date_for_the_named_message() {
    let mut app = App::at_studio();
    app.has_taken("first");
    app.has_taken("second");
    let reset = app.now.real + MINUTE;
    let quota = "account_limit_exhausted";
    let stopped = |code, snapshot| {
        shows(
            "refused",
            json!({"state":"unsent", "reason":"error", "runnerCode":code,
        "retryAfterMs":2 * MINUTE, "endedAtMs":0, "poolReset":snapshot}),
        )
    };
    app.is_shown_by(studio(), &[("first", stopped(quota, pool(reset)))]);
    let newer = stopped(quota, pool(reset + SECOND));
    let Shows::Refused(refused) = &newer else {
        panic!("expected a refusal")
    };
    assert_eq!(refused.account_reset_at_ms, Some(reset + SECOND));
    let why = app.why("first");
    let offers = app.offers("first");
    app.is_shown_by(studio(), &[("first", newer.clone()), ("second", newer)]);
    assert_eq!(
        app.state("first").account_reset_at_ms(),
        Some(reset + SECOND)
    );
    assert_eq!(
        app.state("second").account_reset_at_ms(),
        Some(reset + SECOND)
    );
    assert_eq!(app.why("first"), why);
    assert_eq!(app.offers("first"), offers);
    app.is_shown_by(
        studio(),
        &[("first", stopped("account_selection_refused", pool(reset)))],
    );
    app.is_shown_by(laptop(), &[("first", stopped(quota, pool(reset)))]);
    assert_eq!(
        app.state("first").account_reset_at_ms(),
        Some(reset + SECOND)
    );
    let writes = app.writes;
    app.is_shown_by(studio(), &[("first", stopped(quota, pool(reset + SECOND)))]);
    assert_eq!(app.writes, writes);
    app.is_shown_by(studio(), &[("first", stopped(quota, Value::Null))]);
    assert_eq!(app.state("first").account_reset_at_ms(), None);
    assert_eq!(
        app.state("second").account_reset_at_ms(),
        Some(reset + SECOND)
    );
    assert_eq!(app.starts_again(SECOND), []);
    assert_eq!(app.state("first").account_reset_at_ms(), None);
    assert_eq!(
        app.state("second").account_reset_at_ms(),
        Some(reset + SECOND)
    );
}
