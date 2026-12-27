use super::*;

#[test]
fn a_wait_for_the_internet_names_the_computer_and_no_time() {
    let run: LastRun = serde_json::from_value(serde_json::json!({
        "runId": "r1", "state": "active",
        "awaits": {
            "party": "runner", "reason": "no_network", "sinceMs": 1_000,
            "message": {"text": "Waiting for the network.", "from": "runner"},
        },
    }))
    .unwrap();
    assert_eq!(
        run.ending(0, Zone::Utc, crate::Language::English)
            .map(|ending| ending.words),
        Some(
            "The Fonso\u{2019}s computer has no internet right now. It continues by itself.".into()
        )
    );
}

/// The runner gives up after a while, so the line says when, and names
/// the vault again in the end it came to.
#[test]
fn a_wait_for_the_vault_says_so_until_the_runner_gives_up() {
    let run = |run| serde_json::from_value::<LastRun>(run).unwrap();
    let words = |run: LastRun| {
        run.ending(0, Zone::Utc, crate::Language::English)
            .unwrap()
            .words
    };
    let waiting = run(serde_json::json!({
        "runId": "r1", "state": "active",
        "awaits": {
            "party": "runner", "reason": "credential_vault_unavailable",
            "sinceMs": 1_000, "deadlineMs": 301_000,
        },
    }));
    assert_eq!(
        words(waiting),
        "The Credential Vault on the Fonso\u{2019}s computer can\u{2019}t be reached right \
             now. It continues by itself. It gives up at 00:05."
    );
    let ended = run(serde_json::json!({
        "runId": "r1", "state": "error", "reason": "error",
        "error": {"class": "transient", "providerCode": "credential_vault_unavailable"},
    }));
    assert_eq!(
        words(ended),
        "No answer: the Credential Vault on the Fonso\u{2019}s computer couldn\u{2019}t be \
             reached."
    );
}

#[test]
fn reasoning_deadline_is_a_stop_not_a_provider_refusal() {
    let run: LastRun = serde_json::from_value(serde_json::json!({
        "runId": "r1", "state": "error", "reason": "error",
        "error": {"class": "permanent", "providerCode": "reasoning_deadline"}
    }))
    .unwrap();
    assert_eq!(
        run.ending(0, Zone::Utc, crate::Language::English),
        Some(Ending {
            cancelled: false,
            tone: Tone::Stopped,
            words: "The reply stopped: the model reached its time limit.".into(),
            said: None,
        })
    );
}
