use key_edit::{AddressTrouble, Blocked, FieldTrouble, Kind, NoChanges, Said, Seal, look};

use super::*;

fn begin_edit(part: Part) -> KeyEdit {
    let mut edit = fresh();
    match part {
        Part::Websites => change(&mut edit, "draft.example"),
        Part::Key => key(&mut edit),
    }
    edit
}

fn button(page: &key_edit::Page, part: Part) -> &key_edit::Button {
    match part {
        Part::Websites => &page.save_websites,
        Part::Key => &page.replace_key,
    }
}

fn assert_same_send(first: &[Action], retry: &[Action]) {
    match (first, retry) {
        (
            [Action::Websites { id, body, .. }],
            [
                Action::Websites {
                    id: again,
                    body: same,
                    ..
                },
            ],
        ) => {
            assert_eq!((id, body), (again, same));
        }
        (
            [
                Action::Key {
                    id,
                    fields,
                    replaces,
                    aad,
                    material,
                    ..
                },
            ],
            [
                Action::Key {
                    id: again,
                    fields: same,
                    replaces: binding,
                    aad: bytes,
                    material: layout,
                    seal: Seal::TheSameBytes,
                    ..
                },
            ],
        ) => assert_eq!(
            (id, fields, replaces, aad, material),
            (again, same, binding, bytes, layout)
        ),
        _ => panic!("expected the exact original request"),
    }
    assert_ne!(attempt(first), attempt(retry));
}

#[test]
fn the_edit_refusals_that_follow_receipt_lookup_settle_a_lost_answer() {
    let cases = [
        ("row_changed", Said::Changed),
        ("sync_replacement_pending", Said::Refused),
        ("sync_update_needed", Said::Refused),
        ("statement_outdated", Said::Refused),
        ("sync_conflict_unresolved", Said::Refused),
        ("last_website", Said::Refused),
        ("limit_exceeded", Said::Refused),
        ("secret_multi_host_disabled", Said::Refused),
        ("secret_basic_auth_disabled", Said::Refused),
        ("secret_port_unsupported", Said::Refused),
        ("secret_key_unusable", Said::Refused),
        ("approval_declined", Said::Declined),
        ("approval_unavailable", Said::NotAnswered),
        ("approval_stale", Said::Refused),
    ];
    for (code, expected) in cases {
        for part in [Part::Websites, Part::Key] {
            let mut edit = begin_edit(part);
            let first = press(&mut edit, part);
            ended(&mut edit, &first, Answer::Lost);
            let retry = press(&mut edit, part);
            assert_same_send(&first, &retry);
            let actions = ended(
                &mut edit,
                &retry,
                Answer::Answered(&json!({"error":{"code":code}})),
            );
            assert_eq!(
                has(&actions, &Action::ForgetSealed),
                part == Part::Key,
                "{part:?}: {code}"
            );
            assert!(!has(&actions, &Action::ForgetKey));
            if code == "row_changed" {
                assert!(has(&actions, &Action::ReadAgain));
                got(&mut edit, Some(&row(2)), true);
            }
            assert_eq!(
                button(&edit.page(EN), part).last_try,
                expected,
                "{part:?}: {code}"
            );
            if matches!(
                code,
                "sync_replacement_pending" | "sync_conflict_unresolved"
            ) {
                got(&mut edit, Some(&row(2)), true);
            }
            let next = press(&mut edit, part);
            match (first.as_slice(), next.as_slice()) {
                ([Action::Websites { id, .. }], [Action::Websites { id: new, .. }])
                | (
                    [Action::Key { id, .. }],
                    [
                        Action::Key {
                            id: new,
                            seal: Seal::Anew,
                            ..
                        },
                    ],
                ) => {
                    assert_ne!(id, new, "{part:?}: {code}");
                }
                _ => panic!("expected a new request after {part:?}: {code}"),
            }
        }
    }
}

#[test]
fn admission_and_unknown_refusals_do_not_settle_a_lost_answer() {
    for (code, reread) in [
        ("pairing_unavailable", false),
        ("phone_not_registered", false),
        ("phone_not_attested", false),
        ("secret_home_elsewhere", false),
        ("secret_remote_setup_incomplete", false),
        ("secret_setup_incomplete", false),
        ("sync_not_ready", false),
        ("not_found", true),
        ("invalid_params", false),
        ("deposit_conflict", false),
        ("op_version_unsupported", false),
        ("operator_summary_invalid", false),
        ("manage_home_elsewhere", false),
        ("store_error", true),
        ("fed_new_error", true),
        ("", true),
    ] {
        for part in [Part::Websites, Part::Key] {
            let mut edit = begin_edit(part);
            let first = press(&mut edit, part);
            ended(&mut edit, &first, Answer::Lost);
            let retry = press(&mut edit, part);
            assert_same_send(&first, &retry);
            let actions = ended(
                &mut edit,
                &retry,
                Answer::Answered(&json!({"error":{"code":code}})),
            );
            assert_eq!(
                has(&actions, &Action::ReadAgain),
                reread,
                "{part:?}: {code}"
            );
            assert!(
                !has(&actions, &Action::ForgetSealed) && !has(&actions, &Action::ForgetKey),
                "{part:?}: {code}"
            );
            let page = edit.page(EN);
            let button = button(&page, part);
            assert_eq!(button.last_try, Said::Unclear, "{part:?}: {code}");
            assert!(!button.under_way);
            assert!(shown(&button.lines[0]).starts_with("It isn’t clear"));
            assert!(
                button
                    .lines
                    .iter()
                    .all(|line| !shown(line).contains("Nothing was changed"))
            );
            if reread {
                let mut newer = row(2);
                newer["host"] = json!("external.example");
                assert!(got(&mut edit, Some(&newer), true).is_empty());
            }
            assert_same_send(&first, &press(&mut edit, part));
        }
    }
}

#[test]
fn a_first_answer_with_an_unknown_code_is_unclear_even_in_a_transport_error() {
    for part in [Part::Websites, Part::Key] {
        for response in [
            json!({"code":"fed_new_error"}),
            json!({"error":{"code":"new_future_code"}}),
        ] {
            let mut edit = begin_edit(part);
            let sent = press(&mut edit, part);
            let actions = ended(&mut edit, &sent, Answer::Answered(&response));
            assert!(has(&actions, &Action::ReadAgain) && !has(&actions, &Action::ForgetSealed));
            assert_eq!(button(&edit.page(EN), part).last_try, Said::Unclear);
            assert_same_send(&sent, &press(&mut edit, part));
        }
        let mut edit = begin_edit(part);
        let sent = press(&mut edit, part);
        ended(
            &mut edit,
            &sent,
            Answer::Answered(&json!({"code":"invalid_params"})),
        );
        assert_eq!(button(&edit.page(EN), part).last_try, Said::Refused);
    }
}

#[test]
fn not_found_on_a_retry_rereads_without_itself_settling_the_edit() {
    for (part, disappears) in [
        (Part::Websites, false),
        (Part::Websites, true),
        (Part::Key, true),
    ] {
        let mut edit = begin_edit(part);
        let first = press(&mut edit, part);
        ended(&mut edit, &first, Answer::Lost);
        let retry = press(&mut edit, part);
        ended(
            &mut edit,
            &retry,
            Answer::Answered(&json!({"error":{"code":"not_found"}})),
        );
        assert_eq!(button(&edit.page(EN), part).last_try, Said::Unclear);
        let mut proved = row(2);
        proved["host"] = json!("draft.example");
        let actions = got(&mut edit, (!disappears).then_some(&proved), true);
        assert_eq!(
            button(&edit.page(EN), part).last_try,
            if disappears {
                Said::Missing
            } else {
                Said::Done
            }
        );
        assert!(has(&actions, &Action::ForgetSealed) && has(&actions, &Action::ForgetKey));
        assert!(press(&mut edit, part).is_empty());
    }
}

#[test]
fn only_a_shared_key_mentions_other_computers_when_removing_a_website() {
    for shared in [false, true] {
        let mut raw = row(1);
        if shared {
            raw["sync"] =
                json!({"items":[{"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":1}]});
        } else {
            raw["this_computer_only"] = json!(true);
        }
        raw["rules"] = json!([{"host":"first.example"}, {"host":"second.example"}]);
        let mut edit = opened(&raw, MEMBER, true);
        edit.apply(Event::RemoveWebsite(1));
        let line = shown(&edit.page(EN).website_hints[0]);
        assert!(line.starts_with("Fonsos can’t use the key there any more."));
        assert_eq!(line.contains("Other computers"), shared);
    }
}

fn moved(revision: u64, host: &str) -> Value {
    let mut raw = row(revision);
    raw["host"] = json!(host);
    raw
}

#[test]
fn only_a_reading_begun_after_loss_can_prove_the_websites() {
    for read_first in [false, true] {
        let mut edit = fresh();
        change(&mut edit, "other.example");
        let sent = press(&mut edit, Part::Websites);
        let started = edit.begin_read();
        let new = moved(2, "other.example");
        let read = Event::Read {
            id: started,
            reading: Reading::Row(Some(&new)),
            rule_ports: true,
        };
        if read_first {
            assert!(edit.apply(read).is_empty());
            assert!(edit.page(EN).save_websites.under_way);
            assert!(edit.page(EN).current_websites.is_none());
            assert!(has(
                &ended(&mut edit, &sent, Answer::Lost),
                &Action::ReadAgain
            ));
        } else {
            assert!(has(
                &ended(&mut edit, &sent, Answer::Lost),
                &Action::ReadAgain
            ));
            assert!(edit.apply(read).is_empty());
        }
        assert_eq!(edit.page(EN).save_websites.last_try, Said::Unclear);
        assert_eq!(
            edit.page(EN).save_websites.blocked,
            None,
            "an observed set is not proof by itself"
        );
        got(&mut edit, Some(&new), true);
        let page = edit.page(EN);
        assert_eq!(page.save_websites.last_try, Said::Done);
        assert_eq!(page.save_websites.blocked, Some(Blocked::NothingChanged));
        assert!(press(&mut edit, Part::Websites).is_empty());
    }
}

#[test]
fn a_read_after_a_lost_key_answer_never_proves_the_value() {
    let mut edit = fresh();
    key(&mut edit);
    let first = press(&mut edit, Part::Key);
    ended(&mut edit, &first, Answer::Lost);
    got(&mut edit, Some(&moved(2, "new.example")), true);
    let page = edit.page(EN);
    assert_eq!(page.replace_key.last_try, Said::Unclear);
    assert_eq!(page.current_websites.unwrap(), ["new.example"]);
    let again = press(&mut edit, Part::Key);
    let [
        Action::Key {
            id,
            fields,
            replaces,
            aad,
            seal: Seal::Anew,
            ..
        },
    ] = first.as_slice()
    else {
        panic!("expected first key send")
    };
    let [
        Action::Key {
            id: same,
            fields: same_fields,
            replaces: same_revision,
            aad: same_aad,
            seal: Seal::TheSameBytes,
            ..
        },
    ] = again.as_slice()
    else {
        panic!("expected retry")
    };
    assert_eq!(
        (id, fields, replaces, aad),
        (same, same_fields, same_revision, same_aad)
    );
    assert_ne!(attempt(&first), attempt(&again));
    ended(&mut edit, &first, Answer::NotSent);
    assert!(
        edit.page(EN).replace_key.under_way,
        "the first attempt cannot end its retry"
    );
    ended(&mut edit, &again, Answer::NotSent);
    assert_eq!(
        edit.page(EN).replace_key.last_try,
        Said::Unclear,
        "the first send might have arrived"
    );
    let actions = edit.apply(Event::KeyChanged(Looked::Fine));
    assert!(has(&actions, &Action::ForgetSealed));
    assert!(!has(&actions, &Action::ForgetKey));
    assert_eq!(edit.page(EN).replace_key.last_try, Said::Unclear);
    let changed = press(&mut edit, Part::Key);
    let [
        Action::Key {
            id: new_id,
            replaces: new_revision,
            aad: new_aad,
            seal: Seal::Anew,
            ..
        },
    ] = changed.as_slice()
    else {
        panic!("expected a new deposit")
    };
    assert_ne!(new_id, id);
    assert_ne!(new_aad, aad);
    assert_eq!(new_revision["revision"], 2);
}

#[test]
fn a_seal_failure_does_not_authorize_resealing_an_unclear_request() {
    let mut edit = fresh();
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    assert!(edit.may_dispatch(attempt(&sent)));
    ended(&mut edit, &sent, Answer::Lost);
    let sent = press(&mut edit, Part::Key);
    assert!(matches!(
        sent.as_slice(),
        [Action::Key {
            seal: Seal::TheSameBytes,
            ..
        }]
    ));
    assert!(ended(&mut edit, &sent, Answer::NotPrepared).is_empty());
    let sent = press(&mut edit, Part::Key);
    assert!(matches!(
        sent.as_slice(),
        [Action::Key {
            seal: Seal::TheSameBytes,
            ..
        }]
    ));
    edit.apply(Event::PairingEnded);
    assert!(!edit.may_dispatch(attempt(&sent)));
}

#[test]
fn a_new_reviewed_set_updates_the_next_request_without_changing_the_page() {
    let mut raw = row(1);
    raw["sync"] = json!({"items":[{"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":1}]});
    let mut edit = opened(&raw, MEMBER, true);
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    ended(&mut edit, &sent, Answer::NotSent);
    let before = edit.page(EN);
    raw["sync"]["items"][0]["version"] = json!(2);
    let actions = got(&mut edit, Some(&raw), true);
    assert_eq!(edit.page(EN), before);
    assert!(has(&actions, &Action::ForgetSealed));
    let next = press(&mut edit, Part::Key);
    let [
        Action::Key {
            id,
            replaces,
            seal: Seal::Anew,
            ..
        },
    ] = next.as_slice()
    else {
        panic!("expected a new deposit")
    };
    let [Action::Key { id: old, .. }] = sent.as_slice() else {
        panic!("expected original deposit")
    };
    assert_ne!(id, old);
    assert_eq!(replaces["items"][0]["version"], 2);
}

#[test]
fn changed_website_draft_gets_a_new_id_but_no_automatic_send() {
    let mut edit = fresh();
    change(&mut edit, "target.example");
    let first = press(&mut edit, Part::Websites);
    ended(&mut edit, &first, Answer::NotSent);
    assert_eq!(edit.page(EN).save_websites.last_try, Said::NotReached);
    let again = press(&mut edit, Part::Websites);
    let [Action::Websites { id, body, .. }] = first.as_slice() else {
        panic!("expected website save")
    };
    let [
        Action::Websites {
            id: same,
            body: same_body,
            ..
        },
    ] = again.as_slice()
    else {
        panic!("expected website retry")
    };
    assert_eq!((id, body), (same, same_body));
    ended(&mut edit, &again, Answer::Lost);
    got(&mut edit, Some(&moved(2, "external.example")), true);
    change(&mut edit, "other-target.example");
    assert_eq!(edit.page(EN).save_websites.last_try, Said::Unclear);
    let new = press(&mut edit, Part::Websites);
    let [
        Action::Websites {
            id: new_id, body, ..
        },
    ] = new.as_slice()
    else {
        panic!("expected changed website save")
    };
    assert_ne!(new_id, id);
    assert_eq!(body["revision"], 2);
    assert_eq!(body["scope"]["host"], "other-target.example");
}

#[test]
fn row_changed_preserves_the_typed_draft_and_untouched_fields_follow_the_list() {
    let now = moved(2, "current.example");
    let mut edit = fresh();
    got(&mut edit, Some(&now), true);
    assert_eq!(edit.page(EN).websites[0].text, "current.example");
    assert_eq!(edit.page(EN).save_websites.last_try, Said::None);

    change(&mut edit, "draft.example");
    let sent = press(&mut edit, Part::Websites);
    let next = moved(3, "newer.example");
    let response = json!({"error":{"code":"row_changed","row":next}});
    assert!(ended(&mut edit, &sent, Answer::Answered(&response)).is_empty());
    let page = edit.page(EN);
    assert_eq!(page.save_websites.last_try, Said::Changed);
    assert_eq!(page.websites[0].text, "draft.example");
    assert_eq!(page.current_websites.unwrap(), ["newer.example"]);
    edit.apply(Event::CancelWebsites);
    assert_eq!(edit.page(EN).websites[0].text, "newer.example");

    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    let response = json!({"error":{"code":"row_changed","row":moved(4,"latest.example")}});
    let actions = ended(&mut edit, &sent, Answer::Answered(&response));
    assert!(has(&actions, &Action::ForgetSealed) && !has(&actions, &Action::ForgetKey));
    assert!(edit.page(EN).replace_open);
    assert_eq!(edit.page(EN).replace_key.last_try, Said::Changed);
    let new = press(&mut edit, Part::Key);
    let [
        Action::Key {
            id,
            seal: Seal::Anew,
            replaces,
            ..
        },
    ] = new.as_slice()
    else {
        panic!("expected new seal")
    };
    let [Action::Key { id: old, .. }] = sent.as_slice() else {
        panic!("expected original seal")
    };
    assert_ne!(id, old);
    assert_eq!(replaces["revision"], 4);
}

#[test]
fn row_changed_without_a_row_waits_for_a_reading_and_reports_a_missing_key() {
    for is_missing in [false, true] {
        let mut edit = fresh();
        change(&mut edit, "draft.example");
        let sent = press(&mut edit, Part::Websites);
        let result = json!({"error":{"code":"row_changed"}});
        assert!(has(
            &ended(&mut edit, &sent, Answer::Answered(&result)),
            &Action::ReadAgain
        ));
        assert!(edit.page(EN).save_websites.under_way);
        let next = moved(2, "news.example");
        let actions = got(&mut edit, (!is_missing).then_some(&next), true);
        let page = edit.page(EN);
        assert!(!page.save_websites.under_way);
        if is_missing {
            assert!(has(&actions, &Action::ForgetKey) && has(&actions, &Action::ForgetSealed));
            assert_eq!(page.save_websites.blocked, Some(Blocked::Gone));
            assert_eq!(page.save_websites.last_try, Said::Missing);
        } else {
            assert_eq!(page.save_websites.last_try, Said::Changed);
            assert_eq!(page.websites[0].text, "draft.example");
        }
    }
}

#[test]
fn not_found_on_the_same_key_is_not_a_change_and_requires_a_new_seal() {
    let mut edit = fresh();
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    let response = json!({"error":{"code":"not_found"}});
    let actions = ended(&mut edit, &sent, Answer::Answered(&response));
    assert!(has(&actions, &Action::ReadAgain) && has(&actions, &Action::ForgetSealed));
    assert!(!has(&actions, &Action::ForgetKey));
    assert!(edit.page(EN).replace_key.under_way);
    assert!(press(&mut edit, Part::Key).is_empty());
    got(&mut edit, Some(&row(1)), true);
    assert_eq!(edit.page(EN).replace_key.last_try, Said::Refused);
    let actions = press(&mut edit, Part::Key);
    let [
        Action::Key {
            id,
            seal: Seal::Anew,
            ..
        },
    ] = actions.as_slice()
    else {
        panic!("expected new seal")
    };
    let [Action::Key { id: old, .. }] = sent.as_slice() else {
        panic!("expected original seal")
    };
    assert_ne!(id, old);
}

#[test]
fn an_unreadable_list_is_not_evidence_that_a_key_is_gone() {
    let mut edit = fresh();
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    ended(
        &mut edit,
        &sent,
        Answer::Answered(&json!({"error":{"code":"not_found"}})),
    );
    let id = edit.begin_read();
    assert!(
        edit.apply(Event::Read {
            id,
            reading: Reading::Unavailable,
            rule_ports: false
        })
        .is_empty()
    );
    let page = edit.page(EN);
    assert!(page.missing.is_none() && page.replace_open);
    assert_eq!(page.replace_key.last_try, Said::Refused);
}

#[test]
fn a_lost_answer_does_not_allow_a_retry_after_the_key_disappears() {
    let mut edit = fresh();
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    ended(&mut edit, &sent, Answer::Lost);
    let actions = got(&mut edit, None, true);
    assert!(has(&actions, &Action::ForgetKey) && has(&actions, &Action::ForgetSealed));
    assert_eq!(edit.page(EN).replace_key.blocked, Some(Blocked::Gone));
    assert!(press(&mut edit, Part::Key).is_empty());
}

#[test]
fn a_read_while_a_request_is_out_waits_and_only_the_latest_read_counts() {
    let mut edit = fresh();
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    assert_eq!(
        edit.page(EN).save_websites.blocked,
        Some(Blocked::TheOtherIsUnderWay)
    );
    let old = edit.begin_read();
    let latest = edit.begin_read();
    let newer = moved(3, "newer.example");
    let older = moved(2, "older.example");
    assert!(
        edit.apply(Event::Read {
            id: latest,
            reading: Reading::Row(Some(&newer)),
            rule_ports: true
        })
        .is_empty()
    );
    assert!(
        edit.apply(Event::Read {
            id: old,
            reading: Reading::Row(Some(&older)),
            rule_ports: true
        })
        .is_empty()
    );
    assert_eq!(edit.page(EN).websites[0].text, "private.example");
    let actions = ended(&mut edit, &sent, Answer::NotSent);
    assert!(has(&actions, &Action::ForgetSealed));
    let page = edit.page(EN);
    assert_eq!(page.websites[0].text, "newer.example");
    assert_eq!(page.replace_key.last_try, Said::Changed);
    let sent = press(&mut edit, Part::Key);
    assert!(
        matches!(sent.as_slice(), [Action::Key { replaces, seal: Seal::Anew, .. }] if replaces["revision"] == 3)
    );
}

#[test]
fn going_offline_keeps_the_draft_but_close_and_end_of_pairing_forget_everything() {
    for ending in [Event::Close, Event::PairingEnded] {
        let mut edit = fresh();
        change(&mut edit, "draft.example");
        key(&mut edit);
        let sent = press(&mut edit, Part::Key);
        assert!(
            edit.apply(Event::Access {
                connected: false,
                changes: Ok(())
            })
            .is_empty()
        );
        assert!(edit.page(EN).replace_key.under_way);
        let actions = edit.apply(ending);
        assert_eq!(actions.len(), 3);
        for action in [Action::ForgetKey, Action::ForgetSealed, Action::ReadAgain] {
            assert!(has(&actions, &action));
        }
        let page = edit.page(EN);
        assert!(page.closed && page.websites.is_empty() && !page.replace_open);
        assert_eq!(page.replace_key.last_try, Said::LeftUnclear);
        assert!(ended(&mut edit, &sent, Answer::Lost).is_empty());
        edit.apply(Event::Access {
            connected: true,
            changes: Ok(()),
        });
        got(&mut edit, Some(&row(2)), true);
        assert!(press(&mut edit, Part::Key).is_empty());
        assert!(press(&mut edit, Part::Websites).is_empty());
    }
    let mut edit = fresh();
    change(&mut edit, "draft.example");
    edit.apply(Event::Access {
        connected: false,
        changes: Ok(()),
    });
    assert_eq!(
        edit.page(EN).save_websites.blocked,
        Some(Blocked::NoConnection)
    );
    assert_eq!(edit.page(EN).websites[0].text, "draft.example");
    edit.apply(Event::Access {
        connected: true,
        changes: Err(NoChanges::ReadOnly),
    });
    assert_eq!(
        edit.page(EN).save_websites.blocked,
        Some(Blocked::NoChangesHere(NoChanges::ReadOnly))
    );
}

#[test]
fn an_unchanged_website_is_not_judged_by_todays_rules() {
    let mut raw = row(1);
    raw["rules"] =
        json!([{"host":"*.github.io", "path_prefix":""}, {"host":"private.example","port":8443}]);
    let mut edit = opened(&raw, MEMBER, false);
    assert_eq!(
        edit.page(EN).save_websites.blocked,
        Some(Blocked::NothingChanged)
    );
    assert!(
        edit.page(EN)
            .websites
            .iter()
            .all(|field| field.trouble.is_none())
    );
    edit.apply(Event::AddWebsite);
    edit.apply(Event::WebsiteChanged(2, "valid.example".into()));
    let sent = press(&mut edit, Part::Websites);
    let [Action::Websites { body, .. }] = sent.as_slice() else {
        panic!("expected scope edit")
    };
    assert_eq!(
        body["scope"]["rules"],
        json!([{"host":"*.github.io"},
        {"host":"private.example", "port":8443}, {"host":"valid.example"}])
    );
}

#[test]
fn empty_duplicate_and_last_fields_and_both_limits() {
    for (kind, max) in [("agent_api_key", 8), ("site_login", 4)] {
        let mut raw = row(1);
        raw["kind"] = json!(kind);
        raw["origin"] = json!("https://private.example");
        let mut edit = opened(&raw, MEMBER, true);
        assert!(!edit.page(EN).can_remove);
        edit.apply(Event::RemoveWebsite(0));
        assert_eq!(edit.page(EN).websites.len(), 1);
        edit.apply(Event::AddWebsite);
        assert_eq!(
            edit.page(EN).save_websites.blocked,
            Some(Blocked::SomethingWrong)
        );
        edit.apply(Event::WebsiteLeft(1));
        assert_eq!(edit.page(EN).websites[1].trouble, Some(FieldTrouble::Empty));
        edit.apply(Event::WebsiteChanged(1, "https://private.example/".into()));
        assert_eq!(
            edit.page(EN).websites[1].trouble,
            Some(FieldTrouble::Address(AddressTrouble::Twice))
        );
        for _ in 0..max + 3 {
            edit.apply(Event::AddWebsite);
        }
        assert_eq!(edit.page(EN).websites.len(), max);
        assert!(!edit.page(EN).can_add);
        for _ in 0..max + 3 {
            edit.apply(Event::RemoveWebsite(0));
        }
        assert_eq!(edit.page(EN).websites.len(), 1);
        assert!(press(&mut edit, Part::Websites).is_empty());
    }
}

#[test]
fn a_long_question_warns_without_blocking_a_press() {
    let mut edit = fresh();
    let address = format!("a.test/{}", "x".repeat(113));
    change(&mut edit, &address);
    let page = edit.page(EN);
    assert_eq!(page.website_hints.len(), 3);
    assert_eq!(shown(&page.website_hints[2]), "Add fewer websites at once.");
    assert_eq!(page.save_websites.blocked, None);
    assert!(matches!(
        press(&mut edit, Part::Websites).as_slice(),
        [Action::Websites { .. }]
    ));
}

#[test]
fn new_values_follow_the_phone_form_rules() {
    for (value, wanted) in [
        ("", Looked::Empty),
        ("0123456789abcde", Looked::TooShort),
        ("0123456789abcdef", Looked::Fine),
        (" 0123456789abcde\n", Looked::TooShort),
        ("sample-key-accent-é", Looked::NeverInAHeader),
        ("0123456789 \n abcdef", Looked::NeverInAHeader),
    ] {
        assert_eq!(look(value.as_bytes(), Kind::ApiKey), wanted);
    }
    assert_eq!(look(&vec![b'a'; 8192], Kind::ApiKey), Looked::Fine);
    assert_eq!(look(&vec![b'a'; 8193], Kind::ApiKey), Looked::TooLong);
    assert_eq!(look(&vec![b'a'; 1025], Kind::Login), Looked::TooLong);
    assert_eq!(look(b"\xff", Kind::ApiKey), Looked::CantBeSent);
    assert_eq!(look(b" \n", Kind::Login), Looked::Fine);
    for (place, result) in [
        ("authorization_bearer", Some(Blocked::SomethingWrong)),
        ("query:token", None),
        ("authorization_basic:user", None),
    ] {
        let mut raw = row(1);
        raw["location"] = json!(place);
        let mut edit = opened(&raw, MEMBER, true);
        edit.apply(Event::OpenReplace);
        edit.apply(Event::KeyChanged(look(
            "sample-key-accent-é".as_bytes(),
            Kind::ApiKey,
        )));
        assert_eq!(edit.page(EN).replace_key.blocked, result);
    }
}

#[test]
fn only_the_rendered_pieces_and_the_wire_fields_contain_private_names() {
    for part in [Part::Key, Part::Websites] {
        let mut edit = fresh();
        change(&mut edit, "new-private.example");
        if part == Part::Key {
            key(&mut edit);
        }
        let sent = press(&mut edit, part);
        let page = edit.page(EN);
        for logged in [
            format!("{edit:?}"),
            format!("{sent:?}"),
            format!("{page:?}"),
            format!("{:?}", page.websites),
        ] {
            for private in [NAME, "private.example", "new-private.example"] {
                assert!(!logged.contains(private));
            }
        }
        assert!(shown(&page.title).contains(NAME));
        assert_eq!(page.websites[0].text, "new-private.example");
    }
}
