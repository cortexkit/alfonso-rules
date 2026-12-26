//! More than fits on a screen: all of it is in the facts, and nothing says "and three more".

use std::collections::BTreeSet;

use cingulate_grant::Names;
use phone_signed::{Destination, Facts, Holder};
use serde_json::{Value, json};

use crate::support::{
    FILED, MINUTE, canonical, permission_card, record_for, settings_card, signed,
};

const USE: &str = "68830269f3dbeae0fb95c89a3522b703a9dde4cfd673c99db667954f3e4f8bbe";

#[test]
fn as_many_rows_hosts_and_computers_as_there_can_be() {
    let computers: Vec<String> = (0..64).map(|number| format!("{number:032x}")).collect();
    let rules: Vec<Value> = (0..8)
        .map(|number| json!({"host": format!("*.h{number}.test"), "path_prefix": format!("/p{number}")}))
        .collect();
    let rows: Vec<Value> = (0..64)
        .map(|number| {
            json!({
                "holder": {"kind": "agent", "agent_id": format!("agent-{number:02}"), "workers": true},
                "subject": {"kind": "secret", "id": "key", "destination": {
                    "kind": "agent_api_key", "use": {"rules": rules, "location": "header:X-Key"},
                }},
                "actions": [{"id": "use", "effect": "send", "label": "Use this secret", "definition_digest": USE}],
            })
        })
        .collect();
    let payload = canonical(&json!({
        "kind": "grant-payload/v2", "grant_id": "a1".repeat(16), "issuer": "claustrum", "decision": "use",
        "computers": computers, "expires_at_ms": null, "rows": rows,
        "replaces": (0..16).map(|number| format!("{number:032x}")).collect::<Vec<_>>(),
    }));
    let card = signed(&permission_card(
        &record_for(&payload, FILED, FILED + MINUTE),
        &payload,
        &Names::default(),
    ));
    assert_eq!(card.only_no(), []);
    let Some(Facts::Permission(permission)) = card.facts() else {
        panic!("a permission")
    };
    assert_eq!(
        (permission.computers.len(), permission.replaces.len()),
        (64, 16)
    );
    let ids: BTreeSet<&str> = permission
        .computers
        .iter()
        .map(|computer| computer.short_id.as_str())
        .collect();
    assert_eq!(
        ids.len(),
        64,
        "each short id tells its computer from the others"
    );
    let mut fonsos = BTreeSet::new();
    for row in &permission.rows {
        let Holder::Fonso {
            name,
            workers: Some(true),
        } = &row.holder
        else {
            panic!("a Fonso with its workers")
        };
        fonsos.insert(name.id.clone());
        let Some(Destination::Key { rules, .. }) = &row.subject.destination else {
            panic!("a key")
        };
        let hosts: Vec<String> = rules
            .iter()
            .map(|rule| format!("{}{}", rule.host, rule.path_prefix))
            .collect();
        assert_eq!(
            hosts,
            (0..8)
                .map(|number| format!("*.h{number}.test/p{number}"))
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(fonsos.len(), 64);
}

fn plan(changes: usize, files: usize) -> Value {
    let changes: Vec<Value> = (0..changes)
        .map(|number| {
            json!({
                "module_id": "lamp", "path": format!("/{number}"), "old": "o".repeat(4_000), "new": number,
                "old_source": "default", "new_source": "user", "apply": "live",
            })
        })
        .collect();
    let files: Vec<Value> = (0..files)
        .map(|number| {
            json!({
                "module_id": "lamp", "operation": "adopt", "scope": "project", "scope_id": "p", "folder": "/f",
                "file": format!("{number}.jsonc"),
            })
        })
        .collect();
    let modules: Vec<Value> = (0..64)
        .map(|number| {
            json!({
                "module_id": format!("m{number}"), "transition": "module_restart", "whole_generation": true,
                "waits_for_next_start": false, "waits_for_daemon_restart": false, "explanation": "It restarts.",
                "deferred_live_fields": (0..64).map(|field| format!("/{field}")).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "plan_digest": "sha256:ab", "base_revision": "7", "changes": changes, "files": files,
        "affected_projects": (0..64).map(|number| format!("p{number}")).collect::<Vec<_>>(),
        "apply": {"operation": "change", "rollback_to": null, "modules": modules, "review": null},
    })
}

#[test]
fn as_large_a_change_of_settings_as_there_can_be() {
    let card = signed(&settings_card(&plan(64, 64)));
    assert_eq!(card.only_no(), []);
    let Some(Facts::Settings(settings)) = card.facts() else {
        panic!("settings")
    };
    assert_eq!(
        (
            settings.changes.len(),
            settings.files.len(),
            settings.projects.len()
        ),
        (64, 64, 64)
    );
    let modules = &settings.effect.as_ref().unwrap().modules;
    assert_eq!((modules.len(), modules[63].held.len()), (64, 64));
}

/// More than the contract allows isn't cut. It's a card that can only be declined.
#[test]
fn one_more_than_allowed_leaves_only_the_no() {
    for plan in [plan(65, 1), plan(1, 65)] {
        let card = signed(&settings_card(&plan));
        assert!(!card.only_no().is_empty());
        assert_eq!(card.choices().count(), 0);
        assert!(card.decline().is_some());
    }
}
