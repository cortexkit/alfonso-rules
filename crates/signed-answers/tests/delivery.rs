//! Delivery at the crate boundary, without the phone's other sends.

use std::collections::VecDeque;

use signed_answers::{
    Action, Answer, Card, ChangeId, ComputerId, Event, FIRST_CHANGE, Key, Line, Now, Outcome,
    Receipt, Records, RecordsState, SignedAnswers, StorageTrouble, VaultCall, VaultEnd, VaultState,
    VaultYes, YesKey,
};

const VAULT: ComputerId = ComputerId(3);
const CARD: ComputerId = ComputerId(9);
const SUBMISSION: YesKey = YesKey(71);
const REAL: i64 = 10_000_000;
const WINDOW: i64 = 100_000;
const END: i64 = 900_000;
const PARAMS: &str = r#"{ "signed" : "one", "bytes": "as written" }"#;
const ANSWER: &str = r#"{ "choiceId": "allow", "elicitationId": "card:fiction" }"#;
const GRANT: &str = r#"{"result":{"results":[{"request_id":"r1","outcome":"granted"}]}}"#;

fn now(time: i64) -> Now {
    Now {
        steady: time,
        real: REAL + time,
    }
}

fn card() -> Card {
    Card {
        computer: CARD,
        id: "card:fiction".into(),
        round: 2,
    }
}

fn yes(params: &str, request: &str) -> VaultYes {
    VaultYes {
        card: card(),
        vault: VAULT,
        call: VaultCall::Secret,
        params: params.into(),
        requests: vec![request.into()],
        all_or_nothing: false,
        answer: ANSWER.into(),
        tapped: 0,
        until: REAL + END,
    }
}

fn new_yes(yes: VaultYes) -> Event {
    Event::Yes {
        key: SUBMISSION,
        may_have_begun: false,
        yes,
    }
}

fn stored() -> Event {
    Event::Stored(Key::Yes(SUBMISSION))
}

fn ran(body: &str) -> Outcome {
    Outcome::Ran(Answer::Body(body.as_bytes().to_vec()))
}

fn refused(code: &str) -> Outcome {
    Outcome::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

fn connected() -> SignedAnswers {
    let mut machine = SignedAnswers::starting_at(now(0), FIRST_CHANGE + 17);
    for event in [
        Event::YesFound(vec![]),
        Event::SessionUp(VAULT),
        Event::SessionUp(CARD),
    ] {
        assert!(machine.handle(event, now(0)).is_empty());
    }
    machine
}

fn send(actions: &[Action], destination: ComputerId) -> (ChangeId, &str) {
    let sends: Vec<_> = actions
        .iter()
        .filter_map(|action| match action {
            Action::Send {
                change,
                computer,
                call,
                ..
            } if *computer == destination => Some((*change, call.params.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(sends.len(), 1, "{actions:?}");
    sends[0]
}

fn asking(yes: VaultYes) -> (SignedAnswers, ChangeId) {
    let mut machine = connected();
    machine.handle(new_yes(yes), now(0));
    let actions = machine.handle(stored(), now(1));
    (machine, send(&actions, VAULT).0)
}

#[test]
fn nothing_is_sent_until_the_signature_is_on_storage() {
    let mut machine = connected();
    let actions = machine.handle(new_yes(yes(PARAMS, "r1")), now(0));
    assert!(matches!(
        actions.as_slice(),
        [Action::Store(Key::Yes(SUBMISSION), Line::Yes(_))]
    ));
    let actions = machine.handle(stored(), now(1));
    assert!(actions.contains(&Action::Receipt(SUBMISSION, Receipt::Kept)));
    assert_eq!(send(&actions, VAULT), (ChangeId(FIRST_CHANGE + 17), PARAMS));
}

#[test]
fn an_old_first_send_stays_home_but_lost_bytes_can_still_ask_for_their_answer() {
    let mut machine = connected();
    machine.handle(new_yes(yes(PARAMS, "r1")), now(0));
    let actions = machine.handle(stored(), now(WINDOW));
    assert!(actions.contains(&Action::Delete(Key::Vault(card()))));
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Send { .. }))
    );

    let (mut machine, first) = asking(yes(PARAMS, "r1"));
    machine.handle(Event::Ended(first, Outcome::Unknown), now(120_000));
    let actions = machine.handle(Event::Tick, now(150_000));
    let (second, params) = send(&actions, VAULT);
    assert_ne!(first, second);
    assert_eq!(params, PARAMS);
    let actions = machine.handle(
        Event::Ended(second, refused("approval_invalid")),
        now(150_001),
    );
    assert!(actions.iter().any(|action| matches!(
        action,
        Action::Vault(_, VaultState::Over(VaultEnd::MayBeAllowed { .. }))
    )));
}

#[test]
fn only_the_vault_can_start_the_card_and_its_line_is_kept_first() {
    let (mut machine, first) = asking(yes(PARAMS, "r1"));
    let actions = machine.handle(Event::Ended(first, ran(GRANT)), now(2));
    let [
        Action::Store(Key::Card(stored_card), Line::Card(line)),
        Action::Vault(_, VaultState::Telling),
        Action::Delete(Key::Vault(deleted_card)),
        Action::Send {
            computer: CARD,
            call,
            ..
        },
    ] = actions.as_slice()
    else {
        panic!(
            "the card's line, the vault line's removal, and the card call must go in order: {actions:?}"
        );
    };
    assert_eq!(
        (*stored_card == card(), *deleted_card == card()),
        (true, true)
    );
    assert_eq!(line.answer, ANSWER);
    assert_eq!(call.params, ANSWER);
}

#[test]
fn an_unknown_completion_leaves_a_waiting_signature_unchanged() {
    let (mut machine, active) = asking(yes(PARAMS, "r1"));
    let wake = machine.wake_at();
    for number in [ChangeId(1), ChangeId(active.0 + 1)] {
        assert_eq!(
            machine.handle(Event::Ended(number, Outcome::Unknown), now(END + 1)),
            [Action::NotMine(number, Outcome::Unknown)]
        );
        assert_eq!(machine.wake_at(), wake);
    }
    let actions = machine.handle(Event::Ended(active, ran(GRANT)), now(2));
    assert_eq!(send(&actions, CARD).1, ANSWER);
}

#[test]
fn a_quiet_app_deletes_the_old_signature_when_its_doubt_can_be_forgotten() {
    let (mut machine, first) = asking(yes(PARAMS, "r1"));
    machine.handle(Event::Ended(first, Outcome::Unknown), now(2));
    let actions = machine.handle(Event::Tick, now(1_002));
    let second = send(&actions, VAULT).0;
    let actions = machine.handle(
        Event::Ended(second, refused("phone_not_attested")),
        now(1_003),
    );
    assert!(matches!(
        actions.as_slice(),
        [Action::Vault(
            _,
            VaultState::Over(VaultEnd::MayBeAllowed { .. })
        )]
    ));
    let forgets = END + 24 * 60 * 60 * 1_000;
    assert_eq!(machine.wake_at(), Some(forgets));
    assert_eq!(
        machine.handle(Event::Tick, now(forgets)),
        [Action::Delete(Key::Vault(card()))]
    );
    assert!(
        machine
            .handle(Event::Deleted(Key::Vault(card())), now(forgets + 1))
            .is_empty()
    );
    assert_eq!(machine.wake_at(), None);
}

#[test]
fn records_can_arrive_after_a_restart_without_being_signed_again() {
    let mut machine = SignedAnswers::start(now(0));
    machine.handle(Event::RecordsFound(vec![]), now(0));
    machine.handle(Event::SessionUp(VAULT), now(0));
    let records = Records {
        computer: VAULT,
        ids: vec!["record-1".into()],
        params: PARAMS.into(),
        about: "kept for the list".into(),
        until: REAL + END,
    };
    let actions = machine.handle(Event::Records(records), now(1));
    let [Action::Store(key, Line::Records(line))] = actions.as_slice() else {
        panic!("the record has to be kept before it leaves: {actions:?}");
    };
    let first = machine.handle(Event::Stored(key.clone()), now(2));
    assert_eq!(send(&first, VAULT).1, PARAMS);

    let mut machine = SignedAnswers::start(now(3));
    let actions = machine.handle(Event::RecordsFound(vec![line.clone()]), now(3));
    assert!(matches!(
        actions.as_slice(),
        [Action::Records {
            state: RecordsState::Unsure,
            ..
        }]
    ));
    let actions = machine.handle(Event::SessionUp(VAULT), now(4));
    let (change, params) = send(&actions, VAULT);
    assert_eq!(params, PARAMS);
    let actions = machine.handle(
        Event::Ended(change, ran(r#"{"records":[{"id":"record-1"}]}"#)),
        now(5),
    );
    assert!(
        matches!(actions.as_slice(), [Action::Delete(deleted), Action::Records { state: RecordsState::Taken, about, .. }] if deleted == key && about == "kept for the list")
    );
}

#[test]
fn each_recorded_answer_to_a_list_ends_as_the_vault_means_it() {
    use service_answers::VaultCode;
    use signed_answers::NotGranted;

    let recorded = phone_signed_fakes::sample("secret-approve-digests-v1/cases.json");
    let mut seen = std::collections::BTreeMap::new();
    for case in recorded["cases"].as_array().unwrap() {
        let name = case["case"].as_str().unwrap();
        let (_, what) = name.split_once('.').unwrap();
        let (params, reply) = (case["request"]["params"].to_string(), &case["reply"]);
        let request = reply["result"]["results"][0]["request_id"]
            .as_str()
            .unwrap_or("r1");
        let yes = VaultYes {
            all_or_nothing: true,
            ..yes(&params, request)
        };
        let (mut machine, change) = asking(yes);
        let transport_refused = case["reply_frame_type"] == "error";
        let outcome = if transport_refused {
            refused(reply["code"].as_str().unwrap())
        } else {
            ran(&reply.to_string())
        };
        let actions = machine.handle(Event::Ended(change, outcome), now(2));
        if what.starts_with("list_of_") && what != "list_of_1" {
            assert!(
                actions.contains(&Action::Vault(card(), VaultState::Telling)),
                "{name}"
            );
            *seen.entry("granted".to_owned()).or_insert(0) += 1;
            continue;
        }
        assert!(
            actions.contains(&Action::Delete(Key::Vault(card()))),
            "{name}"
        );
        let actions = machine.handle(Event::Deleted(Key::Vault(card())), now(3));
        let expected = match (what, transport_refused) {
            ("removed_key", _) => VaultEnd::NotAllowed {
                granted: Vec::new(),
                refused: vec![NotGranted {
                    request: request.into(),
                    code: VaultCode::from("pairing_revoked".to_owned()),
                }],
            },
            (_, true) => VaultEnd::Refused(VaultCode::InvalidParams),
            (_, false) => VaultEnd::Refused(VaultCode::ApprovalInvalid),
        };
        *seen.entry(format!("{expected:?}")).or_insert(0) += 1;
        assert_eq!(
            actions,
            [Action::Vault(card(), VaultState::Over(expected))],
            "{name}"
        );
    }
    assert_eq!(seen["granted"], 9);
    assert_eq!(seen.len(), 4, "{seen:?}");
}

#[test]
fn the_vault_and_card_remember_one_yes_through_losses() {
    let mut coverage = [0; 5];
    for seed in 1_u64..=96 {
        let mut random = seed;
        let mut next = |limit| {
            random = random
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (random >> 32) % limit
        };
        let mut machine = connected();
        let mut waiting = VecDeque::from([new_yes(yes(PARAMS, "r1"))]);
        let mut vault_line = None;
        let mut card_line = None;
        let mut granted = false;
        let mut grant_reported = false;
        let mut doubt = false;
        let mut card_applied = false;
        let mut steady = 0;
        let mut recovered = false;
        for _ in 0..180 {
            steady += next(35_000) as i64;
            let event = match next(13) {
                0 => Event::SessionDown(VAULT),
                1 => Event::SessionUp(VAULT),
                2 => Event::SessionDown(CARD),
                3 => Event::SessionUp(CARD),
                4 if vault_line.is_some() || card_line.is_some() => {
                    coverage[0] += 1;
                    machine = SignedAnswers::start(now(steady));
                    waiting.clear();
                    recovered = true;
                    if let Some(line) = card_line.clone() {
                        waiting.push_back(Event::CardFound(line));
                    }
                    waiting.push_back(Event::YesFound(vault_line.clone().into_iter().collect()));
                    waiting.push_back(Event::SessionUp(VAULT));
                    waiting.push_back(Event::SessionUp(CARD));
                    waiting.pop_front().unwrap()
                }
                5 => Event::Tick,
                _ => waiting.pop_front().unwrap_or(Event::Tick),
            };
            if matches!(&event, Event::Ended(_, Outcome::Ran(Answer::Body(bytes))) if bytes == GRANT.as_bytes())
            {
                grant_reported = true;
            }
            for action in machine.handle(event, now(steady)) {
                match action {
                    Action::Store(Key::Yes(key), Line::Yes(line)) => {
                        if next(4) == 0 {
                            coverage[1] += 1;
                            waiting
                                .push_back(Event::NotStored(Key::Yes(key), StorageTrouble::Full));
                        } else {
                            assert!(vault_line.replace(line).is_none());
                            waiting.push_back(Event::Stored(Key::Yes(key)));
                        }
                    }
                    Action::Delete(Key::Vault(card)) => {
                        if next(4) == 0 {
                            waiting.push_back(Event::NotDeleted(Key::Vault(card)));
                        } else {
                            vault_line = None;
                            waiting.push_back(Event::Deleted(Key::Vault(card)));
                        }
                    }
                    Action::Store(Key::Card(_), Line::Card(line)) => {
                        assert!(grant_reported);
                        assert!(vault_line.is_some());
                        assert!(card_line.replace(line).is_none());
                    }
                    Action::Send {
                        change,
                        computer: VAULT,
                        call,
                        ..
                    } => {
                        assert!(vault_line.is_some());
                        assert_eq!(call.params, PARAMS);
                        assert!(steady < END);
                        assert!(steady < WINDOW || doubt || recovered);
                        let reply = match next(5) {
                            0 => Outcome::DidNotRun { updating: false },
                            1 => {
                                doubt = true;
                                coverage[2] += 1;
                                Outcome::Unknown
                            }
                            _ if granted => ran(GRANT),
                            _ if steady < 120_000 => {
                                granted = true;
                                coverage[3] += 1;
                                if next(2) == 0 {
                                    doubt = true;
                                    Outcome::Unknown
                                } else {
                                    ran(GRANT)
                                }
                            }
                            _ => refused("approval_invalid"),
                        };
                        waiting.push_back(Event::Ended(change, reply));
                    }
                    Action::Send {
                        change,
                        computer: CARD,
                        call,
                        ..
                    } => {
                        assert!(granted && grant_reported && card_line.is_some());
                        assert_eq!(call.params, ANSWER);
                        let outcome = if next(4) == 0 {
                            Outcome::Unknown
                        } else {
                            if !card_applied {
                                coverage[4] += 1;
                                card_applied = true;
                            }
                            ran(r#"{"ok":true}"#)
                        };
                        waiting.push_back(Event::Ended(change, outcome));
                    }
                    Action::CardFinished(_, _) => card_line = None,
                    Action::Vault(_, VaultState::Over(VaultEnd::Allowed { .. })) => {
                        assert!(granted && grant_reported)
                    }
                    Action::Vault(
                        _,
                        VaultState::Over(
                            VaultEnd::Refused(_)
                            | VaultEnd::NotAllowed { .. }
                            | VaultEnd::TooLate
                            | VaultEnd::NeedsAnotherYes,
                        ),
                    ) => {
                        assert!(!granted, "seed {seed}: a grant was lost");
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(
        coverage.into_iter().all(|count| count > 0),
        "the world did not exercise every failure and success: {coverage:?}"
    );
}
