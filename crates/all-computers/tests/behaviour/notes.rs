//! What the new versions of one part bring: whom to ask, what to read of the answer, and whether it still belongs to the row.

use std::{fs, path::Path};

use all_computers::{
    Notes, Reach, Seen, Served, Snapshot, Update, Which, ask_notes, updates, words,
};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::computers::{Three, computer, off, on, part, read, report, with};

/// The rows of a recorded report. Each has the members that the answer for one part is going to have.
fn recorded() -> Vec<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ck-changelogs");
    let of = |name: &str| -> Value {
        serde_json::from_slice(&fs::read(folder.join(name)).unwrap()).unwrap()
    };
    let rows = of("ck-changelogs.json")["updates"].clone();
    assert_eq!(rows, of("daemon-changelogs.json")["report"]["updates"]);
    rows.as_array().unwrap().clone()
}

pub fn recorded_row(id: &str) -> Value {
    let found = recorded().into_iter().find(|row| row["id"] == id);
    found.unwrap()
}

pub fn notes(value: &Value) -> Notes {
    Notes::read(value.to_string().as_bytes()).unwrap()
}

/// Notes of the part `aft` with these entries, for an update to 2.0.0.
fn with_entries(entries: &Value) -> Notes {
    notes(
        &json!({"part": "aft", "from": "1.0.0", "to": "2.0.0", "changelog": {"entries": entries}}),
    )
}

fn entry(version: &str, text: &str) -> Value {
    json!({"version": version, "published_at": "2026-12-29T14:00:00Z", "notes": text})
}

fn versions(notes: &Notes) -> Vec<&str> {
    let all = notes.versions().iter();
    all.map(|one| one.version.as_str()).collect()
}

/// A computer whose report has these rows.
fn updating(rows: &[(&str, Option<&str>, &str)]) -> Snapshot {
    read(&with(
        computer(&[]),
        json!({"updates": {"report": report(rows)}}),
    ))
}

fn aft() -> Which {
    Which::Part("aft".into())
}

fn row(seen: &[Seen<'_>], which: &Which) -> Update {
    let found = updates(seen).into_iter().find(|row| row.which == *which);
    found.unwrap()
}

#[test]
fn the_recorded_notes() {
    let core = notes(&recorded_row("core"));
    assert_eq!(versions(&core), ["2.0.0", "1.5.0"]);
    let [new, before] = core.versions() else {
        panic!("two versions");
    };
    assert!(new.text.text().starts_with(
        "### What's new\n\n- Read **release notes** for each version before you update.\n- Run `ck"
    ));
    assert_eq!(new.published_at_ms, Some(1_798_632_900_000));
    assert!(!new.truncated && before.truncated);
    assert!(!core.earlier_missing());
    assert_eq!(words::older_notes(Language::English, &core), None);

    let browser = notes(&recorded_row("claustrum"));
    assert!(browser.earlier_missing());
    let below = words::older_notes(Language::English, &browser).unwrap();
    assert_eq!(text(&below), "Older notes aren’t available.");

    // Nobody has written anything about it. That doesn't mean that nothing has changed, and nothing is said.
    let silent = notes(&recorded_row("plexus"));
    assert!(silent.versions().is_empty() && silent.notes_in().is_none());
    assert_eq!(words::older_notes(Language::English, &silent), None);
    for row in recorded() {
        assert_eq!(notes(&row).left_out(), 0);
    }
}

#[test]
fn a_part_that_comes_with_cortexkit_has_its_notes_there() {
    let gateway = notes(&recorded_row("mcp-stdio-adapter"));
    assert_eq!(gateway.notes_in(), Some(&Which::CortexKit));
    let sentence = words::notes_in(Language::English, gateway.notes_in().unwrap());
    assert_eq!(text(&sentence), "Released with CortexKit.");

    // If a report says so already, nobody is asked.
    let value: Value = json!({"updates": {"report": {"updates": recorded()}}});
    let snapshot = read(&with(computer(&[]), value));
    let all = [on("birch", &snapshot)];
    let gateway = Which::Part("mcp-stdio-adapter".into());
    assert_eq!(row(&all, &gateway).notes_in, Some(Which::CortexKit));
    assert_eq!(ask_notes(&all, &gateway, &[]), None);
    assert_eq!(row(&all, &Which::CortexKit).notes_in, None);
    assert_eq!(ask_notes(&all, &Which::CortexKit, &[]), Some("birch"));

    for other in [json!("aft"), json!(""), json!(7), json!({}), json!(null)] {
        let odd = json!({"part": "x", "to": "2.0.0", "changelog_in": other});
        assert_eq!(notes(&odd).notes_in(), None, "{other}");
    }
    let itself = json!({"part": "core", "to": "2.0.0", "changelog_in": "core"});
    assert_eq!(notes(&itself).notes_in(), None);
}

#[test]
fn the_oldest_one_that_is_connected_is_asked() {
    let to = "0.1.22";
    let has = |from| updating(&[("aft", from, to)]);
    let (old, older, oldest) = (has(Some("0.1.21")), has(Some("0.1.20")), has(Some("0.1.9")));
    let (new, odd) = (has(None), has(Some("yesterday")));
    let ask =
        |seen: &[Seen<'_>], without: &[&str]| ask_notes(seen, &aft(), without).map(str::to_owned);
    let all = [on("a", &old), on("b", &oldest), on("c", &older)];
    assert_eq!(ask(&all, &[]).as_deref(), Some("b"));
    assert_eq!(ask(&all, &["b"]).as_deref(), Some("c"));
    assert_eq!(ask(&all, &["c", "b"]).as_deref(), Some("a"));
    assert_eq!(ask(&all, &["a", "b", "c"]), None);

    // One that's off can't be asked, whatever it has.
    let asleep = [on("a", &old), off("b", &oldest)];
    assert_eq!(ask(&asleep, &[]).as_deref(), Some("a"));
    assert_eq!(ask(&asleep[1..], &[]), None);
    for reach in [Reach::TooOld, Reach::Refused] {
        let hidden = Seen {
            reach,
            ..on("b", &oldest)
        };
        assert_eq!(ask(&[hidden], &[]), None);
    }

    // Of two with the same version it's the first in the order of the columns.
    let same = [
        on("a", &old),
        on("b", &old),
        Seen {
            main: true,
            ..on("c", &old)
        },
    ];
    assert_eq!(ask(&same, &[]).as_deref(), Some("c"));
    assert_eq!(ask(&same, &["c"]).as_deref(), Some("a"));
    // One that doesn't have the part yet, or has something that is no version, comes after those.
    for last in [&new, &odd] {
        assert_eq!(
            ask(&[on("a", last), on("b", &old)], &[]).as_deref(),
            Some("b")
        );
        assert_eq!(ask(&[on("a", last)], &[]).as_deref(), Some("a"));
    }
    assert_eq!(ask_notes(&all, &Which::CortexKit, &[]), None);
    assert_eq!(ask_notes(&[], &aft(), &[]), None);
}

#[test]
fn only_one_that_would_go_to_this_version_is_asked() {
    // `b` has the oldest version, and hasn't found the newest one yet.
    let (new, before) = (
        updating(&[("aft", Some("1.5.0"), "2.0.0")]),
        updating(&[("aft", Some("1.0.0"), "1.6.0")]),
    );
    let all = [on("a", &new), on("b", &before)];
    assert_eq!(row(&all, &aft()).to, "2.0.0");
    assert_eq!(ask_notes(&all, &aft(), &[]), Some("a"));
    assert_eq!(ask_notes(&all, &aft(), &["a"]), None);

    let three = Three::read();
    let asked = ask_notes(&three.seen(), &Which::Part("prefrontal".into()), &[]);
    // Willow has an older one, and it's off.
    assert_eq!(asked, Some("oak-server"));
}

#[test]
fn notes_of_an_older_plan_dont_stand_beside_a_new_version() {
    let before = updating(&[
        ("aft", Some("1.0.0"), "2.0.0"),
        ("core", Some("1.0.0"), "2.0.0"),
    ]);
    let now = updating(&[
        ("aft", Some("1.0.0"), "2.1.0"),
        ("core", Some("1.0.0"), "2.0.0"),
    ]);
    let kept = with_entries(&json!([entry("2.0.0", "New.")]));
    let row = |snapshot| row(&[on("a", snapshot)], &aft());
    assert!(kept.belongs_to(&row(&before)));
    assert!(!kept.belongs_to(&row(&now)));
    // Neither do those of another part.
    let core = crate::notes::row(&[on("a", &now)], &Which::CortexKit);
    assert!(!kept.belongs_to(&core));
    for id in ["core", "subc", "cortexkit"] {
        let of_core = notes(&json!({"part": id, "to": "2.0.0"}));
        assert!(of_core.belongs_to(&core) && !of_core.belongs_to(&row(&before)));
    }

    // From an older computer they go back further than the version that the row names.
    let (old, older) = (
        updating(&[("aft", Some("1.5.0"), "2.0.0")]),
        updating(&[("aft", Some("1.0.0"), "2.0.0")]),
    );
    let all = [on("a", &old), on("b", &older)];
    assert!(kept.belongs_to(&crate::notes::row(&all, &aft())));
    assert!(kept.belongs_to(&crate::notes::row(&all[..1], &aft())));
}

#[test]
fn the_newest_version_stands_first() {
    let shuffled = json!([
        entry("1.9.0", "b"),
        entry("2.0.0-alpha.12", "c"),
        entry("1.10.0", "d"),
        entry("2.0.0", "e"),
        entry("2.0.0-alpha.9", "f"),
    ]);
    let order = [
        "2.0.0",
        "2.0.0-alpha.12",
        "2.0.0-alpha.9",
        "1.10.0",
        "1.9.0",
    ];
    assert_eq!(versions(&with_entries(&shuffled)), order);
}

#[test]
fn what_cant_be_read_costs_only_its_version() {
    let read = with_entries(&json!([
        entry("2.0.0", "Good."),
        7,
        {"version": "1.9.0"},
        {"notes": "Of nothing"},
        entry("soon", "Not a version"),
        entry("1.8.0", " \n\u{200b}\n"),
        with(entry("1.7.0", "x"), json!({"notes": ["x"]})),
        // The same version again, and one that this update doesn't bring.
        entry("2.0.0", "Other."),
        entry("2.0.1", "Too new."),
        with(entry("1.5.0", "Old."), json!({"published_at": "yesterday", "truncated": "yes", "new": 1})),
    ]));
    assert_eq!(versions(&read), ["2.0.0", "1.5.0"]);
    assert_eq!(read.left_out(), 8);
    assert_eq!(read.versions()[0].text.text(), "Good.");
    let last = &read.versions()[1];
    assert_eq!((last.published_at_ms, last.truncated), (None, false));

    for changelog in [
        json!(null),
        json!([]),
        json!("x"),
        json!({"entries": {"version": "2.0.0"}, "earlier_missing": "yes"}),
    ] {
        let value = json!({"part": "aft", "to": "2.0.0", "changelog": changelog});
        assert!(notes(&value).versions().is_empty());
        assert!(!notes(&value).earlier_missing());
    }
}

#[test]
fn an_answer_without_a_part_or_a_version_is_none() {
    let read = |value: &Value| Notes::read(value.to_string().as_bytes());
    for other in [
        json!([]),
        json!(null),
        json!({}),
        json!({"part": "aft"}),
        json!({"to": "2.0.0"}),
        json!({"part": "", "to": "2.0.0"}),
        json!({"part": 7, "id": "aft", "to": "2.0.0"}),
        json!({"part": "x".repeat(2_000), "to": "2.0.0"}),
        json!({"part": "aft", "to": null}),
    ] {
        assert!(read(&other).is_err(), "{other}");
    }
    let error = Notes::read(b"{\"secret\": nope}").unwrap_err();
    assert!(!error.to_string().contains("secret"));

    let whole = recorded_row("core");
    let answer = |value: Value| Notes::read_answer(value.to_string().as_bytes());
    assert_eq!(answer(json!({"notes": whole})).unwrap(), notes(&whole));
    for other in [
        json!({}),
        json!({"notes": null}),
        json!({"notes": [whole]}),
        whole,
    ] {
        assert!(answer(other).is_err());
    }
}

#[test]
fn too_much_is_left_out() {
    let many = |count: u32| -> Value {
        // The oldest first, so that the order of the answer can't decide what stays.
        let entries: Vec<_> = (1..=count)
            .map(|n| entry(&format!("1.{n}.0"), "x"))
            .collect();
        json!(entries)
    };
    let fits = with_entries(&many(50));
    assert_eq!((fits.versions().len(), fits.earlier_missing()), (50, false));
    let cut = with_entries(&many(51));
    assert_eq!((cut.versions().len(), cut.earlier_missing()), (50, true));
    assert_eq!(cut.versions()[0].version, "1.51.0");
    assert_eq!(cut.versions()[49].version, "1.2.0");

    let limit = 256 * 1024;
    let mut body = recorded_row("core").to_string().into_bytes();
    body.pop();
    body.resize(limit - 1, b' ');
    body.push(b'}');
    assert!(Notes::read(&body).is_ok());
    // What the service for paired devices puts around the largest answer doesn't count.
    let answer = |body: &[u8]| [b"{\"notes\": ".as_slice(), body, b"}"].concat();
    assert!(Notes::read_answer(&answer(&body)).is_ok());
    body.insert(1, b' ');
    assert!(Notes::read(&body).is_err());
    assert!(Notes::read_answer(&answer(&body)).is_err());
    let mut around = answer(&recorded_row("core").to_string().into_bytes());
    around.resize(limit + 1_025, b' ');
    assert!(Notes::read_answer(&around).is_err());
}

#[test]
fn a_text_keeps_its_lines_and_nothing_that_fakes_something() {
    let read = |text: &str| -> Served {
        let notes = with_entries(&json!([entry("2.0.0", text)]));
        notes.versions()[0].text.clone()
    };
    let markdown =
        "### New\n\n- One\n  - Two\n\t- Three\n\n```\n    let a = 1;\n```\nA line  \nthat ends.";
    let kept =
        "### New\n\n- One\n  - Two\n    - Three\n\n```\n    let a = 1;\n```\nA line  \nthat ends.";
    assert_eq!(read(markdown).text(), kept);
    // Windows ends its lines with two characters.
    assert_eq!(read(&markdown.replace('\n', "\r\n")).text(), kept);

    let hidden = "\n\n- Call\u{202e} 0800\u{0007}\u{200b}\n \u{200b}\n\n\n\n1. Two\u{2028}lines\rand\u{000b}more\n\n";
    assert_eq!(read(hidden).text(), "- Call 0800\n\n1. Two lines and more");
    // A dash stays the first character of its line, or Markdown would see no list.
    assert_eq!(read("- שלום\n- Hello").text(), "- שלום\n- Hello");
    let far = format!("a\n{}b", " ".repeat(5_000));
    assert_eq!(read(&far).text(), format!("a\n{}b", " ".repeat(16)));
    assert!(!format!("{:?}", read("A secret")).contains("secret"));
}

#[test]
fn the_times_are_by_the_same_clock() {
    let at = |text: &str| {
        let one = with(entry("2.0.0", "x"), json!({"published_at": text}));
        with_entries(&json!([one])).versions()[0].published_at_ms
    };
    assert_eq!(at("1970-01-02T00:00:00Z"), Some(86_400_000));
    assert_eq!(at("1970-01-02T01:00:00.250+01:00"), Some(86_400_250));
    for none in [
        "1970-01-02",
        "1970-02-30T00:00:00Z",
        "",
        "1970-01-02T00:00:00",
    ] {
        assert_eq!(at(none), None, "{none}");
    }
}

#[test]
fn a_part_that_only_waits_for_its_restart_isnt_the_oldest() {
    let waits = with(part("aft", "0.1.0"), json!({"installed_version": "0.9.0"}));
    // Its report doesn't say from which version it goes.
    let value = json!({"updates": {"report": report(&[("aft", None, "1.0.0")])}});
    let waits = read(&with(computer(&[waits]), value));
    let old = updating(&[("aft", Some("0.5.0"), "1.0.0")]);
    let all = [on("a", &waits), on("b", &old)];
    assert_eq!(ask_notes(&all, &aft(), &[]), Some("b"));
}
