//! Reading what a computer says, whatever it is.

use std::fs;

use all_computers::{Offer, Shows, Snapshot, Why, offer, table};
use serde_json::{Value, json};

use crate::computers::{body, computer, folder, on, part, read, with, with_updates};

#[test]
fn every_file_can_be_read() {
    let mut count = 0;
    for file in fs::read_dir(folder()).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|end| end == "json") {
            let snapshot = Snapshot::read(&fs::read(&path).unwrap());
            let snapshot = snapshot.unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(snapshot.left_out(), Some(0), "{}", path.display());
            assert!(snapshot.read_at_ms().is_some());
            count += 1;
        }
    }
    assert!(count >= 3);
}

#[test]
fn an_answer_that_was_cut_isnt_one() {
    for name in ["invented-birch.json", "invented-oak-server.json"] {
        let whole = body(name);
        let text = whole.trim_ascii_end();
        for end in 0..text.len() {
            assert!(Snapshot::read(&text[..end]).is_err(), "{name} cut at {end}");
        }
        assert!(Snapshot::read(text).is_ok());
    }
}

#[test]
fn only_this_form_is_read() {
    for other in [
        json!([]),
        json!("ck.computer/v1"),
        json!({}),
        json!({"schema": null}),
        json!({"schema": "ck.computer/v2"}),
    ] {
        assert!(
            Snapshot::read(other.to_string().as_bytes()).is_err(),
            "{other}"
        );
    }
    let bare = read(&json!({"schema": "ck.computer/v1"}));
    assert_eq!((bare.left_out(), bare.read_at_ms()), (None, None));
    let error = Snapshot::read(b"{\"secret\": nope}").unwrap_err();
    assert!(!error.to_string().contains("secret"));
}

#[test]
fn what_cant_be_read_costs_only_itself() {
    let parts = json!([
        part("a", "1.0.0"),
        7,
        null,
        [],
        {"name": "No id"},
        {"module_id": ""},
        {"module_id": "\u{200b}"},
        {"module_id": "x".repeat(2_000)},
        with(part("b", "1.0.0"), json!({"name": 7, "health_line": ["x"], "causes": "?", "new": {"x": 1}})),
        with(part("c", "1.0.0"), json!({"version": 2})),
    ]);
    let snapshot = read(&with(
        computer(&[]),
        json!({"parts": parts, "cortexkit": 5, "read_at_ms": "now", "new": [1]}),
    ));
    assert_eq!(snapshot.left_out(), Some(7));
    let table = table(&[on("birch", &snapshot)]);
    let rows: Vec<_> = table
        .rows
        .iter()
        .map(|row| (&*row.name, &row.cells[0].shows))
        .collect();
    let version = Shows::Version("1.0.0".into());
    assert_eq!(
        rows,
        [
            ("CortexKit", &Shows::Unknown),
            ("b", &version),
            ("The a", &version),
            ("The c", &Shows::Unknown),
        ]
    );
}

#[test]
fn a_broken_member_may_have_anything_in_it() {
    // Half of a pair of surrogates is no text, and the member twice is no answer.
    let text = br#"{"schema": "ck.computer/v1", "cortexkit": {"version": "1.0.0", "version": "2.0.0"},
        "parts": [{"module_id": "a", "version": "1.0.0", "name": "\ud800"}, {"module_id": "\udfff"}]}"#;
    let snapshot = Snapshot::read(text).unwrap();
    assert_eq!(snapshot.left_out(), Some(1));
    let table = table(&[on("birch", &snapshot)]);
    assert_eq!(table.columns[0].version, None);
    assert_eq!(table.rows[1].name, "a");
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let deep = format!(r#"{{"schema": "ck.computer/v1", "parts": {deep}}}"#);
    let _ = Snapshot::read(deep.as_bytes());
}

#[test]
fn too_much_of_something_is_left_out() {
    let many: Vec<_> = (0..1_200)
        .map(|n| part(&format!("p{n}"), "1.0.0"))
        .collect();
    let snapshot = read(&computer(&many));
    assert_eq!(snapshot.left_out(), Some(200));
    assert_eq!(table(&[on("birch", &snapshot)]).rows.len(), 1_001);

    let mut large = computer(&[]).to_string().into_bytes();
    large.resize(4 * 1024 * 1024, b' ');
    assert!(Snapshot::read(&large).is_ok());
    large.push(b' ');
    assert!(Snapshot::read(&large).is_err());

    let says = |length: usize| {
        let one = with(
            part("a", "1.0.0"),
            json!({"health_line": "x".repeat(length)}),
        );
        let table = table(&[on("birch", &read(&computer(&[one])))]);
        table.rows[1].cells[0]
            .says
            .as_ref()
            .map(|says| says.text().len())
    };
    // Never cut: it's there as a whole or not at all.
    assert_eq!(says(16 * 1024), Some(16 * 1024));
    assert_eq!(says(16 * 1024 + 1), None);
}

#[test]
fn somebody_elses_words_stay_in_their_place() {
    let text = "Call\n\u{202e}0800\u{0007} 1234\u{200b}, שלום";
    let one = with(
        part("a", "1.0.0"),
        json!({"health_line": text, "name": "Good\u{202e} part\n"}),
    );
    let from_here = json!({"possible": false, "code": "new", "sentence": text});
    let snapshot = read(&with(
        computer(&[one]),
        json!({"update_from_here": from_here, "updates": with_updates()["updates"]}),
    ));
    let table = table(&[on("birch", &snapshot)]);
    let clean = "\u{2068}Call 0800 1234, שלום\u{2069}";
    assert_eq!(table.rows[1].name, "Good part");
    assert_eq!(table.rows[1].cells[0].says.as_ref().unwrap().text(), clean);
    let Offer::Not(Why::Other(Some(served))) = offer(&on("birch", &snapshot)) else {
        panic!("a code from tomorrow");
    };
    assert_eq!(served.text(), clean);
    assert!(!format!("{served:?}").contains("Call"));
}

#[test]
fn the_service_for_paired_devices_passes_the_answer_on() {
    let read_answer = |value: Value| Snapshot::read_answer(value.to_string().as_bytes());
    for answer in [
        json!({"computer": with_updates()}),
        json!({"computer": with_updates(), "something": "new"}),
    ] {
        assert_eq!(read_answer(answer).unwrap(), read(&with_updates()));
    }
    for other in [json!({}), json!({"computer": 7}), json!([]), with_updates()] {
        assert!(read_answer(other).is_err());
    }
}
