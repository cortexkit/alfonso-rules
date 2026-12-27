use serde_json::json;

use super::*;

/// 24 December 2026, 14:06 in UTC.
const AT: i64 = 1_798_121_160_000;
const DAY: i64 = 86_400_000;

fn record(data: Value) -> Value {
    json!({"sender": "colliculus", "view": "nv1:colliculus:call:1", "data": data})
}

fn data() -> Value {
    json!({"call_id": "a-call", "started_at_ms": AT, "duration_ms": 372_000, "camera": true,
        "lines": [{"who": "person", "text": "Is the harbour walk open?"},
            {"who": "fonso", "text": "It is, all day."}],
        "omitted_lines": 0, "passed_on": ["send-1"]})
}

fn read(data: Value, entry: &str) -> (Option<CallRecord>, Vec<String>) {
    let mut call = None;
    let logged = crate::log::capture(|| call = CallRecord::of(&record(data), entry));
    (call, logged)
}

fn with(member: &str, value: Value) -> CallRecord {
    let mut data = data();
    data[member] = value;
    read(data, "with").0.expect("the record reads")
}

#[test]
fn a_record_gives_every_member() {
    let (call, logged) = read(data(), "whole");
    let said = |who, text: &str| Spoken {
        who,
        text: text.into(),
    };
    let whole = CallRecord {
        call_id: "a-call".into(),
        started_at_ms: AT,
        duration_ms: 372_000,
        camera: Some(true),
        lines: vec![
            said(Who::Person, "Is the harbour walk open?"),
            said(Who::Fonso, "It is, all day."),
        ],
        omitted_lines: 0,
        passed_on: vec!["send-1".into()],
    };
    assert_eq!(call, Some(whole));
    assert!(logged.is_empty(), "{logged:?}");
}

#[test]
fn another_view_version_or_sender_is_no_call() {
    assert_eq!(read(data(), "supported-view").0.unwrap().call_id, "a-call");
    for (sender, view) in [
        ("colliculus", "nv1:colliculus:call:2"),
        ("colliculus", "nv1:colliculus:call:10"),
        ("colliculus", "nv1:colliculus:hand_off:1"),
        ("aft", "nv1:colliculus:call:1"),
        ("aft", "nv1:aft:call:1"),
    ] {
        let mut record = record(data());
        record["sender"] = sender.into();
        record["view"] = view.into();
        let logged = crate::log::capture(|| {
            assert_eq!(CallRecord::of(&record, view), None, "{sender} {view}");
        });
        assert!(logged.is_empty(), "it isn't broken: {logged:?}");
    }
}

/// The words of a call stand in the record beside what is broken in it, and
/// can be what is broken.
#[test]
fn a_record_with_a_member_missing_or_of_another_type_is_logged_without_its_words() {
    let members = [
        "call_id",
        "started_at_ms",
        "duration_ms",
        "lines",
        "omitted_lines",
        "passed_on",
    ];
    for member in members {
        let mut missing = data();
        missing.as_object_mut().unwrap().remove(member);
        let mut other = data();
        other[member] = json!({"text": "It is, all day."});
        for (data, how) in [(missing, "missing"), (other, "another type")] {
            let entry = format!("{member} {how}");
            let (call, logged) = read(data, &entry);
            assert_eq!(call, None, "{entry}");
            let [line] = logged.as_slice() else {
                panic!("{entry}: {logged:?}");
            };
            assert!(line.contains(&entry) && line.ends_with(member), "{line}");
            assert!(!line.contains("all day"), "{line}");
        }
    }
    for (member, value) in [
        ("duration_ms", json!(-1)),
        ("camera", json!("It is, all day.")),
        ("passed_on", json!(["send-1", 7])),
        ("lines", json!([{"who": "person"}])),
    ] {
        let mut data = data();
        data[member] = value.clone();
        let (call, logged) = read(data, &format!("{member} is {value}"));
        assert_eq!((call, logged.len()), (None, 1), "{member}");
    }
}

#[test]
fn a_line_of_an_unknown_speaker_is_left_out_and_logged_without_its_words() {
    let mut data = data();
    let lines = data["lines"].as_array_mut().unwrap();
    lines.insert(1, json!({"who": "guest", "text": "Hello, everybody"}));
    lines.insert(1, json!({"text": "Hello, everybody"}));
    let (call, logged) = read(data.clone(), "a guest");
    let call = call.expect("the rest of it reads");
    let who: Vec<Who> = call.lines.iter().map(|line| line.who).collect();
    assert_eq!(who, [Who::Person, Who::Fonso]);
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert!(logged[0].ends_with("unknown speaker: 2"), "{logged:?}");
    assert!(!logged[0].contains("everybody") && !logged[0].contains("harbour"));
    assert!(read(data, "a guest").1.is_empty(), "it is said once");
}

#[test]
fn a_length_is_in_seconds_then_in_whole_minutes_then_with_hours() {
    for (ms, words) in [
        (0, "Call \u{b7} 0 s"),
        (45_250, "Call \u{b7} 45 s"),
        (59_999, "Call \u{b7} 59 s"),
        (60_000, "Call \u{b7} 1 min"),
        (419_999, "Call \u{b7} 6 min"),
        (3_599_999, "Call \u{b7} 59 min"),
        (3_600_000, "Call \u{b7} 1 h"),
        (4_325_000, "Call \u{b7} 1 h 12 min"),
    ] {
        assert_eq!(
            with("duration_ms", ms.into()).title(crate::Language::English),
            words
        );
    }
}

#[test]
fn a_card_says_when_no_words_were_kept() {
    let call = with("lines", json!([]));
    assert!(!call.has_words());
    assert_eq!(
        call.under("14:06".into(), crate::Language::English),
        "14:06 \u{b7} What was said on this call wasn\u{2019}t kept."
    );
    let call = with("lines", data()["lines"].clone());
    assert_eq!(
        call.under("14:06".into(), crate::Language::English),
        "14:06 \u{b7} Read the whole conversation"
    );
}

#[test]
fn a_page_says_that_the_start_is_missing() {
    assert_eq!(
        start_missing(crate::Language::English),
        "The start of this call isn\u{2019}t here. Only the last part of a long call is kept."
    );
}

#[test]
fn a_page_names_the_day_the_time_the_length_and_a_camera_that_was_on() {
    let heading = |camera: Value, now| {
        with("camera", camera).heading(now, Zone::Utc, crate::Language::English)
    };
    let on = json!(true);
    assert_eq!(
        heading(on.clone(), AT),
        "Today, 14:06 \u{b7} 6 min \u{b7} Camera on"
    );
    assert_eq!(heading(json!(false), AT), "Today, 14:06 \u{b7} 6 min");
    assert_eq!(heading(Value::Null, AT), "Today, 14:06 \u{b7} 6 min");
    let off = json!(false);
    let day = |now| heading(off.clone(), now);
    assert_eq!(day(AT + DAY), "Yesterday, 14:06 \u{b7} 6 min");
    assert_eq!(day(AT + 2 * DAY), "24 Dec, 14:06 \u{b7} 6 min");
    assert_eq!(day(AT + 30 * DAY), "24 Dec 2026, 14:06 \u{b7} 6 min");
    // A time that no calendar has is left out, not made up.
    let call = with("started_at_ms", i64::MAX.into());
    assert_eq!(
        call.heading(AT, Zone::Utc, crate::Language::English),
        "6 min \u{b7} Camera on"
    );
}
