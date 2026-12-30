//! What a computer gives as the reasons for a refusal, and how long that is the last word.

use chat_outbox::{Event, Outcome, Shows, State, WaitsFor, Why};
use serde_json::{Map, Value, json};

use crate::support::{App, AsId, MINUTE, OK, SECOND, busy, sent, to_the_room};

const STOPPING: &str = r#"[{"code":"stopping","group":"service"}]"#;
const KEY: &str = r#"[{"code":"key_refused","group":"sign_in"},{"code":"x","group":"other"}]"#;

/// The detail of an answer, with these causes.
fn with(detail: &str, causes: &str) -> String {
    let mut detail: Map<String, Value> = serde_json::from_str(detail).unwrap();
    detail.insert("causes".into(), serde_json::from_str(causes).unwrap());
    Value::from(detail).to_string()
}

impl App {
    fn causes(&self, id: &str) -> Option<Value> {
        let causes = match self.state(id) {
            State::Waiting { causes, .. } | State::Stopped { causes, .. } => causes,
            other => panic!("{id} neither waits nor has stopped: {other:?}"),
        };
        causes.map(|causes| serde_json::from_str(causes.json()).unwrap())
    }

    fn has_causes(&self, id: &str, causes: &str) {
        let causes: Value = serde_json::from_str(causes).unwrap();
        assert_eq!(self.causes(id), Some(causes));
    }

    fn record(&self, id: &str) -> String {
        String::from_utf8_lossy(self.disk[&id.as_id()].bytes()).into_owned()
    }
}

#[test]
fn a_waiting_message_has_those_of_the_last_refusal() {
    let mut app = App::at_studio();
    let limit = busy("account_limit_exhausted", 0);
    let request = app.sends("m1");
    app.has_waiting("m2");
    app.refuses(&request, "runner_refused", &with(&limit, KEY));
    app.waits(10 * SECOND);
    app.has_causes("m1", KEY);
    // The one behind it waits for the same.
    app.has_causes("m2", KEY);
    app.starts_again(SECOND);
    app.mila(chat_outbox::Place::At(crate::support::studio()));
    app.is_here("studio");
    app.waits(8 * SECOND);
    app.has_causes("m1", KEY);

    let request = sent(&app.waits(30 * SECOND));
    app.refuses(&request, "runner_refused", &with(&limit, STOPPING));
    app.has_causes("m1", STOPPING);
    let request = sent(&app.waits(30 * SECOND));
    app.refuses(&request, "runner_refused", &limit);
    assert!(matches!(app.waits_for("m1"), WaitsFor::Refusal { .. }));
    assert_eq!(app.causes("m1"), None);
    assert!(!app.record("m1").contains("causes"));
}

#[test]
fn a_service_that_is_not_ready_says_why_until_the_next_try() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    for _ in 0..3 {
        app.refuses(&request, "provider_unavailable", &with("{}", STOPPING));
        request = sent(&app.waits(5 * SECOND));
    }
    app.refuses(&request, "provider_unavailable", &with("{}", STOPPING));
    assert!(matches!(app.waits_for("m1"), WaitsFor::Service(_)));
    app.has_causes("m1", STOPPING);
    let request = sent(&app.waits(5 * SECOND));
    app.refuses(&request, "provider_unavailable", "");
    assert!(matches!(app.waits_for("m1"), WaitsFor::Service(_)));
    assert_eq!(app.causes("m1"), None);
}

#[test]
fn without_a_session_nobody_has_said_anything() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, "provider_unavailable", &with("{}", STOPPING));
    app.is_away("studio");
    app.waits(10 * SECOND);
    assert!(matches!(app.waits_for("m1"), WaitsFor::Computer(_)));
    assert_eq!(app.causes("m1"), None);
}

/// "No confirmation yet" is about the earlier try, and the reasons are about the later one.
#[test]
fn a_message_that_may_have_arrived_has_none() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    let limit = with(&busy("account_limit_exhausted", 0), KEY);
    app.refuses(&request, "runner_refused", &limit);
    app.waits(6 * SECOND);
    let state = app.state("m1");
    assert!(
        matches!(
            state,
            State::Waiting {
                may_have_arrived: true,
                causes: None,
                ..
            }
        ),
        "{state:?}"
    );

    let request = sent(&app.waits(30 * SECOND));
    app.refuses(&request, "invalid_request", &with("{}", STOPPING));
    assert_eq!(app.why("m1"), Why::MayHaveArrived);
    assert_eq!(app.causes("m1"), None);
}

#[test]
fn a_stopped_message_keeps_them_until_it_goes_again() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, "not_found", &with("{}", STOPPING));
    app.has_causes("m1", STOPPING);
    app.starts_again(MINUTE);
    app.has_causes("m1", STOPPING);
    app.mila(chat_outbox::Place::At(crate::support::studio()));
    app.is_here("studio");

    let request = sent(&app.wants_again("m1", "m1-2")[1..]);
    app.loses_the_answer(&request);
    app.waits(7 * SECOND);
    let State::Waiting { causes, .. } = app.state("m1") else {
        panic!("it goes under its own id");
    };
    assert_eq!(causes, None);
}

#[test]
fn after_ten_minutes_it_stops_with_those_of_the_last_refusal() {
    let mut app = App::at_studio();
    let limit = busy("account_limit_exhausted", 0);
    let mut request = app.sends("m1");
    app.refuses(&request, "runner_refused", &with(&limit, KEY));
    loop {
        let actions = app.waits(30 * SECOND);
        if actions.is_empty() {
            break;
        }
        request = sent(&actions);
        app.refuses(&request, "runner_refused", &with(&limit, STOPPING));
    }
    assert!(matches!(app.why("m1"), Why::Refused { .. }));
    app.has_causes("m1", STOPPING);
}

#[test]
fn an_answer_that_refuses_and_an_entry_of_the_list_have_them_too() {
    let receipt = json!({"ok": false, "code": "not_delivered", "reason": "x",
        "detail": {"causes": serde_json::from_str::<Value>(STOPPING).unwrap()}});
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.answers(&request, &receipt.to_string());
    app.has_causes("m1", STOPPING);

    let request = app.sends("m2");
    app.answers(&request, OK);
    let entry = with("{}", STOPPING);
    let content = json!({"state": "unsent", "reason": "x", "detail": serde_json::from_str::<Value>(&entry).unwrap()});
    app.shows(&[("m2", Shows::read("refused", content.as_object().unwrap()))]);
    app.has_causes("m2", STOPPING);
}

#[test]
fn a_post_has_them_like_a_message() {
    let mut app = App::at_studio();
    let letter = app.letter("p1", to_the_room());
    let request = sent(&app.does(Event::Send(letter))[1..]);
    let refused = Outcome::Refused {
        code: "forbidden".into(),
        detail: Some(with("{}", STOPPING)),
    };
    app.does(Event::Ended(request.number, refused));
    app.has_causes("p1", STOPPING);
}

/// They come from outside and are stored again with each write.
#[test]
fn what_is_no_short_list_is_left_out_whole() {
    let long = |letters: usize| format!(r#"[{{"code":"{}","group":"x"}}]"#, "a".repeat(letters));
    let most = 4_096 - long(0).len();
    for (causes, is_kept) in [
        (long(most), true),
        (long(most + 1), false),
        ("[]".to_owned(), false),
        (r#"{"code":"x"}"#.to_owned(), false),
        (r#"["stopping"]"#.to_owned(), false),
        (r#"[{"code":"x","group":"y"},7]"#.to_owned(), false),
        ("null".to_owned(), false),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.refuses(&request, "a_later_code", &with("{}", &causes));
        assert_eq!(app.causes("m1").is_some(), is_kept, "{causes}");
        assert_eq!(app.why("m1"), Why::Unknown);
        assert_eq!(app.record("m1").contains("causes"), is_kept);
    }
}
