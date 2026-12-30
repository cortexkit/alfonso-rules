//! What a computer says of messages that were on their way when their chat was replaced by the one of a backup. Whether the
//! Fonso had them is lost, so nobody may be led to send them a second time.

use chat_outbox::{Shows, Why};
use serde_json::Value;

use crate::support::{App, DAY, SECOND};

const SENDS: &str = include_str!("../../fixtures/chat-restore-outcomes-v1/sends.json");

/// Each recorded case, with its name.
fn cases() -> Vec<(String, Value)> {
    let all: Value = serde_json::from_str(SENDS).unwrap();
    let cases: Vec<_> = all
        .as_object()
        .unwrap()
        .iter()
        .flat_map(|(step, chats)| {
            let chats = chats.as_object().unwrap().iter();
            chats.map(move |(chat, case)| (format!("{step} {chat}"), case.clone()))
        })
        .collect();
    assert_eq!(cases.len(), 11);
    cases
}

#[track_caller]
fn can_only_be_deleted(app: &App, id: &str, name: &str) {
    assert_eq!(app.why(id), Why::MayHaveArrived, "{name}");
    let offers = app.offers(id);
    assert!(offers.delete, "{name}: {offers:?}");
    assert!(
        !offers.send_again && !offers.edit && !offers.try_now,
        "{name}: {offers:?}"
    );
}

#[test]
fn a_direct_answer_that_nobody_knows_the_end_of_leaves_only_delete() {
    for (name, case) in cases() {
        let direct = &case["direct"];
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.refuses(
            &request,
            direct["code"].as_str().unwrap(),
            &direct["detail"].to_string(),
        );
        can_only_be_deleted(&app, "m1", &name);
        // The chat of the backup doesn't know the message, and that proves nothing.
        assert_eq!(app.shows(&[("m1", Shows::NeverSeen)]), [], "{name}");
        can_only_be_deleted(&app, "m1", &name);
        app.starts_again(SECOND);
        app.is_here("studio");
        app.shows(&[("m1", Shows::NeverSeen)]);
        assert_eq!(app.waits(DAY), [], "{name}");
        can_only_be_deleted(&app, "m1", &name);
        // After an undo, the first chat is back and has it.
        app.shows(&[("m1", Shows::Arrived)]);
        assert!(!app.is_there("m1"), "{name}");
    }
}

/// These stand in the chat's list, where the page draws them without an offer.
#[test]
fn what_the_list_calls_unknown_is_never_sent_again() {
    for (name, case) in cases() {
        for way in ["queued", "held"] {
            let entry = &case[way]["entries"][0];
            let shows = Shows::read(
                entry["state"].as_str().unwrap(),
                entry["content"].as_object().unwrap(),
            );
            assert_eq!(shows, Shows::Unknown, "{name} {way}");
            let mut app = App::at_studio();
            app.has_taken(way);
            app.shows(&[(way, shows)]);
            app.starts_again(SECOND);
            assert_eq!(app.is_here("studio"), [], "{name} {way}");
            assert_eq!(app.waits(DAY), [], "{name} {way}");
            if app.is_there(way) {
                assert!(!app.offers(way).send_again, "{name} {way}");
            }
        }
    }
}
