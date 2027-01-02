//! The place service's recorded replies before, during and after a computer-wide rest.

use phone_merge::{Location, Place, PlaceStatus};
use serde_json::Value;

use crate::support::*;

const READS: &str = include_str!("../../fixtures/agent-rest-v1-pretag/reads.json");
const WATCH: &str = include_str!("../../fixtures/agent-rest-v1-pretag/watch.json");
const END_REST: &str = include_str!("../../fixtures/agent-rest-v1-pretag/end-rest.json");
const FUTURE_WORD: &str = include_str!("../../fixtures/agent-rest-v1-pretag/future-rest-word.json");
const FERN: &str = "agent_0000000000000261";
const MOSS: &str = "agent_0000000000000262";
const ELM: &str = "agent_0000000000000263";

fn recording(json: &str) -> Vec<Value> {
    serde_json::from_str(json).expect("valid JSON recording")
}

fn place(fonso: &str, result: &Value) -> APlace {
    let status = match result["status"].as_str().expect("place status") {
        "held_here" => PlaceStatus::HeldHere,
        "held_elsewhere" => PlaceStatus::HeldElsewhere,
        "unclaimed" => PlaceStatus::Unclaimed,
        "archived" => PlaceStatus::Archived,
        _ => PlaceStatus::Other,
    };
    Place {
        fonso: fonso.into(),
        status,
        known: result["known"].as_bool().expect("known flag"),
        stale: result["stale"].as_bool().expect("stale flag"),
        epoch: result["epoch"].as_i64().expect("epoch"),
        holder_box: result["holder_box"].as_str().map(Into::into),
        holder_name: result["holder_name"].as_str().map(str::to_owned),
        rests: result["rests"].as_str().map(str::to_owned),
        carry: result.to_string(),
    }
}

fn places(read: &Value) -> Vec<APlace> {
    assert_eq!(read["request"]["method"], "agent.where_many");
    read["reply"]["result"]["agents"]
        .as_array()
        .expect("place rows")
        .iter()
        .map(|row| place(row["agent_id"].as_str().expect("Fonso id"), row))
        .collect()
}

fn initial_phone() -> Phone {
    let mut workshop = computer("workshop");
    workshop.box_id = Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into());
    let mut studio = computer("studio");
    studio.box_id = Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into());
    Phone::new([
        workshop
            .names(1, &[FERN, MOSS, ELM])
            .runs([stopped(FERN), running(MOSS, "old run")]),
        studio.at([here(ELM, 2), unclaimed(FERN)]).runs([]),
    ])
}

fn apply_phase(phone: &mut Phone, phase: &str, rows: Vec<APlace>) {
    let fern = rows
        .iter()
        .find(|row| row.fonso.as_str() == FERN)
        .expect("Fern");
    let moss = rows
        .iter()
        .find(|row| row.fonso.as_str() == MOSS)
        .expect("Moss");
    let elm = rows
        .iter()
        .find(|row| row.fonso.as_str() == ELM)
        .expect("Elm");
    let resting = matches!(phase, "resting" | "second_read" | "subscribe_while_resting");
    for (row, epoch) in [(fern, 0), (moss, 3)] {
        assert_eq!(row.epoch, epoch);
        assert_eq!(
            row.rests.as_deref(),
            resting.then_some("removed_from_account")
        );
        if resting {
            assert_eq!(row.status, PlaceStatus::HeldElsewhere);
            assert!(row.holder_box.is_none() && row.holder_name.is_none());
        }
    }
    assert!(elm.rests.is_none());
    assert_eq!(elm.stale, resting);
    phone.hears("workshop", |computer| computer.at(rows));
    assert_eq!(phone.fonso(ELM).location, Location::On("studio".into()));
    if resting {
        for id in [FERN, MOSS] {
            let row = phone.fonso(id);
            assert_eq!(row.location, Location::Resting("workshop".into()));
            assert!(row.epoch.is_none() && row.run.is_none());
        }
    } else {
        assert_eq!(phone.fonso(FERN).location, Location::NotRunning);
        assert_eq!(phone.fonso(MOSS).location, Location::On("workshop".into()));
        assert_eq!(phone.fonso(MOSS).epoch, Some(3));
    }
}

#[test]
fn recorded_individual_and_batched_reads_agree_through_rest_and_resume() {
    let reads = recording(READS);
    let mut phone = initial_phone();
    for phase in ["working", "resting", "second_read", "ended"] {
        let for_phase = || reads.iter().filter(|read| read["phase"] == phase);
        let batch = for_phase()
            .find(|read| read["request"]["method"] == "agent.where_many")
            .unwrap();
        let single: Vec<_> = for_phase()
            .filter(|read| read["request"]["method"] == "agent.where")
            .map(|read| {
                place(
                    read["request"]["params"]["agent_id"].as_str().unwrap(),
                    &read["reply"]["result"],
                )
            })
            .collect();
        let rows = places(batch);
        // The batch includes each row's id inside the result; the single read only has it in the request.
        assert_eq!(single.len(), rows.len());
        for (mut single, mut batched) in single.into_iter().zip(rows.iter().cloned()) {
            single.carry.clear();
            batched.carry.clear();
            assert_eq!(single, batched);
        }
        if phase == "ended" {
            phone.starts_again();
        }
        apply_phase(&mut phone, phase, rows);
    }
}

#[test]
fn each_recorded_watch_notice_has_a_place_read_including_a_subscription_during_rest() {
    let mut phone = initial_phone();
    let watch = recording(WATCH);
    let phases: Vec<_> = watch
        .iter()
        .map(|message| message["phase"].as_str().unwrap())
        .collect();
    assert_eq!(
        phases,
        ["working", "resting", "subscribe_while_resting", "ended"]
    );
    let end = recording(END_REST);
    let confirmed = end
        .iter()
        .find(|call| call["phase"] == "confirmed")
        .unwrap();
    assert!(
        confirmed["reply"]["result"]
            .as_object()
            .is_some_and(|result| result.get("rest") == Some(&Value::Null))
    );
    for (phase, message) in phases.into_iter().zip(&watch) {
        if phase == "subscribe_while_resting" {
            phone = initial_phone();
        }
        apply_phase(&mut phone, phase, places(&message["follow_up"]));
    }
}

#[test]
fn the_synthetic_future_reason_is_kept_and_still_means_rest() {
    let sample = recording(FUTURE_WORD);
    let fern = place(FERN, &sample[0]);
    assert_eq!(fern.rests.as_deref(), Some("future_rest_reason"));
    let list = merged([computer("workshop").names(1, &[FERN]).at([fern.clone()])]);
    let row = fonso_in(&list, FERN);
    assert_eq!(row.location, Location::Resting("workshop".into()));
    assert_eq!(row.place.as_ref(), Some(&fern.carry));
}
