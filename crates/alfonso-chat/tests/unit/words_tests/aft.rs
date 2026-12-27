//! The Agent Foundational Toolkit's recorded calls, worded from the
//! summaries its views serve (`fixtures/phone-reader-aft-read-side-v2`).

use super::*;

fn calls() -> (Vec<Entry>, HeldFacts) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/phone-reader-aft-read-side-v2");
    let read = |file: &str| std::fs::read(path.join(file)).unwrap();
    let entries = calls_of(&read("01-page.json"));
    assert_eq!(entries.len(), 32);
    let views = tool_display::views(&read("02-views.json")).unwrap();
    assert!(views.skipped.is_empty());
    let mut facts = HeldFacts::default();
    for (pin, answer) in views.values {
        let ViewAnswer::Kept(PinView::View(view)) = answer else {
            panic!("missing {pin}")
        };
        facts.summaries.insert(pin, *view.summary.unwrap());
    }
    assert_eq!(facts.summaries.len(), 13);
    assert!(facts.take_records(&tool_display::records(&read("03-records.json")).unwrap()));
    assert_eq!(facts.records.len(), 32);
    (entries, facts)
}

#[test]
fn aft_summary_grouping_on_held_views() {
    let (entries, facts) = calls();
    for e in &entries {
        let name = key(e);
        let held = tools::summarised(call(e), &facts).unwrap();
        assert!(facts.records.contains_key(&name));
        assert!(!held.now.is_empty());
        assert!(!line(std::slice::from_ref(e), &facts).is_empty(), "{name}");
    }
    let get = |names: &[&str]| {
        names
            .iter()
            .map(|n| entries.iter().find(|e| key(e) == *n).unwrap().clone())
            .collect::<Vec<_>>()
    };
    let one = get(&[
        "read-file",
        "read-lines",
        "read-one-line",
        "outline-file",
        "zoom-symbols",
    ]);
    assert_eq!(line(&one, &facts), ["Read 1 file"]);
    let group = get(&[
        "read-file",
        "read-lines",
        "outline-file",
        "read-picture",
        "search-results",
        "grep-matches",
        "glob-files",
    ]);
    let sample = chat(group);
    let (before, _) = stretch_lines(&sample, &NoFacts);
    let (after, phrases) = stretch_lines(&sample, &facts);
    assert_eq!(before, after);
    assert_eq!(phrases, [vec!["Read 2 files", "Searched 3 times"]]);
    assert_eq!(
        line(
            &get(&["bash-status-running", "bash-status-stopped"]),
            &facts
        ),
        ["Checked on 2 commands"]
    );
}

#[test]
fn aft_summary_only_counts_a_command_as_stopped_when_it_was_stopped() {
    let (entries, facts) = calls();
    let stops: Vec<_> = entries
        .into_iter()
        .filter(|e| key(e).starts_with("bash-kill-"))
        .collect();
    assert_eq!(stops.len(), 3);
    let stopped: Vec<_> = stops
        .iter()
        .filter(|e| facts.records[&key(e)]["killResult"] == "stopped")
        .collect();
    assert_eq!(stopped.len(), 1);
    let actual = line(&stops, &facts);
    assert_eq!(actual.len(), 2);
    assert!(actual.iter().any(|text| text == "Stopped 1 command"));
    assert!(actual.iter().any(|text| text == "Tried to stop 2 commands"));
}
