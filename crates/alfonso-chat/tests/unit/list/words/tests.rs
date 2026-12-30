use super::*;
use serde_json::{Value, json};

fn refused(code: &str, detail: Option<Value>) -> Failure {
    Failure::Refused {
        code: code.into(),
        message: "the service's own words".into(),
        detail,
    }
}

fn said(failure: &Failure) -> String {
    words(
        failure,
        Names {
            fonso: "Sam",
            computer: "Workshop",
        },
        crate::Language::English,
    )
}

#[test]
fn a_restore_is_named_only_when_the_computer_says_so() {
    let rows =
        include_str!("../../../../fixtures/host-refusal-hint-v1.1-pretag/host-refusal-hint.jsonl");
    let mut matched = 0;
    for line in rows.lines().filter(|line| line.starts_with('{')) {
        let frame: Value = serde_json::from_str(line).unwrap();
        for body in [&frame["route_open_refusal"], &frame["terminal"]["body"]] {
            if body.is_null() {
                continue;
            }
            let failure = refused(body["code"].as_str().unwrap(), body.get("detail").cloned());
            if frame["name"] == "restoring_from_a_backup" {
                matched += 1;
                assert_eq!(
                    said(&failure),
                    "Bringing Workshop back. You can go on writing when it’s done."
                );
                assert_eq!(
                    over_rows(None, Some(&failure), crate::Language::English),
                    "This chat is being brought back from the backup."
                );
            } else {
                assert!(!said(&failure).contains("brought back"));
            }
        }
    }
    assert_eq!(matched, 2);
    for (code, field) in [
        ("target_unavailable", "host_reason"),
        ("fed_target_unavailable", "reason"),
    ] {
        assert!(
            !said(&refused(code, Some(json!({(field): "restoring"})))).contains("brought back")
        );
    }
}

#[test]
fn every_failure_has_a_sentence_without_the_services_own_words() {
    let archive = || Some(json!({"archive": "arc_1"}));
    for (failure, sentence) in [
        (
            refused("chat_not_readable", None),
            "This chat can’t be shown in the app.",
        ),
        (
            refused("session_held_elsewhere", archive()),
            "Sam is archived.",
        ),
        (
            refused("session_held_elsewhere", None),
            "This Fonso now lives on another computer, and this app can’t read its chat \
                 there yet.",
        ),
        (
            refused(
                "provider_unavailable",
                Some(json!({"cause": "key_unavailable"})),
            ),
            "This chat is still unlocking after a restart. It tries again by itself.",
        ),
        (
            refused(
                "provider_unavailable",
                Some(json!({"cause": "session_restoring"})),
            ),
            "This chat is being brought back from the backup.",
        ),
        (
            refused(
                "provider_unavailable",
                Some(
                    json!({"cause": "session_restoring", "reason": "needs_folder",
                                "path": "/home/robin/bakehouse"}),
                ),
            ),
            "This chat comes back once its folder is chosen on this computer. It was \
                 /home/robin/bakehouse.",
        ),
        (
            refused("session_not_backed_up", None),
            "This chat’s messages are missing on this computer, and the backup doesn’t hold \
                 them.",
        ),
        (
            refused("provider_unavailable", None),
            "Chat Views is busy right now. The app tries again.",
        ),
        (
            refused(
                "provider_unavailable",
                Some(json!({"cause": "runner_away", "runner": "thalamus-harness"})),
            ),
            "Third-Party Harnesses isn’t running right now. The chat goes on when it’s back.",
        ),
        (
            refused(
                "provider_unavailable",
                Some(json!({"cause": "runner_away", "runner": "broca"})),
            ),
            "Model Runner isn’t running right now. The chat goes on when it’s back.",
        ),
        (
            refused("unknown_session", None),
            "This chat is no longer kept.",
        ),
        (
            refused("not_admitted", None),
            "This computer didn’t let this app read this chat.",
        ),
        (
            refused("module_reloading", None),
            "Chat Views isn’t running right now.",
        ),
        (
            refused("store_error", None),
            "Chat Views couldn’t give this chat.",
        ),
        (Failure::RouteDead, "Chat Views can’t be reached right now."),
        (
            Failure::Other("socket closed".into()),
            "Chat Views can’t be reached right now.",
        ),
    ] {
        assert_eq!(said(&failure), sentence, "{failure:?}");
    }
}

#[test]
fn an_older_chat_views_says_which_computer_to_update() {
    for code in ["unknown_method", "unknown_operation", "unsupported_op"] {
        assert_eq!(
            said(&refused(code, None)),
            "Update CortexKit on Workshop to read this chat."
        );
    }
}

#[test]
fn only_a_chat_that_is_gone_or_closed_to_apps_loses_its_copy() {
    assert!(is_gone(&refused("unknown_session", None)));
    assert!(is_forbidden(&refused("chat_not_readable", None)));
    // An older Chat Views knows the chat, only not this way to read it.
    for passing in ["unknown_operation", "session_held_elsewhere", "busy"] {
        let passing = refused(passing, None);
        assert!(!is_gone(&passing) && !is_forbidden(&passing), "{passing:?}");
    }
    assert!(!is_gone(&Failure::RouteDead));
}

#[test]
fn a_chat_that_only_a_newer_version_can_read_says_which_computer_to_update() {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/chat-list-rollback-v1/unavailable.json"
    ))
    .unwrap();
    let code = recorded["code"].as_str().unwrap();
    let says = |computer: &str, cause: Option<Value>| {
        let mut detail = recorded["detail"].clone();
        if let Some(cause) = cause {
            detail["cause"] = cause;
        }
        let names = Names {
            fonso: "Sam",
            computer,
        };
        words(
            &refused(code, Some(detail)),
            names,
            crate::Language::English,
        )
    };
    for (computer, place) in [
        ("studio", "studio"),
        ("this computer", "this computer"),
        ("the other computer", "that computer"),
        ("", "that computer"),
        // Letters from right to left keep their direction to themselves.
        ("סטודיו", "\u{2068}סטודיו\u{2069}"),
    ] {
        let expected = format!(
            "This chat needs a newer version of CortexKit. Update it on {place} to read it."
        );
        assert_eq!(says(computer, None), expected);
    }
    // Nobody knows what would help with any other cause.
    for cause in [json!("unknown"), json!(7), Value::Null] {
        assert_eq!(
            says("studio", Some(cause)),
            "Chat Views is busy right now. The app tries again."
        );
    }
    let elsewhere = refused("busy", Some(recorded["detail"].clone()));
    assert!(!said(&elsewhere).contains("newer version"));
}
