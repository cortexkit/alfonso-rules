//! A program whose result is too large for its reply, and the calls that
//! read on in it: the same tool, worded as reads and never counted as
//! programs (`fixtures/phone-reader-basal-tool-views-v4`).

use super::*;

/// The recorded calls in the chat's order, with every view and record held.
fn recorded() -> (Vec<Entry>, HeldFacts) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/phone-reader-basal-tool-views-v4");
    let read = |file: &str| std::fs::read(path.join(file)).unwrap();
    let calls = calls_of(&read("01-page.json"));
    let views = tool_display::views(&read("02-views.json")).unwrap();
    assert!(views.skipped.is_empty(), "{:?}", views.skipped);
    let mut facts = HeldFacts::default();
    for (pin, answer) in views.values {
        let ViewAnswer::Kept(PinView::View(view)) = answer else {
            panic!("missing {pin}")
        };
        facts.summaries.insert(pin, *view.summary.unwrap());
    }
    assert!(facts.take_records(&tool_display::records(&read("03-records.json")).unwrap()));
    (calls, facts)
}

#[test]
fn reading_on_in_a_programs_result_counts_as_a_read_and_not_as_a_program() {
    let (calls, facts) = recorded();
    let said: Vec<(String, Kind, Vec<String>)> = calls
        .iter()
        .map(|entry| {
            let words = tools::summarised(call(entry), &facts).unwrap();
            (
                key(entry),
                tools::level_kind(words.kind),
                line(std::slice::from_ref(entry), &facts),
            )
        })
        .collect();
    let expected = [
        ("flow-list", Kind::Housekeeping, "Checked automations"),
        ("flow-enable", Kind::Edits, "Changed 1 automation"),
        ("program-failed", Kind::Shell, "Ran 1 program"),
        ("program-ok", Kind::Shell, "Ran 1 program"),
        ("program-held", Kind::Shell, "Ran 1 program"),
        ("program-large", Kind::Shell, "Ran 1 program"),
        ("result-read", Kind::Reads, "Read 1 result part"),
        ("result-missing", Kind::Reads, "Read 1 result part"),
    ]
    .map(|(key, kind, alone)| (key.to_owned(), kind, vec![alone.to_owned()]));
    assert_eq!(said, expected);
    assert_eq!(
        line(&calls, &facts),
        [
            "Checked automations",
            "Changed 1 automation",
            "Ran 4 programs",
            "Read 2 result parts"
        ]
    );
    // The program with the large result is done, not failed; the read that
    // found no result is.
    let failed: Vec<String> = calls
        .iter()
        .filter(|entry| call(entry).failed)
        .map(key)
        .collect();
    assert_eq!(failed, ["flow-enable", "program-failed", "result-missing"]);
}
