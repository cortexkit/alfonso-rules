//! What a person sees after a tap, and what a yes would then allow.

use std::collections::BTreeSet;

use tick_list::{Change, Mark, Row, Shown, Tapped, TickList};

fn within(id: &str, whole: &str) -> Row {
    Row {
        within: Some(whole.into()),
        ..Row::new(id)
    }
}

fn stays_out(id: &str, whole: &str) -> Row {
    Row {
        stays_out: true,
        ..within(id, whole)
    }
}

/// Two mail accounts, and one mailbox that belongs to none.
fn mail() -> Vec<Row> {
    vec![
        Row::new("icloud"),
        within("icloud-inbox", "icloud"),
        within("icloud-archive", "icloud"),
        stays_out("icloud-junk", "icloud"),
        Row::new("google"),
        within("google-inbox", "google"),
        within("google-receipts", "google"),
        Row::new("local"),
    ]
}

fn list(max: u64) -> TickList {
    TickList::new(mail(), max)
}

fn after(list: &TickList, ticked: &[&str], id: &str) -> Vec<String> {
    match list.tap(ticked.iter().copied(), id) {
        Tapped::Changed(change) => change.ticked,
        other => panic!("{id} on {ticked:?}: {other:?}"),
    }
}

fn marks(list: &TickList, ticked: &[&str]) -> Vec<Mark> {
    list.shown(ticked.iter().copied())
        .iter()
        .map(|row| row.mark)
        .collect()
}

#[test]
fn an_account_stands_for_everything_in_it_but_junk() {
    use Mark::{Off, On, Through};
    let list = list(64);
    assert_eq!(after(&list, &[], "icloud"), ["icloud"]);
    assert_eq!(
        marks(&list, &["icloud"]),
        [On, Through, Through, Off, Off, Off, Off, Off]
    );
    assert_eq!(
        after(&list, &["icloud"], "icloud-junk"),
        ["icloud", "icloud-junk"]
    );
}

#[test]
fn ticking_the_account_takes_the_place_of_its_mailboxes_and_keeps_junk() {
    let ticked = ["icloud-inbox", "icloud-junk", "google-inbox"];
    assert_eq!(
        after(&list(64), &ticked, "icloud"),
        ["icloud", "icloud-junk", "google-inbox"]
    );
}

#[test]
fn taking_the_account_away_leaves_nothing_of_it_behind() {
    let list = list(64);
    assert_eq!(
        after(&list, &["icloud", "icloud-junk", "local"], "icloud"),
        ["local"]
    );
}

#[test]
fn one_mailbox_taken_out_leaves_exactly_the_others() {
    let answer = list(64).tap(["icloud", "icloud-junk"], "icloud-inbox");
    assert_eq!(
        answer,
        Tapped::Changed(Change {
            ticked: vec!["icloud-archive".into(), "icloud-junk".into()],
            no_longer_follows: Some("icloud".into()),
        })
    );
}

#[test]
fn all_mailboxes_one_by_one_are_not_the_account() {
    let list = list(64);
    let ticked = ["google-inbox", "google-receipts"];
    assert_eq!(marks(&list, &ticked)[4], Mark::Partly);
    assert_eq!(list.settled(ticked), ticked);
}

#[test]
fn a_covered_mailbox_that_comes_along_is_not_sent() {
    // An app without the layers can send both, and a card can begin with both.
    let list = list(64);
    let ticked = [
        "local",
        "icloud-inbox",
        "icloud",
        "icloud-junk",
        "gone",
        "local",
    ];
    assert_eq!(list.settled(ticked), ["icloud", "icloud-junk", "local"]);
}

#[test]
fn too_many_are_refused_and_never_cut() {
    let list = list(2);
    assert_eq!(
        list.tap(["icloud", "local"], "google"),
        Tapped::TooMany { needs: 3 }
    );
    // Two mailboxes instead of one account, beside the account that's ticked already.
    let mut rows = mail();
    rows.insert(3, within("icloud-sent", "icloud"));
    let longer = TickList::new(rows, 2);
    assert_eq!(
        longer.tap(["icloud", "google"], "icloud-inbox"),
        Tapped::TooMany { needs: 3 }
    );
    let shown = longer.shown(["icloud", "google"]);
    assert!(!shown[1].can_change && shown[0].can_change && !shown[8].can_change);
    // The account needs fewer ids than its mailboxes, so it can still be ticked.
    assert_eq!(
        after(&list, &["icloud-inbox", "icloud-archive"], "icloud"),
        ["icloud"]
    );
}

#[test]
fn where_one_can_be_ticked_it_takes_the_place_of_the_other() {
    let list = list(1);
    assert_eq!(after(&list, &["icloud-inbox"], "google"), ["google"]);
    assert_eq!(after(&list, &["google"], "google"), Vec::<String>::new());
    assert_eq!(self::list(0).tap([], "icloud"), Tapped::Nothing);
}

/// Its mark says that it's ticked, so a tap takes it out. It must never become the only one that is left.
#[test]
fn where_one_can_be_ticked_a_covered_mailbox_is_still_taken_out() {
    let list = list(1);
    assert_eq!(
        after(&list, &["icloud"], "icloud-inbox"),
        ["icloud-archive"]
    );
    let mut rows = mail();
    rows.insert(3, within("icloud-notes", "icloud"));
    let three = TickList::new(rows, 1);
    assert_eq!(
        three.tap(["icloud"], "icloud-inbox"),
        Tapped::TooMany { needs: 2 }
    );
}

#[test]
fn all_chats_is_never_ticked_beside_a_chat() {
    let everything = Row {
        stands_alone: true,
        ..Row::new("all")
    };
    let list = TickList::new(vec![everything, Row::new("ada"), Row::new("robin")], 64);
    assert_eq!(after(&list, &["ada", "robin"], "all"), ["all"]);
    assert_eq!(after(&list, &["all"], "ada"), ["ada"]);
}

#[test]
fn layers_that_make_no_sense_count_as_a_flat_list() {
    let broken = [
        vec![within("inbox", "icloud"), Row::new("icloud")],
        vec![
            Row::new("icloud"),
            Row::new("google"),
            within("inbox", "icloud"),
        ],
        vec![
            Row::new("icloud"),
            within("google", "icloud"),
            within("inbox", "google"),
        ],
        vec![Row::new("icloud"), within("inbox", "gone")],
        vec![
            Row::new("icloud"),
            within("inbox", "icloud"),
            within("inbox", "icloud"),
        ],
        vec![
            Row::new("icloud"),
            within("inbox", "icloud"),
            Row {
                stays_out: true,
                ..Row::new("junk")
            },
        ],
    ];
    for rows in broken {
        let list = TickList::new(rows.clone(), 64);
        assert!(!list.has_layers(), "{rows:?}");
        assert_eq!(
            list.rows().map(|(id, _)| id).collect::<Vec<_>>(),
            rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>()
        );
        assert_eq!(
            after(&list, &["icloud"], "inbox").len(),
            2,
            "each for itself: {rows:?}"
        );
    }
    assert!(list(64).has_layers());
    assert_eq!(list(64).tap([], "gone"), Tapped::Nothing);
}

/// The mailboxes that a Fonso could read with these ticks: worked out here from the contract alone, not with the crate.
fn readable(rows: &[Row], ticked: &BTreeSet<String>) -> BTreeSet<String> {
    (rows.iter())
        .filter(|row| {
            ticked.contains(&row.id)
                || (!row.stays_out
                    && row
                        .within
                        .as_ref()
                        .is_some_and(|whole| ticked.contains(whole)))
        })
        .map(|row| row.id.clone())
        .collect()
}

/// Every tick set, and every tap on it: what the list shows is what a Fonso could read, and a tap changes only the row tapped and
/// what lies in it.
#[test]
fn a_tap_changes_what_it_says_and_nothing_else() {
    let rows = mail();
    let list = TickList::new(rows.clone(), 64);
    for bits in 0..1_u32 << rows.len() {
        let picked = (rows.iter().enumerate())
            .filter(|(place, _)| bits >> place & 1 == 1)
            .map(|(_, row)| row.id.as_str());
        let before = list.settled(picked);
        let ticked = || before.iter().map(String::as_str);
        let could = readable(&rows, &before.iter().cloned().collect());
        let shown = list.shown(ticked());
        for (row, Shown { mark, can_change }) in rows.iter().zip(shown) {
            assert_eq!(
                matches!(mark, Mark::On | Mark::Through),
                could.contains(&row.id),
                "{} in {before:?}",
                row.id
            );
            assert!(can_change);
            let Tapped::Changed(change) = list.tap(ticked(), &row.id) else {
                panic!("{} in {before:?}", row.id)
            };
            assert_eq!(
                list.settled(change.ticked.iter().map(String::as_str)),
                change.ticked
            );
            let can = readable(&rows, &change.ticked.iter().cloned().collect());
            assert_ne!(
                can.contains(&row.id),
                could.contains(&row.id),
                "a tap turns the row over"
            );
            for other in rows.iter().filter(|other| other.id != row.id) {
                let is_its_own = other.within.as_ref() == Some(&row.id)
                    || row.within.as_ref() == Some(&other.id);
                assert!(
                    is_its_own || can.contains(&other.id) == could.contains(&other.id),
                    "{} changed {}",
                    row.id,
                    other.id
                );
            }
            // A tick that says "all of it, also later" never comes from a tap on a mailbox.
            if let Some(whole) = &row.within {
                assert!(!can.contains(whole) || could.contains(whole));
            }
        }
    }
}
