use occipital_chat_list::Entry;
use serde_json::{Value, json};

use super::*;
use crate::transcript::{QueuedSend, Sender, turn};

const START: i64 = 1_797_940_800_000;
const AT_MINUTE: i64 = START + 60_000;
const SHORT: &str = "Waiting: your spending can’t be checked right now.";
const LONG: &str = "Waiting: your spending can’t be checked right now. The Spending Tracker may \
                    need attention. While it’s switched off, work goes on without limits.";
const BOUNDED: &str = "Waiting: your spending can’t be checked right now. It gives up at 12:01.";
const PAUSED: &str = fixture!("spend-check-wait-v1/paused.json");
const WITH_DEADLINE: &str = fixture!("spend-check-wait-v1/bounded.json");

fn entry(recorded: &str, id: &str) -> Value {
    let chat: Value = serde_json::from_str(recorded).unwrap();
    chat["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap()
        .clone()
}

fn run(recorded: &str) -> Value {
    entry(recorded, "chat")["content"]["lastRun"].take()
}

fn check_line(run: &LastRun, now: i64, words: &str, next: Option<i64>) {
    let ending = run.ending(now, Zone::Utc).unwrap();
    assert_eq!(ending.tone, Tone::Waiting);
    assert_eq!(ending.words, words);
    assert_eq!(run.spend_check_next_change(now), next);
    assert_eq!(run.spend_limit_paused(), None);
}

#[test]
fn spend_check_wait_is_stoppable_and_changes_at_one_minute() {
    let paused: LastRun = serde_json::from_value(run(PAUSED)).unwrap();
    let sender = Sender {
        interrupt: true,
        ..Sender::default()
    };
    assert_eq!(turn::stoppable(&sender, Some(&paused)), Some("r0"));
    assert_eq!(turn::stoppable(&Sender::default(), Some(&paused)), None);
    check_line(&paused, START, SHORT, Some(AT_MINUTE));
    check_line(&paused, AT_MINUTE - 1, SHORT, Some(AT_MINUTE));
    check_line(&paused, AT_MINUTE, LONG, None);
}

#[test]
fn spend_check_opened_late_already_shows_the_longer_line() {
    let now = AT_MINUTE + 1_000;
    let paused: LastRun = serde_json::from_value(run(PAUSED)).unwrap();
    check_line(&paused, now, LONG, None);

    let mut bounded = run(WITH_DEADLINE);
    let deadline = START + 120_000;
    bounded["awaits"]["deadlineMs"] = deadline.into();
    let bounded: LastRun = serde_json::from_value(bounded).unwrap();
    check_line(
        &bounded,
        now,
        "Waiting: your spending can’t be checked right now. It gives up at 12:02. The Spending \
         Tracker may need attention. While it’s switched off, work goes on without limits.",
        Some(deadline),
    );
}

#[test]
fn spend_check_deadline_and_minute_can_share_one_redraw() {
    let paused: LastRun = serde_json::from_value(run(WITH_DEADLINE)).unwrap();
    check_line(&paused, START, BOUNDED, Some(AT_MINUTE));
    check_line(&paused, AT_MINUTE, LONG, None);
}

#[test]
fn spend_check_without_a_past_start_keeps_its_deadline() {
    let mut missing = run(WITH_DEADLINE);
    missing["awaits"].as_object_mut().unwrap().remove("sinceMs");
    let mut future = run(WITH_DEADLINE);
    future["awaits"]["sinceMs"] = (START + 1).into();
    for mut bounded in [missing, future] {
        let paused: LastRun = serde_json::from_value(bounded.clone()).unwrap();
        check_line(&paused, START, BOUNDED, Some(AT_MINUTE));
        bounded["awaits"]
            .as_object_mut()
            .unwrap()
            .remove("deadlineMs");
        let paused: LastRun = serde_json::from_value(bounded).unwrap();
        check_line(&paused, START, SHORT, None);
    }
}

#[test]
fn spend_check_on_a_queued_send_has_its_own_deadline() {
    let queued = fixture!("spend-check-wait-v1/queued.json");
    let entry: Entry = serde_json::from_value(entry(queued, "c-1")).unwrap();
    let send = QueuedSend::of_entry(&entry).unwrap();
    assert_eq!(send.held_until(), None);
    let waits = send.waits("Alma", START, Zone::Utc).unwrap();
    assert_eq!(waits.line, BOUNDED);
    assert_eq!(waits.reason, None);
    assert_eq!(
        send.waits("Alma", AT_MINUTE, Zone::Utc).unwrap().line,
        SHORT
    );
    assert!(!send.unsent(), "only the computer can end this wait");
}

#[test]
fn spend_check_is_neither_a_limit_nor_an_unknown_pause() {
    let mut paused = run(PAUSED);
    let old: Value = serde_json::from_str(fixture!(
        "phone-reader-spend-limit-v1/01-last-run-paused-card-open.json"
    ))
    .unwrap();
    paused["spendLimit"] = old["lastRun"]["spendLimit"].clone();
    let parsed: LastRun = serde_json::from_value(paused).unwrap();
    assert!(parsed.spend_limit.as_ref().unwrap().card_id.is_some());
    check_line(&parsed, START, SHORT, Some(AT_MINUTE));

    let unknown: LastRun = serde_json::from_value(json!({
        "runId": "r1", "state": "paused", "reason": "later_reason",
        "awaits": {"party": "runner", "reason": "later_reason", "sinceMs": START}
    }))
    .unwrap();
    check_line(
        &unknown,
        START,
        "The Fonso is waiting and continues by itself.",
        None,
    );
    let sender = Sender {
        interrupt: true,
        ..Sender::default()
    };
    assert_eq!(turn::stoppable(&sender, Some(&unknown)), None);
}

#[test]
fn spend_check_error_stops_a_run_without_suggesting_a_resend() {
    let stopped: LastRun = serde_json::from_value(json!({
        "runId": "r1", "state": "error",
        "error": {"class": "transient", "providerCode": "spend_check_unavailable"},
        "awaits": {"party": "caller", "sinceMs": START, "nextMs": AT_MINUTE}
    }))
    .unwrap();
    let ending = stopped.ending(START, Zone::Utc).unwrap();
    assert_eq!(ending.tone, Tone::Stopped);
    assert_eq!(ending.words, "Stopped: your spending couldn’t be checked.");
    assert_eq!(stopped.spend_check_next_change(START), None);
}
