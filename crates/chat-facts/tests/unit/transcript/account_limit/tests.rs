use super::*;
use serde_json::{Value, json};

const RESET: i64 = 1_800_000_840_000; // Fri 15 Jan 2027 at 08:14 UTC

#[test]
fn account_limit_ending_names_the_published_window() {
    for (sample, now, expected) in [
        (
            fixture!("phone-reader-limit-window-v1/01-last-run-five-hour.json"),
            1_800_000_000_000,
            "No answer: the Fonso’s account is at its 5-hour limit. It resets in 14 min.",
        ),
        (
            fixture!("phone-reader-limit-window-v1/02-last-run-seven-day.json"),
            1_800_000_000_000,
            "No answer: the Fonso’s account is at its weekly limit. It resets in 14 min.",
        ),
        (
            fixture!("phone-reader-limit-window-v1/03-last-run-window-unknown.json"),
            1_800_000_000_000,
            "No answer: the Fonso’s account is at its usage limit. It resets in 14 min.",
        ),
        (
            fixture!("phone-reader-limit-window-v1/04-last-run-seven-day-thalamus.json"),
            4_102_178_400_000,
            "No answer: the Fonso’s account is at its weekly limit. It resets in 3 days, on Fri at 00:00.",
        ),
        (
            fixture!("phone-reader-limit-window-v3/05-last-run-chatgpt-usage-limit-thalamus.json"),
            1_797_333_844_000,
            "No answer: the Fonso’s account is at its weekly limit. It resets in 3 days, on Sat at 04:05.",
        ),
    ] {
        let mut facts: Value = serde_json::from_str(sample).unwrap();
        let run: LastRun = serde_json::from_value(facts["lastRun"].take()).unwrap();
        let ending = run
            .ending(now, Zone::Utc, crate::Language::English)
            .unwrap();
        assert_eq!(ending.words, expected);
        assert_eq!(ending.tone, Tone::Waiting);
        assert_eq!(ending.said, run.awaits.and_then(|awaits| awaits.message));
    }
}

#[test]
fn account_limit_ending_does_not_call_a_routing_recheck_a_reset() {
    let sample = fixture!("phone-reader-limit-window-v3/04-last-run-seven-day-thalamus.json");
    let mut facts: Value = serde_json::from_str(sample).unwrap();
    let run: LastRun = serde_json::from_value(facts["lastRun"].take()).unwrap();
    let now = 1_767_225_600_000;
    assert_eq!(run.awaits.as_ref().unwrap().next_ms, Some(now + 120_000));
    assert!(run.account_limit_reset().is_none());
    let ending = run
        .ending(now, Zone::Utc, crate::Language::English)
        .unwrap();
    assert_eq!(
        ending.words,
        "No answer: the Fonso’s account is at its weekly limit."
    );
    assert_eq!(ending.tone, Tone::Waiting);
}

#[test]
fn account_limit_ending_without_a_reset_names_open_windows() {
    for (window, expected) in [
        (
            "monthly",
            "No answer: the Fonso’s account is at its monthly limit.",
        ),
        (
            "credit",
            "No answer: the Fonso’s account has used up its credits.",
        ),
        (
            "some_future_window",
            "No answer: the Fonso’s account is at its usage limit.",
        ),
    ] {
        let run: LastRun = serde_json::from_value(json!({
                "runId": "r1", "state": "error",
                "error": {"class": "transient", "providerCode": "account_limit_exhausted", "limitWindow": window}
            }))
            .unwrap();
        assert_eq!(
            run.ending(RESET, Zone::Utc, crate::Language::English)
                .unwrap()
                .words,
            expected
        );
        assert!(run.account_limit_reset().is_none());
    }
}

#[test]
fn account_limit_ending_words_each_reset_span() {
    let reset = AccountLimitReset(RESET);
    for (left, expected) in [
        (MINUTE - 1, "It resets in under a minute."),
        (MINUTE, "It resets in 1 min."),
        (25 * MINUTE + 999, "It resets in 25 min."),
        (HOUR, "It resets in 1 h, at 08:14."),
        (2 * HOUR + 14 * MINUTE, "It resets in 2 h 14 min, at 08:14."),
        (DAY, "It resets in 1 day, on Fri at 08:14."),
        (3 * DAY + HOUR, "It resets in 3 days, on Fri at 08:14."),
        (0, "It reset at 08:14."),
        (-DAY, "It reset on Fri at 08:14."),
    ] {
        assert_eq!(
            reset
                .sentence(RESET - left, Zone::Utc, crate::Language::English)
                .unwrap(),
            expected
        );
    }
}

#[test]
fn account_limit_ending_wakes_at_the_minute_change_and_reset() {
    let reset = AccountLimitReset(RESET);
    for (left, expected) in [
        (2 * MINUTE + 17_000, Some(RESET - 2 * MINUTE + 1)),
        (MINUTE, Some(RESET - MINUTE + 1)),
        (MINUTE - 1, Some(RESET)),
        (0, None),
        (-1, None),
    ] {
        assert_eq!(reset.next_wake(RESET - left, Zone::Utc), expected);
    }
}
