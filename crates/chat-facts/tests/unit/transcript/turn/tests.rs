use std::{collections::BTreeSet, fs, path::Path};

use serde_json::{Value, json};

use super::super::{Tone, Zone};
use super::*;

fn run(run: Value) -> LastRun {
    serde_json::from_value(run).unwrap()
}

/// Every run that some recording has.
fn recorded(at: &Path, found: &mut Vec<Value>) {
    fn walk(value: &Value, found: &mut Vec<Value>) {
        match value {
            Value::Object(members) => {
                found.extend(
                    members
                        .get("lastRun")
                        .filter(|run| run.is_object())
                        .cloned(),
                );
                members.values().for_each(|value| walk(value, found));
            }
            Value::Array(all) => all.iter().for_each(|value| walk(value, found)),
            _ => {}
        }
    }
    for entry in fs::read_dir(at).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            recorded(&path, found);
        } else if path.extension().is_some_and(|it| it == "json")
            && let Ok(value) = serde_json::from_slice(&fs::read(&path).unwrap())
        {
            walk(&value, found);
        }
    }
}

/// The rule and the line are written in two places, so each recorded run is asked for both.
#[test]
fn a_run_waits_exactly_when_its_line_says_so() {
    let mut runs = Vec::new();
    recorded(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
        &mut runs,
    );
    let awaits = |party: &str, reason: &str| {
        ["active", "paused"].map(|state| {
            json!({
                "runId": "r1", "state": state, "reason": reason,
                "awaits": {"party": party, "reason": reason, "sinceMs": 1, "nextMs": 99_000_000},
            })
        })
    };
    for reason in [
        "account_limit",
        "concurrency_full",
        "spend_limit",
        "restart",
        "no_network",
        "newer",
    ] {
        runs.extend(awaits("runner", reason));
    }
    for party in ["person", "caller", "newer"] {
        runs.extend(awaits(party, "auth_required"));
    }
    for reason in ["account_limit", "auth_required", "restart", "newer"] {
        runs.push(json!({"runId": "r1", "state": "paused", "reason": reason}));
    }
    let mut seen = BTreeSet::new();
    for value in runs {
        let run = run(value.clone());
        let line = run.ending(10, Zone::Utc, crate::Language::English);
        let is_done_meanwhile = run.retry_wait().is_some()
            || ["compaction_wait", "context_ceiling_wait"]
                .contains(&run.reason.as_deref().unwrap_or(""));
        let says_so = run.is_open()
            && line.is_some_and(|line| line.tone == Tone::Waiting)
            && !is_done_meanwhile;
        assert_eq!(run.waits(), says_so, "{value}");
        seen.insert((run.state.clone(), run.waits(), is_done_meanwhile));
    }
    for state in ["active", "paused"] {
        assert!(seen.contains(&(state.into(), true, false)), "{state}");
        assert!(seen.contains(&(state.into(), false, false)), "{state}");
    }
    assert!(seen.contains(&("active".into(), false, true)));
}

#[test]
fn a_busy_session_works_only_while_its_run_does_not_wait() {
    let waits = run(json!({
        "runId": "r1", "state": "paused", "reason": "account_limit",
        "awaits": {"party": "runner", "reason": "account_limit", "sinceMs": 1, "nextMs": 9},
    }));
    let retries = run(json!({
        "runId": "r1", "state": "active", "reason": "server_busy",
        "awaits": {"party": "runner", "reason": "server_busy", "sinceMs": 1, "nextMs": 9, "attempt": 2},
    }));
    let goes_on = run(json!({"runId": "r1", "state": "active"}));
    let busy = Some(&Activity::Busy);
    assert!(!works(busy, Some(&waits)) && in_turn(busy, Some(&waits)));
    assert!(works(busy, Some(&retries)) && works(busy, Some(&goes_on)) && works(busy, None));
    assert!(!works(None, None));
}
