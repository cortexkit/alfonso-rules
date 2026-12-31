use super::*;
use crate::transcript::Tone;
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
    let reset = AccountLimitReset {
        at_ms: RESET,
        name_reset: false,
    };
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
    let reset = AccountLimitReset {
        at_ms: RESET,
        name_reset: false,
    };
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

fn ended(snapshot: Option<Value>, failed_reset_ms: Option<i64>) -> LastRun {
    let mut error = json!({
        "class": "transient", "providerCode": "account_limit_exhausted",
        "limitWindow": "five_hour", "resetsAtMs": failed_reset_ms, "retryAfterSecs": 120,
    });
    if let Some(snapshot) = snapshot {
        error["poolReset"] = snapshot;
    }
    serde_json::from_value(json!({
        "runId": "r1", "state": "error", "error": error,
        "awaits": {"party": "caller", "sinceMs": RESET - HOUR, "nextMs": RESET - MINUTE}
    }))
    .unwrap()
}

fn words(run: &LastRun, now: i64) -> String {
    run.ending(now, Zone::Utc, Language::English).unwrap().words
}

#[test]
fn published_pool_time_names_the_reset_and_validates_the_date() {
    let reset = AccountLimitReset::from_pool_time(RESET).unwrap();
    assert_eq!(reset.resets_at_ms(), RESET);
    assert_eq!(
        reset
            .sentence(RESET - MINUTE, Zone::Utc, Language::English)
            .as_deref(),
        Some("Next account reset in 1 min.")
    );
    assert_eq!(
        reset.next_wake(RESET - MINUTE, Zone::Utc),
        Some(RESET - MINUTE + 1)
    );
    assert_eq!(AccountLimitReset::from_pool_time(i64::MAX), None);
}

#[test]
fn a_repeated_enqueue_keeps_the_retry_and_reset_separate() {
    let mut result = json!({
        "ok": false, "terminal": true, "code": "not_delivered", "reason": "routing_refused",
        "runnerCode": "account_selection_refused", "retryAfterMs": 120_000,
        "poolReset": {"accounts": 3, "resetsAtMs": 1_900_000_300_000_i64, "limitWindow": "seven_day"}
    });
    assert_eq!(
        AccountLimitReset::from_detail(&result)
            .unwrap()
            .resets_at_ms(),
        1_900_000_300_000
    );
    result["poolReset"] = json!({"accounts": 3});
    assert!(AccountLimitReset::from_detail(&result).is_none());
}

#[test]
fn a_direct_refusal_has_only_the_pool_clock() {
    let mut detail = json!({
        "runnerCode":"account_limit_exhausted", "retryAfterMs": 5_000, "resetsAtMs": RESET + DAY,
        "poolReset":{"accounts": 1}
    });
    assert!(AccountLimitReset::from_detail(&detail).is_none());
    detail["poolReset"] = json!({"accounts": 3, "resetsAtMs": RESET, "limitWindow":"five_hour"});
    for code in ["account_limit_exhausted", "account_selection_refused"] {
        detail["runnerCode"] = json!(code);
        assert_eq!(
            AccountLimitReset::from_detail(&detail)
                .unwrap()
                .resets_at_ms(),
            RESET
        );
    }
    detail["runnerCode"] = json!("concurrency_full");
    assert!(AccountLimitReset::from_detail(&detail).is_none());
}

#[test]
fn pool_reset_uses_the_pool_clock_without_renaming_the_failed_window() {
    let run = ended(
        Some(json!({"accounts": 3, "resetsAtMs": RESET, "limitWindow": "seven_day"})),
        Some(RESET + DAY),
    );
    let now = RESET - 2 * DAY;
    assert_eq!(
        words(&run, now),
        "No answer: the Fonso’s account is at its 5-hour limit. Next account reset in 2 days, on Fri at 08:14."
    );
    let reset = run.account_limit_reset().unwrap();
    assert_eq!(reset.resets_at_ms(), RESET);
    assert_eq!(reset.next_wake(now, Zone::Utc), Some(now + 1));
    assert_eq!(reset.next_wake(RESET - 1, Zone::Utc), Some(RESET));
    assert_eq!(reset.next_wake(RESET, Zone::Utc), None);
    assert!(words(&run, RESET).ends_with("Next account reset was at 08:14."));
    assert!(words(&run, RESET + DAY).ends_with("Next account reset was on Fri at 08:14."));
    assert_eq!(run.error.as_ref().unwrap().resets_at_ms, Some(RESET + DAY));
    assert_eq!(run.awaits.as_ref().unwrap().next_ms, Some(RESET - MINUTE));
}

#[test]
fn pool_reset_falls_back_only_to_the_failed_accounts_provider_clock() {
    let now = RESET - MINUTE;
    for (pool, failed_at, suffix) in [
        (None, Some(RESET), "It resets in 1 min."),
        (
            Some(json!({"accounts": 1})),
            Some(RESET),
            "It resets in 1 min.",
        ),
        (Some(json!({"accounts": 2})), Some(RESET), "5-hour limit."),
        (None, None, "5-hour limit."),
        (Some(json!({"accounts": 1})), None, "5-hour limit."),
        (Some(json!({"accounts": 2})), None, "5-hour limit."),
    ] {
        assert!(words(&ended(pool, failed_at), now).ends_with(suffix));
    }
    let single = ended(
        Some(json!({"accounts": 1, "resetsAtMs": RESET, "limitWindow": "future_window"})),
        Some(RESET + DAY),
    );
    assert!(words(&single, now).ends_with("It resets in 1 min."));
    let reserve = ended(
        Some(json!({"accounts": 3, "resetsAtMs": now + 40_000, "limitWindow": "five_hour"})),
        None,
    );
    assert!(words(&reserve, now).ends_with("Next account reset in under a minute."));
}

#[test]
fn malformed_pool_reset_never_erases_an_ending_or_provides_a_date() {
    for snapshot in [
        Value::Null,
        json!([]),
        json!({}),
        json!({"accounts": "2"}),
        json!({"accounts": 1.5}),
        json!({"accounts": 0}),
        json!({"accounts": -1}),
        json!({"accounts": 1, "resetsAtMs": RESET}),
        json!({"accounts": 1, "limitWindow": "five_hour"}),
        json!({"accounts": 1, "resetsAtMs": null, "limitWindow": null}),
        json!({"accounts": 1, "resetsAtMs": RESET, "limitWindow": 5}),
        json!({"accounts": 1, "resetsAtMs": RESET, "limitWindow": " "}),
        json!({"accounts": 1, "resetsAtMs": "later", "limitWindow": "five_hour"}),
        json!({"accounts": 1, "resetsAtMs": i64::MAX, "limitWindow": "five_hour"}),
    ] {
        let run = ended(Some(snapshot.clone()), Some(RESET));
        assert_eq!(run.error.as_ref().unwrap().pool_reset, Some(snapshot));
        assert!(run.account_limit_reset().is_none());
        assert_eq!(
            words(&run, RESET - MINUTE),
            "No answer: the Fonso’s account is at its 5-hour limit."
        );
    }
}

#[test]
fn pool_reset_does_not_turn_other_reasons_into_account_quota() {
    let pool = json!({"accounts": 2, "resetsAtMs": RESET, "limitWindow": "five_hour"});
    let mut run = ended(Some(pool.clone()), None);
    run.error.as_mut().unwrap().provider_code = Some("concurrency_full".into());
    assert!(run.account_limit_reset().is_none());
    assert!(!words(&run, RESET - MINUTE).contains("reset"));
    for reason in [
        "provider_retry",
        "routing_hold",
        "quota_reading",
        "concurrency_full",
    ] {
        let wait: Awaits = serde_json::from_value(json!({
            "party": "runner", "reason": reason, "sinceMs": 0,
            "nextMs": RESET, "deadlineMs": RESET, "poolReset": pool,
        }))
        .unwrap();
        assert!(wait.account_limit_reset().is_none(), "{reason}");
    }
}

#[test]
fn account_selection_refused_requires_an_explicit_provider_snapshot() {
    for (pool, expected) in [
        (None, None),
        (Some(json!({"accounts": 1})), None),
        (Some(json!({"accounts": 2})), None),
        (
            Some(json!({"accounts": 1, "limitWindow": "monthly", "resetsAtMs": RESET})),
            Some(RESET),
        ),
    ] {
        let mut run = ended(pool.clone(), Some(RESET + DAY));
        run.error.as_mut().unwrap().provider_code = Some("account_selection_refused".into());
        let send: QueuedSend = serde_json::from_value(json!({
            "state": "unsent", "clientMessageId": "q", "runnerCode": "account_selection_refused",
            "retryAfterMs": 30000, "endedAtMs": RESET - HOUR, "poolReset": pool
        }))
        .unwrap();
        assert_eq!(send.account_limit_reset(), run.account_limit_reset());
        assert_eq!(
            run.account_limit_reset().map(|reset| reset.resets_at_ms()),
            expected
        );
        assert_eq!(
            words(&run, RESET - MINUTE).contains("Next account reset in 1 min."),
            expected.is_some()
        );
    }
}

#[test]
fn paused_and_queued_account_limit_use_the_same_reset_but_keep_the_retry() {
    let now = 1_000_000;
    let retry = now + 600_000;
    let mut wait = json!({
        "party": "runner", "reason": "account_limit", "sinceMs": now, "nextMs": retry,
        "poolReset": {"accounts": 2, "resetsAtMs": now + 7_000, "limitWindow": "five_hour"},
    });
    // The reply has begun and stands still. The message hasn't, and only waits its turn.
    let paused = "Paused: the account’s usage limit was reached. Next try: 00:26.";
    let queued = "Waiting for the Fonso’s account. Trying again at 00:26.";
    for (pool, suffix) in [
        (
            Some(wait["poolReset"].clone()),
            " Next account reset in under a minute.",
        ),
        (Some(Value::Null), ""),
        (Some(json!({"accounts": 2})), ""),
        (Some(json!({"accounts": 1})), ""),
        (None, ""),
    ] {
        let members = wait.as_object_mut().unwrap();
        match pool {
            Some(p) => {
                members.insert("poolReset".into(), p);
            }
            None => {
                members.remove("poolReset");
            }
        }
        let run: LastRun = serde_json::from_value(json!({
            "runId": "r1", "state": "paused", "reason": "account_limit",
            "resumeNotBeforeMs": retry, "awaits": wait,
        }))
        .unwrap();
        assert_eq!(run.resume_not_before_ms, Some(retry));
        assert_eq!(run.awaits.as_ref().unwrap().next_ms, Some(retry));
        let send: QueuedSend = serde_json::from_value(json!({
            "clientMessageId": "q1", "state": "queued", "awaits": wait,
        }))
        .unwrap();
        assert_eq!(run.account_limit_reset(), send.account_limit_reset());
        assert_eq!(run.account_limit_reset().is_some(), !suffix.is_empty());
        assert_eq!(words(&run, now), format!("{paused}{suffix}"));
        assert_eq!(
            send.waits("Helper", now, Zone::Utc, Language::English)
                .unwrap()
                .line,
            format!("{queued}{suffix}")
        );
    }
}

/// A chat whose accounts are used up, while its message waits and after it was refused. The run also names the next day, when the account
/// that failed is free again: with several accounts another one can be free earlier, so that day alone says nothing about the message.
#[test]
fn recorded_chats_name_the_first_account_that_is_free_again() {
    const FIRST: i64 = 1_900_000_300_000;
    const FAILED: i64 = 1_900_086_400_000;
    for (name, recorded, send_waits, send_refused, run_waits, run_ended) in [
        (
            "first",
            fixture!("chat-list-pool-reset-v2/first_known_reset.json"),
            Some(FIRST),
            Some(FIRST),
            Some(FIRST),
            Some(FIRST),
        ),
        (
            "several",
            fixture!("chat-list-pool-reset-v2/multiple_accounts_no_time.json"),
            None,
            None,
            None,
            None,
        ),
        (
            "one",
            fixture!("chat-list-pool-reset-v2/one_account_no_time.json"),
            None,
            None,
            None,
            Some(FAILED),
        ),
        (
            "no snapshot",
            fixture!("chat-list-pool-reset-v2/no_snapshot.json"),
            None,
            None,
            None,
            Some(FAILED),
        ),
    ] {
        let recorded: Value = serde_json::from_str(recorded).unwrap();
        for (read, send, run) in [
            ("waiting", send_waits, run_waits),
            ("ended", send_refused, run_ended),
        ] {
            let entries = &recorded[read]["entries"];
            let entry = serde_json::from_value(entries[3].clone()).unwrap();
            let at = |reset: Option<AccountLimitReset>| reset.map(AccountLimitReset::resets_at_ms);
            assert_eq!(
                at(QueuedSend::of_entry(&entry).unwrap().account_limit_reset()),
                send,
                "{name}: the message, {read}"
            );
            let last: LastRun =
                serde_json::from_value(entries[4]["content"]["lastRun"].clone()).unwrap();
            assert_eq!(
                at(last.account_limit_reset()),
                run,
                "{name}: the run, {read}"
            );
        }
    }
}
