//! When a row may say that something was removed on one computer only.

use crate::support::*;

fn here(row: &Value) -> Value {
    with(row.clone(), json!({"revoke": {"scope": "this_computer"}}))
}

/// Each computer has this one row.
fn each_with(rows: &[Value]) -> Permissions {
    let mut all = paired(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let list = vault("v1", std::slice::from_ref(row));
        hears(&mut all, index, &list, NOW);
    }
    all
}

fn only_on(all: &Permissions) -> Option<ComputerKey> {
    only(all).removed_only_on
}

#[test]
fn a_removal_kept_here_is_for_this_computer_alone_while_others_have_it() {
    let live = shared("a", &["applied", "applied"]);
    assert_eq!(only_on(&each_with(&[live.clone(), live.clone()])), None);
    let kept = here(&live);
    // The other computer says it itself, or is only known from this one.
    assert_eq!(
        only_on(&each_with(&[kept.clone(), live.clone()])),
        Some(key(0))
    );
    assert_eq!(
        only_on(&one_with(std::slice::from_ref(&kept))),
        Some(key(0))
    );

    // Nobody else had it, or it's gone there, too.
    assert_eq!(
        only_on(&one_with(&[here(&shared("a", &["applied"]))])),
        None
    );
    assert_eq!(only_on(&each_with(&[kept.clone(), kept.clone()])), None);
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", std::slice::from_ref(&kept)), NOW);
    hears(&mut all, 1, &vault("v1", &[]), NOW);
    assert_eq!(only_on(&all), None, "its own list doesn't have it");
}

#[test]
fn a_third_computer_that_is_done_or_in_doubt_makes_it_more_than_one() {
    for (state, is_only) in [
        ("applied", true),
        ("removed", false),
        ("expired", false),
        ("unconfirmed", false),
        ("pending", false),
        ("a new word", false),
    ] {
        let live = shared("a", &["applied", "applied", state]);
        let all = each_with(&[here(&live), live]);
        assert_eq!(only_on(&all), is_only.then(|| key(0)), "{state}");
    }
    // There are more computers than can be read.
    let mut live = shared("a", &["applied", "applied"]);
    let list = live["fleet"]["computers"].as_array_mut();
    list.expect("the computers").push(json!(1));
    assert_eq!(only_on(&each_with(&[here(&live), live])), None);
}

fn asked(all: &mut Permissions, silent: Option<usize>) -> Question {
    let asks = all.press(&only(all).key);
    let same = unchanged("v1");
    for ask in asks {
        let came = if silent.is_some_and(|index| ask.computer == key(index)) {
            Came::NoAnswer
        } else {
            Came::Answer(&same)
        };
        let _ = all.heard(ask.id, came, NOW);
    }
    question(all)
}

const DONE: &[u8] = br#"{"results": [{"module": "vault", "id": "a", "outcome": "revoked"}]}"#;

#[test]
fn a_revoke_on_one_of_two_is_for_that_one_until_the_other_is_revoked_too() {
    let two = || {
        let live = shared("a", &["applied", "applied"]);
        each_with(&[live.clone(), live])
    };
    let mut all = two();
    let question = asked(&mut all, None);
    let is_second = |choice: &&Choice| matches!(choice, Choice::Only(one) if one.key == key(1));
    let one = question.choices.iter().find(is_second);
    let call = all
        .confirm(question.id, one.expect("this choice"))
        .remove(0);
    assert_eq!(only_on(&all), None, "it's on its way");
    let _ = all.ended(call.id, End::Answer(DONE));
    assert_eq!(only_on(&all), Some(key(1)));

    let mut all = two();
    let question = asked(&mut all, None);
    let calls = all.confirm(question.id, &question.choices[0]);
    assert_eq!(calls.len(), 2);
    let _ = all.ended(calls[0].id, End::Answer(DONE));
    assert_eq!(only_on(&all), None, "the other one is on its way");
    for end in [End::NotKnown, End::Answer(DONE)] {
        let _ = all.ended(calls[1].id, end);
        assert_eq!(only_on(&all), None);
    }
    assert!(only(&all).revoked);
}

#[test]
fn a_computer_that_was_not_reached_still_has_it() {
    let live = shared("a", &["applied", "applied", "applied"]);
    let mut all = each_with(&[live.clone(), live.clone(), live]);
    let question = asked(&mut all, Some(2));
    let calls = all.confirm(question.id, &question.choices[0]);
    assert!(matches!(question.choices[0], Choice::These { .. }));
    let _ = all.ended(calls[0].id, End::Answer(DONE));
    let _ = all.ended(calls[1].id, End::NotSent);
    assert_eq!(only_on(&all), Some(key(0)));
}

#[test]
fn a_revoke_for_all_computers_is_never_for_one_alone() {
    let mut row = shared("a", &["applied", "applied"]);
    row["fleet"]["revoke_all"] = true.into();
    let other_text = with(row.clone(), json!({"subject_label": "another spelling"}));
    // The second computer has the same grant on the same row, or on one of its own.
    for other in [row.clone(), other_text] {
        let mut all = each_with(&[row.clone(), other]);
        let asks = all.press_id(&key(0), "vault", "a");
        for ask in asks {
            let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
        }
        let question = question(&all);
        let call = all.confirm(question.id, &Choice::Everywhere).remove(0);
        let _ = all.ended(call.id, End::Answer(DONE));
        let rows = all_rows(&all);
        let is_over = |row: &Row| matches!(states(row)[0], PlaceState::Revoked { .. });
        assert!(rows.iter().any(is_over));
        assert!(rows.iter().all(|row| row.removed_only_on.is_none()));
    }
}
