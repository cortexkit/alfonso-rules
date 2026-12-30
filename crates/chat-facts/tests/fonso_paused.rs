//! What a list of Fonsos shows of a paused turn: the recorded answer, every form of the member, and the day on both sides of midnight.

use std::{fmt::Write as _, fs, path::Path};

use alfonso_chat_facts::{
    Language,
    clock::Zone,
    transcript::{FonsoPaused, LastRun},
};
use serde_json::{Value, json};

/// 2027-01-02 23:15:00 UTC.
const NEXT: i64 = 1_798_931_700_000;
/// The first moment of that day.
const MIDNIGHT: i64 = 1_798_848_000_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn paused(reason: &str, next: Option<i64>) -> FonsoPaused {
    let mut member = json!({"reason": reason, "since_ms": MIDNIGHT - DAY});
    if let Some(next) = next {
        member["next_ms"] = next.into();
    }
    FonsoPaused::read(&member).unwrap()
}

fn line(of: FonsoPaused, now: i64) -> String {
    of.line(now, Zone::Utc, Language::English)
}

/// What the chat of the same Fonso says under its last message.
fn chat(reason: &str, next: Option<i64>, now: i64, language: Language) -> String {
    let run =
        json!({"runId": "run-1", "state": "paused", "reason": reason, "resumeNotBeforeMs": next});
    let run: LastRun = serde_json::from_value(run).unwrap();
    run.ending(now, Zone::Utc, language).unwrap().words
}

#[test]
fn the_recorded_answer_says_when_the_next_try_is() {
    let answer = include_str!("../fixtures/fleet-paused-0115/response.paused.json");
    let answer: Value = serde_json::from_str(answer).unwrap();
    let fonso = FonsoPaused::read(&answer["agents"][0]["paused"]).unwrap();
    let next = 1_700_000_060_000;
    assert_eq!(line(fonso, next - 60_000), "Paused, next try 22:14");
    assert_eq!(line(fonso, next - DAY), "Paused, next try 14 Nov 22:14");
    assert_eq!(line(fonso, next), "Paused");
    assert_eq!(
        fonso.sentence(next - 60_000, Zone::Utc, Language::English),
        "Paused: the account’s usage limit was reached. Next try: 22:14."
    );
}

#[test]
fn the_sentence_is_the_one_of_the_chat() {
    for language in Language::ALL {
        for reason in ["account_limit", "spend_limit"] {
            for next in [Some(NEXT), None] {
                for now in [NEXT - DAY, NEXT - HOUR, NEXT, NEXT + DAY] {
                    let own = paused(reason, next).sentence(now, Zone::Utc, language);
                    assert_eq!(own, chat(reason, next, now, language));
                }
            }
        }
    }
}

#[test]
fn a_reason_that_nobody_knows_yet_says_only_that_the_turn_is_paused() {
    for reason in ["moon_phase", "Account_limit", "restart"] {
        let fonso = paused(reason, Some(NEXT));
        let now = NEXT - HOUR;
        assert_eq!(line(fonso, now), "Paused");
        for language in Language::ALL {
            let line = fonso.line(now, Zone::Utc, language);
            assert_eq!(fonso.sentence(now, Zone::Utc, language), line);
            assert_eq!(
                line,
                paused("account_limit", None).line(now, Zone::Utc, language)
            );
        }
        assert_eq!(fonso.next_wake(now, Zone::Utc), None);
    }
}

#[test]
fn a_member_without_a_reason_is_no_pause() {
    for member in [
        json!(null),
        json!(true),
        json!("account_limit"),
        json!(["account_limit"]),
        json!({}),
        json!({"since_ms": 1, "next_ms": NEXT}),
        json!({"reason": null, "next_ms": NEXT}),
        json!({"reason": 7, "next_ms": NEXT}),
        json!({"reason": ["account_limit"]}),
        json!({"reason": ""}),
        json!({"reason": " "}),
    ] {
        assert_eq!(FonsoPaused::read(&member), None, "{member}");
    }
}

#[test]
fn a_time_that_cannot_be_right_is_left_out_and_the_turn_is_paused_all_the_same() {
    for next in [
        json!(null),
        json!("1798931700000"),
        json!(1_798_931_700_000.5),
        json!(true),
        json!([NEXT]),
        json!({"ms": NEXT}),
        json!(-1),
        json!(i64::MIN),
        json!(i64::MAX),
        json!(u64::MAX),
        json!(1e300),
        // Microseconds in the place of milliseconds.
        json!(NEXT * 1000),
        // The same day of another year would read like today.
        json!(NEXT + 365 * DAY),
    ] {
        for since in [json!(MIDNIGHT), json!("yesterday"), json!(null)] {
            let member = json!({"reason": "account_limit", "since_ms": since, "next_ms": next});
            let fonso = FonsoPaused::read(&member).unwrap();
            for now in [NEXT - HOUR, NEXT, 0, -1, i64::MIN, i64::MAX] {
                assert_eq!(line(fonso, now), "Paused", "{member} at {now}");
                assert_eq!(
                    fonso.sentence(now, Zone::Utc, Language::English),
                    "Paused: the account’s usage limit was reached."
                );
                assert_eq!(fonso.next_wake(now, Zone::Utc), None, "{member} at {now}");
            }
        }
    }
}

#[test]
fn only_null_ends_the_pause_in_a_patch() {
    let held = Some(paused("account_limit", Some(NEXT)));
    assert_eq!(FonsoPaused::after_patch(held, None), held);
    assert_eq!(FonsoPaused::after_patch(None, None), None);
    assert_eq!(FonsoPaused::after_patch(held, Some(&Value::Null)), None);
    let other = json!({"reason": "spend_limit", "since_ms": 5});
    for before in [held, None] {
        let after = FonsoPaused::after_patch(before, Some(&other));
        assert_eq!(after, Some(paused("spend_limit", None)));
    }
}

/// The line stays the same until the time that `next_wake` gave, and changes at exactly that time.
#[test]
fn the_line_changes_at_midnight_and_at_the_next_try_and_says_so() {
    let fonso = paused("spend_limit", Some(NEXT));
    for (now, says, wake) in [
        (
            NEXT - 2 * DAY,
            "Paused, next try 2 Jan 23:15",
            Some(MIDNIGHT),
        ),
        (MIDNIGHT - 1, "Paused, next try 2 Jan 23:15", Some(MIDNIGHT)),
        (MIDNIGHT, "Paused, next try 23:15", Some(NEXT)),
        (NEXT - 1, "Paused, next try 23:15", Some(NEXT)),
        (NEXT, "Paused", None),
        (NEXT + 1, "Paused", None),
    ] {
        assert_eq!(line(fonso, now), says);
        assert_eq!(fonso.next_wake(now, Zone::Utc), wake, "{says}");
    }
    let at_midnight = paused("account_limit", Some(MIDNIGHT));
    assert_eq!(
        line(at_midnight, MIDNIGHT - 1),
        "Paused, next try 2 Jan 00:00"
    );
    assert_eq!(
        at_midnight.next_wake(MIDNIGHT - 1, Zone::Utc),
        Some(MIDNIGHT)
    );
}

/// The device's own zone can't be given to a test, so this one runs once more by itself for each zone.
#[cfg(unix)]
#[test]
fn the_day_is_the_one_of_the_time_zone() {
    const ZONE: &str = "FONSO_PAUSED_ZONE";
    // The zone, the next try, the line right before its day begins there and on it, and when the day begins.
    let zones: [(&str, i64, &str, &str, i64); 4] = [
        // Nine hours ahead: the next try is on the next day there.
        (
            "JST-9",
            NEXT,
            "Paused, next try 3 Jan 08:15",
            "Paused, next try 08:15",
            MIDNIGHT + 15 * HOUR,
        ),
        (
            "PST8",
            NEXT,
            "Paused, next try 2 Jan 15:15",
            "Paused, next try 15:15",
            MIDNIGHT + 8 * HOUR,
        ),
        // The clocks go forward at 02:00 on 28 March 2027, between the beginning of the day and the next try.
        (
            "CET-1CEST,M3.5.0,M10.5.0/3",
            1_806_228_000_000,
            "Paused, next try 28 Mar 12:00",
            "Paused, next try 12:00",
            1_806_188_400_000,
        ),
        // There they go forward at midnight on 14 March 2027, so that day begins at 01:00.
        (
            "AAA3BBB,M3.2.0/0,M11.1.0/0",
            1_805_036_400_000,
            "Paused, next try 14 Mar 13:00",
            "Paused, next try 13:00",
            1_804_993_200_000,
        ),
    ];
    if let Some(zone) = std::env::var_os(ZONE) {
        let (_, next, before, after, begins) =
            zones.into_iter().find(|one| *one.0 == *zone).unwrap();
        let fonso = paused("account_limit", Some(next));
        let says = |now| fonso.line(now, Zone::Local, Language::English);
        assert_eq!(says(begins - 1), before);
        assert_eq!(fonso.next_wake(begins - 1, Zone::Local), Some(begins));
        assert_eq!(says(begins), after);
        assert_eq!(fonso.next_wake(begins, Zone::Local), Some(next));
        return;
    }
    for (zone, ..) in zones {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "the_day_is_the_one_of_the_time_zone"])
            .env("TZ", zone)
            .env(ZONE, zone)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(
            run.status.success() && said.contains("1 passed"),
            "{zone}: {said}"
        );
    }
}

/// As a person reads it in each language. After a change of words, run this test with `UPDATE=1` and read the files.
#[test]
fn all_lines_read_as_they_did() {
    let mut changed = Vec::new();
    for language in Language::ALL {
        let mut page = String::new();
        for (reason, next) in [
            ("account_limit", Some(NEXT)),
            ("account_limit", None),
            ("spend_limit", Some(NEXT)),
            ("spend_limit", None),
            ("a_newer_reason", Some(NEXT)),
        ] {
            for (when, now) in [
                ("the day before", NEXT - DAY),
                ("on the day", NEXT - HOUR),
                ("later", NEXT),
            ] {
                if next.is_none() && now != NEXT {
                    continue;
                }
                let time = if next.is_some() {
                    when
                } else {
                    "without a time"
                };
                let fonso = paused(reason, next);
                let line = fonso.line(now, Zone::Utc, language);
                let sentence = fonso.sentence(now, Zone::Utc, language);
                writeln!(page, "{reason}, {time}\n    {line}\n    {sentence}\n").unwrap();
            }
        }
        let name = format!("fonso-paused.{}.txt", language.tag());
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(&name);
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &page).unwrap();
        }
        if !fs::read_to_string(&path).is_ok_and(|before| before == page) {
            changed.push(name);
        }
    }
    assert!(
        changed.is_empty(),
        "run this test with UPDATE=1 and read what changed in {changed:?}"
    );
}
