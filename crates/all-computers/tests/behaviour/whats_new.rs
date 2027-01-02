//! What's new, once for all computers.

use all_computers::{
    Brief, CountsThere, FromHere, Reach, Seen, Snapshot, Update, Which, line, updates,
    with_updates, words,
};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::computers::{self, Three, computer, off, on, part, read, report, with};

fn lines(updates: &[Update]) -> Vec<String> {
    let line = |update: &Update| {
        let others: Vec<_> = update
            .others
            .iter()
            .map(|one| format!("{} {}", one.name, one.version))
            .collect();
        format!(
            "{}: {} → {} ({})",
            update.name,
            update.from.as_deref().unwrap_or("?"),
            update.to,
            others.join(", ")
        )
    };
    updates.iter().map(line).collect()
}

fn one(parts: &[Value], rows: &[(&str, Option<&str>, &str)]) -> Snapshot {
    read(&with(
        computer(parts),
        json!({"updates": {"report": report(rows)}}),
    ))
}

#[test]
fn one_row_for_each_part_of_all_computers() {
    let three = Three::read();
    assert_eq!(
        lines(&updates(&three.seen())),
        [
            "CortexKit: 0.25.73 → 0.25.80 (Oak server 0.25.76, Willow 0.25.73)",
            "Alfonso: 0.5.99 → 0.5.101 (Willow 0.5.99)",
            "Agent Coordination: 0.1.18 → 0.1.22 (Oak server 0.1.20, Willow 0.1.18)",
            "Agent Foundational Toolkit: 0.86.0 → 0.88.0 (Oak server 0.87.0, Willow 0.86.0)",
            "AI Model Routing: 0.1.10 → 0.1.11 (Oak server 0.1.11, Willow 0.1.10)",
            "Connected Devices: 0.1.18 → 0.1.20 (Oak server 0.1.20, Willow 0.1.18)",
            "Credential Vault: 0.13.0 → 0.14.0 (Oak server 0.14.0, Willow 0.13.0)",
            "Magic Context: 1.0.0-alpha.9 → 1.0.0 (Oak server 1.0.0-alpha.12, Willow 1.0.0-alpha.9)",
            "Model Runner: 0.4.304 → 0.4.305 (Oak server 0.4.305, Willow 0.4.304)",
        ]
    );
}

#[test]
fn nobody_is_named_where_all_have_the_same() {
    let old = one(
        &[part("aft", "0.87.0")],
        &[("aft", Some("0.87.0"), "0.88.0")],
    );
    let all = [on("birch", &old), on("oak-server", &old)];
    assert_eq!(lines(&updates(&all)), ["The aft: 0.87.0 → 0.88.0 ()"]);

    // On a phone no computer is the one that the app runs on, so each of them has its name there.
    let new = one(&[part("aft", "0.88.0")], &[]);
    let all = [on("birch", &old), on("oak-server", &new)];
    assert_eq!(
        lines(&updates(&all)),
        ["The aft: 0.87.0 → 0.88.0 (Birch 0.87.0, Oak server 0.88.0)"]
    );
    let all = [
        on("birch", &old),
        Seen {
            here: true,
            ..on("oak-server", &new)
        },
    ];
    assert_eq!(
        lines(&updates(&all)),
        ["The aft: 0.87.0 → 0.88.0 (Birch 0.87.0)"]
    );
}

#[test]
fn a_part_that_only_waits_for_its_restart_has_the_new_version() {
    let waits = with(
        part("aft", "0.87.0"),
        json!({"installed_version": "0.88.0"}),
    );
    let (waits, old) = (
        one(&[waits], &[]),
        one(&[], &[("aft", Some("0.87.0"), "0.88.0")]),
    );
    let all = [on("birch", &waits), on("oak-server", &old)];
    assert_eq!(
        lines(&updates(&all)),
        ["The aft: 0.87.0 → 0.88.0 (Birch 0.88.0, Oak server 0.87.0)"]
    );
}

#[test]
fn a_version_that_only_an_old_report_knows_isnt_offered() {
    let now = one(&[], &[("aft", Some("0.86.0"), "0.88.0")]);
    let last = one(
        &[],
        &[("aft", Some("0.86.0"), "0.89.0"), ("basal", None, "0.1.8")],
    );
    let all = [on("birch", &now), off("willow", &last)];
    assert_eq!(
        lines(&updates(&all)),
        ["aft: 0.86.0 → 0.88.0 ()", "basal: ? → 0.1.8 ()"]
    );
}

#[test]
fn versions_that_cant_be_compared_are_still_named() {
    let odd = one(&[], &[("aft", Some("yesterday"), "0.88.0")]);
    let old = one(&[], &[("aft", Some("0.87.0"), "0.88.0")]);
    let all = [on("birch", &odd), on("oak-server", &old)];
    assert_eq!(
        lines(&updates(&all)),
        ["aft: 0.87.0 → 0.88.0 (Birch yesterday, Oak server 0.87.0)"]
    );
    assert_eq!(lines(&updates(&all[..1])), ["aft: yesterday → 0.88.0 ()"]);
}

#[test]
fn a_row_leads_to_its_notes() {
    let three = Three::read();
    let ids: Vec<_> = updates(&three.seen())
        .into_iter()
        .map(|update| update.which)
        .collect();
    assert_eq!(ids[..2], [Which::CortexKit, Which::Alfonso]);
    let ids: Vec<_> = ids.iter().take(3).map(Which::id).collect();
    assert_eq!(ids, ["core", "alfonso-desktop", "prefrontal"]);
}

#[test]
fn the_row_names_every_computer_that_has_updates() {
    let ids = |seen: &[Seen<'_>]| -> Vec<String> {
        let named = with_updates(seen).into_iter();
        named.map(|computer| computer.id).collect()
    };
    let three = Three::read();
    // Birch needs attention as well, and says only that in the list of computers. Willow is off.
    assert!(matches!(
        line(&three.seen()[2]),
        Some(Brief::NeedAttention(_))
    ));
    assert_eq!(ids(&three.seen()), ["birch", "oak-server", "willow"]);
    let names = with_updates(&three.seen());
    let sentence = words::for_computers(Language::English, &names).unwrap();
    assert_eq!(text(&sentence), "For Birch, Oak server and Willow");

    let some = read(&computers::with_updates());
    let none = read(&computer(&[part("a", "1.0.0")]));
    // Without the list of releases, no row means that nobody knows.
    let unknown =
        read(&json!({"schema": "ck.computer/v1", "updates": {"report": {"updates": []}}}));
    let silent = Seen {
        snapshot: None,
        ..on("silent", &some)
    };
    assert_eq!(
        ids(&[on("none", &none), on("unknown", &unknown), silent]),
        [""; 0]
    );
    for reach in [Reach::TooOld, Reach::Refused] {
        let hidden = Seen {
            reach,
            ..on("1", &some)
        };
        assert_eq!(ids(&[hidden]), [""; 0]);
    }
    // Whether an update can be started from here doesn't matter: it's there.
    let locked = Seen {
        updates_from_here: FromHere::SwitchedOff,
        counts_there: CountsThere::No,
        main: true,
        ..on("z", &some)
    };
    assert_eq!(ids(&[off("a", &some), locked]), ["z", "a"]);
}
