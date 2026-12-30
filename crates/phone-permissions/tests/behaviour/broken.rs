//! Answers that no computer should send. Whatever comes, nothing breaks, and nothing vanishes unsaid.

use crate::support::*;

fn odd(random: &mut Random) -> Value {
    random
        .one_of(&[
            json!(null),
            json!(7),
            json!(-1.5),
            json!(""),
            json!("ok"),
            json!("deny"),
            json!(true),
            json!([]),
            json!({}),
            json!([{"id": "1"}]),
            json!(i64::MIN),
            json!(u64::MAX),
            json!("all_computers"),
            json!("agent"),
        ])
        .clone()
}

/// Breaks one member somewhere in the value.
fn spoil(random: &mut Random, value: &mut Value) {
    let inner = match value {
        Value::Object(members) if !members.is_empty() => {
            let names: Vec<String> = members.keys().cloned().collect();
            let name = random.one_of(&names).clone();
            if random.once_in(6) {
                members.remove(&name);
                return;
            }
            members.get_mut(&name)
        }
        Value::Array(all) if !all.is_empty() => {
            let index = random.below(all.len());
            all.get_mut(index)
        }
        _ => None,
    };
    match inner {
        Some(inner) if (inner.is_object() || inner.is_array()) && !random.once_in(3) => {
            spoil(random, inner)
        }
        Some(inner) => *inner = odd(random),
        None => {}
    }
}

#[test]
fn whatever_comes_each_row_is_shown_or_counted_and_the_disk_gives_it_back() {
    let account = json!({"address": "a@post.test", "mail_account_id": "m"});
    let scope = json!({
        "method": "apple_mail", "computer": MACHINES[0], "account": account, "from": ["a@post.test"],
        "recipients": {"kind": "anyone"},
    });
    let on = json!([{"machine_id": MACHINES[0], "name": "x", "state": "applied"}]);
    let rows = [
        row("a"),
        with(
            shared("b", &["applied", "queued"]),
            json!({"revoke_pending": {"requested_at_ms": 1}}),
        ),
        with(
            shared("c", &["applied"]),
            json!({"revoke": {"scope": "all_computers", "complete": true, "computers": on}}),
        ),
        with(
            row("d"),
            json!({"scope": "email_send", "email_scope": scope}),
        ),
        held_by("e", json!({"kind": "project", "project_root": "/work/app"})),
    ];
    let whole = json!({"version": "v2", "modules": [module("vault", &rows)]});
    cases(3_000, |random| {
        let mut body = whole.clone();
        for _ in 0..=random.below(3) {
            spoil(random, &mut body);
        }
        let mut all = one_with(&[row("a"), row("before")]);
        let taken = hears(&mut all, 0, body.to_string().as_bytes(), NOW);
        let page = all.page();
        let shown = all_rows(&all);
        let sent = body["modules"][0]["grants"].as_array().map_or(0, Vec::len);
        if taken.unexpected.is_none() && page.notes.is_empty() {
            assert_eq!(shown.len(), sent, "{body}");
        } else {
            assert!(
                shown.iter().any(|row| row.subject.as_str() == "key before")
                    || !page.notes.is_empty()
            );
            assert!(!page.nothing);
        }
        let mut later = paired(1);
        assert!(later.restore(&key(0), &all.to_keep(&key(0)).unwrap()));
        assert!(all_rows(&later).iter().all(|row| {
            let same = shown
                .iter()
                .find(|one| one.key == row.key)
                .expect("no other one");
            // A row beside it may be missing.
            same.subject == row.subject && same.holder == row.holder && same.offer == row.offer
        }));
        for row in shown {
            for ask in all.press(&row.key) {
                let _ = all.heard(ask.id, Came::NoAnswer, NOW);
            }
        }
    });
}

#[test]
fn nothing_grows_without_end() {
    let taken = |body: &[u8]| {
        let mut all = paired(1);
        let taken = hears(&mut all, 0, body, NOW);
        (taken.unexpected.is_some(), all)
    };
    let mut huge = vault("v", &[]);
    huge.resize(9 * 1024 * 1024, b' ');
    assert!(taken(&huge).0);
    let many: Vec<Value> = (0..201)
        .map(|index| module(&index.to_string(), &[]))
        .collect();
    assert!(taken(&answer("v", &many)).0);

    let rows: Vec<Value> = (0..10_005).map(|index| row(&index.to_string())).collect();
    let (_, all) = taken(&vault("v", &rows));
    assert_eq!(all_rows(&all).len(), 10_000);
    assert!(matches!(
        all.page().notes[..],
        [Note::RowsUnreadable { count: 5, .. }]
    ));

    let (_, all) = taken(&vault(
        "v",
        &[with(row("a"), json!({"scope_label": "x".repeat(5_000)}))],
    ));
    let sentence = only(&all).sentence.unwrap();
    assert_eq!(sentence.as_str().chars().count(), 2_001);
    assert!(sentence.as_str().ends_with('…'), "a cut text says so");

    // More computers than can be read: nobody may say that it's over everywhere.
    let computers: Vec<Value> = (0..70)
        .map(|index| json!({"machine_id": index.to_string(), "state": "removed"}))
        .collect();
    let mut one = shared("a", &[]);
    one["fleet"]["computers"] = computers.into();
    one["revoke"] = json!({"scope": "this_computer"});
    let (_, all) = taken(&vault("v", &[one]));
    assert!(!only(&all).revoked);

    let mut all = one_with(&[]);
    let first = all.ask(&key(0)).unwrap();
    for _ in 0..100 {
        let _ = all.ask(&key(0));
    }
    let _ = all.heard(first.id, Came::NoAnswer, NOW);
    assert!(
        all.page().notes.is_empty(),
        "nobody knows this reading any more"
    );
}

#[test]
fn a_deep_answer_is_refused_and_not_followed() {
    let deep = format!("{}{}", r#"{"modules":["#.repeat(500), "]}".repeat(500));
    let mut all = paired(1);
    assert!(
        hears(&mut all, 0, deep.as_bytes(), NOW)
            .unexpected
            .is_some()
    );
}
