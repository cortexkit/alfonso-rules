//! The service's own recordings of its answers, in `fixtures/computer-read-v1`.

use std::{collections::BTreeMap, fs, path::Path};

use all_computers::{
    Line, Notes, Offer, Phase, Reach, Seen, Snapshot, Which, Why, offer, parts, updates,
};
use serde_json::Value;

use crate::computers::{on, read};

fn body(name: &str) -> Vec<u8> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/computer-read-v1");
    fs::read(folder.join(name)).unwrap()
}

fn all(name: &str) -> BTreeMap<String, Value> {
    serde_json::from_slice(&body(name)).unwrap()
}

#[test]
fn every_state_of_a_computer_is_read_whole() {
    let all = all("snapshots.json");
    for (name, one) in &all {
        // The service's page also shows how the object travels: in a reply, and in the events of a watch.
        let events = one
            .as_array()
            .map(|events| events.iter().map(|event| &event["status"]));
        let objects: Vec<_> = events.map_or_else(|| vec![one], Iterator::collect);
        for object in objects {
            let snapshot = read(object);
            assert_eq!(snapshot.left_out(), Some(0), "{name}");
            assert_eq!(snapshot.read_at_ms(), Some(1_798_816_500_000), "{name}");
        }
    }
    assert_eq!(all.len(), 9);
}

#[test]
fn each_state_offers_what_the_service_allows() {
    let all = all("snapshots.json");
    let offered = |name: &str| {
        let snapshot = read(&all[name]);
        offer(&on("birch", &snapshot))
    };
    assert_eq!(offered("healthy"), Offer::UpToDate);
    assert_eq!(offered("asks_there"), Offer::Not(Why::AsksThere));
    assert_eq!(offered("unfinished"), Offer::Not(Why::Unfinished));
    assert_eq!(offered("not_checked_yet"), Offer::Not(Why::NotChecked));
    let Offer::Running(progress) = offered("update_running") else {
        panic!("an update is under way")
    };
    assert_eq!(
        (progress.phase, progress.percent),
        (Phase::Download, Some(62))
    );
    let Offer::Updates { count, plan_digest } = offered("degraded_stopped_and_update_waiting")
    else {
        panic!("there are updates")
    };
    assert_eq!((count, plan_digest), (3, Some("12".repeat(32))));
}

/// A part that doesn't say how it is isn't in trouble, and neither is one that the person has switched off.
#[test]
fn only_trouble_needs_attention() {
    let all = all("snapshots.json");
    let needs = |name: &str| -> Vec<String> {
        let snapshot = read(&all[name]);
        let seen = [on("birch", &snapshot)];
        let rows = parts(&seen, "birch").rows;
        let needs = rows.into_iter().filter(|row| row.cell.attention);
        needs.map(|row| row.name).collect()
    };
    assert_eq!(needs("healthy"), [""; 0]);
    assert_eq!(needs("degraded_stopped_and_update_waiting"), ["example"]);
}

#[test]
fn a_part_released_with_cortexkit_leads_to_its_row() {
    let snapshot = read(&all("snapshots.json")["degraded_stopped_and_update_waiting"]);
    let updates = updates(&[on("birch", &snapshot)]);
    let leads: Vec<_> = (updates.iter())
        .map(|one| (one.which.clone(), one.notes_in.clone()))
        .collect();
    let example = (Which::Part("example".into()), Some(Which::CortexKit));
    let widget = (Which::Part("widget".into()), None);
    assert_eq!(leads, [(Which::CortexKit, None), example, widget]);
}

/// The largest answer that the service sends. It has cut a sentence for it, and no part.
#[test]
fn the_largest_answer_is_read() {
    let body = body("size-limit.json");
    assert!((130_000..=128 * 1024).contains(&body.len()));
    let snapshot = Snapshot::read(&body).unwrap();
    assert_eq!(snapshot.left_out(), Some(0));
    let seen: [Seen<'_>; 1] = [on("birch", &snapshot)];
    assert_eq!(seen[0].reach, Reach::Connected);
    assert!(!matches!(parts(&seen, "birch").line, Line::TooOld));
}

#[test]
fn notes_are_read_whole_cut_and_refused() {
    let all = all("notes.json");
    let notes = |name: &str| Notes::read(all[name].to_string().as_bytes());
    let whole = notes("reply").unwrap();
    assert_eq!(whole.which(), &Which::Part("example".into()));
    assert_eq!(
        (whole.versions().len(), whole.earlier_missing()),
        (2, false)
    );
    assert_eq!(
        whole.versions()[0].text.text(),
        "The latest release adds an overview."
    );
    assert_eq!(whole.versions()[0].published_at_ms, Some(1_798_777_800_000));
    assert_eq!(whole.left_out(), 0);
    let cut = notes("cut_reply").unwrap();
    assert_eq!((cut.versions().len(), cut.earlier_missing()), (1, true));
    // Only CortexKit's row has the notes of other parts. The service has invented another one for this recording.
    let elsewhere = notes("reference_reply").unwrap();
    assert!(elsewhere.notes_in().is_none() && elsewhere.versions().is_empty());
    assert!(notes("refusal").is_err());
}
