use phone_approval::{
    Action, Age, Allow, AnswerId, Answered, Approval, Event, Listed, NoYes, NotHere, ReadId,
    Reading, SecondKey, Sign, SignEnd, Signer, Signing, SigningHere, State, Tap, TransferAttempt,
    TransferRestoreError,
};
use phone_signed::Pairing;
use serde_json::{Value, json};

use crate::signed_support::{Key, decode, digest, own_key};
use crate::transfer_reader::{DEVICE, ENDS, PHONE, came, case, opening, time};

#[path = "transfer_results.rs"]
mod results;

const ISSUE: i64 = 1_700_000_000_000;
const EXPIRY: i64 = ISSUE + 3_600_000;

fn pending() -> Value {
    case(PHONE, "phone-get")["reply"]["result"].take()
}

fn read(actions: &[Action]) -> ReadId {
    let reads = actions
        .iter()
        .filter_map(|action| match action {
            Action::Read(id, call) => {
                assert_eq!(call.operation, "consent.get");
                let params: Value = serde_json::from_str(&call.params).unwrap();
                assert_eq!(
                    params["clientFeatures"],
                    json!(phone_approval::CLIENT_FEATURES)
                );
                Some(*id)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(reads.len(), 1, "{actions:?}");
    reads[0]
}

fn response(
    approval: &mut Approval,
    number: ReadId,
    card: &Value,
    sent: i64,
    at: i64,
) -> Vec<Action> {
    approval.handle(
        Event::Read(
            number,
            Reading::Answered(
                serde_json::to_vec(card).unwrap(),
                Age {
                    asked: sent,
                    clock_ahead: None,
                },
            ),
        ),
        time(at),
    )
}

fn signing(approval: &Approval, pairing: Option<&str>) -> Signing {
    let about = approval
        .signs_for()
        .expect("a genuine transfer asks for the registered approval key");
    assert!(!about.card_checks_too && !about.names_the_pairing && about.vault.is_none());
    Signing {
        about,
        here: SigningHere::Ready(Box::new(Signer {
            key: own_key().public(),
            pairing: pairing.map(|pairing| Pairing::new(pairing).unwrap()),
            session: None,
        })),
        clock: Some(0),
        second: SecondKey::Known(Key::new(9).public()),
    }
}

fn live(card: &Value) -> Approval {
    let mut approval = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
    let first = read(&approval.handle(Event::Open(opening(card, Some(DEVICE), true)), time(0)));
    let state = signing(&approval, Some(DEVICE));
    assert!(approval.handle(Event::Signing(state), time(1)).is_empty());
    let get = read(&response(&mut approval, first, card, 0, 2));
    assert!(approval.page().unwrap().signed.unwrap().yes.is_none());
    assert!(response(&mut approval, get, card, 2, 2).is_empty());
    assert!(approval.page().unwrap().signed.unwrap().yes.is_some());
    approval
}

fn allow(approval: &mut Approval, at: i64) -> Vec<Action> {
    let version = approval.page().unwrap().version;
    approval.handle(
        Event::Allow(Allow {
            version,
            length: "allow".into(),
            things: vec![],
        }),
        time(at),
    )
}

fn sign(approval: &mut Approval, at: i64) -> Sign {
    let actions = allow(approval, at);
    let [Action::Sign(sign)] = actions.as_slice() else {
        panic!("expected one prompt: {actions:?}")
    };
    sign.as_ref().clone()
}

fn signature(approval: &mut Approval, sign: &Sign, at: i64) -> ReadId {
    let signature = SignEnd::Signature(own_key().sign(&sign.bytes));
    read(&approval.handle(Event::Signed(sign.id, signature, at), time(at)))
}

fn answer(actions: &[Action]) -> (AnswerId, Value, i64) {
    let [
        Action::Answer {
            number,
            call,
            until,
            ..
        },
    ] = actions
    else {
        panic!("expected one answer: {actions:?}")
    };
    assert_eq!(call.operation, "consent.answer");
    let params: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(
        params["clientFeatures"],
        json!(phone_approval::CLIENT_FEATURES)
    );
    (*number, params, *until)
}

fn tap(approval: &mut Approval, option: &str, at: i64) -> Vec<Action> {
    let page = approval.page().unwrap();
    approval.handle(
        Event::Tap(Tap {
            version: page.version,
            choices: page.choices,
            option: option.into(),
        }),
        time(at),
    )
}

#[test]
fn recovery_transfer_signing_rechecks_once_after_a_long_prompt_and_sends_the_original_envelope() {
    let card = pending();
    let mut approval = live(&card);
    let prompt = sign(&mut approval, 1_002);
    assert_eq!(
        prompt.words.place,
        phone_approval::Place::On("Café Oak".into())
    );
    assert!(prompt.words.who.is_none() && prompt.words.vault.is_none());
    let envelope: Value = serde_json::from_slice(&prompt.bytes).unwrap();
    assert_eq!(envelope["issued_at_ms"], ISSUE + 1_000);
    assert_eq!(envelope["device_fingerprint"], DEVICE);
    assert!(approval.handle(Event::Tick, time(182_000)).is_empty());
    let obsolete = read(&approval.handle(Event::LookAgain, time(182_001)));
    let recheck = signature(&mut approval, &prompt, 182_002);
    assert_ne!(obsolete, recheck);
    assert!(
        approval
            .handle(Event::Read(obsolete, Reading::Failed), time(182_003))
            .is_empty()
    );
    let mut later = card.clone();
    later["servedAtMs"] = json!(ISSUE + 183_000);
    let actions = response(&mut approval, recheck, &later, 182_002, 192_001);
    let (number, params, until) = answer(&actions);
    assert_eq!(until, 192_002);
    assert_eq!(decode(&params["envelope_b64url"]), prompt.bytes);
    let expected = case(PHONE, "phone-allow-wins")["request"]["params"].take();
    assert_eq!(
        params
            .as_object()
            .unwrap()
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        expected
            .as_object()
            .unwrap()
            .keys()
            .collect::<std::collections::BTreeSet<_>>()
    );
    let marker = approval.transfer_attempt(number).unwrap();
    assert_eq!(
        marker.statement_sha256(),
        envelope["statement_sha256"].as_str().unwrap()
    );
    assert_eq!(marker.envelope_sha256(), digest(&prompt.bytes));
    assert_eq!(marker.signing_pairing().as_str(), DEVICE);
    assert!(approval.may_leave(number));
    assert!(response(&mut approval, recheck, &later, 182_002, 192_001).is_empty());
    assert!(
        approval
            .handle(
                Event::Signed(
                    prompt.id,
                    SignEnd::Signature(own_key().sign(&prompt.bytes)),
                    192_001
                ),
                time(192_001)
            )
            .is_empty()
    );
    let end = case(PHONE, "phone-allow-wins")["reply"].take();
    let follow = read(&approval.handle(
        Event::Answered(
            number,
            Answered::Answered(
                serde_json::to_vec(&end).unwrap(),
                Age {
                    asked: 192_001,
                    clock_ahead: None,
                },
            ),
        ),
        time(192_002),
    ));
    assert!(response(&mut approval, follow, &later, 192_002, 192_003).is_empty());
    assert_eq!(approval.transfer_attempts().count(), 1);
    assert_eq!(approval.page().unwrap().state, State::NotKnown);
    assert!(allow(&mut approval, 193_000).is_empty());
}

#[test]
fn recovery_transfer_signing_checks_raw_recheck_time_separately_from_monotonic_time() {
    for (advance, raw, wait, releases) in [
        (119_000, ISSUE, 9_999, true),
        (119_001, ISSUE, 9_999, false),
        (1, ISSUE - 1, 0, false),
        (1, EXPIRY, 0, false),
        (EXPIRY - ISSUE - 1_100, EXPIRY - 500, 99, true),
        (EXPIRY - ISSUE - 1_100, EXPIRY - 500, 100, false),
        (1, ISSUE + 1_001, 10_000, false),
    ] {
        let mut card = pending();
        card["servedAtMs"] = json!(ISSUE + advance);
        let mut approval = live(&card);
        let prompt = sign(&mut approval, 1_002);
        let get = signature(&mut approval, &prompt, 1_002);
        card["servedAtMs"] = json!(raw);
        let actions = response(&mut approval, get, &card, 1_002, 1_002 + wait);
        assert_eq!(
            actions.iter().any(|a| matches!(a, Action::Answer { .. })),
            releases,
            "advance={advance}, raw={raw}, wait={wait}: {actions:?}"
        );
    }
}

#[test]
fn recovery_transfer_signing_refuses_new_winner_fields_and_non_approval_signatures() {
    for winner in [
        "answeredChoiceId",
        "answeredDevice",
        "answeredSurface",
        "answeredAtMs",
        "envelope_sha256",
        "bad-key",
        "bad-der",
    ] {
        let mut card = pending();
        let mut approval = live(&card);
        let prompt = sign(&mut approval, 1_002);
        let signature = match winner {
            "bad-key" => Key::new(9).sign(&prompt.bytes),
            "bad-der" => vec![1, 2, 3],
            _ => own_key().sign(&prompt.bytes),
        };
        let get = read(&approval.handle(
            Event::Signed(prompt.id, SignEnd::Signature(signature), 1_003),
            time(1_003),
        ));
        match winner {
            "bad-key" | "bad-der" => {}
            "envelope_sha256" => card["vaultRecoveryTransfer"][winner] = json!("0".repeat(64)),
            _ => card[winner] = json!(null),
        }
        assert!(
            response(&mut approval, get, &card, 1_003, 1_004)
                .iter()
                .all(|a| !matches!(a, Action::Answer { .. })),
            "{winner}"
        );
        assert_eq!(approval.transfer_attempts().count(), 0);
    }
}

#[test]
fn a_disconnect_cannot_extend_a_newly_shortened_decline_deadline() {
    let card = pending();
    let mut approval = live(&card);
    let (number, _, until) = answer(&tap(&mut approval, "decline", 1_004));
    assert!(until > 1_010 && approval.may_leave(number));
    let get = read(&approval.handle(Event::LookAgain, time(1_005)));
    let mut ending = card.clone();
    ending["servedAtMs"] = json!(EXPIRY - 5);
    response(&mut approval, get, &ending, 1_005, 1_006);
    assert_eq!(approval.wake_at(), Some(1_010));
    approval.handle(Event::ConnectionEnded, time(1_007));
    assert_eq!(approval.wake_at(), Some(1_010));
    let get = read(&approval.handle(Event::LookAgain, time(1_008)));
    response(&mut approval, get, &card, 1_008, 1_009);
    assert!(approval.may_leave(number));
    assert_eq!(approval.wake_at(), Some(1_010));
    approval.handle(Event::Tick, time(1_010));
    assert!(!approval.may_leave(number));
    approval.handle(Event::Answered(number, Answered::NotSent), time(1_011));
    assert!(approval.page().unwrap().options.is_empty());
    assert!(allow(&mut approval, 2_000).is_empty());
}

#[test]
fn recovery_transfer_signing_new_expiry_permanently_blocks_queued_yes_and_decline() {
    for signed in [true, false] {
        let card = pending();
        let mut approval;
        let actions = if signed {
            approval = live(&card);
            let prompt = sign(&mut approval, 1_002);
            let get = signature(&mut approval, &prompt, 1_003);
            response(&mut approval, get, &card, 1_003, 1_004)
        } else {
            approval = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
            let get = read(&approval.handle(Event::Open(opening(&card, None, true)), time(0)));
            let mut timeless = card.clone();
            timeless.as_object_mut().unwrap().remove("servedAtMs");
            assert!(response(&mut approval, get, &timeless, 0, 0).is_empty());
            let page = approval.page().unwrap();
            approval.handle(
                Event::Tap(Tap {
                    version: page.version,
                    choices: page.choices,
                    option: "decline".into(),
                }),
                time(1_004),
            )
        };
        let (number, params, until) = answer(&actions);
        assert!(until > 1_008 && approval.may_leave(number));
        if !signed {
            let mut expected = case(ENDS, "unsigned-phone-decline")["request"]["params"].take();
            expected["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
            assert_eq!(params, expected);
            assert_eq!(until, 31_004);
        }
        let get = read(&approval.handle(Event::LookAgain, time(1_005)));
        let mut expired = card.clone();
        expired["servedAtMs"] = json!(EXPIRY - 2);
        assert!(response(&mut approval, get, &expired, 1_005, 1_006).is_empty());
        assert_eq!(approval.wake_at(), Some(1_007));
        assert!(approval.handle(Event::Tick, time(1_007)).is_empty());
        assert!(!approval.may_leave(number));
        approval.handle(Event::ConnectionEnded, time(1_008));
        let get = read(&approval.handle(Event::LookAgain, time(1_009)));
        assert!(response(&mut approval, get, &card, 1_009, 1_009).is_empty());
        assert!(!approval.may_leave(number));
        approval.handle(Event::Answered(number, Answered::NotSent), time(1_010));
        assert!(approval.page().unwrap().options.is_empty());
        assert!(allow(&mut approval, 2_000).is_empty());
    }
}

#[test]
fn recovery_transfer_signing_requires_a_pairing_and_a_bound_read() {
    let card = pending();
    let mut approval = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
    let get = read(&approval.handle(Event::Open(opening(&card, None, true)), time(0)));
    response(&mut approval, get, &card, 0, 0);
    let here = signing(&approval, None);
    let get = read(&approval.handle(Event::Signing(here), time(1)));
    response(&mut approval, get, &card, 1, 1);
    assert_eq!(
        approval.page().unwrap().signed.unwrap().no_yes,
        Some(NoYes::NotHere(NotHere::VaultIsElsewhere))
    );
    assert!(allow(&mut approval, 1_000).is_empty());
    let known = signing(&approval, Some(DEVICE));
    let get = read(&approval.handle(Event::Signing(known), time(1_001)));
    assert_eq!(
        approval.page().unwrap().signed.unwrap().no_yes,
        Some(NoYes::NotReadYet)
    );
    let mut before = card.clone();
    before["servedAtMs"] = json!(ISSUE - 1);
    assert!(response(&mut approval, get, &before, 1_001, 1_002).is_empty());
    assert_eq!(
        approval.page().unwrap().signed.unwrap().no_yes,
        Some(NoYes::NotReadYet)
    );
    assert_eq!(approval.page().unwrap().options[0].id, "decline");
}

#[test]
fn recovery_transfer_signing_checks_no_yes_precedence_and_the_exact_decline_shape() {
    let standard = pending();
    for (mutation, blank, reason, named, decline) in [
        ("statement", true, NoYes::OnlyNo, false, true),
        ("sender", true, NoYes::OnlyNo, false, true),
        ("requester", true, NoYes::OnlyNo, false, true),
        ("none", true, NoYes::NoComputerName, true, true),
        (
            "none",
            false,
            NoYes::NotHere(NotHere::NoScreenLock),
            true,
            true,
        ),
        ("duplicate-decline", false, NoYes::OnlyNo, false, false),
        ("id-only-decline", false, NoYes::OnlyNo, false, false),
    ] {
        let mut card = standard.clone();
        match mutation {
            "statement" => card["vaultRecoveryTransfer"] = Value::Null,
            "requester" => card["requesterLabel"] = json!("reserved:other"),
            "duplicate-decline" => card["options"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id":"extra", "effect":"decline"})),
            "id-only-decline" => {
                for option in card["options"].as_array_mut().unwrap() {
                    if option["id"] == "decline" {
                        option["effect"] = json!("grant");
                    }
                }
            }
            _ => {}
        }
        let mut open = opening(&card, None, true);
        if blank {
            open.names.computer.clear();
        }
        if mutation == "sender" {
            open.names.computers.this_vault = None;
        }
        let mut approval = Approval::with_transfer_attempts(time(0), Ok(vec![])).unwrap();
        let get = read(&approval.handle(Event::Open(open), time(0)));
        let mut reply = card.clone();
        reply.as_object_mut().unwrap().remove("servedAtMs");
        response(&mut approval, get, &reply, 0, 0);
        if let Some(about) = approval.signs_for() {
            approval.handle(
                Event::Signing(Signing {
                    about,
                    here: SigningHere::Not(NotHere::NoScreenLock),
                    clock: None,
                    second: SecondKey::Not,
                }),
                time(1),
            );
        }
        let page = approval.page().unwrap();
        assert_eq!(
            page.place,
            phone_approval::Place::On(if named {
                "Café Oak".into()
            } else {
                String::new()
            }),
            "{mutation}"
        );
        assert_eq!(page.options.len(), usize::from(decline), "{mutation}");
        let signed = page.signed.unwrap();
        assert!(signed.yes.is_none());
        assert_eq!(signed.no_yes, Some(reason.clone()), "{mutation}");
        assert!(allow(&mut approval, 1_000).is_empty());
        if mutation != "statement" {
            let get = read(&approval.handle(Event::LookAgain, time(1_001)));
            card["servedAtMs"] = json!(EXPIRY);
            response(&mut approval, get, &card, 1_001, 1_001);
            let page = approval.page().unwrap();
            assert!(page.options.is_empty(), "{mutation}");
            assert_eq!(
                page.signed.unwrap().no_yes,
                Some(if reason == NoYes::NotHere(NotHere::NoScreenLock) {
                    NoYes::RequestOver
                } else {
                    reason
                }),
                "{mutation}"
            );
        }
    }
}

#[test]
fn recovery_transfer_signing_discards_only_from_the_read_that_still_counts() {
    for pre_tap in [false, true] {
        let card = pending();
        let mut approval = live(&card);
        let get = pre_tap.then(|| read(&approval.handle(Event::LookAgain, time(1_001))));
        let prompt = sign(&mut approval, 1_002);
        let get = get.unwrap_or_else(|| read(&approval.handle(Event::LookAgain, time(1_003))));
        let actions = approval.handle(Event::Read(get, Reading::Failed), time(1_004));
        assert_eq!(
            actions
                .iter()
                .any(|a| matches!(a, Action::EndSign(id) if *id == prompt.id)),
            !pre_tap
        );
        let actions = approval.handle(
            Event::Signed(
                prompt.id,
                SignEnd::Signature(own_key().sign(&prompt.bytes)),
                1_005,
            ),
            time(1_005),
        );
        assert_eq!(
            actions
                .iter()
                .filter(|a| matches!(a, Action::Read(..)))
                .count(),
            usize::from(pre_tap)
        );
    }
}

#[test]
fn recovery_transfer_signing_only_reacts_to_matching_notices_and_first_omissions() {
    let card = pending();
    let mut approval = live(&card);
    let prompt = sign(&mut approval, 1_002);
    let mut unreadable = card.clone();
    unreadable["vaultRecoveryTransfer"] = Value::Null;
    let mut wrong = came(&unreadable, 1_003);
    wrong.computer = "elsewhere".into();
    assert!(approval.handle(Event::Came(wrong), time(1_003)).is_empty());
    let mut wrong = unreadable.clone();
    wrong["elicitationId"] = json!(null);
    assert!(
        approval
            .handle(Event::Came(came(&wrong, 1_004)), time(1_004))
            .is_empty()
    );
    let actions = approval.handle(Event::Came(came(&unreadable, 1_005)), time(1_005));
    let obsolete = read(&actions);
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, Action::EndSign(id) if *id == prompt.id))
    );
    let omitted = Listed {
        computer: "giving route".into(),
        cards: vec![],
        age: Age {
            asked: 1_006,
            clock_ahead: None,
        },
    };
    assert!(
        approval
            .handle(Event::Listed(omitted.clone()), time(1_006))
            .is_empty()
    );
    // The superseded response does not return the yes or delay the get queued by the omission.
    let get = read(&response(&mut approval, obsolete, &card, 1_005, 1_007));
    assert!(
        approval
            .handle(Event::Listed(omitted), time(1_008))
            .is_empty()
    );
    assert!(response(&mut approval, get, &card, 1_007, 1_009).is_empty());
    assert!(
        approval
            .handle(
                Event::Signed(
                    prompt.id,
                    SignEnd::Signature(own_key().sign(&prompt.bytes)),
                    1_010
                ),
                time(1_010)
            )
            .is_empty()
    );
}

#[test]
fn recovery_transfer_signing_unsent_settles_without_a_page_but_uncertainty_survives_reconnect() {
    for proven in [false, true] {
        let card = pending();
        let mut approval = live(&card);
        let prompt = sign(&mut approval, 1_002);
        let get = signature(&mut approval, &prompt, 1_003);
        let (number, _, _) = answer(&response(&mut approval, get, &card, 1_003, 1_004));
        let marker = approval.transfer_attempt(number).unwrap().clone();
        assert!(approval.handle(Event::Close, time(1_005)).is_empty());
        assert!(!approval.may_leave(number));
        let end = if proven {
            Answered::NotSent
        } else {
            Answered::NotKnown(None)
        };
        assert!(
            approval
                .handle(Event::Answered(number, end), time(1_006))
                .is_empty()
        );
        assert_eq!(
            approval.take_settled_transfer_attempts(),
            if proven { vec![marker] } else { vec![] }
        );
        assert!(
            approval
                .handle(Event::Answered(number, Answered::NotSent), time(1_007))
                .is_empty()
        );
        assert_eq!(approval.transfer_attempts().count(), usize::from(!proven));
        let get =
            read(&approval.handle(Event::Open(opening(&card, Some(DEVICE), true)), time(1_008)));
        response(&mut approval, get, &card, 1_008, 1_008);
        if proven {
            let here = signing(&approval, Some(DEVICE));
            let get = read(&approval.handle(Event::Signing(here), time(1_009)));
            response(&mut approval, get, &card, 1_009, 1_009);
        }
        assert!(
            approval
                .handle(Event::ConnectionEnded, time(1_010))
                .is_empty()
        );
        let get = read(&approval.handle(Event::LookAgain, time(1_011)));
        assert!(response(&mut approval, get, &card, 1_011, 1_011).is_empty());
        assert_eq!(
            approval.page().unwrap().signed.unwrap().yes.is_some(),
            proven
        );
    }
}

#[test]
fn recovery_transfer_signing_restores_atomically_and_locks_the_route_even_for_an_ordinary_card() {
    let card = pending();
    let statement_digest = digest(&decode(&card["vaultRecoveryTransfer"]["statement_b64url"]));
    let marker = |route: &str, digest: &str| {
        TransferAttempt::new(
            route.into(),
            "el_1".into(),
            statement_digest.clone(),
            digest.repeat(32),
            DEVICE,
        )
        .unwrap()
    };
    let one = marker("giving route", "cd");
    let another = marker("other route", "ef");
    assert!(matches!(
        Approval::with_transfer_attempts(time(0), Err(TransferRestoreError::Unavailable)),
        Err(TransferRestoreError::Unavailable)
    ));
    let mut approval = Approval::new(time(0));
    assert_eq!(
        approval
            .restore_transfer_attempts([one.clone(), marker("giving route", "ef")])
            .unwrap_err(),
        TransferRestoreError::Conflict
    );
    read(&approval.handle(Event::Open(opening(&card, None, true)), time(0)));
    assert!(approval.page().unwrap().options.is_empty());
    let actions = approval
        .restore_transfer_attempts([one.clone(), one.clone(), another.clone()])
        .unwrap();
    assert!(
        actions.is_empty(),
        "the restore read is queued behind the superseded open read"
    );
    assert_eq!(
        approval.transfer_attempts().cloned().collect::<Vec<_>>(),
        [one.clone(), another.clone()]
    );
    assert_eq!(
        approval.restore_transfer_attempts([]).unwrap_err(),
        TransferRestoreError::AlreadyInitialized
    );
    assert!(
        TransferAttempt::new(
            "route".into(),
            "".into(),
            "ab".repeat(32),
            "AB".repeat(32),
            DEVICE
        )
        .is_err()
    );

    let mut approval = Approval::with_transfer_attempts(time(0), Ok(vec![one, another])).unwrap();
    let mut ordinary = card.clone();
    ordinary["kind"] = json!("approval");
    ordinary["target"] = json!({"kind": "other"});
    ordinary
        .as_object_mut()
        .unwrap()
        .remove("vaultRecoveryTransfer");
    let read_id = read(&approval.handle(Event::Open(opening(&ordinary, None, true)), time(0)));
    assert!(response(&mut approval, read_id, &ordinary, 0, 0).is_empty());
    let page = approval.page().unwrap();
    assert_eq!(page.state, State::NotKnown);
    assert!(page.options.is_empty() && page.place == phone_approval::Place::On(String::new()));
    assert!(approval.take_settled_transfer_attempts().is_empty());
    let mut contradictory = case(PHONE, "phone-winner-read")["reply"]["result"].take();
    contradictory["kind"] = json!("approval");
    let read_id = read(&approval.handle(Event::Came(came(&contradictory, 10)), time(10)));
    assert!(response(&mut approval, read_id, &contradictory, 10, 10).is_empty());
    assert_eq!(approval.transfer_attempts().count(), 2);
    assert_eq!(
        approval.page().unwrap().place,
        phone_approval::Place::On(String::new())
    );
    let collision = include_str!(
        "../../../phone-signed/fixtures/vault-recovery-transfer-served-v1/local-wins.json"
    );
    let replacement =
        case(collision, "get-pending-with-both-full-fingerprints")["reply"]["result"].take();
    let get = read(&approval.handle(Event::Came(came(&replacement, 20)), time(20)));
    response(&mut approval, get, &replacement, 20, 20);
    let page = approval.page().unwrap();
    assert_eq!(page.state, State::NotKnown);
    assert_eq!(page.place, phone_approval::Place::On(String::new()));
    assert!(page.signed.is_none());
}

/// A durable slot and scheduled cleanup for a single route/id in the host's waiting log.
#[derive(Default)]
struct WaitingLog {
    stored: Option<TransferAttempt>,
    cleanup: Option<TransferAttempt>,
}

impl WaitingLog {
    fn persist(&mut self, marker: TransferAttempt) {
        // Cancel old cleanup in the same serialized operation that writes the replacement.
        self.cleanup = None;
        self.stored = Some(marker);
    }

    fn finish_cleanup(&mut self) {
        if self
            .cleanup
            .take()
            .is_some_and(|settled| self.stored.as_ref() == Some(&settled))
        {
            self.stored = None;
        }
    }
}

#[test]
fn recovery_transfer_signing_waiting_log_does_not_remove_an_identical_replacement() {
    let card = pending();
    let perform = |approval: &mut Approval| {
        let prompt = sign(approval, 1_002);
        let get = signature(approval, &prompt, 1_003);
        answer(&response(approval, get, &card, 1_003, 1_004)).0
    };
    let mut approval = live(&card);
    let number = perform(&mut approval);
    let marker = approval.transfer_attempt(number).unwrap().clone();
    let mut log = WaitingLog::default();
    log.persist(marker.clone());
    let mut restarted =
        Approval::with_transfer_attempts(time(0), Ok(vec![log.stored.clone().unwrap()])).unwrap();
    read(&restarted.handle(Event::Open(opening(&card, None, true)), time(0)));
    assert_eq!(restarted.page().unwrap().state, State::NotKnown);
    assert!(!restarted.may_leave(number));
    approval.handle(Event::Answered(number, Answered::NotSent), time(1_005));
    log.cleanup = approval.take_settled_transfer_attempts().pop();
    assert_eq!(log.cleanup.as_ref(), Some(&marker));

    let mut without_replacement = WaitingLog {
        stored: log.stored.clone(),
        cleanup: log.cleanup.clone(),
    };
    without_replacement.finish_cleanup();
    assert!(without_replacement.stored.is_none());

    for replacement in [
        marker.clone(),
        TransferAttempt::new(
            marker.computer().into(),
            marker.id().into(),
            marker.statement_sha256().into(),
            "ab".repeat(32),
            DEVICE,
        )
        .unwrap(),
    ] {
        let mut next = WaitingLog {
            stored: log.stored.clone(),
            cleanup: log.cleanup.clone(),
        };
        next.persist(replacement.clone());
        next.finish_cleanup();
        assert_eq!(next.stored.as_ref(), Some(&replacement));
    }
}

#[test]
fn recovery_transfer_signing_restore_invalidates_an_ordinary_queued_answer_without_locking_other_ids()
 {
    let mut ordinary = crate::support::card();
    ordinary["expiresAtMs"] = json!(time(0).real + 600_000);
    let mut approval = Approval::new(time(0));
    read(&approval.handle(Event::Open(opening(&ordinary, None, true)), time(0)));
    // Exercise low-level restoration with an already open page, not a supported host dispatch sequence.
    let (number, _, _) = answer(&tap(&mut approval, "deny", 1_000));
    let mark = TransferAttempt::new(
        "giving route".into(),
        "el_1".into(),
        "ab".repeat(32),
        "cd".repeat(32),
        DEVICE,
    )
    .unwrap();
    approval.restore_transfer_attempts([mark]).unwrap();
    assert!(!approval.may_leave(number));
    assert_eq!(approval.page().unwrap().state, State::NotKnown);
    assert!(approval.page().unwrap().options.is_empty());
    ordinary["elicitationId"] = json!("unrelated");
    read(&approval.handle(Event::Open(opening(&ordinary, None, true)), time(1_001)));
    let (different, _, _) = answer(&tap(&mut approval, "deny", 2_000));
    assert!(approval.may_leave(different));
    assert!(!approval.may_leave(number));
}

#[test]
fn recovery_transfer_signing_decline_guard_is_not_an_end_and_terminal_read_wins_over_a_late_end() {
    for terminal_first in [false, true] {
        let card = pending();
        let mut approval = live(&card);
        let (number, _, _) = answer(&tap(&mut approval, "decline", 1_002));
        assert!(approval.transfer_attempt(number).is_none());
        assert!(allow(&mut approval, 1_003).is_empty());
        let get = read(&approval.handle(Event::Tick, time(91_002)));
        let declined = case(ENDS, "phone-read-after-decline")["reply"]["result"].take();
        let result = if terminal_first { &declined } else { &card };
        assert!(response(&mut approval, get, result, 91_002, 91_003).is_empty());
        assert!(approval.page().unwrap().options.is_empty());
        let end = if terminal_first {
            Answered::NotSent
        } else {
            Answered::NotKnown(None)
        };
        let actions = approval.handle(Event::Answered(number, end), time(91_004));
        if terminal_first {
            assert!(actions.is_empty());
            assert!(matches!(approval.page().unwrap().state, State::Settled(_)));
        } else {
            let get = read(&actions);
            assert!(response(&mut approval, get, &card, 91_004, 91_005).is_empty());
            let page = approval.page().unwrap();
            assert_eq!(page.line, Some(phone_approval::Line::NotAnswered));
            assert_eq!(page.options[0].id, "decline");
            assert!(page.signed.unwrap().yes.is_some());
        }
        assert!(
            approval
                .handle(Event::Answered(number, Answered::NotSent), time(91_006))
                .is_empty()
        );
    }
}
