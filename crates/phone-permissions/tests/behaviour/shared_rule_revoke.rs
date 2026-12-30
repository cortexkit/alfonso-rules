use crate::support::*;

const SERVICE: &str = "plexus";
const RULE: &str = "service-rule";

fn rule() -> Value {
    with(
        row(RULE),
        json!({"module": SERVICE, "scope": "target_rule"}),
    )
}

fn inventory(version: &str, rows: &[Value]) -> Vec<u8> {
    answer(version, &[module(SERVICE, rows)])
}

fn ready(all: &mut Permissions) -> Question {
    let asks = all.press_id(&key(0), SERVICE, RULE);
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].computer, key(0));
    assert_eq!(all.asking(), Some(&Asking::Reading));
    let _ = all.heard(asks[0].id, Came::Answer(&inventory("read", &[rule()])), NOW);
    question(all)
}

fn removable(all: &Permissions, computer: usize) -> Removable {
    let rules = all.service_rules(&key(computer));
    let [(id, state)] = rules.as_slice() else {
        panic!("one service rule: {rules:?}")
    };
    assert_eq!(&**id, RULE);
    *state
}

#[test]
fn duplicate_rule_ids_cannot_authorize_a_previous_confirmation() {
    for duplicate in [
        with(
            rule(),
            json!({"scope_label": "Different rule with that id"}),
        ),
        with(rule(), json!({"holder":null})),
    ] {
        for rows in [[rule(), duplicate.clone()], [duplicate, rule()]] {
            let mut all = paired(1);
            let old = ready(&mut all);
            hears(&mut all, 0, &inventory("duplicate", &rows), NOW);
            assert!(all.confirm(old.id, &old.choices[0]).is_empty());
            assert_eq!(removable(&all, 0), Removable::NotOffered);
        }
    }
}

#[test]
fn new_inventory_invalidates_a_ready_service_rule_question() {
    let mut all = paired(1);
    let old = ready(&mut all);
    let changed = with(rule(), json!({"scope_label": "Use a different connection"}));
    hears(&mut all, 0, &inventory("changed", &[changed]), NOW);
    assert!(all.confirm(old.id, &old.choices[0]).is_empty());

    let current = question(&all);
    assert_ne!(current.id, old.id);
    let calls = all.confirm(current.id, &current.choices[0]);
    let [call] = calls.as_slice() else {
        panic!("one call for the new yes: {calls:?}")
    };
    assert_eq!(call.computer, key(0));
    assert_eq!(call.params, r#"{"module":"plexus","id":"service-rule"}"#);
}

#[test]
fn other_computers_copy_cannot_keep_a_named_service_rule_question_alive() {
    let mut all = paired(2);
    hears(&mut all, 1, &inventory("other", &[rule()]), NOW);
    let old = ready(&mut all);
    let now_pending = with(rule(), json!({"revoke_pending": {"requested_at_ms": 1}}));
    hears(&mut all, 0, &inventory("pending", &[now_pending]), NOW);
    assert_eq!(removable(&all, 0), Removable::Pending);
    assert_eq!(
        removable(&all, 1),
        Removable::Offered {
            asks_the_person: false
        }
    );
    assert!(all.confirm(old.id, &old.choices[0]).is_empty());
    assert_eq!(all.asking(), None);

    let other = all.press_id(&key(1), SERVICE, RULE);
    assert_eq!(other.len(), 1);
    let _ = all.heard(
        other[0].id,
        Came::Answer(&inventory("other", &[rule()])),
        NOW,
    );
    let other = question(&all);
    let calls = all.confirm(other.id, &other.choices[0]);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].computer, key(1));
}

#[test]
fn missing_or_unreadable_service_inventory_cannot_authorize_an_old_yes() {
    for (name, modules) in [
        (
            "wrong module",
            vec![module(SERVICE, &[]), module("vault", &[row(RULE)])],
        ),
        ("missing", vec![module(SERVICE, &[])]),
        (
            "duplicate module",
            vec![module(SERVICE, &[rule()]), module(SERVICE, &[rule()])],
        ),
        (
            "malformed row",
            vec![module(SERVICE, &[without(rule(), "scope_label")])],
        ),
    ] {
        let mut all = paired(1);
        let old = ready(&mut all);
        hears(&mut all, 0, &answer("unsafe", &modules), NOW);
        assert!(all.confirm(old.id, &old.choices[0]).is_empty(), "{name}");
        assert!(!matches!(all.asking(), Some(Asking::Ask(_))), "{name}");
    }
}

#[test]
fn late_named_rule_end_is_not_settled_by_the_other_lane() {
    let mut all = paired(2);
    hears(&mut all, 1, &inventory("other", &[rule()]), NOW);
    let asked = ready(&mut all);
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].computer, key(0));
    let earlier = all
        .ended(calls[0].id, End::NotKnown)
        .ask
        .expect("read after loss");
    let later = all
        .ended(calls[0].id, End::Answer(br#"{"outcome":"revoked"}"#))
        .ask
        .expect("read after terminal end");
    assert_eq!((earlier.computer, later.computer.clone()), (key(0), key(0)));

    let _ = all.heard(
        earlier.id,
        Came::Answer(&inventory("before-end", &[rule()])),
        NOW,
    );
    hears(&mut all, 1, &inventory("other-new", &[rule()]), NOW);
    assert_eq!(removable(&all, 0), Removable::Removed);
    assert_eq!(
        removable(&all, 1),
        Removable::Offered {
            asks_the_person: false
        }
    );

    let incomplete = with(module(SERVICE, &[]), json!({"incomplete": true}));
    let _ = all.heard(
        later.id,
        Came::Answer(&answer("partial", &[incomplete])),
        NOW,
    );
    assert_eq!(removable(&all, 0), Removable::Removed);
    let incomplete = with(module(SERVICE, &[rule()]), json!({"incomplete":true}));
    hears(&mut all, 0, &answer("partial-match", &[incomplete]), NOW);
    assert_eq!(removable(&all, 0), Removable::Removed);
    hears(&mut all, 0, &inventory("exact-source", &[rule()]), NOW);
    assert_eq!(
        removable(&all, 0),
        Removable::Offered {
            asks_the_person: false
        }
    );
}
