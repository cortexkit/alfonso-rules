//! The service's own recordings of its answers, in `fixtures/computer-read-v1`.

use std::{collections::BTreeMap, fs, path::Path};

use all_computers::{
    Line, Next, Notes, Offer, Phase, Reach, Refusal, Run, RunState, Seen, Snapshot, Which, Why,
    offer, parts, refused, updates, where_it_stands,
};
use serde_json::Value;

use crate::computers::{on, read};

fn body(name: &str) -> Vec<u8> {
    recorded("computer-read-v1", name)
}

fn recorded(set: &str, name: &str) -> Vec<u8> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    fs::read(folder.join(set).join(name)).unwrap()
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
            assert_eq!(
                snapshot.read_at_ms(),
                object["read_at_ms"].as_i64(),
                "{name}"
            );
        }
    }
    assert_eq!(all.len(), 14);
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

/// Two devices have confirmed the same updates of the computer at nearly the same time. One update begins there, with the yes of the first one, and the
/// run of the other device must not take it for its own.
#[test]
fn a_computer_says_whose_yes_its_update_has() {
    // CortexKit 0.25.82 leaves the plan of an update out when it has ended, and later versions name it. Both mean the same.
    let older = serde_json::from_slice(&recorded("computer-read-v1.0", "snapshots.json"));
    for all in [older.unwrap(), all("snapshots.json")] {
        says_whose_yes_its_update_has(&all);
    }
}

fn says_whose_yes_its_update_has(all: &BTreeMap<String, Value>) {
    let plan = "12".repeat(32);
    let stands = |name: &str, device: &str, signed_at_ms: i64| {
        let snapshot = read(&all[name]);
        let run = Run::new(&device.repeat(16), signed_at_ms, &[("birch", &plan)]);
        let stand = where_it_stands(&[on("birch", &snapshot)], &run, 1_798_816_500_000);
        (stand.lines[0].state.clone(), stand.next)
    };
    let first = |name| stands(name, "ab", 1_798_816_200_000);
    let second = |name| stands(name, "cd", 1_798_816_201_000);
    let its_turn = (RunState::Starts, Next::Start("birch".into()));
    assert_eq!(first("two_approvals_before_start"), its_turn);
    assert_eq!(second("two_approvals_before_start"), its_turn);

    // The answer doesn't name the plan any more once the update has begun, only who confirmed it and when.
    let running = "after_two_approvals_one_run_starts";
    assert!(matches!(first(running), (RunState::Working(_), Next::Wait)));
    assert!(matches!(second(running).0, RunState::Busy));
    assert!(matches!(
        first("remote_run_finished").0,
        RunState::Updated | RunState::Trouble { .. }
    ));
    // It had found another list by then, so nothing began.
    assert_eq!(first("remote_run_failed").0, RunState::NotStarted);
}

/// The update has ended well, and two minutes later a part that ran before doesn't any more. The next computer waits for the person.
#[test]
fn a_part_that_fails_after_the_end_is_trouble() {
    let all = all("snapshots.json");
    let plan = "12".repeat(32);
    let confirmed = [("birch", plan.as_str()), ("oak", plan.as_str())];
    let run = Run::new(&"ab".repeat(16), 1_798_816_200_000, &confirmed);
    let birch = read(&all["remote_run_worse_later"]);
    let oak = read(&all["two_approvals_before_start"]);
    let stand = where_it_stands(
        &[on("birch", &birch), on("oak", &oak)],
        &run,
        1_798_816_660_000,
    );
    assert!(matches!(
        &stand.lines[0].state,
        RunState::Trouble { parts } if parts.len() == 1
    ));
    assert!(matches!(stand.next, Next::AskToGoOn { .. }));
}

#[test]
fn each_recorded_refusal_has_its_own_meaning() {
    let calls: Value =
        serde_json::from_slice(&recorded("update-consent-v1", "operations.json")).unwrap();
    let meant = |code: &str| match code {
        "approval_expired" => Refusal::TooLate,
        "approver_waiting" => Refusal::AllowThere,
        "bad_approval" => Refusal::NotValid,
        "clocks_differ" => Refusal::ClocksDiffer,
        "not_accepted" => Refusal::NotKept,
        "not_an_approver" => Refusal::DoesntCount,
        "not_detached" => Refusal::Not(Why::StartThere),
        "plan_stale" => Refusal::PlanChanged,
        code => panic!("{code} is new"),
    };
    for (code, answer) in calls["refusals"].as_object().unwrap() {
        assert_eq!(answer["code"], code.as_str());
        assert_eq!(refused(code), meant(code));
    }
}
