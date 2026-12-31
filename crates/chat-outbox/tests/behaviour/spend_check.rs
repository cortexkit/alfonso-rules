use chat_outbox::{ForNow, Offers, PausedBy, Shows, State, WaitsFor, Why, WithoutEnd};
use serde_json::{Value, json};

use crate::support::{App, MINUTE, SECOND, guarded, studio};

#[test]
fn a_spend_check_refusal_can_only_go_again_from_the_list() {
    for receipt in [
        Some(r#"{"ok":false,"code":"not_delivered","reason":"spend_check_unavailable"}"#),
        Some(
            r#"{"ok":false,"code":"not_delivered","reason":"error","runnerCode":"spend_check_unavailable","terminal":true}"#,
        ),
        Some(r#"{"ok":false,"code":"not_delivered","reason":"spending_unsettled"}"#),
        None,
    ] {
        let mut app = App::at_studio();
        if let Some(receipt) = receipt {
            let request = app.sends("m1");
            assert_eq!(app.answers(&request, receipt), []);
            assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
        } else {
            app.has_taken("m1");
        }
        app.offers_retry_at(studio());
        assert!(!app.offers("m1").send_again);
        assert_eq!(app.waits(MINUTE), [], "a receipt stops automatic tries");
        let entry = json!({"state":"unsent", "reason":"spend_check_unavailable"});
        assert_eq!(
            app.shows(&[("m1", Shows::read("refused", entry.as_object().unwrap()))]),
            []
        );
        assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
        assert!(app.offers("m1").send_again);
        guarded(&app.wants_again("m1", "m2"), "m1", "m2");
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

fn recorded(file: &str, folder: &str) -> Shows {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../chat-facts/fixtures");
    let read = std::fs::read_to_string(path.join(folder).join(file)).unwrap();
    let chat: Value = serde_json::from_str(&read).unwrap();
    let mut entries = chat["entries"].as_array().unwrap().iter();
    let entry = entries.find(|entry| entry["id"] == "c-1").unwrap();
    let content = entry["content"].as_object().unwrap();
    Shows::read(entry["state"].as_str().unwrap_or("settled"), content)
}

/// Only the message that never reached the chat can go again. The one that is stored has arrived, whatever became of the reply.
#[test]
fn earlier_spending_that_was_not_added_up_in_time_sends_only_what_never_arrived() {
    let of = |file| recorded(file, "chat-list-spending-unsettled-v1");
    let mut app = App::at_studio();
    app.has_taken("m1");
    let waits = of("queued.json");
    let Shows::Waits { awaits: Some(own) } = &waits else {
        panic!("a queued send has its own wait");
    };
    assert_eq!(
        (own.reason.as_str(), &own.without_end),
        ("spending_unsettled", &None)
    );
    app.shows(&[("m1", waits)]);
    assert!(!app.offers("m1").send_again);
    app.shows(&[("m1", of("unsent.json"))]);
    assert_eq!(app.why("m1"), Why::SpendCheckUnavailable);
    app.offers_retry_at(studio());
    guarded(&app.wants_again("m1", "m2"), "m1", "m2");

    let mut app = App::at_studio();
    app.has_taken("m1");
    app.shows(&[("m1", of("stored.json"))]);
    assert!(!app.is_there("m1"));
}

#[test]
fn a_direct_refusal_for_unsettled_spending_tries_again_by_itself() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(app.refuses(&request, "spending_unsettled", ""), []);
    assert_eq!(app.waits(10 * SECOND), []);
    let WaitsFor::Refusal { by, .. } = app.waits_for("m1") else {
        panic!("it goes again by itself");
    };
    assert_eq!(by, ForNow::SpendCheck);
}

#[test]
fn a_message_whose_folder_is_gone_names_the_folder_if_the_computer_did() {
    for (file, folder) in [
        ("queued.json", Some("/example/project-moved")),
        ("without-path.json", None),
    ] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        app.shows(&[("m1", recorded(file, "chat-list-folder-gone-v2"))]);
        let path = folder.map(str::to_owned);
        assert_eq!(app.why("m1"), Why::NoFolder { path });
        app.offers_retry_at(studio());
        assert!(app.offers("m1").send_again);
    }
}

/// A no to the card about the cost is the person's word. Nothing asks them again until they press "Send again" themselves, whatever class
/// the runner gives the refusal, and then it's a new request.
#[test]
fn a_message_whose_cost_wasnt_allowed_waits_for_the_person() {
    let detail = json!({"limit": {"reason": "declined"}});
    let refused = |class| {
        json!({"code": "runner_refused", "detail": {
            "class": class, "runnerCode": "spend_limit_reached", "limit": {"reason": "declined"},
        }})
    };
    for (answer, is_refused) in [
        (
            json!({"ok": false, "code": "not_delivered", "reason": "spend_limit_reached", "detail": detail}),
            false,
        ),
        (
            json!({"ok": false, "code": "not_delivered", "reason": "error", "runnerCode": "spend_limit_reached",
                "terminal": true, "detail": detail}),
            false,
        ),
        (refused("transient"), true),
        (refused("final"), true),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        let next = if is_refused {
            app.refuses(&request, "runner_refused", &answer["detail"].to_string())
        } else {
            app.answers(&request, &answer.to_string())
        };
        assert_eq!(next, []);
        assert_eq!(app.why("m1"), Why::CostDeclined);
        assert_eq!(app.waits(24 * 60 * MINUTE), [], "{answer}");

        app.offers_retry_at(studio());
        let entry = json!({"state": "unsent", "reason": "spend_limit_reached", "detail": detail});
        app.shows(&[("m1", Shows::read("refused", entry.as_object().unwrap()))]);
        assert_eq!(app.why("m1"), Why::CostDeclined);
        guarded(&app.wants_again("m1", "m2"), "m1", "m2");
    }

    // A full limit with room later on is another matter, and so is a reason of a later version.
    for reason in ["limit_reached", "later"] {
        let entry = json!({"state": "unsent", "reason": "spend_limit_reached",
            "detail": {"limit": {"reason": reason}}});
        let mut app = App::at_studio();
        app.has_taken("m1");
        app.shows(&[("m1", Shows::read("refused", entry.as_object().unwrap()))]);
        assert_ne!(app.why("m1"), Why::CostDeclined);
    }
}

/// What Chat Views sends after such a no: the refusal of a message it was just given, and the entry of one that had waited.
#[test]
fn a_recorded_no_to_the_cost_stops_the_message() {
    const REFUSED: &str =
        include_str!("../../../chat-facts/fixtures/chat-list-declined-v1/refused.json");
    const UNSENT: &str =
        include_str!("../../../chat-facts/fixtures/chat-list-declined-v1/unsent.json");
    let mut app = App::at_studio();
    let request = app.sends("m1");
    assert_eq!(app.refuses(&request, "runner_refused", REFUSED), []);
    assert_eq!(app.why("m1"), Why::CostDeclined);
    assert_eq!(app.waits(24 * 60 * MINUTE), []);

    let entry: serde_json::Value = serde_json::from_str(UNSENT).unwrap();
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.shows(&[(
        "m1",
        Shows::read(
            entry["state"].as_str().unwrap(),
            entry["content"].as_object().unwrap(),
        ),
    )]);
    assert_eq!(app.why("m1"), Why::CostDeclined);
    assert_eq!(app.waits(24 * 60 * MINUTE), []);
}
