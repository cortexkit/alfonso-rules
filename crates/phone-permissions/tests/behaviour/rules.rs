//! What the page of a connection gets: whether each of its rules can be removed, and the way to the question.

use crate::support::*;

const PLEXUS: &str = "plexus";

fn rule(id: &str, more: Value) -> Value {
    with(
        with(row(id), json!({"module": PLEXUS, "scope": "target_rule"})),
        more,
    )
}

fn plexus(version: &str, rows: &[Value]) -> Vec<u8> {
    answer(version, &[module(PLEXUS, rows)])
}

fn with_rules(rows: &[Value]) -> Permissions {
    let mut all = paired(1);
    hears(&mut all, 0, &plexus("v1", rows), NOW);
    all
}

fn removable(all: &Permissions, id: &str) -> Removable {
    let mut rules = all.service_rules(&key(0)).into_iter();
    rules.find(|(rule, _)| **rule == *id).expect("the rule").1
}

const FREE: Removable = Removable::Offered {
    asks_the_person: false,
};

#[test]
fn they_are_the_rules_of_service_connections_and_nothing_else() {
    let mail = rule("mail", json!({"scope": "email_send"}));
    let rows = [
        rule("yes", json!({"scope": "action_rule"})),
        rule("no", json!({"effect": "deny"})),
        rule("what", json!({"effect": "hold_for_review"})),
        rule("waits", json!({"revoke_pending": {}})),
        mail,
    ];
    let mut all = paired(1);
    assert!(all.service_rules(&key(0)).is_empty(), "nothing is read yet");
    let modules = [module(PLEXUS, &rows), module("vault", &[row("key")])];
    hears(&mut all, 0, &answer("v1", &modules), NOW);
    let expected = [
        ("yes", FREE),
        (
            "no",
            Removable::Offered {
                asks_the_person: true,
            },
        ),
        ("what", Removable::NotOffered),
        ("waits", Removable::Pending),
    ];
    let expected = expected.map(|(id, its)| (text(id), its));
    assert_eq!(all.service_rules(&key(0)), expected);
    assert!(all.service_rules(&key(1)).is_empty());
}

/// Nobody has opened the page of the permissions, and no list was ever read.
#[test]
fn a_rule_that_nobody_has_read_yet_gets_its_question() {
    let mut all = paired(1);
    let asks = all.press_id(&key(0), PLEXUS, "no");
    assert_eq!(asks.len(), 1);
    assert_eq!(all.asking(), Some(&Asking::Reading));
    let rows = [rule("no", json!({"effect": "deny"})), rule("b", json!({}))];
    let _ = all.heard(asks[0].id, Came::Answer(&plexus("v1", &rows)), NOW);
    let asked = question(&all);
    assert_eq!(
        (asked.change, asked.subject.as_str()),
        (Change::AllowAgain, "key no")
    );
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls[0].params, r#"{"module":"plexus","id":"no"}"#);
    assert_eq!(removable(&all, "no"), Removable::Underway);
    assert!(
        all.press_id(&key(0), PLEXUS, "no").is_empty(),
        "it's on its way"
    );
    assert_eq!(all.asking(), None);
    let _ = all.ended(calls[0].id, End::Answer(br#"{"outcome":"revoked"}"#));
    assert_eq!(removable(&all, "no"), Removable::Removed);
}

#[test]
fn an_id_that_the_newest_list_does_not_have_is_not_asked_about() {
    let mut all = with_rules(&[rule("a", json!({}))]);
    let asks = all.press_id(&key(0), PLEXUS, "a");
    let _ = all.heard(asks[0].id, Came::Answer(&plexus("v2", &[])), NOW);
    assert_eq!(all.asking(), Some(&Asking::NotHere));
    // The same id in another module is another row.
    let mut all = with_rules(&[rule("a", json!({}))]);
    let asks = all.press_id(&key(0), "vault", "a");
    let both = [
        module(PLEXUS, &[rule("a", json!({}))]),
        module("vault", &[]),
    ];
    let _ = all.heard(asks[0].id, Came::Answer(&answer("v2", &both)), NOW);
    assert_eq!(all.asking(), Some(&Asking::NotHere));
    assert!(
        all.press_id(&key(2), PLEXUS, "a").is_empty(),
        "it isn't paired"
    );
}

/// "Not here" would be too much: it may be the one that couldn't be read.
#[test]
fn a_module_that_cannot_be_read_says_so() {
    let status = |status: &str| json!({"module": PLEXUS, "status": status});
    let part = json!({"module": PLEXUS, "status": "ok", "grants": [], "incomplete": true});
    let broken = module(PLEXUS, &[json!(7)]);
    for list in [
        vec![status("unreachable")],
        vec![part],
        vec![broken],
        vec![],
    ] {
        for mut all in [paired(1), with_rules(&[rule("a", json!({}))])] {
            let asks = all.press_id(&key(0), PLEXUS, "a");
            let _ = all.heard(asks[0].id, Came::Answer(&answer("v2", &list)), NOW);
            assert!(
                matches!(all.asking(), Some(Asking::CantRead { module, .. }) if *module.id == *PLEXUS),
                "{list:?}: {:?}",
                all.asking()
            );
        }
    }
}

#[test]
fn a_computer_that_does_not_answer_or_does_not_show_them_is_named() {
    for mut all in [paired(1), with_rules(&[rule("a", json!({}))])] {
        let asks = all.press_id(&key(0), PLEXUS, "a");
        let _ = all.heard(asks[0].id, Came::NoAnswer, NOW);
        assert!(
            matches!(all.asking(), Some(Asking::NoAnswer { computer, ..}) if *computer.name == *"studio")
        );
        let asks = all.press_id(&key(0), PLEXUS, "a");
        let refused = Came::Refused("permissions_operator_required", None);
        let _ = all.heard(asks[0].id, refused, NOW);
        assert!(matches!(all.asking(), Some(Asking::NotAllowed { .. })));
    }
}

/// The row was removed by somebody else between the two lists. The list for the connection says it, and nothing is asked.
#[test]
fn what_is_under_way_meanwhile_is_said_by_the_list() {
    let mut all = with_rules(&[rule("a", json!({}))]);
    let asks = all.press_id(&key(0), PLEXUS, "a");
    let waits = rule("a", json!({"revoke_pending": {"requested_at_ms": 1}}));
    let _ = all.heard(asks[0].id, Came::Answer(&plexus("v2", &[waits])), NOW);
    assert_eq!(all.asking(), None);
    assert_eq!(removable(&all, "a"), Removable::Pending);
}

#[test]
fn each_end_says_how_far_the_removal_is() {
    for (end, expected) in [
        (
            End::Answer(br#"{"outcome":"stopping"}"#),
            Removable::Removed,
        ),
        (End::Answer(br#"{"outcome":"pending"}"#), Removable::Pending),
        (End::Answer(br#"{"outcome":"refused"}"#), FREE),
        (End::NotSent, FREE),
        (End::NotKnown, FREE),
    ] {
        let mut all = with_rules(&[rule("a", json!({}))]);
        let asks = all.press_id(&key(0), PLEXUS, "a");
        let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
        let asked = question(&all);
        let calls = all.confirm(asked.id, &asked.choices[0]);
        let _ = all.ended(calls[0].id, end);
        assert_eq!(removable(&all, "a"), expected, "{end:?}");
    }
    // What the newest list doesn't have can't be removed, and nobody knows that it's gone.
    let mut all = with_rules(&[rule("a", json!({}))]);
    let part = json!({"module": PLEXUS, "status": "ok", "grants": [], "incomplete": true});
    hears(&mut all, 0, &answer("v2", &[part]), NOW);
    assert_eq!(removable(&all, "a"), Removable::NotOffered);
}

/// The person presses again after a doubt, and then the first call has got through after all.
#[test]
fn a_late_end_closes_a_question_that_has_nothing_left_to_ask() {
    let mut all = with_rules(&[rule("a", json!({"effect": "deny"}))]);
    let ask = |all: &mut Permissions| {
        for ask in all.press_id(&key(0), PLEXUS, "a") {
            let list = plexus("v1", &[rule("a", json!({"effect": "deny"}))]);
            let part = Came::Answer(&list);
            let _ = all.heard(ask.id, part, NOW);
        }
        question(all)
    };
    let first = ask(&mut all);
    let calls = all.confirm(first.id, &first.choices[0]);
    let before = all.press_id(&key(0), PLEXUS, "a");
    assert!(before.is_empty());
    let _ = all.ended(calls[0].id, End::NotKnown);
    let asks = all.press_id(&key(0), PLEXUS, "a");
    assert_eq!((asks.len(), all.asking()), (1, Some(&Asking::Reading)));
    let _ = all.ended(calls[0].id, End::Answer(br#"{"outcome":"revoked"}"#));
    let list = plexus("v1", &[rule("a", json!({"effect": "deny"}))]);
    // This list was asked for before the end, so it knows nothing of it.
    let _ = all.heard(asks[0].id, Came::Answer(&list), NOW);
    assert_eq!(all.asking(), None);
    assert_eq!(removable(&all, "a"), Removable::Removed);
}
