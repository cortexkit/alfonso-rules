//! Recorded service exchanges and state transitions the app must reject locally.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use computer_devices::*;
use serde_json::{Value, json};

const COMPUTER: &str = "8cc5e76e360c2208d19ea6a490354c2f";
const PHONE: &str = "fbb9909c372069e8fb2edcbd4ef1f17a";
const TARGET: &str = "f607f61561f553af45ab936be7baa672";
const REFUSAL: &str = "unpair-yes-to-check-and-new-signed-effect";
const INTRO: &str = "introduction-confirmed-with-duplicate-in-flight";
const LEAVE: &str = "leave-then-old-pairing-id-on-new-pairing";
const LOST: &str = "unpair-lost-reply-readback-only";
const START: Clock = Clock {
    epoch: 1,
    steady_ms: 10,
};

fn cases() -> Value {
    serde_json::from_str(include_str!(
        "../fixtures/computer-page-v1-pretag/vectors.json"
    ))
    .unwrap()
}

fn case(id: &str) -> Vec<Value> {
    cases()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == id)
        .unwrap()["steps"]
        .as_array()
        .unwrap()
        .clone()
}

fn session(id: u128) -> Session {
    Session {
        id: SessionId(id),
        authenticated: Identity::new(COMPUTER, PHONE).unwrap(),
        production_phone: true,
        operations: Operations {
            read: true,
            watch: true,
            rename: true,
            unpair: true,
            introduce: true,
        },
        approval_key: None,
    }
}

fn open() -> Machine {
    Machine::new(PageId(101), Identity::new(COMPUTER, PHONE).unwrap())
}

fn read(effects: &[Effect]) -> &Call {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Read(call) => Some(call),
            _ => None,
        })
        .unwrap()
}

fn watch(effects: &[Effect]) -> &Call {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Watch(call) => Some(call),
            _ => None,
        })
        .unwrap()
}

fn queued(effects: &[Effect]) -> &Call {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Mutation(call) => Some(call),
            _ => None,
        })
        .unwrap()
}

fn confirm(effects: &[Effect]) -> Ticket {
    let [Effect::Confirm { ticket, .. }] = effects else {
        panic!("expected one confirmation: {effects:?}")
    };
    *ticket
}

fn read_page(machine: &mut Machine, snapshot: &Value) -> Ticket {
    let effects = machine.set_session(Some(session(200)));
    machine.page_reply(&read(&effects).ticket, &snapshot.to_string(), START);
    watch(&effects).ticket
}

fn find_key(machine: &Machine, matching: impl Fn(&Action) -> bool) -> Result<ActionKey, Blocked> {
    machine
        .view()
        .controls
        .into_iter()
        .find(|control| matching(&control.action))
        .unwrap()
        .key
}

fn unpair(machine: &Machine, fingerprint: &str) -> Result<ActionKey, Blocked> {
    find_key(
        machine,
        |action| matches!(action, Action::Unpair { target, .. } if target.peer.fingerprint.as_str() == fingerprint),
    )
}

fn check_call(call: &Call, request: &Value) {
    assert_eq!(call.method.as_str(), request["method"]);
    assert_eq!(call.params, request["params"]);
}

fn check_outcome(effects: &[Effect], expected: Outcome) {
    assert_eq!(
        effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Outcome { outcome, .. } => Some(*outcome),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [expected]
    );
    assert!(
        effects
            .iter()
            .all(|effect| !matches!(effect, Effect::Mutation(_)))
    );
}

#[test]
fn recorded_main_states_and_watch_priority() {
    assert_eq!(cases()["cases"].as_array().unwrap().len(), 14);
    for (id, main) in [
        ("no-main-computer", None),
        ("this-computer-is-main", Some(COMPUTER)),
        (
            "peer-is-main-read-and-watch",
            Some("1663945714ac14c3d81ca17232fcd264"),
        ),
    ] {
        let steps = case(id);
        let mut machine = open();
        let effects = machine.set_session(Some(session(200)));
        check_call(read(&effects), &steps[0]["request"]);
        let mut reply = steps[0]["outcome"]["reply"].clone();
        if steps.len() == 2 {
            check_call(watch(&effects), &steps[1]["request"]);
            machine.watch_notice(
                &watch(&effects).ticket,
                &steps[1]["outcome"]["notice"].to_string(),
                START,
            );
            reply["main"] = Value::Null;
        }
        machine.page_reply(&read(&effects).ticket, &reply.to_string(), START);
        let view = machine.view();
        assert_eq!(view.status, PageStatus::Current);
        let page = view.page.unwrap();
        assert_eq!(
            page.main.as_ref().map(|peer| peer.fingerprint.as_str()),
            main
        );
        assert_eq!(
            page.devices.iter().filter(|row| row.main).count(),
            usize::from(main.is_some_and(|id| id != COMPUTER))
        );
        assert_eq!(page.computer.name, None);
        let own = page.devices.iter().find(|row| row.this_phone).unwrap();
        assert_eq!(own.paired.peer.fingerprint.as_str(), PHONE);
        assert_eq!(own.paired.pairing_id, page.own_pairing_id);
        assert!(!view.controls.iter().any(|control| matches!(&control.action, Action::Unpair { target, .. } if target == &own.paired)));
    }
}

#[test]
fn recorded_non_phone_is_not_a_page_or_a_proof() {
    let steps = case("computer-even-with-explicit-profile");
    let mut machine = open();
    let mut s = session(200);
    s.production_phone = false;
    assert!(machine.set_session(Some(s)).is_empty());
    assert_eq!(
        machine.view().status,
        PageStatus::Waiting(Blocked::NoPhoneProof)
    );
    assert!(machine.view().controls.is_empty());
    assert_eq!(steps[0]["outcome"]["error"]["code"], "fed_not_exposed");
    let mut s = session(201);
    s.operations.read = false;
    assert!(machine.set_session(Some(s)).is_empty());
    assert_eq!(machine.view().status, PageStatus::Unsupported);
}

#[test]
fn recorded_rename_outcomes_and_current_name_only_from_reading() {
    let page = case("no-main-computer")[0]["outcome"]["reply"].clone();
    let mut machine = open();
    let watch = read_page(&mut machine, &page);
    assert_eq!(
        find_key(&machine, |a| *a == Action::Rename),
        Err(Blocked::Offer(Offer::NotSignedIn))
    );

    for (id, expected) in [
        ("rename-signed-out", Outcome::Refused(Refusal::Unavailable)),
        ("rename-accepted-by-account-service", Outcome::Confirmed),
        ("rename-lost-account-service-response", Outcome::Unknown),
    ] {
        let steps = case(id);
        let mut page = page.clone();
        page["can"]["rename"] = json!("yes");
        machine.watch_notice(&watch, &page.to_string(), START);
        let key = find_key(&machine, |a| *a == Action::Rename).unwrap();
        let effects = machine.press(&key, steps[0]["request"]["params"]["name"].as_str());
        let ticket = queued(&effects).ticket;
        check_call(
            &machine.dispatch(&ticket, START).unwrap(),
            &steps[0]["request"],
        );
        let body = steps[0]["outcome"]["reply"].to_string();
        let reply = steps[0]["outcome"]["error"]["code"]
            .as_str()
            .map(MutationReply::ErrorCode)
            .unwrap_or(MutationReply::Reply(&body));
        let effects = machine.mutation_reply(&ticket, reply);
        check_outcome(&effects, expected);
        assert_eq!(machine.view().page.unwrap().computer.name, None);
        if expected != Outcome::Refused(Refusal::Unavailable) {
            let _ = read(&effects);
        }
        if expected == Outcome::Unknown {
            machine.watch_notice(&watch, &page.to_string(), START);
            let key = find_key(&machine, |a| *a == Action::Rename).unwrap();
            check_outcome(
                &machine.press(&key, Some("Willow workshop")),
                Outcome::NotSent(NotSent::Unsettled),
            );
        }
    }
}

#[test]
fn recorded_introduction_pins_the_original_pair_and_uses_no_local_prompt() {
    let steps = case(INTRO);
    let page = &steps[0]["outcome"]["reply"];
    let mut machine = open();
    read_page(&mut machine, page);
    let key = find_key(&machine, |action| {
        matches!(action, Action::Introduce { .. })
    })
    .unwrap();
    let effects = machine.press(&key, None);
    let [Effect::Mutation(call)] = effects.as_slice() else {
        panic!("the SDK owns verification")
    };
    check_call(call, &steps[1]["request"]);
    assert!(machine.press(&key, None).is_empty());
    assert_eq!(machine.dispatch(&call.ticket, START).unwrap(), *call);
    assert!(machine.dispatch(&call.ticket, START).is_err());
    let duplicate = &steps[1]["while_pending"][0];
    assert_eq!(
        duplicate["request"]["effect"],
        steps[1]["request"]["effect"]
    );
    let outcomes = machine.mutation_reply(
        &call.ticket,
        MutationReply::Reply(&steps[1]["outcome"]["reply"].to_string()),
    );
    check_outcome(&outcomes, Outcome::Confirmed);
    assert!(
        matches!(&outcomes[0], Effect::Outcome { action: Action::Introduce { left, right }, .. }
        if left.peer.fingerprint.as_str() == call.params["left"] && right.peer.fingerprint.as_str() == call.params["right"])
    );
    assert!(
        machine
            .mutation_reply(
                &call.ticket,
                MutationReply::ErrorCode(duplicate["outcome"]["error"]["code"].as_str().unwrap())
            )
            .is_empty()
    );

    let mut machine = open();
    let watch = read_page(&mut machine, page);
    let key = find_key(&machine, |a| matches!(a, Action::Introduce { .. })).unwrap();
    let ticket = queued(&machine.press(&key, None)).ticket;
    machine.dispatch(&ticket, START).unwrap();
    let effects = machine.mutation_reply(
        &ticket,
        MutationReply::ErrorCode(duplicate["outcome"]["error"]["code"].as_str().unwrap()),
    );
    check_outcome(&effects, Outcome::Unknown);
    let mut reversed = page.clone();
    reversed["missing_links"][0]["left"] = page["missing_links"][0]["right"].clone();
    reversed["missing_links"][0]["right"] = page["missing_links"][0]["left"].clone();
    machine.watch_notice(&watch, &reversed.to_string(), START);
    assert_eq!(
        find_key(&machine, |a| matches!(a, Action::Introduce { .. })),
        Err(Blocked::Unsettled)
    );
}

fn recorded_key(step: &Value) -> PublicKey {
    let bytes = URL_SAFE_NO_PAD
        .decode(step["approval_public_key_b64url"].as_str().unwrap())
        .unwrap();
    PublicKey::new(&bytes).unwrap()
}

fn recorded_der(step: &Value) -> Vec<u8> {
    URL_SAFE_NO_PAD
        .decode(
            step["request"]["params"]["approval"]["signature_b64url"]
                .as_str()
                .unwrap(),
        )
        .unwrap()
}

#[test]
fn recorded_unsigned_refusal_requires_fresh_press_and_recorded_signature() {
    let steps = case(REFUSAL);
    let mut machine = open();
    let mut s = session(200);
    s.approval_key = Some(recorded_key(&steps[3]));
    let effects = machine.set_session(Some(s));
    let watch = watch(&effects).ticket;
    let unsigned = steps[0]["outcome"]["reply"].to_string();
    machine.page_reply(&read(&effects).ticket, &unsigned, START);
    let key = unpair(&machine, TARGET).unwrap();
    let first = confirm(&machine.press(&key, None));
    let effects = machine.confirm(&first, true, START);
    assert_eq!(queued(&effects).ticket, first);
    assert!(machine.may_dispatch(&first, START));
    check_call(
        &machine.dispatch(&first, START).unwrap(),
        &steps[1]["request"],
    );

    let code = steps[1]["outcome"]["error"]["code"].as_str().unwrap();
    let effects = machine.mutation_reply(&first, MutationReply::ErrorCode(code));
    check_outcome(&effects, Outcome::Refused(Refusal::ApprovalRequired));
    check_call(read(&effects), &steps[2]["request"]);
    assert!(machine.press(&key, None).is_empty());

    let signed = steps[2]["outcome"]["reply"].to_string();
    assert!(machine.watch_notice(&watch, &signed, START).is_empty());
    machine.page_reply(&read(&effects).ticket, &unsigned, START);
    assert_eq!(machine.view().page.unwrap().devices[0].unpair, Offer::Check);
    machine.watch_notice(&watch, &unsigned, START);
    assert_eq!(unpair(&machine, TARGET), Err(Blocked::RefreshNeedsCheck));
    machine.watch_notice(&watch, &signed, START);
    assert!(machine.press(&key, None).is_empty());

    let second = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    assert!(second.sequence() > first.sequence());
    assert!(machine.confirm(&first, true, START).is_empty());
    let effects = machine.confirm(&second, true, START);
    let [
        Effect::Sign {
            ticket,
            key,
            statement,
        },
    ] = effects.as_slice()
    else {
        panic!("expected one sign request")
    };
    assert_eq!(*ticket, second);
    assert_eq!(
        statement,
        steps[3]["approval_statement_utf8"]
            .as_str()
            .unwrap()
            .as_bytes()
    );
    let signature = recorded_der(&steps[3]);
    assert!(key.has_signed(statement, &signature));
    assert!(machine.may_sign(&second, START));
    let effects = machine.signed(&second, SignReply::Signature(signature), START);
    let call = queued(&effects);
    assert_eq!(call.ticket, second);
    assert!(!machine.may_sign(&second, START));
    assert!(machine.confirm(&second, true, START).is_empty());
    check_call(
        &machine.dispatch(&second, START).unwrap(),
        &steps[3]["request"],
    );
    check_outcome(
        &machine.mutation_reply(&second, MutationReply::Reply("{}")),
        Outcome::Confirmed,
    );
}

#[test]
fn recorded_approval_errors_are_refusals_not_success_or_retries() {
    for (id, expected) in [
        ("unpair-approval-malformed", Refusal::BadRequest),
        ("unpair-approval-bad-base64url", Refusal::InvalidApproval),
        (
            "unpair-approval-key-not-registered",
            Refusal::InvalidApproval,
        ),
    ] {
        let steps = case(id);
        let mut machine = open();
        let mut snapshot = case(REFUSAL)[0]["outcome"]["reply"].clone();
        let params = &steps[0]["request"]["params"];
        snapshot["devices"][0]["fingerprint"] = params["fingerprint"].clone();
        read_page(&mut machine, &snapshot);
        let ticket = confirm(&machine.press(
            &unpair(&machine, params["fingerprint"].as_str().unwrap()).unwrap(),
            None,
        ));
        machine.confirm(&ticket, true, START);
        let call = machine.dispatch(&ticket, START).unwrap();
        assert_eq!(
            call.params,
            json!({"fingerprint": params["fingerprint"], "pairing_id": params["pairing_id"]})
        );
        let effects = machine.mutation_reply(
            &ticket,
            MutationReply::ErrorCode(steps[0]["outcome"]["error"]["code"].as_str().unwrap()),
        );
        check_outcome(&effects, Outcome::Refused(expected));
        assert_eq!(effects.len(), 1);
    }
}

#[test]
fn recorded_lost_unpair_is_not_settled_by_disappearance_or_reappearance() {
    let steps = case(LOST);
    let mut machine = open();
    let original = &steps[0]["outcome"]["reply"];
    let watch = read_page(&mut machine, original);
    let fp = steps[1]["request"]["params"]["fingerprint"]
        .as_str()
        .unwrap();
    let ticket = confirm(&machine.press(&unpair(&machine, fp).unwrap(), None));
    machine.confirm(&ticket, true, START);
    check_call(
        &machine.dispatch(&ticket, START).unwrap(),
        &steps[1]["request"],
    );
    assert_eq!(steps[1]["outcome"]["terminal"], "lost");
    let effects = machine.mutation_reply(&ticket, MutationReply::Unknown);
    check_outcome(&effects, Outcome::Unknown);
    let read = read(&effects);
    check_call(read, &steps[2]["request"]);
    assert!(
        machine
            .page_reply(
                &read.ticket,
                &steps[2]["outcome"]["reply"].to_string(),
                START
            )
            .is_empty()
    );
    assert!(
        !machine.view().page.unwrap().devices.iter().any(|row| row
            .paired
            .peer
            .fingerprint
            .as_str()
            == fp)
    );
    assert!(
        machine
            .watch_notice(&watch, &original.to_string(), START)
            .is_empty()
    );
    assert_eq!(unpair(&machine, fp), Err(Blocked::Unsettled));
}

#[test]
fn recorded_own_pairing_changes_only_across_an_authenticated_replacement() {
    let steps = case(LEAVE);
    let mut machine = open();
    let watch = read_page(&mut machine, &steps[0]["outcome"]["reply"]);
    let first = machine.own_pairing_id().unwrap().clone();
    assert_eq!(first.as_str(), steps[1]["request"]["params"]["pairing_id"]);
    assert_eq!(first.as_str(), steps[3]["request"]["params"]["pairing_id"]);
    assert_eq!(steps[3]["outcome"]["error"]["code"], "pairing_changed");
    let replacement = steps[2]["outcome"]["reply"].to_string();
    let effects = machine.watch_notice(&watch, &replacement, START);
    assert_eq!(effects, [Effect::StopWatch(watch)]);
    assert!(machine.own_pairing_id().is_none());
    assert_eq!(machine.view().page.unwrap().own_pairing_id, first);
    assert_eq!(
        machine.view().status,
        PageStatus::Waiting(Blocked::Identity)
    );
    let effects = machine.set_session(Some(session(201)));
    machine.page_reply(&read(&effects).ticket, &replacement, START);
    assert_ne!(machine.own_pairing_id().unwrap(), &first);
    assert!(
        machine
            .watch_notice(&watch, &steps[0]["outcome"]["reply"].to_string(), START)
            .is_empty()
    );
}

fn start_signing() -> (Machine, Ticket, Ticket, Vec<u8>, Value) {
    let steps = case(REFUSAL);
    let mut machine = open();
    let mut s = session(200);
    s.approval_key = Some(recorded_key(&steps[3]));
    let effects = machine.set_session(Some(s));
    let watch = watch(&effects).ticket;
    let page = steps[2]["outcome"]["reply"].clone();
    machine.page_reply(&read(&effects).ticket, &page.to_string(), START);
    let ticket = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    assert!(matches!(
        machine.confirm(&ticket, true, START).as_slice(),
        [Effect::Sign { .. }]
    ));
    (machine, watch, ticket, recorded_der(&steps[3]), page)
}

fn later(ms: u64) -> Clock {
    Clock {
        steady_ms: START.steady_ms + ms,
        ..START
    }
}

#[test]
fn signature_window_is_inclusive_and_rechecked_immediately_before_issue() {
    let (mut machine, _, ticket, signature, _) = start_signing();
    let effects = machine.signed(&ticket, SignReply::Signature(signature), later(120_000));
    assert_eq!(queued(&effects).ticket, ticket);
    assert!(machine.may_dispatch(&ticket, later(120_000)));
    assert!(!machine.may_dispatch(&ticket, later(119_999)));
    assert!(!machine.may_dispatch(&ticket, later(120_001)));
    check_outcome(
        &machine.dispatch(&ticket, later(120_001)).unwrap_err(),
        Outcome::NotSent(NotSent::Clock),
    );

    let (mut machine, _, ticket, signature, _) = start_signing();
    let effects = machine.signed(&ticket, SignReply::Signature(signature), later(120_001));
    check_outcome(&effects, Outcome::NotSent(NotSent::Clock));

    let (mut machine, _, ticket, signature, _) = start_signing();
    machine.signed(&ticket, SignReply::Signature(signature), START);
    assert!(machine.dispatch(&ticket, later(120_000)).is_ok());
}

#[test]
fn clock_reset_wrong_signature_and_new_key_fail_closed() {
    let (mut machine, _, ticket, signature, _) = start_signing();
    let reset = Clock { epoch: 2, ..START };
    assert!(!machine.may_sign(&ticket, reset));
    let effects = machine.signed(&ticket, SignReply::Signature(signature), reset);
    check_outcome(&effects, Outcome::NotSent(NotSent::Clock));

    let (mut machine, _, ticket, mut signature, _) = start_signing();
    *signature.last_mut().unwrap() ^= 1;
    let effects = machine.signed(&ticket, SignReply::Signature(signature), START);
    check_outcome(&effects, Outcome::NotSent(NotSent::Signature));

    let (mut machine, _, ticket, signature, _) = start_signing();
    let effects = machine.set_session(Some(session(200)));
    assert!(effects.contains(&Effect::CancelSign(ticket)));
    check_outcome(&effects, Outcome::NotSent(NotSent::Superseded));
    assert!(
        machine
            .signed(&ticket, SignReply::Signature(signature), START)
            .is_empty()
    );
    assert_eq!(unpair(&machine, TARGET), Err(Blocked::NoApprovalKey));

    let (mut machine, watch, ticket, signature, mut page) = start_signing();
    page["served_at_ms"] = json!(1_789_999_999_999_u64);
    let effects = machine.watch_notice(&watch, &page.to_string(), START);
    check_outcome(&effects, Outcome::NotSent(NotSent::Clock));
    assert!(
        machine
            .signed(&ticket, SignReply::Signature(signature), START)
            .is_empty()
    );
}

#[test]
fn duplicate_names_need_identity_and_presence_alone_keeps_the_action() {
    let mut page = case(REFUSAL)[0]["outcome"]["reply"].clone();
    let mut peer = page["devices"][0].clone();
    peer["fingerprint"] = json!("11111111111111111111111111111111");
    peer["pairing_id"] = json!("different generation");
    page["devices"].as_array_mut().unwrap().push(peer);
    let mut machine = open();
    let watch = read_page(&mut machine, &page);
    let view = machine.view();
    let rows = &view.page.unwrap().devices;
    assert!(rows[0].paired.peer.duplicate_name && rows[2].paired.peer.duplicate_name);
    assert_ne!(
        unpair(&machine, TARGET),
        unpair(&machine, "11111111111111111111111111111111")
    );
    let key = unpair(&machine, TARGET).unwrap();
    page["devices"][0]["connected"] = json!(true);
    page["devices"][0]["last_seen_ms"] = json!(1_790_000_000_000_u64);
    machine.watch_notice(&watch, &page.to_string(), later(1));
    assert_eq!(unpair(&machine, TARGET), Ok(key));

    let ticket = confirm(&machine.press(&key, None));
    let effects = machine.confirm(&ticket, true, later(1));
    assert_eq!(queued(&effects).params["fingerprint"], TARGET);
    page["devices"][0]["pairing_id"] = json!("never remove the new generation");
    let effects = machine.watch_notice(&watch, &page.to_string(), later(2));
    check_outcome(&effects, Outcome::NotSent(NotSent::Superseded));
    assert!(!machine.may_dispatch(&ticket, later(2)));
    assert!(machine.dispatch(&ticket, later(2)).is_err());
    assert!(machine.press(&key, None).is_empty());
}

#[test]
fn offer_change_and_cancellation_end_unissued_work() {
    let steps = case(REFUSAL);
    let mut machine = open();
    let mut s = session(200);
    s.approval_key = Some(recorded_key(&steps[3]));
    let effects = machine.set_session(Some(s));
    let watch = watch(&effects).ticket;
    machine.page_reply(
        &read(&effects).ticket,
        &steps[0]["outcome"]["reply"].to_string(),
        START,
    );
    let first = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    let effects = machine.watch_notice(&watch, &steps[2]["outcome"]["reply"].to_string(), START);
    assert!(effects.contains(&Effect::CancelConfirm(first)));
    check_outcome(&effects, Outcome::NotSent(NotSent::Superseded));
    assert!(machine.confirm(&first, true, START).is_empty());
    let second = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    check_outcome(&machine.confirm(&second, false, START), Outcome::Cancelled);
    let third = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    assert!(third.sequence() > second.sequence());
    machine.confirm(&third, true, START);
    check_outcome(
        &machine.signed(&third, SignReply::Cancelled, START),
        Outcome::Cancelled,
    );
    assert!(machine.dispatch(&third, START).is_err());
}

#[test]
fn session_page_and_operation_changes_invalidate_unissued_work() {
    let page = case(REFUSAL)[0]["outcome"]["reply"].clone();
    let mut machine = open();
    let watch = read_page(&mut machine, &page);
    let key = unpair(&machine, TARGET).unwrap();
    let ticket = confirm(&machine.press(&key, None));
    machine.confirm(&ticket, true, START);
    let mut s = session(200);
    s.operations.unpair = false;
    check_outcome(
        &machine.set_session(Some(s)),
        Outcome::NotSent(NotSent::Superseded),
    );
    assert!(!machine.may_dispatch(&ticket, START));
    assert_eq!(unpair(&machine, TARGET), Err(Blocked::MissingOperation));
    assert!(machine.set_session(Some(session(200))).is_empty());
    assert!(machine.press(&key, None).is_empty());
    let next = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    machine.confirm(&next, true, START);
    check_outcome(
        &machine.set_session(None),
        Outcome::NotSent(NotSent::Superseded),
    );
    assert_eq!(machine.view().status, PageStatus::Waiting(Blocked::Offline));
    assert!(machine.own_pairing_id().is_none());
    assert!(
        machine
            .watch_notice(&watch, &page.to_string(), START)
            .is_empty()
    );
    assert!(machine.set_session(Some(session(200))).is_empty());
    assert_eq!(
        machine.view().status,
        PageStatus::Waiting(Blocked::Identity)
    );

    let mut reopened = Machine::new(PageId(102), Identity::new(COMPUTER, PHONE).unwrap());
    read_page(&mut reopened, &page);
    assert!(reopened.press(&key, None).is_empty());
    assert!(reopened.confirm(&next, true, START).is_empty());
    let new = confirm(&reopened.press(&unpair(&reopened, TARGET).unwrap(), None));
    let effects = reopened.close();
    assert!(effects.contains(&Effect::CancelConfirm(new)));
    check_outcome(&effects, Outcome::NotSent(NotSent::Superseded));
    assert!(reopened.set_session(Some(session(201))).is_empty());
}

#[test]
fn reopening_keeps_an_uncertain_unpair_even_when_the_terminal_arrives_while_closed() {
    let page = case(REFUSAL)[0]["outcome"]["reply"].clone();
    for while_closed in [true, false] {
        let mut machine = open();
        let old_watch = read_page(&mut machine, &page);
        let old = unpair(&machine, TARGET).unwrap();
        let ticket = confirm(&machine.press(&old, None));
        machine.confirm(&ticket, true, START);
        machine.dispatch(&ticket, START).unwrap();
        machine.close();
        if while_closed {
            let effects = machine.mutation_reply(&ticket, MutationReply::Unknown);
            check_outcome(&effects, Outcome::Unknown);
            assert_eq!(effects.len(), 1);
        }
        assert!(machine.reopen(PageId(101)).is_empty());
        let fresh = machine.reopen(PageId(102));
        assert_eq!(fresh.len(), 2);
        assert_ne!(watch(&fresh).ticket, old_watch);
        assert!(machine.reopen(PageId(103)).is_empty());
        machine.watch_notice(&old_watch, &page.to_string(), START);
        assert!(machine.view().page.is_none());
        machine.page_reply(&read(&fresh).ticket, &page.to_string(), START);
        if !while_closed {
            assert_eq!(unpair(&machine, TARGET), Err(Blocked::Busy));
            let effects = machine.mutation_reply(&ticket, MutationReply::Reply("{}"));
            check_outcome(&effects, Outcome::Unknown);
            machine.page_reply(&read(&effects).ticket, &page.to_string(), START);
        }
        assert!(machine.press(&old, None).is_empty());
        assert_eq!(unpair(&machine, TARGET), Err(Blocked::Unsettled));
        let next = machine.set_session(Some(session(201)));
        machine.page_reply(&read(&next).ticket, &page.to_string(), START);
        assert!(unpair(&machine, TARGET).is_ok());
    }
}

#[test]
fn a_failed_save_is_not_a_cancellation_or_a_transport_result() {
    let page = case(REFUSAL)[0]["outcome"]["reply"].clone();
    let mut machine = open();
    read_page(&mut machine, &page);
    let key = unpair(&machine, TARGET).unwrap();
    let ticket = confirm(&machine.press(&key, None));
    assert!(machine.mutation_not_sent(&ticket).is_empty());
    machine.confirm(&ticket, true, START);
    check_outcome(
        &machine.mutation_not_sent(&ticket),
        Outcome::NotSent(NotSent::Transport),
    );
    assert!(machine.dispatch(&ticket, START).is_err());
    let issued = confirm(&machine.press(&key, None));
    machine.confirm(&issued, true, START);
    assert!(machine.mutation_not_sent(&ticket).is_empty());
    machine.dispatch(&issued, START).unwrap();
    assert!(machine.mutation_not_sent(&issued).is_empty());
    check_outcome(
        &machine.mutation_reply(&issued, MutationReply::Unknown),
        Outcome::Unknown,
    );
}

#[test]
fn issued_uncertainty_survives_reconnect_and_only_the_old_ticket_settles_busy() {
    let page = case(REFUSAL)[0]["outcome"]["reply"].clone();
    let mut machine = open();
    read_page(&mut machine, &page);
    let ticket = confirm(&machine.press(&unpair(&machine, TARGET).unwrap(), None));
    machine.confirm(&ticket, true, START);
    machine.dispatch(&ticket, START).unwrap();
    assert!(
        machine
            .set_session(None)
            .iter()
            .all(|effect| matches!(effect, Effect::StopWatch(_)))
    );
    assert!(machine.cancel_action(&ticket).is_empty());
    let effects = machine.set_session(Some(session(201)));
    machine.page_reply(&read(&effects).ticket, &page.to_string(), START);
    assert_eq!(unpair(&machine, TARGET), Err(Blocked::Busy));
    let effects = machine.mutation_reply(&ticket, MutationReply::Reply("{}"));
    check_outcome(&effects, Outcome::Unknown);
    assert_eq!(effects.len(), 1);
    assert_eq!(machine.view().status, PageStatus::Current);
    assert!(unpair(&machine, TARGET).is_ok());
    assert!(
        machine
            .mutation_reply(&ticket, MutationReply::Unknown)
            .is_empty()
    );
}

#[test]
fn malformed_or_forged_identity_disables_actions_and_does_not_replace_the_reading() {
    let page = case(INTRO)[0]["outcome"]["reply"].clone();
    let mut machine = open();
    let watch = read_page(&mut machine, &page);
    let original = machine.view().page.unwrap().clone();
    let mut variants = Vec::new();
    for (field, value) in [
        ("phone", json!(TARGET)),
        ("computer", json!({"fingerprint": TARGET})),
        (
            "devices",
            json!([page["devices"][0], page["devices"][2], page["devices"][2]]),
        ),
    ] {
        let mut bad = page.clone();
        bad[field] = value;
        variants.push(bad.to_string());
    }
    for (field, value) in [
        ("left", json!(PHONE)),
        ("right", page["missing_links"][0]["left"].clone()),
        ("left", json!(COMPUTER)),
    ] {
        let mut bad = page.clone();
        bad["missing_links"][0][field] = value;
        variants.push(bad.to_string());
    }
    let mut bad = page.clone();
    bad["devices"][2]["pairing_id"] = json!("\nremote-id");
    variants.push(bad.to_string());
    variants.push(page.to_string().replacen(
        "\"fingerprint\":",
        &format!("\"fingerprint\":\"{COMPUTER}\",\"fingerprint\":"),
        1,
    ));
    for body in variants {
        machine.watch_notice(&watch, &body, START);
        assert_eq!(
            machine.view().status,
            PageStatus::Waiting(Blocked::NoReading),
            "{body}"
        );
        assert_eq!(machine.view().page, Some(&original));
        assert!(
            machine
                .view()
                .controls
                .into_iter()
                .all(|control| control.key.is_err())
        );
    }
    let mut s = session(201);
    s.authenticated = Identity::new(COMPUTER, TARGET).unwrap();
    assert_eq!(machine.set_session(Some(s)), [Effect::StopWatch(watch)]);
    assert_eq!(
        machine.view().status,
        PageStatus::Waiting(Blocked::Identity)
    );
}

#[test]
fn rename_normalizes_before_size_validation_and_never_trims() {
    let mut page = case("no-main-computer")[0]["outcome"]["reply"].clone();
    page["can"]["rename"] = json!("yes");
    page["computer"]["name"] = json!(" déjà ");
    let mut machine = open();
    read_page(&mut machine, &page);
    let key = find_key(&machine, |a| *a == Action::Rename).unwrap();
    for invalid in [
        "",
        "a|b",
        "a\u{001f}",
        "a\u{007f}",
        "a\u{0085}",
        &"é".repeat(33),
    ] {
        check_outcome(
            &machine.press(&key, Some(invalid)),
            Outcome::NotSent(NotSent::InvalidName),
        );
    }
    let effects = machine.press(&key, Some(" de\u{301}ja\u{300} "));
    assert_eq!(queued(&effects).params["name"], " déjà ");
    let ticket = queued(&effects).ticket;
    check_outcome(&machine.cancel_action(&ticket), Outcome::Cancelled);
    let effects = machine.press(&key, Some(&"e\u{301}".repeat(32)));
    assert_eq!(queued(&effects).params["name"], "é".repeat(32));
}
