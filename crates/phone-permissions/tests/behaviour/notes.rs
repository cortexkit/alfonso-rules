//! What isn't known is said, by computer and by module, and never looks empty.

use crate::support::*;

fn off(id: &str, last: Value) -> Value {
    json!({"module": id, "status": "unreachable", "last_read": last})
}

fn status(id: &str, status: &str) -> Value {
    json!({"module": id, "status": status})
}

#[test]
fn nothing_is_allowed_only_when_every_computer_has_said_so_completely() {
    let empty = vault("v1", &[]);
    let mut all = paired(2);
    assert!(!all.page().nothing);
    hears(&mut all, 0, &empty, NOW);
    assert!(!all.page().nothing, "the other one hasn't answered");
    hears(&mut all, 1, &empty, NOW + 1);
    let page = all.page();
    assert!(page.nothing && page.notes.is_empty());
    assert_eq!(page.checked_at, Some(NOW), "the older one");
    for other in [
        status("vault", "unreachable"),
        status("vault", "unsupported"),
        status("vault", "something new"),
        json!({"module": "vault", "status": "ok"}),
        json!({"module": "vault", "status": "ok", "grants": {}}),
        json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true}),
        json!({"module": "vault", "status": "ok", "grants": [], "incomplete": "a word"}),
        json!({"module": "vault", "status": "ok", "grants": [], "incomplete": null}),
        json!({"module": "vault", "status": "ok", "grants": [7]}),
        off("vault", json!({"read_at_ms": 5, "grants": []})),
    ] {
        hears(
            &mut all,
            1,
            &answer("v2", std::slice::from_ref(&other)),
            NOW,
        );
        let page = all.page();
        assert!(!page.nothing && page.notes.len() == 1, "{other}: {page:?}");
        hears(&mut all, 1, &empty, NOW);
        assert!(all.page().nothing, "{other}");
    }
    is_silent(&mut all, 0);
    assert!(!all.page().nothing);
    assert!(
        !Permissions::new().page().nothing,
        "without a computer nobody knows anything"
    );
}

#[test]
fn a_silent_computer_keeps_its_rows_with_their_moment() {
    let mut all = paired(2);
    is_silent(&mut all, 1);
    hears(&mut all, 0, &vault("v", &[row("a")]), NOW);
    is_silent(&mut all, 0);
    let page = all.page();
    let [
        Note::Silent {
            since: Some(NOW), ..
        },
        Note::Silent {
            computer,
            since: None,
            ..
        },
    ] = &page.notes[..]
    else {
        panic!("{:?}", page.notes);
    };
    assert_eq!(*computer.name, *"mbp");
    assert_eq!(page.checked_at, None);
    let row = only(&all);
    assert_eq!(row.places[0].seen, Seen::NotSince(Some(NOW)));
    assert_eq!(row.offer, Offer::Revoke, "the tap waits for the computer");
    hears(&mut all, 0, &unchanged("v"), NOW + MINUTE);
    assert_eq!(only(&all).places[0].seen, Seen::WithTheList);
    assert_eq!(all.page().checked_at, Some(NOW + MINUTE));
}

#[test]
fn a_phone_that_may_not_look_says_so() {
    let mut all = one_with(&[row("a")]);
    let ask = all.ask(&key(0)).unwrap();
    let _ = all.heard(
        ask.id,
        Came::Refused("permissions_operator_required", None),
        NOW,
    );
    assert!(matches!(all.page().notes[..], [Note::NotAllowed { .. }]));
    assert_eq!(all_rows(&all).len(), 1);
    // The services can't be asked for a moment. That is nothing else than silence.
    let ask = all.ask(&key(0)).unwrap();
    let _ = all.heard(ask.id, Came::Refused("permissions_unavailable", None), NOW);
    assert!(matches!(all.page().notes[..], [Note::Silent { .. }]));
}

#[test]
fn the_last_rows_of_a_module_that_is_off_can_be_revoked() {
    let mut all = paired(1);
    let last = json!({"read_at_ms": NOW - HOUR, "grants": [row("a")]});
    hears(&mut all, 0, &answer("v", &[off("vault", last)]), NOW);
    let page = all.page();
    assert!(
        matches!(&page.notes[..], [Note::ModuleOff { read_at: Some(at), .. }] if *at == NOW - HOUR)
    );
    let row = only(&all);
    assert_eq!(row.places[0].seen, Seen::NotSince(Some(NOW - HOUR)));
    assert_eq!(row.offer, Offer::Revoke);
}

/// The worst that this page could do is to lose something that is still allowed.
#[test]
fn what_an_answer_does_not_disprove_stays() {
    let unnamed = || answer("v2", &[]);
    let nameless = without(row("x"), "id");
    let keeps: [Vec<u8>; 8] = [
        unnamed(),
        answer("v2", &[status("vault", "unreachable")]),
        answer("v2", &[status("vault", "unsupported")]),
        answer("v2", &[status("vault", "a new word")]),
        answer("v2", &[json!({"module": "vault", "status": "ok"})]),
        answer(
            "v2",
            &[json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true})],
        ),
        answer(
            "v2",
            &[off(
                "vault",
                json!({"read_at_ms": 1, "grants": [], "incomplete": true}),
            )],
        ),
        vault("v2", &[nameless]),
    ];
    for body in keeps {
        let what = String::from_utf8_lossy(&body).into_owned();
        let mut all = one_with(&[row("a")]);
        for later in 1..3 {
            hears(&mut all, 0, &body, NOW + later * HOUR);
            let row = only(&all);
            assert_eq!(row.places[0].seen, Seen::NotSince(Some(NOW)), "{what}");
            assert_eq!(row.offer, Offer::Nothing, "{what}");
            assert!(!row.revoked && !all.page().notes.is_empty(), "{what}");
        }
        hears(&mut all, 0, &vault("v3", &[row("a")]), NOW);
        assert_eq!(only(&all).offer, Offer::Revoke, "{what}");
        hears(&mut all, 0, &body, NOW);
        hears(&mut all, 0, &vault("v4", &[]), NOW);
        assert!(all.page().nothing, "{what}");
    }
}

#[test]
fn a_complete_list_takes_a_row_away() {
    let mut all = one_with(&[row("a"), row("b")]);
    hears(&mut all, 0, &vault("v2", &[row("b")]), NOW);
    assert_eq!(subjects(&all), ["key b"]);
    // The memory of Approvals proves it as well.
    hears(
        &mut all,
        0,
        &answer(
            "v3",
            &[off("vault", json!({"read_at_ms": 1, "grants": []}))],
        ),
        NOW,
    );
    assert!(all_rows(&all).is_empty());
}

#[test]
fn a_row_that_became_unreadable_is_not_gone_and_does_not_hold_others() {
    let mut all = one_with(&[row("a"), row("b")]);
    hears(
        &mut all,
        0,
        &vault("v2", &[with(row("a"), json!({"holder": 1}))]),
        NOW + 1,
    );
    assert_eq!(
        subjects(&all),
        ["key a"],
        "b is gone, and a is only unreadable"
    );
    assert_eq!(only(&all).places[0].seen, Seen::NotSince(Some(NOW)));
    assert!(matches!(
        all.page().notes[..],
        [Note::RowsUnreadable { count: 1, .. }]
    ));
}

#[test]
fn a_service_without_permissions_that_is_gone_leaves_no_note() {
    let mut all = one_with(&[]);
    hears(&mut all, 0, &answer("v2", &[]), NOW);
    assert!(all.page().nothing);
}

#[test]
fn an_answer_that_makes_no_sense_is_as_good_as_none() {
    for body in [
        "",
        "[]",
        "null",
        "{}",
        r#"{"version":"v"}"#,
        r#"{"version":"v","modules":{}}"#,
        r#"{"version":"v","modules":[{"status":"ok","grants":[]}]}"#,
        r#"{"version":"v","modules":[7]}"#,
        r#"{"version":"v","modules":[{"module":"a","status":"ok","grants":[]},{"module":"a","status":"ok","grants":[]}]}"#,
        // Nobody asked about that version.
        r#"{"version":"another","unchanged":true}"#,
    ] {
        let mut all = one_with(&[row("a")]);
        let taken = hears(&mut all, 0, body.as_bytes(), NOW + HOUR);
        assert!(taken.unexpected.is_some() && !taken.list_changed, "{body}");
        assert_eq!(
            only(&all).places[0].seen,
            Seen::NotSince(Some(NOW)),
            "{body}"
        );
        assert!(
            matches!(all.page().notes[..], [Note::Silent { .. }]),
            "{body}"
        );
    }
}

#[test]
fn an_answer_may_stand_in_a_result_and_have_no_version() {
    let mut all = paired(1);
    let body = json!({"result": {"modules": [module("vault", &[row("a")])]}});
    let taken = hears(&mut all, 0, body.to_string().as_bytes(), NOW);
    assert_eq!(
        taken,
        Taken {
            list_changed: true,
            unexpected: None
        }
    );
    let ask = all.ask(&key(0)).unwrap();
    assert!(!ask.params.contains("since_version"));
}

#[test]
fn what_is_asked_for_names_the_version_that_is_there() {
    const FEATURES: &str = r#""clientFeatures":["email-scope","email-scope-replies","last-read-permissions","incomplete-permissions","permissions-sign","permissions-went-back","permissions-catalog-state"]"#;
    let mut all = paired(2);
    assert_eq!(all.ask(&key(0)).unwrap().params, format!("{{{FEATURES}}}"));
    hears(&mut all, 0, &vault("v1", &[]), NOW);
    assert_eq!(
        all.ask(&key(0)).unwrap().params,
        format!(r#"{{{FEATURES},"since_version":"v1"}}"#)
    );
    assert_eq!(all.ask(&key(1)).unwrap().params, format!("{{{FEATURES}}}"));
    assert_eq!(all.ask(&key(2)), None);
}

#[test]
fn an_answer_that_comes_late_changes_nothing() {
    let mut all = paired(1);
    let first = all.ask(&key(0)).unwrap();
    let second = all.ask(&key(0)).unwrap();
    let _ = all.heard(second.id, Came::Answer(&vault("v2", &[row("b")])), NOW);
    let taken = all.heard(first.id, Came::Answer(&vault("v1", &[row("a")])), NOW);
    assert_eq!(taken, Taken::default());
    assert_eq!(subjects(&all), ["key b"]);
    // Each reading ends once.
    let _ = all.heard(second.id, Came::NoAnswer, NOW);
    assert!(all.page().notes.is_empty());
}

#[test]
fn an_unpaired_computer_takes_its_rows_with_it() {
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v", &[row("a")]), NOW);
    hears(&mut all, 1, &vault("v", &[row("b")]), NOW);
    all.set_computers(vec![computer(1)]);
    assert_eq!(subjects(&all), ["key b"]);
    all.set_computers(vec![computer(0), computer(1)]);
    assert_eq!(subjects(&all), ["key b"], "paired again, it's a new one");
}

/// Whether something is missing or old depends on what stands on the page itself.
#[test]
fn an_unread_module_says_whether_its_older_rows_stand_on_the_page() {
    let older = |notes: &[Note]| match notes {
        [Note::ModuleUnread { has_older_rows, .. }] => *has_older_rows,
        other => panic!("{other:?}"),
    };
    let bo = HolderKey::Fonso("bo".into());
    let ada = HolderKey::Fonso("ada".into());
    for unread in [vec![status("vault", "unsupported")], Vec::new()] {
        let mut all = one_with(&[row("a")]);
        hears(&mut all, 0, &answer("v2", &unread), NOW + 1);
        assert!(older(&all.page().notes));
        assert!(older(&all.holder(&ada, NOW).notes));
        assert!(!older(&all.holder(&bo, NOW).notes), "it's Ada's row");
    }

    let mut all = paired(1);
    let unread = answer("v1", &[status("vault", "unsupported")]);
    hears(&mut all, 0, &unread, NOW);
    assert!(!older(&all.page().notes), "it was never read");
    assert!(!older(&all.holder(&ada, NOW).notes));

    // Neither another module of the computer nor the same module of another computer is what couldn't be read.
    let mut all = paired(2);
    let other = module("other", &[with(row("b"), json!({"module": "other"}))]);
    let body = answer("v1", &[status("vault", "unsupported"), other]);
    hears(&mut all, 0, &body, NOW);
    hears(&mut all, 1, &vault("v1", &[row("a")]), NOW);
    assert_eq!(all_rows(&all).len(), 2);
    assert!(!older(&all.page().notes));
}
