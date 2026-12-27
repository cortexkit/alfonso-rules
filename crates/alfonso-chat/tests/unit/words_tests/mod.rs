//! A stretch's line worded by the shared chat library from a view's
//! `summary`, replayed with Chat Views' recording of Automations' calls
//! (`fixtures/phone-reader-basal-tool-views-v2`): the chat as its page
//! serves it, the views as `display.views` serves them and the records as
//! Chat Views served them, each through the app's own readers.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::tool_display::{self, PinView, ViewAnswer};
use crate::transcript::NoFacts;
use serde_json::{Value, json};

use crate::list::sample::Sample;
use crate::rows::steps::Thing;

use crate::chat_levels::{Kind, Stretches, View};
use crate::chat_levels::{KindView, Level};
use crate::rows::call_facts::HeldFacts;
use crate::rows::items::{Call, Pinned};
use crate::rows::items::{Entry, Item};
use crate::rows::{What, rows_with};
use crate::rows::{fold::summary_of, tools};
use crate::transcript::CallFacts;

mod aft;
mod result_reads;

macro_rules! basal {
    ($file:literal) => {
        &include_bytes!(concat!(
            "../../../fixtures/phone-reader-basal-tool-views-v2/",
            $file
        ))[..]
    };
}

/// The calls' keys, in the chat's order.
const KEYS: [&str; 5] = [
    "flow-list",
    "flow-enable",
    "program-failed",
    "program-ok",
    "program-held",
];

/// Each served view's summary, by pin, as the app's views reader reads it.
fn summaries() -> BTreeMap<String, Value> {
    let views = tool_display::views(basal!("02-views.json")).unwrap();
    assert!(views.skipped.is_empty(), "{:?}", views.skipped);
    let summaries: BTreeMap<String, Value> = views
        .values
        .into_iter()
        .filter_map(|(pin, answer)| match answer {
            ViewAnswer::Kept(PinView::View(view)) => Some((pin, *view.summary?)),
            _ => None,
        })
        .collect();
    assert_eq!(summaries.len(), 3);
    summaries
}

fn records() -> tool_display::Records {
    tool_display::records(basal!("03-records.json")).unwrap()
}

/// The views' summaries and every call's final record.
fn finished() -> HeldFacts {
    let mut facts = HeldFacts {
        summaries: summaries(),
        ..HeldFacts::default()
    };
    assert!(facts.take_records(&records()));
    assert_eq!(facts.records.len(), 5);
    facts
}

/// The views' summaries, and each call's recorded facts served as its
/// start record, as for a call still running.
fn running() -> HeldFacts {
    HeldFacts {
        summaries: summaries(),
        starts: records()
            .calls
            .values
            .into_iter()
            .map(|(call, record)| (call, record.record.unwrap()))
            .collect(),
        ..HeldFacts::default()
    }
}

/// What a recorded page's chat draws, from the top.
fn things(page: &[u8]) -> Vec<Thing> {
    Sample::checked(&serde_json::from_slice(page).unwrap()).things(crate::Language::English)
}

fn calls_of(page: &[u8]) -> Vec<Entry> {
    let calls = things(page).into_iter().filter_map(|thing| match thing {
        Thing::Entry(entry) => Some((*entry).clone()),
        _ => None,
    });
    calls.filter(|e| matches!(e, Entry::Call(_))).collect()
}

/// The chat's calls, as a saved page of it makes them.
fn calls() -> Vec<Entry> {
    let calls = calls_of(basal!("01-page.json"));
    let keys: Vec<String> = calls.iter().map(key).collect();
    assert_eq!(keys, KEYS);
    calls
}

fn call(entry: &Entry) -> &Call {
    let Entry::Call(call) = entry else {
        panic!("not a call: {entry:?}")
    };
    call
}

fn key(entry: &Entry) -> String {
    call(entry).pinned.as_ref().unwrap().key.clone()
}

/// `entry` again under the key `key`.
fn rekeyed(entry: &Entry, key: &str) -> Entry {
    let mut call = call(entry).clone();
    let pinned = call.pinned.as_deref().unwrap();
    call.pinned = Some(Arc::new(Pinned {
        key: key.into(),
        ..pinned.clone()
    }));
    call.id = format!("{}:{key}", call.id);
    Entry::Call(call)
}

fn line(entries: &[Entry], facts: &dyn CallFacts) -> Vec<String> {
    summary_of(entries, facts, alfonso_chat_facts::Language::English).phrases
}

/// Settings under which every kind shows and folds into its stretch, and
/// each stretch is one line.
fn every_kind_folded() -> View {
    let mut view = Level::Work.view();
    view.stretches = Stretches::Collapsed;
    for kind in Kind::ALL {
        *view.kind_mut(kind) = KindView {
            show: true,
            group: true,
            collapse: false,
        };
    }
    view
}

fn chat(entries: Vec<Entry>) -> Vec<Item> {
    let first = things(basal!("01-page.json")).into_iter().next();
    let Some(Thing::Item(first)) = first else {
        panic!("the chat begins with the person's message")
    };
    assert!(matches!(*first, Item::User(_)));
    std::iter::once((*first).clone())
        .chain([Item::Work {
            id: "work".into(),
            entries,
        }])
        .collect()
}

/// Each stretch line's key and words among `items`' rows.
fn stretch_lines(items: &[Item], facts: &dyn CallFacts) -> (Vec<String>, Vec<Vec<String>>) {
    let rows = rows_with(
        items,
        &every_kind_folded(),
        &HashMap::new(),
        false,
        facts,
        alfonso_chat_facts::Language::English,
    );
    let keys = rows.iter().map(|row| row.key.clone()).collect();
    let lines = rows
        .iter()
        .filter_map(|row| match &row.what {
            What::Stretch { summary, .. } => Some(summary.phrases.clone()),
            _ => None,
        })
        .collect();
    (keys, lines)
}

#[test]
fn each_recorded_automations_call_collapses_to_its_table_words_finished_and_running() {
    let calls = calls();
    // The README's table: each call's kind, its line alone, and its words
    // while it runs.
    let table = [
        (Kind::Housekeeping, "Checked flows", "Checking flows"),
        (Kind::Edits, "Changed 1 flow", "Changing"),
        (Kind::Shell, "Ran 1 program", "Running"),
        (Kind::Shell, "Ran 1 program", "Running"),
        (Kind::Shell, "Ran 1 program", "Running"),
    ];
    for (name, facts) in [("finished", finished()), ("running", running())] {
        for (entry, (kind, alone, now)) in calls.iter().zip(table) {
            let key = key(entry);
            let words = tools::summarised(call(entry), &facts).unwrap();
            assert_eq!(tools::level_kind(words.kind), kind, "{name} {key}");
            assert_eq!(words.now, now, "{name} {key}");
            assert_eq!(
                line(std::slice::from_ref(entry), &facts),
                [alone],
                "{name} {key}"
            );
        }
    }
    // The wording takes nothing from how a call ended: the failed calls
    // keep their mark, and the stretch still counts them.
    let failed: Vec<bool> = calls.iter().map(|entry| call(entry).failed).collect();
    assert_eq!(failed, [false, true, true, false, false]);
    assert_eq!(
        summary_of(&calls, &finished(), alfonso_chat_facts::Language::English).failed,
        2
    );
}

#[test]
fn calls_of_one_kind_group_with_their_count_and_the_same_flow_counts_once() {
    let calls = calls();
    let mut facts = finished();
    assert_eq!(
        line(&calls, &facts),
        ["Checked flows", "Changed 1 flow", "Ran 3 programs"]
    );
    // The flow enabled again: the same flow, so still one.
    let again = rekeyed(&calls[1], "flow-enable-again");
    facts.records.insert(
        "flow-enable-again".into(),
        facts.records["flow-enable"].clone(),
    );
    let mut more = calls.clone();
    more.push(again);
    assert_eq!(
        line(&more, &facts),
        ["Checked flows", "Changed 1 flow", "Ran 3 programs"]
    );
    // Another flow changed is a second flow.
    let other = rekeyed(&calls[1], "flow-disable-other");
    facts.records.insert(
        "flow-disable-other".into(),
        json!({"action": "disable", "flow_id": "other-flow", "outcome": "success"}),
    );
    more.push(other);
    assert_eq!(
        line(&more, &facts),
        ["Checked flows", "Changed 2 flows", "Ran 3 programs"]
    );
}

#[test]
fn a_stretch_mixing_summarised_and_unsummarised_calls_keeps_each_calls_own_words() {
    let mut calls = calls();
    // A command with no view: worded by the app's own table, not the
    // shared chat library.
    let mut command = call(&calls[0]).clone();
    let input: tools::Input = json!({"command": "cargo test"})
        .as_object()
        .unwrap()
        .clone();
    command.id = "command".into();
    command.pinned = None;
    command.group = tools::kind("bash", &input);
    command.sum = Some(tools::sum("bash", &input));
    calls.push(Entry::Call(command));
    let all = finished();
    assert_eq!(
        line(&calls, &all),
        [
            "Checked flows",
            "Changed 1 flow",
            "Ran 3 programs",
            "Ran 1 command"
        ]
    );
    // Without the programs' view, the programs keep the app's own words
    // and kind, Other tools: hidden here, they leave the line, while the
    // flows keep the library's words.
    let mut flows_only = all.clone();
    flows_only
        .summaries
        .retain(|pin, _| !pin.starts_with("tp1:codemode:"));
    assert_eq!(
        line(&calls, &flows_only),
        [
            "Checked flows",
            "Changed 1 flow",
            "Ran 3 programs",
            "Ran 1 command"
        ]
    );
    let mut view = every_kind_folded();
    view.kind_mut(Kind::Other).show = false;
    let items = chat(calls);
    let words = |facts: &HeldFacts| -> Vec<Vec<String>> {
        rows_with(
            &items,
            &view,
            &HashMap::new(),
            false,
            facts,
            alfonso_chat_facts::Language::English,
        )
        .into_iter()
        .filter_map(|one| match &one.what {
            What::Stretch { summary, .. } => Some(summary.phrases.clone()),
            _ => None,
        })
        .collect()
    };
    assert_eq!(
        words(&all),
        [[
            "Checked flows",
            "Changed 1 flow",
            "Ran 3 programs",
            "Ran 1 command"
        ]]
    );
    assert_eq!(
        words(&flows_only),
        [["Checked flows", "Changed 1 flow", "Ran 1 command"]]
    );
}

#[test]
fn a_view_or_record_arriving_after_its_call_rewords_the_line_in_place() {
    let items = chat(calls());
    let (keys, lines) = stretch_lines(&items, &HeldFacts::default());
    assert_eq!(lines, [["Managed automations", "Ran 3 programs"]]);
    // The views arrive: every call of a view that serves a summary is the
    // library's, a flow whose record hasn't come yet as "Used flow".
    let mut facts = HeldFacts {
        summaries: summaries(),
        ..HeldFacts::default()
    };
    let (viewed, lines) = stretch_lines(&items, &facts);
    assert_eq!(viewed, keys);
    assert_eq!(lines, [["Used flow 2 times", "Ran 3 programs"]]);
    // The records land: the same one line, in the same place, worded from
    // them.
    assert!(facts.take_records(&records()));
    let (recorded, lines) = stretch_lines(&items, &facts);
    assert_eq!(recorded, keys);
    assert_eq!(
        lines,
        [["Checked flows", "Changed 1 flow", "Ran 3 programs"]]
    );
    // The same records again change nothing.
    assert!(!facts.take_records(&records()));
}

#[test]
fn a_call_whose_view_serves_no_summary_keeps_todays_words_exactly() {
    let calls = calls();
    let today = summary_of(&calls, &NoFacts, alfonso_chat_facts::Language::English);
    assert_eq!(today.phrases, ["Managed automations", "Ran 3 programs"]);
    // Records held, but no view's summary: nothing is the library's.
    let mut records_only = finished();
    records_only.summaries.clear();
    for entry in &calls {
        assert!(tools::summarised(call(entry), &records_only).is_none());
        assert!(tools::summarised(call(entry), &NoFacts).is_none());
    }
    assert_eq!(
        summary_of(&calls, &records_only, alfonso_chat_facts::Language::English),
        today
    );
    let items = chat(calls);
    assert_eq!(
        stretch_lines(&items, &records_only),
        stretch_lines(&items, &NoFacts)
    );
}
