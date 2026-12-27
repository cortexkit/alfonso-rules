use chat_outbox::{ForNow, Offers, PausedBy, Shows, State, Why, WithoutEnd};
use serde_json::{Value, json};

use crate::support::{App, AsId, MINUTE, id_in, sent};

#[test]
fn spend_check_receipt_or_list_refusal_needs_a_new_id() {
    for receipt in [
        Some(r#"{"ok":false,"code":"not_delivered","reason":"spend_check_unavailable"}"#),
        Some(
            r#"{"ok":false,"code":"not_delivered","reason":"error","runnerCode":"spend_check_unavailable","terminal":true}"#,
        ),
        None,
    ] {
        let mut app = App::at_studio();
        if let Some(receipt) = receipt {
            let request = app.sends("m1");
            assert_eq!(app.answers(&request, receipt), []);
        } else {
            app.has_taken("m1");
            let entry = json!({"reason": "spend_check_unavailable"});
            assert_eq!(
                app.shows(&[("m1", Shows::read("refused", entry.as_object().unwrap()))]),
                []
            );
        }
        assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
        assert!(app.offers("m1").send_again);
        assert_eq!(app.waits(MINUTE), [], "a receipt stops automatic tries");
        let actions = app.wants_again("m1", "m2");
        assert_eq!(id_in(&sent(&actions[1..])), "m2".as_id());
    }
}

#[test]
fn spend_check_with_an_ordinary_receipt_never_offers_to_resend_or_edit() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let receipt = r#"{"ok":true,"runId":"r1","error":{"providerCode":"spend_check_unavailable"}}"#;
    assert_eq!(app.answers(&request, receipt), []);
    assert_eq!(app.state("m1"), State::Taken { awaits: None });
    assert_eq!(app.offers("m1"), Offers::default());
    assert_eq!(app.shows(&[("m1", Shows::Arrived)]), []);
    assert!(!app.is_there("m1"));
    assert_eq!(app.waits(MINUTE), []);
}

#[test]
fn spend_check_own_wait_is_bounded_but_the_wait_behind_a_reply_isnt() {
    let queued: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../chat-facts/fixtures/spend-check-wait-v1/queued.json"
    )))
    .unwrap();
    let content = queued["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == "c-1")
        .unwrap()["content"]
        .as_object()
        .unwrap();
    let Shows::Waits { awaits: Some(own) } = Shows::read("waiting", content) else {
        panic!("a queued send has its own wait");
    };
    assert_eq!(own.reason, "spend_check");
    assert_eq!(own.deadline, Some(1_797_940_860_000));
    assert_eq!(own.without_end, None);

    for (cause, expected) in [
        ("spend_check", Some(PausedBy::SpendCheck)),
        ("spend_limit", Some(PausedBy::SpendLimit)),
        ("later_reason", None),
    ] {
        let content = json!({"awaits": {
            "party": "runner", "reason": "run_paused", "cause": cause, "deadlineMs": 60000,
        }});
        let Shows::Waits {
            awaits: Some(behind),
        } = Shows::read("waiting", content.as_object().unwrap())
        else {
            panic!("a queued send waits behind the reply");
        };
        assert_eq!(behind.deadline, expected.is_none().then_some(60_000));
        assert_eq!(
            behind.without_end,
            expected.map(|by| WithoutEnd::Refusal(ForNow::ReplyPaused(by)))
        );
    }
}
