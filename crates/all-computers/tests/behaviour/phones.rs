//! The rows of a phone, and the line on a Fonso's page.

use all_computers::{
    Below, Brief, ComputerName, Group, Line, PartRow, Parts, Reach, Seen, Snapshot, Which,
    home_lags, line, parts, table, updates, words,
};
use serde_json::json;

use crate::computers::{Three, YESTERDAY, computer, off, on, part, read, with, with_updates};

/// The three computers as a phone sees them: none of them is the one that the app runs on.
fn on_a_phone(three: &Three) -> [Seen<'_>; 3] {
    three.seen().map(|seen| Seen {
        here: false,
        ..seen
    })
}

fn rows(parts: &Parts) -> Vec<String> {
    parts
        .rows
        .iter()
        .map(|row| {
            let mark = if row.cell.attention { "! " } else { "" };
            let newest = row.newest.as_ref().map(|newest| format!(" < {newest}"));
            format!("{mark}{}{}", row.name, newest.unwrap_or_default())
        })
        .collect()
}

fn older(count: u32, than_on: Option<(&str, &str)>) -> Option<Below> {
    let than_on = than_on.map(|(id, name)| ComputerName {
        id: id.into(),
        name: name.into(),
    });
    Some(Below::Older { count, than_on })
}

#[test]
fn only_the_most_important_stands_in_the_list_of_computers() {
    let three = Three::read();
    let [willow, oak, birch] = on_a_phone(&three);
    // Birch has two updates as well.
    assert_eq!(line(&birch), Some(Brief::NeedAttention(1)));
    assert_eq!(line(&oak), Some(Brief::Updates(4)));
    assert_eq!(line(&willow), None);

    let quiet = read(&computer(&[part("a", "1.0.0")]));
    assert_eq!(line(&on("1", &quiet)), None);
    let waiting = read(&with_updates());
    for reach in [Reach::TooOld, Reach::Refused, Reach::Off { since_ms: None }] {
        assert_eq!(
            line(&Seen {
                reach,
                ..on("1", &waiting)
            }),
            None
        );
    }
    assert_eq!(
        line(&Seen {
            snapshot: None,
            ..on("1", &waiting)
        }),
        None
    );
}

#[test]
fn the_parts_of_one_computer() {
    let three = Three::read();
    let all = on_a_phone(&three);

    let birch = parts(&all, "birch");
    assert_eq!(birch.version.as_deref(), Some("0.25.79"));
    assert_eq!(birch.below, Some(Below::NeedAttention(1)));
    let first: Vec<_> = rows(&birch).into_iter().take(3).collect();
    assert_eq!(
        first,
        ["! Backup and Restore", "CortexKit", "Agent Coordination"]
    );
    let says = birch.rows[0].cell.says.as_ref().map(|says| says.text());
    assert_eq!(says, Some("The backup disk can’t be reached."));

    let oak = parts(&all, "oak-server");
    assert_eq!(oak.line, Line::Healthy);
    assert_eq!(oak.below, older(5, Some(("birch", "Birch"))));
    let older_ones = oak.rows.iter().filter(|row| row.group() == Group::Older);
    assert_eq!(older_ones.count(), 5);
    assert_eq!(words::part_name(&Which::CortexKit), "CortexKit");
    assert_eq!(
        rows(&oak),
        [
            "CortexKit < 0.25.79",
            "Agent Coordination < 0.1.21",
            "Agent Foundational Toolkit < 0.88.0",
            "Magic Context < 1.0.0",
            "Service Connections < 0.1.6",
            "AI Model Routing",
            "Automations",
            "Backup and Restore",
            "Connected Devices",
            "Credential Vault",
            "MCP Gateway",
            "Model Runner",
        ]
    );
}

#[test]
fn one_that_is_off_has_what_was_known_last() {
    let three = Three::read();
    let willow = parts(&on_a_phone(&three), "willow");
    let since_ms = Some(YESTERDAY);
    assert_eq!(willow.line, Line::Off { since_ms });
    assert_eq!(willow.version.as_deref(), Some("0.25.73"));
    // Backup and Restore stood still when Willow was there last.
    assert!(
        willow
            .rows
            .iter()
            .all(|row| !row.cell.attention && row.cell.says.is_none())
    );
    assert_eq!(willow.below, older(9, Some(("birch", "Birch"))));
    assert_eq!(rows(&willow)[0], "CortexKit < 0.25.79");
}

#[test]
fn several_computers_can_have_the_newest_versions() {
    let has = |a: &str, b: &str| read(&computer(&[part("a", a), part("b", b)]));
    let (old, one, other) = (
        has("1.0.0", "1.0.0"),
        has("2.0.0", "1.0.0"),
        has("1.0.0", "2.0.0"),
    );
    let both = has("2.0.0", "2.0.0");
    let below = |all: &[Seen<'_>]| parts(all, "1").below;
    assert_eq!(
        below(&[on("1", &old), on("2", &one)]),
        older(1, Some(("2", "2")))
    );
    assert_eq!(
        below(&[on("1", &old), on("2", &one), on("3", &other)]),
        older(2, None)
    );
    let all = [
        on("1", &old),
        on("2", &one),
        on("3", &other),
        on("4", &both),
    ];
    assert_eq!(below(&all), older(2, Some(("4", "4"))));
    // A computer that's off has the newest of both, and nobody counts as behind because of it.
    assert_eq!(below(&[on("1", &old), off("2", &both)]), None);
    assert_eq!(below(&[on("1", &both), on("2", &old)]), None);
}

#[test]
fn a_computer_that_isnt_there_has_no_parts() {
    let snapshot = read(&computer(&[part("a", "1.0.0")]));
    let nothing =
        |parts: Parts| parts.version.is_none() && parts.below.is_none() && parts.rows.is_empty();
    assert!(nothing(parts(&[on("1", &snapshot)], "2")));
    for reach in [Reach::TooOld, Reach::Refused] {
        assert!(nothing(parts(
            &[Seen {
                reach,
                ..on("1", &snapshot)
            }],
            "1"
        )));
    }
}

#[test]
fn cortexkit_stands_first_in_its_group() {
    let ill = with(part("z", "1.0.0"), json!({"health": "failing"}));
    let snapshot = read(&computer(&[part("a", "1.0.0"), ill]));
    let shown = parts(&[on("1", &snapshot)], "1");
    assert_eq!(rows(&shown), ["! The z", "CortexKit", "The a"]);
    let groups: Vec<Group> = shown.rows.iter().map(PartRow::group).collect();
    assert_eq!(groups, [Group::NeedsAttention, Group::Other, Group::Other]);
    assert_eq!(shown.rows[1].which, Which::CortexKit);
}

#[test]
fn the_table_and_the_phone_have_the_same_cells() {
    let three = Three::read();
    let all = on_a_phone(&three);
    let table = table(&all);
    for (at, column) in table.columns.iter().enumerate() {
        for row in parts(&all, &column.id).rows {
            let same = table
                .rows
                .iter()
                .find(|one| one.which == row.which)
                .unwrap();
            assert_eq!((&same.name, &same.cells[at]), (&row.name, &row.cell));
        }
    }
    // On a phone all three are named, this one too.
    assert_eq!(updates(&all)[0].others.len(), 3);
}

#[test]
fn a_fonso_lives_on_a_computer_that_is_behind() {
    let has = |version: &str| read(&computer(&[part("a", version)]));
    let (old, new, odd): (Snapshot, _, _) =
        (has("1.0.0-alpha.9"), has("1.0.0-alpha.12"), has("new"));
    let lag = Some(("1.0.0-alpha.9".to_owned(), "1.0.0-alpha.12".to_owned()));
    assert_eq!(home_lags(&[on("1", &old), on("2", &new)], "1", "a"), lag);
    assert_eq!(home_lags(&[on("1", &old), on("2", &new)], "2", "a"), None);
    assert_eq!(home_lags(&[on("1", &old), on("2", &new)], "3", "a"), None);
    assert_eq!(home_lags(&[on("1", &old), on("2", &new)], "1", "b"), None);
    assert_eq!(home_lags(&[on("1", &old), off("2", &new)], "1", "a"), None);
    assert_eq!(home_lags(&[off("1", &old), on("2", &new)], "1", "a"), None);
    assert_eq!(home_lags(&[on("1", &odd), on("2", &new)], "1", "a"), None);
    assert_eq!(home_lags(&[on("1", &old), on("2", &odd)], "1", "a"), None);
    for reach in [Reach::TooOld, Reach::Refused] {
        let home = Seen {
            reach,
            ..on("1", &old)
        };
        assert_eq!(home_lags(&[home, on("2", &new)], "1", "a"), None);
    }
    let three = Three::read();
    let lag = Some(("0.25.76".to_owned(), "0.25.79".to_owned()));
    assert_eq!(home_lags(&three.seen(), "oak-server", "core"), lag);
}

#[test]
fn an_older_part_names_the_computer_that_has_the_newest_one() {
    let has = |version: &str| read(&computer(&[part("a", version)]));
    let (old, new) = (has("1.0.0"), has("2.0.0"));
    let newest_on = |all: &[Seen<'_>]| {
        let rows = parts(all, "1").rows;
        let row = rows.iter().find(|row| row.which.id() == "a").unwrap();
        row.newest_on.as_ref().map(|one| one.id.clone())
    };
    let main = Seen {
        main: true,
        ..on("3", &new)
    };
    assert_eq!(newest_on(&[on("1", &old), on("2", &new)]), Some("2".into()));
    // The main computer stands before the others.
    assert_eq!(
        newest_on(&[on("1", &old), on("2", &new), main]),
        Some("3".into())
    );
    assert_eq!(newest_on(&[on("1", &old), off("2", &new)]), None);
    assert_eq!(newest_on(&[on("1", &new), on("2", &new)]), None);
}
