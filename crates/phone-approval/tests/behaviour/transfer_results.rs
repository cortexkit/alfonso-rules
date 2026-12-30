use super::*;
use crate::transfer_reader::LOCAL;
use phone_approval::{By, Ending, Place};

const PAYLOAD: &str = "vaultRecoveryTransfer";
const OTHER_DEVICE: &str = "0123456789abcdef0123456789abcdef";
const OTHER_DIGEST: &str = "abababababababababababababababababababababababababababababababab";

fn get_reply(file: &str, name: &str) -> Value {
    case(file, name)["reply"].take()
}

fn get_case(file: &str, name: &str) -> Value {
    get_reply(file, name)["result"].take()
}

fn winner(marker: &TransferAttempt) -> Value {
    let mut card = get_case(PHONE, "phone-winner-read");
    card[PAYLOAD]["envelope_sha256"] = json!(marker.envelope_sha256());
    card
}

fn marker_for(card: &Value, route: &str, digest: &str) -> TransferAttempt {
    TransferAttempt::new(
        route.into(),
        card["elicitationId"].as_str().unwrap().into(),
        super::digest(&decode(&card[PAYLOAD]["statement_b64url"])),
        digest.into(),
        DEVICE,
    )
    .unwrap()
}

fn restored(
    marker: &TransferAttempt,
    card: &Value,
    own_device: Option<&str>,
) -> (Approval, ReadId) {
    let mut approval = Approval::with_transfer_attempts(time(0), Ok(vec![marker.clone()])).unwrap();
    let mut opened = opening(card, own_device, true);
    opened.computer = marker.computer().into();
    opened.card.as_mut().unwrap().computer = marker.computer().into();
    let get = read(&approval.handle(Event::Open(opened), time(0)));
    (approval, get)
}

fn ending(approval: &Approval, how: Ending, by: By) {
    let page = approval.page().unwrap();
    let State::Settled(end) = page.state else {
        panic!("expected a settled page, got {:?}", page.state);
    };
    assert_eq!(end.how, how);
    assert_eq!(end.by, by);
    assert!(end.outcome.is_none() && end.replaced_by.is_none());
    assert!(page.options.is_empty());
    assert!(page.signed.unwrap().yes.is_none());
}

fn locked(approval: &mut Approval, marker: &TransferAttempt) {
    assert_eq!(
        approval.transfer_attempts().collect::<Vec<_>>(),
        vec![marker]
    );
    assert!(approval.take_settled_transfer_attempts().is_empty());
    let page = approval.page().unwrap();
    assert_eq!(page.state, State::NotKnown);
    assert!(page.options.is_empty());
    assert!(page.signed.is_none_or(|signed| signed.yes.is_none()));
}

fn settled(approval: &mut Approval, marker: TransferAttempt, how: Ending, by: By) {
    ending(approval, how, by);
    assert_eq!(approval.transfer_attempts().count(), 0);
    assert_eq!(approval.take_settled_transfer_attempts(), vec![marker]);
}

fn release() -> (Approval, AnswerId, TransferAttempt) {
    let card = pending();
    let mut approval = live(&card);
    let prompt = sign(&mut approval, 1_002);
    let get = signature(&mut approval, &prompt, 1_003);
    let (number, _, _) = answer(&response(&mut approval, get, &card, 1_003, 1_003));
    let marker = approval.transfer_attempt(number).unwrap().clone();
    (approval, number, marker)
}

fn answer_case(name: &str, marker: &TransferAttempt) -> Value {
    let mut reply = case(PHONE, name)["reply"].take();
    reply["result"]["elicitation"][PAYLOAD]["envelope_sha256"] = json!(marker.envelope_sha256());
    reply
}

fn answered(reply: &Value) -> Answered {
    Answered::Answered(
        serde_json::to_vec(reply).unwrap(),
        Age {
            asked: 1_003,
            clock_ahead: None,
        },
    )
}

#[test]
fn recovery_transfer_direct_win_settles_without_a_get() {
    for name in [
        "phone-allow-wins",
        "phone-replays-exact-answer-after-deadline",
    ] {
        let (mut approval, number, marker) = release();
        let reply = answer_case(name, &marker);
        let actions = approval.handle(Event::Answered(number, answered(&reply)), time(1_004));
        assert!(actions.is_empty(), "{name}: {actions:?}");
        assert!(approval.transfer_attempt(number).is_none());
        settled(
            &mut approval,
            marker,
            Ending::ApprovalRecorded,
            By::ThisPhone,
        );
    }
}

#[test]
fn an_old_pending_notice_cannot_reopen_a_confirmed_transfer() {
    let (mut approval, number, marker) = release();
    let reply = answer_case("phone-allow-wins", &marker);
    approval.handle(Event::Answered(number, answered(&reply)), time(1_004));
    settled(
        &mut approval,
        marker,
        Ending::ApprovalRecorded,
        By::ThisPhone,
    );
    // A watch that started before the answer can still have the pending card in flight.
    assert!(
        approval
            .handle(Event::Came(came(&pending(), 1_002)), time(1_005))
            .is_empty()
    );
    ending(&approval, Ending::ApprovalRecorded, By::ThisPhone);
    let get = read(&approval.handle(Event::LookAgain, time(1_006)));
    assert!(response(&mut approval, get, &pending(), 1_006, 1_007).is_empty());
    ending(&approval, Ending::ApprovalRecorded, By::ThisPhone);
    let replacement = get_case(LOCAL, "get-pending-with-both-full-fingerprints");
    read(&approval.handle(Event::Came(came(&replacement, 1_008)), time(1_008)));
    assert!(!matches!(approval.page().unwrap().state, State::Settled(_)));
}

#[test]
fn recovery_transfer_late_first_get_only_counts_after_the_end_or_guard() {
    for ended in [true, false] {
        let (mut approval, number, marker) = release();
        let win = winner(&marker);
        let early = read(&approval.handle(Event::LookAgain, time(1_004)));
        let early_end = response(&mut approval, early, &win, 1_004, 1_005);
        assert!(early_end.is_empty());
        locked(&mut approval, &marker);
        let get = if ended {
            read(&approval.handle(
                Event::Answered(number, Answered::NotKnown(Some(came(&win, 1_005)))),
                time(1_006),
            ))
        } else {
            let guard = approval.wake_at().unwrap();
            read(&approval.handle(Event::Tick, time(guard)))
        };
        locked(&mut approval, &marker);
        assert_ne!(early, get);
        assert!(response(&mut approval, early, &win, 1_004, 1_006).is_empty());
        locked(&mut approval, &marker);

        // A matching get can confirm after the signing window without carrying signed bytes.
        assert!(win.get("signed").is_none());
        let at = EXPIRY - ISSUE + 10_000;
        assert!(response(&mut approval, get, &win, at, at).is_empty());
        settled(
            &mut approval,
            marker,
            Ending::ApprovalRecorded,
            By::ThisPhone,
        );
        assert!(
            approval
                .handle(Event::Answered(number, Answered::NotSent), time(at))
                .is_empty()
        );
        ending(&approval, Ending::ApprovalRecorded, By::ThisPhone);
    }
}

#[test]
fn recovery_transfer_restored_recorded_win_survives_without_the_old_pairing_or_a_signer() {
    let card = pending();
    let reply = get_reply(PHONE, "phone-winner-read");
    let win = &reply["result"];
    let marker = marker_for(
        win,
        "giving route",
        win[PAYLOAD]["envelope_sha256"].as_str().unwrap(),
    );
    // This number exists in the abandoned controller, not in the one built from the log.
    let (_, old_number, old) = release();
    for delayed in [false, true] {
        let mut approval =
            Approval::with_transfer_attempts(time(0), Ok(vec![marker.clone()])).unwrap();
        let mut opened = opening(&card, Some(OTHER_DEVICE), true);
        opened.names.computers.this_vault = None;
        let first = read(&approval.handle(Event::Open(opened), time(0)));
        let earlier = answered(&answer_case("phone-allow-wins", &old));
        assert!(
            approval
                .handle(Event::Answered(old_number, earlier), time(1))
                .is_empty()
        );
        locked(&mut approval, &marker);
        let (get, at) = if delayed {
            assert!(response(&mut approval, first, &card, 0, 2).is_empty());
            locked(&mut approval, &marker);
            (read(&approval.handle(Event::LookAgain, time(3))), 3)
        } else {
            (first, 0)
        };
        assert!(response(&mut approval, get, &reply, at, at + 2).is_empty());
        settled(
            &mut approval,
            marker.clone(),
            Ending::ApprovalRecorded,
            By::ThisPhone,
        );
        assert_eq!(approval.page().unwrap().place, Place::On(String::new()));
    }
}

#[test]
fn recovery_transfer_other_coherent_ends_settle_but_never_confirm() {
    let local = get_reply(LOCAL, "phone-winner-read");
    let mut device = get_reply(PHONE, "phone-winner-read");
    device["result"]["answeredDevice"] = json!(OTHER_DEVICE);
    let declined = get_reply(ENDS, "phone-read-after-decline");
    assert_eq!(declined["result"]["answeredDevice"], DEVICE);
    for (reply, how, by) in [
        (device, Ending::Allowed(None), By::AnotherDevice),
        (local, Ending::Allowed(None), By::AnotherDevice),
        (declined, Ending::Declined(None), By::Somebody),
        (
            get_reply(ENDS, "phone-get-withdrawn"),
            Ending::Withdrawn,
            By::Nobody,
        ),
        (
            get_reply(ENDS, "phone-get-expired"),
            Ending::Expired,
            By::Nobody,
        ),
    ] {
        let card = &reply["result"];
        let marker = marker_for(card, "giving route", OTHER_DIGEST);
        // Even when own_device is the winner, the active attempt's different signing pairing is decisive.
        let (mut approval, get) = restored(&marker, card, Some(OTHER_DEVICE));
        assert!(response(&mut approval, get, &reply, 0, 1).is_empty());
        settled(&mut approval, marker, how, by);
    }
    let (mut approval, number, marker) = release();
    let mut card = winner(&marker);
    card["answeredChoiceId"] = json!("decline");
    card[PAYLOAD]
        .as_object_mut()
        .unwrap()
        .remove("envelope_sha256");
    let end = answered(&json!({"result":{"ok":true,"elicitation":card}}));
    assert!(
        approval
            .handle(Event::Answered(number, end), time(1_004))
            .is_empty()
    );
    settled(&mut approval, marker, Ending::Declined(None), By::Somebody);
}

#[test]
fn recovery_transfer_malformed_or_contradictory_ends_keep_the_lock() {
    let recorded = get_case(PHONE, "phone-winner-read");
    let marker = marker_for(
        &recorded,
        "giving route",
        recorded[PAYLOAD]["envelope_sha256"].as_str().unwrap(),
    );
    let declined = get_case(ENDS, "phone-read-after-decline");
    let mut cases = vec![pending(), Value::Null];
    for card in [&recorded, &declined] {
        for bad in [
            json!(""),
            Value::Null,
            json!("abc"),
            json!(DEVICE.to_uppercase()),
        ] {
            let mut mutated = card.clone();
            mutated["answeredDevice"] = bad;
            cases.push(mutated);
        }
        for bad in [
            json!("operator_app"),
            Value::Null,
            json!(""),
            json!("other"),
        ] {
            let mut mutated = card.clone();
            mutated["answeredSurface"] = bad;
            cases.push(mutated);
        }
        let mut mutated = card.clone();
        mutated.as_object_mut().unwrap().remove("answeredDevice");
        cases.push(mutated);
    }
    for name in ["phone-get-expired", "phone-get-withdrawn"] {
        let plain = get_case(ENDS, name);
        for (field, value) in [
            ("answeredChoiceId", "allow"),
            ("answeredDevice", DEVICE),
            ("answeredSurface", "operator_app"),
        ] {
            let mut card = plain.clone();
            card[field] = json!(value);
            cases.push(card);
        }
        let mut card = plain;
        card[PAYLOAD]["envelope_sha256"] = json!(OTHER_DIGEST);
        cases.push(card);
    }
    for (field, value) in [
        ("kind", "secret_use"),
        ("elicitationId", "not this card"),
        ("answeredDevice", OTHER_DEVICE),
    ] {
        let mut card = recorded.clone();
        card[field] = json!(value);
        cases.push(card);
    }
    let mut local = recorded.clone();
    local.as_object_mut().unwrap().remove("answeredDevice");
    local["answeredSurface"] = json!("operator_app");
    cases.push(local);
    let mut missing_digest = recorded.clone();
    missing_digest[PAYLOAD]
        .as_object_mut()
        .unwrap()
        .remove("envelope_sha256");
    cases.push(missing_digest);
    let mut wrong_digest = recorded.clone();
    wrong_digest[PAYLOAD]["envelope_sha256"] = json!(OTHER_DIGEST);
    cases.push(wrong_digest);
    let mut declined_with_digest = declined;
    declined_with_digest[PAYLOAD]["envelope_sha256"] = json!(OTHER_DIGEST);
    cases.push(declined_with_digest);
    let mut unreadable = recorded.clone();
    unreadable[PAYLOAD]["statement_b64url"] = json!("unreadable statement");
    cases.push(unreadable);

    for card in cases {
        let (mut approval, get) = restored(&marker, &recorded, Some(DEVICE));
        assert!(response(&mut approval, get, &card, 0, 1).is_empty());
        locked(&mut approval, &marker);
        assert!(allow(&mut approval, 1_000).is_empty());
        assert!(tap(&mut approval, "decline", 1_001).is_empty());
    }
}

#[test]
fn recovery_transfer_failures_and_notices_need_a_new_get() {
    for (code, terminal) in [
        ("not_found", None),
        ("conflict", None),
        ("conflict", Some("phone-read-after-decline")),
        ("conflict", Some("phone-get-withdrawn")),
        ("conflict", Some("winner")),
        ("elicitation_not_found", None),
        ("elicitation_invalid_request", None),
        ("elicitation_invalid_answer", None),
        ("elicitation_operator_required", None),
        ("elicitation_requester_refused", None),
        ("elicitation_expired", None),
        ("elicitation_store_error", None),
        ("consent_unavailable", None),
        ("unknown-code", None),
    ] {
        let (mut approval, number, marker) = release();
        let mut reply = json!({"result": {"ok": false, "code": code}});
        if let Some(terminal) = terminal {
            reply["result"]["elicitation"] = if terminal == "winner" {
                winner(&marker)
            } else {
                get_case(ENDS, terminal)
            };
        }
        let get = read(&approval.handle(Event::Answered(number, answered(&reply)), time(1_004)));
        locked(&mut approval, &marker);
        assert!(
            approval
                .handle(Event::Read(get, Reading::Failed), time(1_005))
                .is_empty()
        );
        locked(&mut approval, &marker);
    }

    let (mut approval, number, marker) = release();
    let read_after_loss = read(&approval.handle(
        Event::Answered(number, Answered::NotKnown(None)),
        time(1_004),
    ));
    assert!(response(&mut approval, read_after_loss, &pending(), 1_004, 1_005).is_empty());
    let watch = case(PHONE, "phone-watch-answer")["item"]["card"].take();
    let get = read(&approval.handle(Event::Came(came(&watch, 1_006)), time(1_006)));
    locked(&mut approval, &marker);
    assert!(response(&mut approval, get, &winner(&marker), 1_006, 1_007).is_empty());
    settled(
        &mut approval,
        marker,
        Ending::ApprovalRecorded,
        By::ThisPhone,
    );
}

#[test]
fn recovery_transfer_lost_answer_reopens_locked_and_other_cards_remain_usable() {
    let (mut approval, number, marker) = release();
    assert!(approval.handle(Event::Close, time(1_004)).is_empty());
    assert!(
        approval
            .handle(
                Event::Answered(number, Answered::NotKnown(None)),
                time(1_005)
            )
            .is_empty()
    );
    assert_eq!(
        approval.transfer_attempts().collect::<Vec<_>>(),
        vec![&marker]
    );

    let card = pending();
    let mut other = card.clone();
    other["elicitationId"] = json!("another card");
    let first = read(&approval.handle(
        Event::Open(opening(&other, Some(DEVICE), true)),
        time(1_006),
    ));
    assert!(response(&mut approval, first, &other, 1_006, 1_007).is_empty());
    assert!(
        approval
            .page()
            .unwrap()
            .options
            .iter()
            .any(|option| option.id == "decline")
    );

    let get = read(&approval.handle(Event::Open(opening(&card, Some(DEVICE), true)), time(1_008)));
    locked(&mut approval, &marker);
    assert!(response(&mut approval, get, &card, 1_008, 1_009).is_empty());
    locked(&mut approval, &marker);
    assert!(allow(&mut approval, 2_000).is_empty());
    assert!(tap(&mut approval, "decline", 2_001).is_empty());
    let get = read(&approval.handle(Event::LookAgain, time(2_002)));
    assert!(response(&mut approval, get, &winner(&marker), 2_002, 2_003).is_empty());
    settled(
        &mut approval,
        marker,
        Ending::ApprovalRecorded,
        By::ThisPhone,
    );
}

#[test]
fn recovery_transfer_other_route_number_and_replacement_can_never_settle_a_marker() {
    let win = get_case(PHONE, "phone-winner-read");
    let digest = win[PAYLOAD]["envelope_sha256"].as_str().unwrap();
    let first = marker_for(&win, "giving route", digest);
    let second = marker_for(&win, "second route", digest);
    let mut approval =
        Approval::with_transfer_attempts(time(0), Ok(vec![first.clone(), second.clone()])).unwrap();
    let first_read =
        read(&approval.handle(Event::Open(opening(&win, Some(DEVICE), true)), time(0)));
    let mut other = opening(&win, Some(DEVICE), true);
    other.computer = second.computer().into();
    other.card.as_mut().unwrap().computer = second.computer().into();
    let second_read = read(&approval.handle(Event::Open(other), time(1)));
    assert!(response(&mut approval, first_read, &win, 0, 2).is_empty());
    let mut unrelated = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
    let unrelated_read = (0..4)
        .map(|at| read(&unrelated.handle(Event::Open(opening(&win, None, true)), time(at))))
        .last()
        .unwrap();
    assert!(unrelated_read > second_read);
    assert!(response(&mut approval, unrelated_read, &win, 0, 2).is_empty());
    assert_eq!(approval.transfer_attempts().count(), 2);
    assert!(approval.take_settled_transfer_attempts().is_empty());
    let mut wrong_card = win.clone();
    wrong_card["elicitationId"] = json!("other card");
    assert!(response(&mut approval, second_read, &wrong_card, 1, 2).is_empty());
    assert_eq!(approval.transfer_attempts().count(), 2);
    assert_eq!(approval.page().unwrap().state, State::NotKnown);

    let get = read(&approval.handle(Event::LookAgain, time(3)));
    assert!(response(&mut approval, get, &win, 3, 4).is_empty());
    ending(&approval, Ending::ApprovalRecorded, By::ThisPhone);
    assert_eq!(approval.take_settled_transfer_attempts(), vec![second]);
    assert_eq!(
        approval.transfer_attempts().collect::<Vec<_>>(),
        vec![&first]
    );

    let get = read(&approval.handle(Event::Open(opening(&win, Some(DEVICE), true)), time(5)));
    let mut replacement = win.clone();
    replacement[PAYLOAD]["statement_b64url"] =
        get_case(LOCAL, "phone-winner-read")[PAYLOAD]["statement_b64url"].take();
    assert!(response(&mut approval, get, &replacement, 5, 6).is_empty());
    locked(&mut approval, &first);
    let page = approval.page().unwrap();
    assert!(page.signed.is_none());
    assert_eq!(page.place, Place::On(String::new()));
}

#[test]
fn recovery_transfer_answer_end_supersedes_an_earlier_get_and_expiry_and_omissions_keep_the_lock() {
    let (mut approval, number, marker) = release();
    let win = winner(&marker);
    let early = read(&approval.handle(Event::LookAgain, time(1_004)));
    let refusal = Answered::Refused {
        code: "not_found".into(),
        message: "not found".into(),
    };
    assert!(
        approval
            .handle(Event::Answered(number, refusal), time(1_005))
            .is_empty()
    );
    locked(&mut approval, &marker);
    let get = read(&response(&mut approval, early, &win, 1_004, 1_006));
    locked(&mut approval, &marker);
    assert!(
        approval
            .handle(
                Event::Read(
                    get,
                    Reading::Refused(
                        "not_found".into(),
                        Age {
                            asked: 1_006,
                            clock_ahead: None,
                        }
                    )
                ),
                time(1_007)
            )
            .is_empty()
    );
    locked(&mut approval, &marker);

    let expiry = EXPIRY - ISSUE;
    assert!(approval.handle(Event::Tick, time(expiry)).is_empty());
    locked(&mut approval, &marker);
    let omitted = Listed {
        computer: marker.computer().into(),
        cards: vec![],
        age: Age {
            asked: expiry,
            clock_ahead: None,
        },
    };
    let get = read(&approval.handle(Event::Listed(omitted.clone()), time(expiry)));
    assert!(
        approval
            .handle(Event::Listed(omitted), time(expiry + 1))
            .is_empty()
    );
    locked(&mut approval, &marker);
    assert!(response(&mut approval, get, &win, expiry, expiry + 2).is_empty());
    settled(
        &mut approval,
        marker,
        Ending::ApprovalRecorded,
        By::ThisPhone,
    );
}

#[test]
fn recovery_transfer_confirmation_memory_is_exact_and_is_not_restored() {
    let (mut approval, number, marker) = release();
    let win = winner(&marker);
    assert!(approval.handle(Event::Close, time(1_004)).is_empty());
    assert!(
        approval
            .handle(
                Event::Answered(number, answered(&answer_case("phone-allow-wins", &marker))),
                time(1_005)
            )
            .is_empty()
    );
    assert!(approval.page().is_none());
    assert_eq!(approval.take_settled_transfer_attempts(), vec![marker]);
    assert_eq!(approval.transfer_attempts().count(), 0);

    let mut statement = win.clone();
    statement[PAYLOAD]["statement_b64url"] =
        get_case(LOCAL, "phone-winner-read")[PAYLOAD]["statement_b64url"].take();
    let mut digest = win.clone();
    digest[PAYLOAD]["envelope_sha256"] = json!(OTHER_DIGEST);
    let mut device = win.clone();
    device["answeredDevice"] = json!(OTHER_DEVICE);
    let mut expired = win.clone();
    expired["state"] = json!("expired");
    for field in ["answeredChoiceId", "answeredDevice", "answeredAtMs"] {
        expired.as_object_mut().unwrap().remove(field);
    }
    expired[PAYLOAD]
        .as_object_mut()
        .unwrap()
        .remove("envelope_sha256");
    let mut new_id = win.clone();
    new_id["elicitationId"] = json!("other id");
    for (card, how, by) in [
        (&win, Ending::ApprovalRecorded, By::ThisPhone),
        (&statement, Ending::Allowed(None), By::Somebody),
        (&digest, Ending::Allowed(None), By::Somebody),
        (&device, Ending::Allowed(None), By::AnotherDevice),
        (&expired, Ending::Expired, By::Nobody),
        (&new_id, Ending::Allowed(None), By::Somebody),
    ] {
        let get =
            read(&approval.handle(Event::Open(opening(card, Some(DEVICE), true)), time(1_006)));
        ending(&approval, how.clone(), by);
        assert!(response(&mut approval, get, card, 1_006, 1_007).is_empty());
        ending(&approval, how, by);
        assert!(approval.take_settled_transfer_attempts().is_empty());
    }
    let mut other = opening(&win, Some(DEVICE), true);
    other.computer = "other route".into();
    other.card.as_mut().unwrap().computer = other.computer.clone();
    read(&approval.handle(Event::Open(other), time(1_008)));
    ending(&approval, Ending::Allowed(None), By::Somebody);

    for (own_device, by) in [
        (Some(DEVICE), By::Somebody),
        (None, By::Somebody),
        (Some(OTHER_DEVICE), By::AnotherDevice),
    ] {
        let mut fresh = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
        let get = read(&fresh.handle(Event::Open(opening(&win, own_device, true)), time(0)));
        assert!(response(&mut fresh, get, &win, 0, 1).is_empty());
        ending(&fresh, Ending::Allowed(None), by);
        assert!(fresh.take_settled_transfer_attempts().is_empty());
    }
}

#[test]
fn recovery_transfer_confirmed_state_and_events_do_not_debug_print_sensitive_payloads() {
    let card = pending();
    let mut approval = live(&card);
    let prompt = sign(&mut approval, 1_002);
    let get = signature(&mut approval, &prompt, 1_003);
    let actions = response(&mut approval, get, &card, 1_003, 1_003);
    let (number, params, _) = answer(&actions);
    let marker = approval.transfer_attempt(number).unwrap().clone();
    let body = answer_case("phone-allow-wins", &marker);
    let event = Event::Answered(number, answered(&body));
    let before = format!("{approval:?} {actions:?} {event:?}");
    assert!(approval.handle(event, time(1_004)).is_empty());
    ending(&approval, Ending::ApprovalRecorded, By::ThisPhone);
    let after = format!("{approval:?} {:?}", approval.reading());
    for output in [before, after] {
        for value in [
            &card[PAYLOAD]["statement_b64url"],
            &params["envelope_b64url"],
            &params["signature_b64url"],
        ] {
            assert!(!output.contains(value.as_str().unwrap()));
            assert!(!output.contains(&format!("{:?}", decode(value))));
        }
        assert!(!output.contains(&serde_json::to_string(&body).unwrap()));
        assert!(!output.contains(&format!("{:?}", serde_json::to_vec(&body).unwrap())));
    }
}
