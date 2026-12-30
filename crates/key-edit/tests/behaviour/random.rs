use std::collections::{BTreeMap, BTreeSet};

use key_edit::{Said, Seal};

use super::*;

#[test]
fn interleaved_events_never_send_or_reseal_without_a_press() {
    let mut random = 0xfe13_a9d7_4ec1_b805_u64;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random
    };
    let mut sends = 0;
    let mut replays = 0;
    for _ in 0..180 {
        let mut edit = fresh();
        let starting_part = if next() & 1 == 0 {
            key(&mut edit);
            1
        } else {
            change(&mut edit, "first.example");
            0
        };
        let mut active = None;
        let mut last_send: Option<(Part, String)> = None;
        let mut first_id = None;
        let mut unanswered = BTreeSet::new();
        let mut known = BTreeMap::new();
        let mut sealed = None;
        let mut older = edit.begin_read();
        let mut revision = 1;
        let mut next_bytes = 0;
        let mut bindings = BTreeMap::new();
        for turn in 0..250 {
            let n = next();
            let event = match turn {
                0 | 2 | 4 => starting_part,
                1 => 7,
                3 => 23,
                _ => n % 24,
            };
            let was_out = active.is_some();
            let refusal = [
                "pairing_unavailable",
                "phone_not_registered",
                "phone_not_attested",
                "secret_home_elsewhere",
                "fed_future_status",
            ][(n % 5) as usize];
            let must_keep = was_out
                && match (event, &last_send) {
                    (7, Some((_, id))) => {
                        unanswered.insert(id.clone());
                        true
                    }
                    (23, Some((_, id))) => {
                        refusal == "fed_future_status" || unanswered.contains(id)
                    }
                    _ => false,
                };
            let mut list_row = row(revision);
            list_row["host"] = json!(format!("site{}.example", n % 7));
            let result = match event {
                0 => press(&mut edit, Part::Websites),
                1 => press(&mut edit, Part::Key),
                2 => edit.apply(Event::WebsiteChanged(0, format!("draft{}.example", n % 4))),
                3 => edit.apply(Event::OpenReplace),
                4 | 5 => edit.apply(Event::KeyChanged(Looked::Fine)),
                6 => edit.apply(Event::KeyChanged(Looked::TooShort)),
                7 if active.is_some() => {
                    edit.apply(Event::Ended(active.take().unwrap(), Answer::Lost))
                }
                8 if active.is_some() => {
                    edit.apply(Event::Ended(active.take().unwrap(), Answer::NotSent))
                }
                9 if active.is_some() => edit.apply(Event::Ended(
                    active.take().unwrap(),
                    Answer::Answered(&json!({"error":{"code":"approval_declined"}})),
                )),
                10 if active.is_some() => {
                    revision += 1;
                    edit.apply(Event::Ended(
                        active.take().unwrap(),
                        Answer::Answered(
                            &json!({"status":"edited","incarnation":INC,"revision":revision}),
                        ),
                    ))
                }
                11 if active.is_some() => edit.apply(Event::Ended(
                    active.take().unwrap(),
                    Answer::Answered(&json!({"error":{"code":"row_changed","row":list_row}})),
                )),
                12 => {
                    revision += n % 2;
                    got(&mut edit, Some(&list_row), true)
                }
                13 => {
                    let actions = edit.apply(Event::Read {
                        id: older,
                        reading: Reading::Row(Some(&list_row)),
                        rule_ports: true,
                    });
                    older = edit.begin_read();
                    actions
                }
                14 => edit.apply(Event::Access {
                    connected: n & 64 != 0,
                    changes: Ok(()),
                }),
                15 => edit.apply(Event::CloseReplace),
                16 => edit.apply(Event::CancelWebsites),
                17 => edit.apply(Event::AddWebsite),
                18 => edit.apply(Event::RemoveWebsite(1)),
                19 if n & 256 == 0 => got(&mut edit, None, true),
                20 if n & 0x0f00 == 0 => edit.apply(Event::Close),
                21 if n & 0xf000 == 0 => edit.apply(Event::PairingEnded),
                23 if active.is_some() => edit.apply(Event::Ended(
                    active.take().unwrap(),
                    Answer::Answered(&json!({"error":{"code":refusal}})),
                )),
                _ => edit.apply(Event::WebsiteLeft(0)),
            };
            let page = edit.page(EN);
            if must_keep && page.missing.is_none() {
                let (part, id) = last_send.as_ref().unwrap();
                unanswered.insert(id.clone());
                let button = if *part == Part::Key {
                    &page.replace_key
                } else {
                    &page.save_websites
                };
                if button.last_try != Said::Done {
                    assert_eq!(button.last_try, Said::Unclear);
                    assert!(!has(&result, &Action::ForgetSealed));
                } else {
                    // A queued newer list can prove the websites, but never a replacement value.
                    assert_eq!(*part, Part::Websites);
                    assert!(turn > 4, "no list has been read in the initial race");
                }
            }
            if page.closed {
                assert!(has(&result, &Action::ForgetKey));
                assert!(has(&result, &Action::ForgetSealed));
                if was_out {
                    assert!(has(&result, &Action::ReadAgain));
                    assert!(
                        page.save_websites.last_try == Said::LeftUnclear
                            || page.replace_key.last_try == Said::LeftUnclear
                    );
                }
                assert!(press(&mut edit, Part::Key).is_empty());
                assert!(press(&mut edit, Part::Websites).is_empty());
                break;
            }
            let mut this_event = 0;
            for action in result {
                let (part, attempt, id, request) = match action {
                    Action::Websites {
                        attempt, id, body, ..
                    } => (Part::Websites, attempt, id, body),
                    Action::Key {
                        attempt,
                        id,
                        fields,
                        replaces,
                        seal,
                        aad,
                        ..
                    } => {
                        if seal == Seal::Anew {
                            assert!(sealed.is_none());
                            next_bytes += 1;
                            sealed = Some((id.clone(), next_bytes));
                        } else {
                            replays += 1;
                        }
                        let (with_id, bytes) =
                            sealed.as_ref().expect("only a kept seal can be replayed");
                        assert_eq!(with_id, &id);
                        let binding = (aad, replaces["revision"].as_u64().unwrap());
                        assert_eq!(
                            bindings.entry(*bytes).or_insert_with(|| binding.clone()),
                            &binding
                        );
                        (
                            Part::Key,
                            attempt,
                            id,
                            json!({"fields": fields, "replaces": replaces, "sealed": bytes}),
                        )
                    }
                    Action::ForgetSealed => {
                        sealed = None;
                        continue;
                    }
                    Action::ForgetKey | Action::ReadAgain => continue,
                };
                this_event += 1;
                sends += 1;
                assert!(matches!(event, 0 | 1), "a send escaped without a press");
                assert!(!was_out);
                assert!(active.replace(attempt).is_none());
                match turn {
                    0 => first_id = Some(id.clone()),
                    2 | 4 => assert_eq!(first_id.as_ref(), Some(&id)),
                    _ => {}
                }
                last_send = Some((part, id.clone()));
                assert_eq!(known.entry(id).or_insert_with(|| request.clone()), &request);
            }
            assert!(this_event <= 1);
            if matches!(turn, 2 | 4) {
                assert_eq!(
                    this_event, 1,
                    "an untouched uncertain request can still be sent"
                );
            }
            assert!(!(page.save_websites.under_way && page.replace_key.under_way));
            assert_eq!(
                active.is_some(),
                page.save_websites.under_way || page.replace_key.under_way
            );
        }
        if !edit.page(EN).closed {
            let actions = edit.apply(Event::PairingEnded);
            assert!(has(&actions, &Action::ForgetKey));
            assert!(has(&actions, &Action::ForgetSealed));
        }
    }
    assert!(
        sends > 100 && replays > 0,
        "simulation sent {sends}, replayed {replays}"
    );
}
