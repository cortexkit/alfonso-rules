//! One permission on several computers.

use crate::support::*;

fn two(first: &[Value], second: &[Value]) -> Permissions {
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v", first), NOW);
    hears(&mut all, 1, &vault("v", second), NOW);
    all
}

fn on(row: &Row) -> Vec<&str> {
    row.places
        .iter()
        .map(|place| &*place.computer.name)
        .collect()
}

#[test]
fn it_is_one_row_with_its_computers() {
    let one = shared("a", &["applied", "applied"]);
    let all = two(std::slice::from_ref(&one), std::slice::from_ref(&one));
    let row = only(&all);
    assert_eq!(on(&row), ["studio", "mbp"]);
    assert!(row.elsewhere.is_empty());
    assert_eq!(all.page().holders[0].count, 1);
}

/// One grant can hold many rows, and one row key can have another grant after a while.
#[test]
fn the_grant_and_the_row_key_make_it_one_and_neither_alone() {
    let one = shared("a", &["applied"]);
    let of = |fleet: Value| with(one.clone(), json!({"fleet": fleet}));
    for other in [
        of(fleet('1', "agent:bo|a|*", &[])),
        of(fleet('2', "agent:ada|a|*", &[])),
        row("a"),
    ] {
        assert_eq!(
            all_rows(&two(std::slice::from_ref(&one), &[other])).len(),
            2
        );
    }
    // The id is each computer's own.
    let other_id = with(one.clone(), json!({"id": "another"}));
    assert_eq!(on(&only(&two(&[one], &[other_id]))), ["studio", "mbp"]);
}

#[test]
fn rows_that_read_differently_stay_apart_and_keep_their_keys() {
    let one = shared("a", &["applied", "applied"]);
    for change in [
        json!({"subject_label": "another"}),
        json!({"scope_label": "another"}),
        json!({"effect": "deny"}),
        json!({"group": "danger"}),
        json!({"methods": ["GET"]}),
        json!({"expires_at_ms": 9}),
        json!({"ends_with_holder": true}),
        json!({"holder": {"kind": "agent", "agent_id": "ada", "workers": true}}),
    ] {
        let mut all = two(
            std::slice::from_ref(&one),
            &[with(one.clone(), change.clone())],
        );
        let rows = all_rows(&all);
        assert_eq!(rows.len(), 2, "{change}");
        assert_ne!(rows[0].key, rows[1].key);
        // As soon as they say the same again, they're one, and it's the row that was there before.
        hears(&mut all, 1, &vault("v2", std::slice::from_ref(&one)), NOW);
        let joined = only(&all);
        assert!(rows.iter().any(|row| row.key == joined.key));
        assert_eq!(joined.key, only(&one_with(std::slice::from_ref(&one))).key);
    }
    // What nobody reads may differ.
    for change in [json!({"granted_at_ms": 5}), json!({"card_ref": "el_9"})] {
        only(&two(
            std::slice::from_ref(&one),
            &[with(one.clone(), change)],
        ));
    }
}

/// Exactly the case in which something is still allowed.
#[test]
fn the_copy_of_a_silent_computer_stays_when_all_others_have_none() {
    let one = shared("a", &["applied", "applied"]);
    let mut all = two(std::slice::from_ref(&one), std::slice::from_ref(&one));
    let key = only(&all).key;
    is_silent(&mut all, 1);
    hears(&mut all, 0, &vault("v2", &[]), NOW + HOUR);
    let row = only(&all);
    assert_eq!(row.key, key);
    assert_eq!(on(&row), ["mbp"]);
    assert_eq!(row.places[0].seen, Seen::NotSince(Some(NOW)));
    assert!(!row.revoked);
}

#[test]
fn a_computer_that_is_not_paired_is_named() {
    let named = shared("a", &["applied", "removed", "applied"]);
    let all = one_with(std::slice::from_ref(&named));
    let row = only(&all);
    let [attic] = &row.elsewhere[..] else {
        panic!("{:?}", row.elsewhere);
    };
    assert_eq!(attic.computer.name.as_deref(), Some("attic"));
    assert_eq!(
        (attic.state, attic.why),
        (AllowedState::Active, NotHere::NotPaired)
    );

    let mut unknown = named;
    unknown["fleet"]["computers"][2]["name_source"] = "unknown".into();
    let row = only(&one_with(&[unknown]));
    assert_eq!(row.elsewhere[0].computer.name, None);
    assert_eq!(*row.elsewhere[0].computer.short_id, *"00000000");
}

#[test]
fn what_a_computer_says_about_itself_counts() {
    let one = shared("a", &["applied", "applied"]);
    // The second one is paired and hasn't been read.
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v", std::slice::from_ref(&one)), NOW);
    let row = only(&all);
    assert_eq!(row.elsewhere[0].why, NotHere::NotRead);
    assert_eq!(
        *row.elsewhere[0].computer.paired.as_ref().unwrap().name,
        *"mbp"
    );
    // Then it says that it has nothing.
    hears(&mut all, 1, &vault("v", &[]), NOW);
    assert!(only(&all).elsewhere.is_empty());
    // A part of a list is no word.
    hears(
        &mut all,
        1,
        &answer(
            "v2",
            &[json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true})],
        ),
        NOW,
    );
    assert_eq!(only(&all).elsewhere.len(), 1);
}

#[test]
fn a_computer_whose_id_nobody_knows_may_be_the_one_that_is_named() {
    let mut all = Permissions::new();
    all.set_computers(vec![
        computer(0),
        Computer {
            machine: None,
            ..computer(1)
        },
    ]);
    let mut one = shared("a", &["applied", "applied"]);
    hears(&mut all, 0, &vault("v", std::slice::from_ref(&one)), NOW);
    assert_eq!(only(&all).elsewhere[0].why, NotHere::NotKnown);
    // Its own list says which one it is.
    one["fleet"]["computers"][1]["this_computer"] = true.into();
    hears(&mut all, 1, &vault("v", &[one]), NOW);
    let row = only(&all);
    assert_eq!((on(&row).len(), row.elsewhere.len()), (2, 0));
}

/// The third computer has the id of the second one by its pairing or its first hello. One of them has taken it, and nobody can say which.
#[test]
fn an_id_that_two_paired_computers_have_names_neither() {
    let mut all = Permissions::new();
    let twin = Computer {
        machine: Some(MACHINES[1].into()),
        ..computer(2)
    };
    all.set_computers(vec![computer(0), computer(1), twin]);
    all.set_fonsos(vec![fonso("ada", "Ada", 0)]);
    let one = shared("a", &["applied", "applied"]);
    hears(&mut all, 0, &vault("v", &[one]), NOW);
    // Each of them says that it has nothing. That's no word about the machine that is meant, and "not paired" would be wrong, too.
    hears(&mut all, 1, &vault("v", &[]), NOW);
    hears(&mut all, 2, &vault("v", &[]), NOW);
    let row = only(&all);
    let [other] = &row.elsewhere[..] else {
        panic!("{:?}", row.elsewhere);
    };
    assert_eq!(other.why, NotHere::NotKnown);
    assert_eq!(
        (&other.computer.paired, &other.computer.name),
        (&None, &None)
    );
    assert_eq!(*other.computer.short_id, MACHINES[1][..8]);
}

#[test]
fn of_two_words_about_a_third_computer_the_newer_one_counts() {
    let mut old = shared("a", &["applied", "applied", "applied"]);
    let mut new = shared("a", &["applied", "applied", "removed"]);
    new["fleet"]["computers"][2]["revision"] = 2.into();
    assert!(
        only(&two(std::slice::from_ref(&old), &[new.clone()]))
            .elsewhere
            .is_empty()
    );
    old["fleet"]["computers"][2]["revision"] = 2.into();
    let row = only(&two(&[new], &[old]));
    assert_eq!(
        row.elsewhere.len(),
        1,
        "of two that are equally old the one that says more"
    );
}

#[test]
fn a_removal_says_how_far_it_is() {
    let kept = |revoke: Value| {
        with(
            shared("a", &["removed", "applied", "applied"]),
            json!({"revoke": revoke}),
        )
    };
    let on = |states: [&str; 3]| -> Value {
        let of = |(machine, state): (&str, &str)| {
            let result_at = (state == "applied").then_some(NOW);
            json!({"machine_id": machine, "name": "x", "state": state, "result_at_ms": result_at})
        };
        MACHINES.into_iter().zip(states).map(of).collect()
    };
    let state = |revoke: Value| {
        let mut all = paired(2);
        hears(&mut all, 0, &vault("v", &[kept(revoke)]), NOW);
        let row = only(&all);
        assert_eq!(row.offer, Offer::Nothing);
        let [PlaceState::Kept(kept)] = &states(&row)[..] else {
            panic!("{row:?}");
        };
        (kept.clone(), row.revoked, row.elsewhere.len())
    };
    let all_of = json!({"scope": "all_computers"});
    let (removing, revoked, _) = state(with(
        all_of.clone(),
        json!({"computers": on(["applied", "queued", "new word"])}),
    ));
    let Kept::Removing { on: computers } = removing else {
        panic!("{removing:?}");
    };
    let how_far: Vec<RemovalState> = computers.iter().map(|one| one.state).collect();
    assert_eq!(
        how_far,
        [
            RemovalState::Removed,
            RemovalState::Queued,
            RemovalState::Other
        ]
    );
    assert_eq!(*computers[1].computer.paired.as_ref().unwrap().name, *"mbp");
    assert!(!revoked);

    let done = json!({
        "complete": true,
        "computers": on(["applied"; 3]),
        "record": {"id": "e".repeat(32), "digest": "f".repeat(64)},
    });
    let (everywhere, revoked, elsewhere) = state(with(all_of.clone(), done.clone()));
    assert!(matches!(everywhere, Kept::Everywhere { .. }) && revoked && elsewhere == 0);

    // "Removed on all computers" needs each of them.
    for lacking in [
        json!({"computers": on(["applied", "applied", "queued"])}),
        json!({"computers": [on(["applied"; 3])[0].clone()]}),
        json!({"complete": 1}),
    ] {
        let (kept, revoked, _) = state(with(with(all_of.clone(), done.clone()), lacking.clone()));
        assert!(kept == Kept::Unreadable && !revoked, "{lacking}");
    }
    let (failed, revoked, _) = state(with(
        all_of,
        json!({"failed": {"code": "signer_removed"}, "computers": on(["unconfirmed"; 3])}),
    ));
    let Kept::Failed { on: computers } = failed else {
        panic!("{failed:?}");
    };
    assert_eq!(computers[2].state, AllowedState::Active);
    assert!(!revoked);

    let (here, revoked, elsewhere) = state(json!({"scope": "this_computer"}));
    assert!(
        here == Kept::Here && !revoked && elsewhere == 2,
        "it still counts on the others"
    );
    assert_eq!(state(json!({"scope": "half of them"})).0, Kept::Unreadable);
    assert_eq!(state(json!("yes")).0, Kept::Unreadable);
}

#[test]
fn a_removal_here_leaves_the_others_on_the_row() {
    let live = shared("a", &["applied", "applied"]);
    let kept = with(live.clone(), json!({"revoke": {"scope": "this_computer"}}));
    let all = two(&[kept], &[live]);
    let row = only(&all);
    assert_eq!(
        states(&row),
        [PlaceState::Kept(Kept::Here), PlaceState::Allowed]
    );
    assert_eq!((row.offer, row.revoked), (Offer::Revoke, false));
    assert_eq!(all.page().holders[0].count, 1);
}

#[test]
fn a_failed_removal_shows_what_each_paired_computer_says_itself() {
    let failed = json!({"scope": "all_computers", "failed": {"code": "x"}, "computers": []});
    let kept = with(
        shared("a", &["removed", "applied"]),
        json!({"revoke": failed}),
    );
    let row = only(&two(&[kept], &[]));
    let [PlaceState::Kept(Kept::Failed { on })] = &states(&row)[..] else {
        panic!("{row:?}");
    };
    assert_eq!(
        on[1].state,
        AllowedState::Removed,
        "its own list has it no more"
    );
}

#[test]
fn two_mail_rules_that_read_the_same_are_marked() {
    let rule = |id: &str, connection: &str, to: &str| {
        let account = json!({"address": "ada@post.test", "credential_id": "c", "account_id": "a"});
        let scope = json!({
            "method": "gmail", "computer": MACHINES[0], "connection_id": connection, "account": account,
            "from": ["ada@post.test"], "recipients": {"kind": "exact", "value": to},
        });
        with(
            row(id),
            json!({"module": "plexus", "scope": "email_send", "subject_label": id, "email_scope": scope}),
        )
    };
    let mut all = paired(1);
    let rules = [
        rule("1", "x", "bo@post.test"),
        rule("2", "y", "bo@post.test"),
        rule("3", "x", "cy@post.test"),
    ];
    hears(&mut all, 0, &answer("v", &[module("plexus", &rules)]), NOW);
    let marked: Vec<bool> = all_rows(&all)
        .into_iter()
        .map(|row| matches!(row.mail, Some(Mail::Rule(rule)) if rule.reads_like_another))
        .collect();
    assert_eq!(marked, [true, true, false]);
}
