//! What is wrong with a part, in the person's language or in the computer's own English.

use all_computers::{Cell, Line, Reach, Seen, Standing, line, parts, table, words};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::computers::{computer, off, on, part, read, with};

const ENGLISH: &str = "The backup disk is full.";

/// Backup and Restore with these causes.
fn ill(causes: &Value) -> Value {
    with(
        part("engram", "1.0.0"),
        json!({"name": "Backup and Restore", "health": "degraded", "health_line": ENGLISH, "causes": causes}),
    )
}

fn no_room() -> Value {
    json!({"code": "not_enough_disk_space", "group": "disk"})
}

/// The sentence in German, or the computer's English behind a star.
fn said(cell: &Cell) -> Option<String> {
    Some(match words::says(Language::German, cell)? {
        words::Says::Ours(sentence) => text(&sentence),
        words::Says::Served(served) => format!("* {}", served.text()),
    })
}

/// What stands beside Backup and Restore if it sends these causes, on a phone and in the table.
fn says(causes: &Value) -> String {
    let snapshot = read(&computer(&[ill(causes)]));
    let all = [on("studio", &snapshot)];
    let row = parts(&all, "studio").rows.swap_remove(0);
    assert_eq!(row.cell, table(&all).rows[1].cells[0]);
    assert!(row.cell.attention);
    said(&row.cell).unwrap()
}

fn english() -> String {
    format!("* {ENGLISH}")
}

#[test]
fn the_first_cause_with_words_says_it() {
    let ours = says(&json!([no_room()]));
    assert_eq!(ours, OURS);
    let unknown = json!({"code": "from_next_year", "group": "disk"});
    let other = json!({"code": "network_metered", "group": "settings"});
    assert_eq!(says(&json!([unknown, no_room(), other])), ours);
    assert_ne!(says(&json!([other, no_room()])), ours);
    // The general sentence of a group says less than the computer does.
    assert_eq!(says(&json!([unknown])), english());
    for none in [json!([]), json!(null), json!("disk"), json!({"code": "x"})] {
        assert_eq!(says(&none), english(), "{none}");
    }
}

#[test]
fn a_broken_cause_never_hides_the_english_sentence() {
    for broken in [
        json!(7),
        json!(null),
        json!({}),
        json!({"code": "not_enough_disk_space"}),
        json!({"code": 7, "group": "disk"}),
        // A value of another form than the words need.
        json!({"code": "not_enough_disk_space", "group": "disk", "values": {"free": "much"}}),
        // Whose cause it is can't be read, so it isn't taken for one of this part.
        json!({"code": "not_enough_disk_space", "group": "disk", "module": 7}),
        json!({"code": "not_enough_disk_space", "group": "disk", "new": "x".repeat(16 * 1024)}),
    ] {
        assert_eq!(says(&json!([broken])), english(), "{broken}");
        assert_eq!(says(&json!([broken, no_room()])), OURS, "{broken}");
    }
    let many: serde_json::Map<String, Value> =
        (0..17).map(|n| (format!("v{n}"), json!(n))).collect();
    let crowded = json!({"code": "not_enough_disk_space", "group": "disk", "values": many});
    assert_eq!(says(&json!([crowded])), english());
    // Only the first eight are read.
    let unknown = json!({"code": "from_next_year", "group": "disk"});
    let mut list = vec![unknown; 8];
    list.push(no_room());
    assert_eq!(says(&json!(list)), english());
    assert_eq!(says(&json!(list[1..])), OURS);

    let twice = r#"{"schema": "ck.computer/v1", "parts": [{"module_id": "engram", "health_line": "x", "causes": [
        {"code": "from_next_year", "code": "not_enough_disk_space", "group": "disk"}]}]}"#;
    let snapshot = all_computers::Snapshot::read(twice.as_bytes()).unwrap();
    let all = [on("studio", &snapshot)];
    assert_eq!(said(&table(&all).rows[1].cells[0]).unwrap(), "* x");
}

#[test]
fn a_cause_of_another_part_isnt_this_ones() {
    let of = |module: &str| with(no_room(), json!({"module": module}));
    assert_eq!(says(&json!([of("engram")])), OURS);
    let sign_in = json!({
        "code": "sign_in_ended", "group": "sign_in", "module": "insula", "values": {"provider": {"id": "zai"}},
    });
    assert_eq!(says(&json!([sign_in])), english());
    assert_eq!(says(&json!([sign_in, no_room()])), OURS);

    // The database that every part shares, and the service that starts them, speak about a part that they name.
    let about = |module: &str, code: &str, part: &str| json!({"code": code, "group": "disk", "module": module, "values": {"module": {"id": part}}});
    assert_eq!(
        says(&json!([about("cortexkit-store", "disk_full", "engram")])),
        "Der Speicher ist voll, deshalb kann „Backup and Restore“ nichts speichern."
    );
    for (module, code) in [("cortexkit-store", "disk_full"), ("subc", "part_stopped")] {
        assert_ne!(says(&json!([about(module, code, "engram")])), english());
        assert_eq!(says(&json!([about(module, code, "insula")])), english());
    }
}

#[test]
fn a_cause_stays_with_its_part_and_its_computer() {
    let well = part("insula", "1.0.0");
    let (one, other) = (
        read(&computer(&[ill(&json!([no_room()])), well.clone()])),
        read(&computer(&[ill(&json!([])), well])),
    );
    let all = [on("studio", &one), on("tower", &other)];
    let table = table(&all);
    let row = |id: &str| table.rows.iter().find(|row| row.which.id() == id).unwrap();
    let says = |id: &str, at: usize| said(&row(id).cells[at]).unwrap();
    assert_eq!(says("engram", 0), OURS);
    assert_eq!(says("engram", 1), english());
    assert_eq!(says("insula", 0), "* Running normally");
}

#[test]
fn the_sentence_names_the_computer_unless_the_app_runs_on_it() {
    let gone = json!([{"code": "account_gone", "group": "not_found"}]);
    let snapshot = read(&computer(&[ill(&gone)]));
    let says = |seen: Seen<'_>| said(&parts(&[seen], seen.id).rows[0].cell).unwrap();
    let there = says(on("oak-server", &snapshot));
    assert!(there.contains("Oak server erstellt keine"), "{there}");
    let here = says(Seen {
        here: true,
        ..on("oak-server", &snapshot)
    });
    assert!(here.contains("Dieser Computer erstellt keine"), "{here}");
    let unnamed = says(Seen {
        name: "",
        ..on("oak-server", &snapshot)
    });
    assert!(!unnamed.contains("oak-server"), "{unnamed}");
}

#[test]
fn a_cause_alone_changes_no_rule() {
    let fine = |causes: Value| {
        let part = with(part("engram", "1.0.0"), json!({"causes": causes}));
        read(&computer(&[part]))
    };
    let (with_one, without) = (fine(json!([no_room()])), fine(json!([])));
    let (one, other) = (on("1", &with_one), on("1", &without));
    assert_eq!(line(&one), line(&other));
    assert_eq!(table(&[one]).columns[0].line, Line::Healthy);
    let cell = &parts(&[one], "1").rows[1].cell;
    assert!(!cell.attention && !cell.not_running);
    assert_eq!(cell.standing, Standing::Newest);
}

#[test]
fn a_computer_that_isnt_connected_says_nothing_about_its_parts() {
    let snapshot = read(&computer(&[ill(&json!([no_room()]))]));
    let refused = Seen {
        reach: Reach::Refused,
        ..on("studio", &snapshot)
    };
    for seen in [off("studio", &snapshot), refused] {
        for row in &table(&[seen]).rows {
            assert_eq!(said(&row.cells[0]), None);
        }
    }
}

#[test]
fn what_a_cause_says_stays_out_of_every_log() {
    let secret = json!([{"code": "x", "group": "disk", "values": {"path": "/Users/ada"}}]);
    let snapshot = read(&computer(&[ill(&secret)]));
    let cell = &parts(&[on("studio", &snapshot)], "studio").rows[0].cell;
    for text in [format!("{snapshot:?}"), format!("{cell:?}")] {
        assert!(!text.contains("ada") && text.contains("1 causes"), "{text}");
    }
}

/// What Backup and Restore says in German about [`no_room`].
const OURS: &str = "Auf studio ist nicht genug Platz für die Sicherung.";
