//! The page with all computers side by side.

use all_computers::{Cell, Line, Reach, Seen, Shows, Standing, Table, Which, table};
use serde_json::{Value, json};

use crate::computers::{Three, YESTERDAY, computer, off, on, part, read, with};

fn cells<'a>(table: &'a Table, name: &str) -> &'a [Cell] {
    let row = table.rows.iter().find(|row| row.name == name);
    &row.unwrap_or_else(|| panic!("no row {name}")).cells
}

fn standings(table: &Table, name: &str) -> Vec<Standing> {
    cells(table, name)
        .iter()
        .map(|cell| cell.standing)
        .collect()
}

fn shown(table: &Table, name: &str) -> Vec<String> {
    let says = |cell: &Cell| match &cell.shows {
        Shows::Version(version) => version.clone(),
        Shows::With(parts) => format!("with {}", parts.join(", ")),
        other => format!("{other:?}"),
    };
    cells(table, name).iter().map(says).collect()
}

/// The line of one connected computer with these parts.
fn line(parts: &[Value]) -> Line {
    let snapshot = read(&computer(parts));
    table(&[on("birch", &snapshot)]).columns[0].line
}

#[test]
fn three_computers_stand_side_by_side() {
    use Standing::{Behind, Missing, Newest, NotCompared};
    let three = Three::read();
    let table = table(&three.seen());

    let heads: Vec<_> = table
        .columns
        .iter()
        .map(|column| (&*column.name, column.version.as_deref(), column.line))
        .collect();
    let since_ms = Some(YESTERDAY);
    assert_eq!(
        heads,
        [
            ("Birch", Some("0.25.79"), Line::NeedAttention(1)),
            ("Oak server", Some("0.25.76"), Line::Healthy),
            ("Willow", Some("0.25.73"), Line::Off { since_ms }),
        ]
    );
    let rows: Vec<_> = table.rows.iter().map(|row| &*row.name).collect();
    assert_eq!(
        rows,
        [
            "CortexKit",
            "Agent Coordination",
            "Agent Foundational Toolkit",
            "AI Model Routing",
            "Automations",
            "Backup and Restore",
            "Browser and Computer Use",
            "Connected Devices",
            "Credential Vault",
            "Magic Context",
            "MCP Gateway",
            "Model Runner",
            "Service Connections",
        ]
    );
    assert_eq!(standings(&table, "CortexKit"), [Newest, Behind, Behind]);
    assert_eq!(standings(&table, "Automations"), [Newest; 3]);
    // Not installed on Oak server.
    assert_eq!(
        standings(&table, "Browser and Computer Use"),
        [Newest, Missing, Newest]
    );
    // Two alphas before the finished version.
    assert_eq!(
        shown(&table, "Magic Context"),
        ["1.0.0", "1.0.0-alpha.12", "1.0.0-alpha.9"]
    );
    assert_eq!(standings(&table, "Magic Context"), [Newest, Behind, Behind]);
    // On Oak server 0.1.6 is installed, and 0.1.5 still runs.
    assert_eq!(
        shown(&table, "Service Connections"),
        ["0.1.6", "0.1.5", "0.1.5"]
    );
    assert_eq!(
        standings(&table, "Service Connections"),
        [Newest, Behind, Behind]
    );
    assert_eq!(
        shown(&table, "MCP Gateway"),
        ["with Service Connections"; 3]
    );
    assert_eq!(standings(&table, "MCP Gateway"), [NotCompared; 3]);

    // The same part stands still on Willow, too, and that was yesterday.
    let backup = cells(&table, "Backup and Restore");
    assert_eq!(
        backup.iter().map(|cell| cell.attention).collect::<Vec<_>>(),
        [true, false, false]
    );
    let says = backup[0].says.as_ref().map(|says| says.text());
    assert_eq!(says, Some("The backup disk can’t be reached."));
    assert!(backup[0].not_running);
    assert_eq!(backup[2].says, None);
}

#[test]
fn the_main_computer_stands_after_this_one_and_the_rest_by_name() {
    let snapshot = read(&computer(&[]));
    let named = |id, name| Seen {
        name,
        ..on(id, &snapshot)
    };
    let all = [
        named("5", "willow"),
        named("4", "Ulme"),
        named("3", "Übersee"),
        Seen {
            main: true,
            ..named("2", "Zelkova")
        },
        Seen {
            here: true,
            ..named("1", "Yew")
        },
        named("0", "willow"),
    ];
    let ids: Vec<_> = table(&all)
        .columns
        .into_iter()
        .map(|column| column.id)
        .collect();
    assert_eq!(ids, ["1", "2", "3", "4", "0", "5"]);
}

#[test]
fn what_needs_attention() {
    let changed = |other: Value| line(&[part("a", "1.0.0"), with(part("b", "1.0.0"), other)]);
    for other in [
        json!({"state": "failed"}),
        json!({"state": "failed", "next_retry_at_ms": 1_798_816_600_000_i64}),
        json!({"state": "stopped"}),
        json!({"state": "stopped", "stopped": {"code": "ended"}}),
        json!({"state": "stopped", "stopped": {"code": "a code from tomorrow"}}),
        json!({"state": "disabled"}),
        json!({"state": "unresponsive"}),
        json!({"health": "degraded"}),
        json!({"health": "failing"}),
        json!({"health": "unresponsive", "live": false}),
    ] {
        assert_eq!(changed(other.clone()), Line::NeedAttention(1), "{other}");
    }
    // Switched off, it doesn't have to run.
    for other in [
        json!({"enabled": false, "state": "disabled", "health": "unknown", "live": false}),
        json!({"enabled": false, "state": "failed", "health": "failing"}),
    ] {
        assert_eq!(changed(other.clone()), Line::Healthy, "{other}");
    }
    // It's never asked about its health, so running is all that it has to do.
    for other in [
        json!({"health": "not_reported"}),
        json!({"health": "not_reported", "live": false}),
    ] {
        assert_eq!(changed(other.clone()), Line::Healthy, "{other}");
    }
    let silent = json!({"health": "not_reported", "state": "failed"});
    assert_eq!(changed(silent), Line::NeedAttention(1));
    // These go on by themselves, and aren't well yet.
    for other in [
        json!({"state": "starting", "health": "unknown"}),
        json!({"state": "starting", "health": "failing"}),
        json!({"state": "restarting", "health": "ok"}),
        json!({"state": "draining", "accepting_drain": true}),
        json!({"state": "restoring"}),
        json!({"state": "stopped", "stopped": {"code": "updating"}}),
        json!({"state": "stopped", "stopped": {"code": "start_waits"}}),
        json!({"state": "stopped", "waits_for_previous": true}),
    ] {
        assert_eq!(changed(other.clone()), Line::Unclear, "{other}");
    }
    let broken = with(part("b", "1.0.0"), json!({"state": "failed"}));
    let ill = with(part("c", "1.0.0"), json!({"health": "degraded"}));
    assert_eq!(
        line(&[broken, ill, part("d", "1.0.0")]),
        Line::NeedAttention(2)
    );
}

#[test]
fn something_unknown_is_neither_good_nor_bad() {
    for other in [
        json!({"state": "dreaming"}),
        json!({"state": 7}),
        json!({"state": null}),
        json!({"health": "unknown"}),
        json!({"health": "splendid"}),
        json!({"health": {"status": "ok"}}),
        json!({"health": null}),
        json!({"enabled": "yes"}),
        json!({"enabled": null, "state": "failed"}),
        // It was well before, and now it isn't there.
        json!({"live": false}),
    ] {
        let one = with(part("b", "1.0.0"), other.clone());
        assert_eq!(
            line(&[part("a", "1.0.0"), one.clone()]),
            Line::Unclear,
            "{other}"
        );
        let broken = with(part("c", "1.0.0"), json!({"state": "failed"}));
        assert_eq!(line(&[one, broken]), Line::NeedAttention(1), "{other}");
    }
    // A part without an id, and two entries for the same one.
    assert_eq!(
        line(&[part("a", "1.0.0"), json!({"state": "running"})]),
        Line::Unclear
    );
    assert_eq!(
        line(&[part("a", "1.0.0"), part("a", "1.0.0")]),
        Line::Unclear
    );
    for list in [json!(null), json!({}), json!("none")] {
        let snapshot = read(&with(computer(&[]), json!({"parts": list})));
        assert_eq!(
            table(&[on("birch", &snapshot)]).columns[0].line,
            Line::Unclear
        );
    }
}

#[test]
fn a_part_that_only_one_computer_has() {
    let (one, other) = (read(&computer(&[part("a", "1.0.0")])), read(&computer(&[])));
    let table = table(&[on("birch", &one), on("oak-server", &other)]);
    assert_eq!(
        standings(&table, "The a"),
        [Standing::Newest, Standing::Missing]
    );
    assert_eq!(shown(&table, "The a"), ["1.0.0", "Missing"]);
}

#[test]
fn a_part_isnt_missing_where_the_list_has_a_hole() {
    let one = read(&computer(&[part("a", "1.0.0")]));
    let other = read(&computer(&[json!({"module_id": 7})]));
    let table = table(&[on("birch", &one), on("oak-server", &other)]);
    assert_eq!(
        standings(&table, "The a"),
        [Standing::Newest, Standing::Unknown]
    );
}

#[test]
fn only_a_connected_computer_makes_another_one_old() {
    use Standing::{Behind, Newest, Unknown};
    let [old, new, newer, odd] = ["1.0.0-beta.1", "1.0.0", "1.1.0", "the newest"]
        .map(|version| read(&computer(&[part("a", version)])));
    let standings = |all: &[Seen<'_>]| standings(&table(all), "The a");
    assert_eq!(standings(&[on("1", &new), on("2", &new)]), [Newest, Newest]);
    assert_eq!(standings(&[on("1", &old), on("2", &new)]), [Behind, Newest]);
    // The one that's off has a newer version than all others.
    assert_eq!(
        standings(&[on("1", &new), off("2", &newer)]),
        [Newest, Newest]
    );
    assert_eq!(
        standings(&[off("1", &old), off("2", &newer)]),
        [Newest, Newest]
    );
    assert_eq!(
        standings(&[off("1", &old), on("2", &new)]),
        [Behind, Newest]
    );
    assert_eq!(
        standings(&[on("1", &odd), on("2", &new)]),
        [Unknown, Newest]
    );
    // Build metadata doesn't make a version newer.
    let built = read(&computer(&[part("a", "1.0.0+9")]));
    assert_eq!(
        standings(&[on("1", &built), on("2", &new)]),
        [Newest, Newest]
    );
}

#[test]
fn a_computer_that_says_nothing_has_empty_cells() {
    let snapshot = read(&computer(&[part("a", "1.0.0")]));
    let silent = |id, reach| Seen {
        reach,
        snapshot: None,
        ..on(id, &snapshot)
    };
    let all = [
        on("0", &snapshot),
        silent("1", Reach::TooOld),
        silent("2", Reach::Refused),
        silent("3", Reach::Connected),
        silent("4", Reach::Off { since_ms: None }),
        // What it said before doesn't count any more.
        Seen {
            reach: Reach::Refused,
            ..on("5", &snapshot)
        },
    ];
    let table = table(&all);
    let lines: Vec<_> = table.columns.iter().map(|column| column.line).collect();
    assert_eq!(
        lines,
        [
            Line::Healthy,
            Line::TooOld,
            Line::Refused,
            Line::Unread,
            Line::Off { since_ms: None },
            Line::Refused,
        ]
    );
    for row in &table.rows {
        for (cell, column) in row.cells.iter().zip(&table.columns).skip(1) {
            assert_eq!(
                (&cell.shows, cell.standing),
                (&Shows::Nothing, Standing::Unknown)
            );
            assert_eq!(column.version, None);
        }
    }
}

#[test]
fn a_part_has_one_row_and_the_name_from_its_newest_version() {
    let named = |version, name: Value| {
        let part = with(part("a", version), json!({"name": name}));
        read(&computer(&[part]))
    };
    let old = named("1.0.0", json!("Old name"));
    let new = named("1.1.0", json!("New name"));
    let nameless = named("1.2.0", json!("\u{200b}"));
    let last = named("2.0.0", json!("Last name"));
    let called = |all: &[Seen<'_>]| {
        let mut table = table(all);
        assert_eq!(table.rows.len(), 2);
        let row = table.rows.remove(1);
        assert_eq!(row.which, Which::Part("a".into()));
        row.name
    };
    assert_eq!(
        called(&[on("1", &old), on("2", &new), on("3", &nameless)]),
        "New name"
    );
    // Only if no connected computer has a name for it, one that's off is asked.
    assert_eq!(called(&[on("1", &old), off("2", &last)]), "Old name");
    assert_eq!(called(&[on("1", &nameless), off("2", &last)]), "Last name");
    assert_eq!(called(&[on("1", &nameless)]), "a");
}

#[test]
fn a_part_that_comes_with_others_names_them() {
    let along = |with_what: Value| {
        let one = json!({"module_id": "x", "state": "running", "enabled": true, "health": "ok", "comes_with": with_what});
        let snapshot = read(&computer(&[part("a", "1.0.0"), part("b", "1.0.0"), one]));
        shown(&table(&[on("1", &snapshot)]), "x").remove(0)
    };
    assert_eq!(along(json!("a")), "with The a");
    assert_eq!(along(json!(["a", "b"])), "with The a, The b");
    assert_eq!(along(json!(["core"])), "with CortexKit");
    assert_eq!(along(json!(["not-here"])), "with not-here");
    for nothing in [json!(null), json!([]), json!(7), json!([7]), json!("")] {
        assert_eq!(along(nothing), "Unknown");
    }
}
