//! A run paused at a spending limit, as Chat Views passes it to the apps
//! (`fixtures/phone-reader-spend-limit-v1`).

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{LastRun, Tone};
use crate::clock::Zone;

fn sample(name: &str) -> Vec<u8> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/phone-reader-spend-limit-v1");
    std::fs::read(dir.join(name)).unwrap()
}

fn run(name: &str) -> LastRun {
    let mut facts: Value = serde_json::from_slice(&sample(name)).unwrap();
    serde_json::from_value(facts["lastRun"].take()).unwrap()
}

#[test]
fn spend_limit_samples_are_the_tagged_bytes() {
    let manifest = String::from_utf8(sample("SHA256SUMS")).unwrap();
    assert_eq!(
        hex::encode(Sha256::digest(&manifest)),
        "87d28da8b7b1dc6e23f6cb8419c0d6029f8a4829b0e89d83c274b31d5069ab50"
    );
    assert_eq!(manifest.lines().count(), 3);
    for line in manifest.lines() {
        let (digest, name) = line.split_once("  ").unwrap();
        assert_eq!(hex::encode(Sha256::digest(sample(name))), digest, "{name}");
    }
}

/// The samples' limit resets at 1_900_000_300_000, five minutes after the
/// pause began; a little over two minutes are left.
const NOW: i64 = 1_900_000_300_000 - 2 * 60_000 - 30_000;

#[test]
fn a_run_paused_at_a_limit_says_which_and_when_it_goes_on() {
    let open = run("01-last-run-paused-card-open.json");
    let ending = open
        .ending(NOW, Zone::Utc, crate::Language::English)
        .unwrap();
    assert_eq!(ending.tone, Tone::Waiting);
    assert_eq!(
        ending.words,
        "Paused: the next step could cost more than the project\u{2019}s $0.20 daily spending \
         limit has left. $0.19 is spent or held back today. It resumes when you approve the \
         card or there’s room under the limit. The limit resets in 2 min."
    );
    let closed = run("02-last-run-paused-no-card.json");
    assert_eq!(
        closed
            .ending(NOW, Zone::Utc, crate::Language::English)
            .unwrap()
            .words,
        "Paused: the next step could cost more than the project\u{2019}s $0.20 daily spending \
         limit has left. $0.19 is spent or held back today. It resumes when there’s room \
         under the limit. The limit resets in 2 min."
    );
    assert_eq!(closed.spend_limit_paused().unwrap().scope, "project");
    // After the reset, the line says it reset, at the time it did.
    assert_eq!(
        closed
            .ending(1_900_000_360_000, Zone::Utc, crate::Language::English)
            .unwrap()
            .words,
        "Paused: the next step could cost more than the project\u{2019}s $0.20 daily spending \
         limit has left. $0.19 is spent or held back today. The limit reset at 17:51."
    );
}

#[test]
fn a_hold_is_part_of_the_total_and_the_reset_is_not_a_retry_time() {
    let mut facts: Value =
        serde_json::from_slice(&sample("02-last-run-paused-no-card.json")).unwrap();
    let run = &mut facts["lastRun"];
    let limit = &mut run["spendLimit"];
    limit["limitNanos"] = 5_000_000_000u64.into();
    limit["spentNanos"] = 3_160_000_000u64.into();
    limit["laterMember"] = true.into();
    for (held, expected) in [
        (
            2_990_000_000u64,
            "$3.16 counted today, including $2.99 set aside.",
        ),
        (0, "$3.16 counted today."),
        (3_160_000_001, "$3.16 is spent or held back today."),
    ] {
        run["spendLimit"]["heldNanos"] = held.into();
        let read: LastRun = serde_json::from_value(run.clone()).unwrap();
        let words = read
            .ending(NOW, Zone::Utc, crate::Language::English)
            .unwrap()
            .words;
        assert!(words.contains(expected), "{words}");
        assert!(
            words.ends_with(
                "It resumes when there’s room under the limit. The limit resets in 2 min."
            )
        );
    }
}

#[test]
fn a_finished_run_has_no_limit_line() {
    let done = run("03-last-run-resumed-and-finished.json");
    assert_eq!(
        (done.run_id.as_str(), done.state.as_str()),
        ("example-run", "completed")
    );
    assert_eq!(done.spend_limit, None);
    assert_eq!(done.spend_limit_paused(), None);
    assert_eq!(done.ending(NOW, Zone::Utc, crate::Language::English), None);
}

#[test]
fn a_limit_this_app_cannot_read_leaves_the_pause_in_plain_words() {
    let mut facts: Value =
        serde_json::from_slice(&sample("02-last-run-paused-no-card.json")).unwrap();
    facts["lastRun"]["spendLimit"]["limitNanos"] = "lots".into();
    let run: LastRun = serde_json::from_value(facts["lastRun"].take()).unwrap();
    assert_eq!(run.spend_limit, None);
    assert_eq!(run.state, "paused");
    assert_eq!(
        run.ending(NOW, Zone::Utc, crate::Language::English)
            .unwrap()
            .words,
        "Paused: a spending limit was reached."
    );
}
