//! What a computer says of messages that were on their way when their chat was replaced by the one of a backup. Whether the
//! Fonso had them is lost, so nobody may be led to send them a second time.

use chat_outbox::{Command, Event, Shows, State, To, Why};
use serde_json::Value;

use crate::support::{App, DAY, OK, SECOND, at, done, replied, sent};

const SENDS: &str = include_str!("../../fixtures/chat-restore-outcomes-v1/sends.json");
const WAITERS: &str =
    include_str!("../../fixtures/chat-restore-waiters-v1.2/thal-waiters-v1.2-468628ae.json");

/// The same from CortexKit's own runner.
const RUNNER: &str =
    include_str!("../../fixtures/chat-restore-runner-v1/broca-restore-944dd1e9.json");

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
        !offers.send_again && !offers.edit && !offers.try_now && !offers.agree,
        "{name}: {offers:?}"
    );
}

#[test]
fn a_direct_answer_that_nobody_knows_the_end_of_leaves_only_delete() {
    let runner = ("runner".to_owned(), serde_json::from_str(RUNNER).unwrap());
    for (name, case) in cases().into_iter().chain([runner]) {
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

fn person_entries(page: &Value) -> impl Iterator<Item = &Value> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["kind"] == "person")
}

fn report(entry: &Value) -> (&str, Shows) {
    let id = entry["id"].as_str().unwrap();
    let state = entry["state"].as_str().unwrap_or_default();
    (
        id,
        Shows::read(state, entry["content"].as_object().unwrap()),
    )
}

#[test]
fn a_waiter_in_the_replaced_chat_settles_when_the_undo_shows_it() {
    let pages: Value = serde_json::from_str(WAITERS).unwrap();
    let outcomes: Value = serde_json::from_str(SENDS).unwrap();
    for kind in ["held", "queued"] {
        for view in ["full", "simple"] {
            let restore = &pages[kind]["restore"][view];
            let undo = &pages[kind]["undo"][view];
            assert_ne!(restore["log"], undo["log"], "{kind} {view}");
            let restored: Vec<_> = person_entries(restore).map(report).collect();
            let undone: Vec<_> = person_entries(undo).map(report).collect();
            let [(id, Shows::Arrived)] = undone.as_slice() else {
                panic!("{kind} {view}: expected one delivered message, got {undone:?}");
            };
            assert!(!restored.iter().any(|(other, _)| other == id));
            let text = person_entries(undo).next().unwrap()["content"]["text"]
                .as_str()
                .unwrap();

            // The replacement page is not an exact-id answer. Use the recorded
            // outcome of a separate exact read, changing only the entry's id.
            let mut outcome = outcomes["restore"][kind][kind]["entries"][0].clone();
            outcome["id"] = (*id).into();
            let unknown = [report(&outcome)];
            assert_eq!(unknown, [(*id, Shows::Unknown)]);

            for (sees_restore, reads_id) in [(true, true), (true, false), (false, false)] {
                let name = format!("{kind} {view}, restore={sees_restore}, exact read={reads_id}");
                let chat = at("test-computer", "opencode2", "test-chat");
                let mut app = App::new();
                assert_eq!(app.is_here("test-computer"), [], "{name}");
                let to = To::Chat {
                    chat: chat.clone(),
                    mode: None,
                };
                let line = to.line();
                let mut letter = app.letter(id, to);
                letter.text = text.into();
                let actions = app.does(Event::Send(letter));
                assert_eq!(actions[0], replied(id, Command::Send, done(id)), "{name}");
                let request = sent(&actions[1..]);
                let mut receipt: Value = serde_json::from_str(OK).unwrap();
                receipt["clientMessageId"] = (*id).into();
                assert_eq!(app.answers(&request, &receipt.to_string()), [], "{name}");
                let waiting = State::Taken { awaits: None };
                assert_eq!(app.state(id), waiting, "{name}");

                if sees_restore {
                    for _ in 0..2 {
                        assert_eq!(app.is_shown_by(chat.clone(), &restored), [], "{name}");
                        assert_eq!(app.state(id), waiting, "{name}");
                    }
                }
                if reads_id {
                    assert_eq!(app.is_shown_by(chat.clone(), &unknown), [], "{name}");
                    can_only_be_deleted(&app, id, &name);
                    assert_eq!(app.starts_again(SECOND), [], "{name}");
                    assert_eq!(app.is_here("test-computer"), [], "{name}");
                    assert_eq!(app.does(Event::Opened), [], "{name}");
                }
                assert_eq!(app.waits(DAY), [], "{name}");
                let local = app.outbox.messages(&line);
                assert_eq!(local.as_slice(), [app.message(id)], "{name}");
                assert_eq!(&*local[0].text, text, "{name}");
                if reads_id {
                    can_only_be_deleted(&app, id, &name);
                } else {
                    assert_eq!(app.state(id), waiting, "{name}");
                }

                for _ in 0..2 {
                    assert_eq!(app.is_shown_by(chat.clone(), &undone), [], "{name}");
                    assert!(app.outbox.messages(&line).is_empty(), "{name}");
                    assert!(!app.is_there(id), "{name}");
                }
            }
        }
    }
}
