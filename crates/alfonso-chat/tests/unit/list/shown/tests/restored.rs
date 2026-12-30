//! A local row stays in the chat until the recorded list has the same message.

use super::*;
use crate::rows::items::{Action, Does, Sending, SendingKind};

const WAITERS: &str = fixture!("chat-restore-waiters-v1.2/thal-waiters-v1.2-468628ae.json");

fn opens(pane: &mut Pane, page: &Answer) {
    // A watch that opens under another log starts a fresh held list, but the
    // same pane and the app's local messages stay.
    if pane
        .held
        .resume(page.view)
        .is_some_and(|(log, _)| log != page.log)
    {
        pane.held = Held::new();
    }
    assert_eq!(pane.held.opened(page), Taken::Done);
    pane.changed();
    pane.looks();
    pane.plays(ALL);
}

fn local(id: &str, text: &str, unknown: bool) -> Unsent {
    let mut local = unsent(id, text);
    let Item::User(user) = Arc::make_mut(&mut local.item) else {
        unreachable!("the app's row holds the person's message");
    };
    user.sending = Some(Sending {
        kind: if unknown {
            SendingKind::Unconfirmed
        } else {
            SendingKind::Floating
        },
        text: if unknown {
            "Delivery unknown"
        } else {
            "Waiting"
        }
        .into(),
        reason: None,
        actions: if unknown {
            vec![Action {
                label: "Delete".into(),
                does: Some(Does::Delete),
            }]
        } else {
            Vec::new()
        },
        press: None,
        tip: None,
    });
    local
}

#[track_caller]
fn one_row(pane: &Pane, key: &str, text: &str, name: &str) -> User {
    for (level, _, rows) in &pane.levels {
        let matches: Vec<_> = rows
            .iter()
            .filter(|row| {
                matches!(&row.what, steps::What::Item(item)
                    if matches!(&**item, Item::User(user) if user.text == text))
            })
            .map(|row| row.key.as_ref())
            .collect();
        assert_eq!(matches, [key], "{name} {level:?}");
    }
    let Item::User(user) = pane.item(key) else {
        panic!("{name}: {key} must hold the person's message");
    };
    assert_eq!(user.text, text, "{name}");
    user
}

#[test]
fn undo_moves_the_only_row_from_the_end_to_the_recorded_place() {
    let pages: Value = serde_json::from_str(WAITERS).unwrap();
    for (kind, before, after) in [
        ("held", "m0016#k0:passage", "m0031#k0:passage"),
        ("queued", "m0035#k0:passage", "m0038#k0:passage"),
    ] {
        for (name, view) in [("full", View::Full), ("simple", View::Simple)] {
            let restore: Answer =
                serde_json::from_value(pages[kind]["restore"][name].clone()).unwrap();
            let undo: Answer = serde_json::from_value(pages[kind]["undo"][name].clone()).unwrap();
            assert_eq!((restore.view, undo.view), (view, view));
            assert_ne!(restore.log, undo.log);
            let person = undo
                .entries
                .iter()
                .find(|entry| entry.kind == Kind::Person)
                .unwrap();
            let id = &person.id;
            let text = person.text().unwrap();
            let key = format!("{id}:person");
            assert!(!restore.entries.iter().any(|entry| entry.id == *id));

            for (sees_restore, reads_id) in [(true, true), (true, false), (false, false)] {
                let name = format!("{kind} {name}, restore={sees_restore}, exact read={reads_id}");
                let mut pane = Pane::new();
                pane.view = view;
                pane.unsent = vec![local(id, text, false)];
                pane.looks();
                assert_eq!(pane.keys(), std::slice::from_ref(&key), "{name}");
                let user = one_row(&pane, &key, text, &name);
                assert_eq!(user.id, key, "{name}");
                assert_eq!(user.sending.unwrap().kind, SendingKind::Floating, "{name}");

                if sees_restore {
                    for _ in 0..2 {
                        opens(&mut pane, &restore);
                        let keys = pane.keys();
                        assert_eq!(keys.last(), Some(&key), "{name}");
                        match (kind, view) {
                            ("held", _) => assert!(keys.iter().any(|key| key == before), "{name}"),
                            (_, View::Full) => {
                                assert!(keys.iter().any(|key| key == "m0019:arrival"), "{name}");
                            }
                            (_, View::Simple) => {
                                assert_eq!(keys, std::slice::from_ref(&key), "{name}");
                            }
                        }
                        let user = one_row(&pane, &key, text, &name);
                        assert_eq!(user.sending.unwrap().kind, SendingKind::Floating, "{name}");
                    }
                }
                if reads_id {
                    // The exact-id read changes what the app supplies for its
                    // local row; it doesn't add an entry to the visible page.
                    pane.unsent = vec![local(id, text, true)];
                    pane.looks();
                    assert_eq!(pane.keys().last(), Some(&key), "{name}");
                    let sending = one_row(&pane, &key, text, &name).sending.unwrap();
                    assert_eq!(sending.kind, SendingKind::Unconfirmed, "{name}");
                    assert_eq!(sending.actions.len(), 1, "{name}");
                    assert_eq!(sending.actions[0].does, Some(Does::Delete), "{name}");
                }

                // The old local copy may still be supplied for one draw.
                for _ in 0..2 {
                    opens(&mut pane, &undo);
                    let user = one_row(&pane, &key, text, &name);
                    assert_eq!(user.id, key, "{name}");
                    assert_eq!(user.sending, None, "{name}");
                    let keys = pane.keys();
                    let at = |value| keys.iter().position(|key| key == value).unwrap();
                    assert!(
                        at(before) < at(&key) && at(&key) < at(after),
                        "{name}: {keys:?}"
                    );
                    pane.unsent.clear();
                }
            }
        }
    }
}
