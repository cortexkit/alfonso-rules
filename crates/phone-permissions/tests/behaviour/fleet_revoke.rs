//! Bounds and proof for fleet permission actions on the Permissions page.

use crate::support::*;

fn recorded_complete() -> Value {
    let recording = include_str!(
        "../../fixtures/permissions-fleet-v1/served-list-kept-complete-paired-phone.json"
    );
    let mut sample: Value = serde_json::from_str(recording).expect("recording JSON");
    sample["reply"]["modules"][0]["grants"][0].take()
}

fn with_kept_row(mut row: Value) -> Permissions {
    row["module"] = "vault".into();
    one_with(&[row])
}

fn assert_unreadable_kept(row: Value) {
    let mut all = with_kept_row(row.clone());
    let shown = only(&all);
    assert_eq!(
        states(&shown),
        [PlaceState::Kept(Kept::Unreadable)],
        "{row}"
    );
    assert!(!shown.revoked);
    assert_ne!(shown.offer, Offer::Revoke);
    assert!(all.press(&shown.key).is_empty());
}

#[test]
fn a_null_kept_revoke_is_not_an_allowed_row() {
    assert_unreadable_kept(with(recorded_complete(), json!({"revoke": null})));
}

#[test]
fn kept_complete_requires_a_removal_record_and_an_applied_time_for_each_computer() {
    let recorded = recorded_complete();
    for (field, invalid) in [
        ("id", json!(3)),
        ("id", json!("")),
        ("digest", json!(null)),
        ("digest", json!("not-a-digest")),
    ] {
        let mut row = recorded.clone();
        row["revoke"]["record"][field] = invalid;
        assert_unreadable_kept(row);
    }
    let mut row = recorded.clone();
    row["revoke"] = without(row["revoke"].take(), "record");
    assert_unreadable_kept(row);
    for incomplete in [
        without(recorded["revoke"].clone(), "complete"),
        with(recorded["revoke"].clone(), json!({"complete": false})),
    ] {
        let shown = only(&with_kept_row(with(
            recorded.clone(),
            json!({"revoke": incomplete}),
        )));
        assert!(matches!(
            states(&shown)[..],
            [PlaceState::Kept(Kept::Removing { .. })]
        ));
    }
    for invalid in [json!(null), json!(-1), json!("1059998")] {
        let mut row = recorded.clone();
        row["revoke"]["computers"][0]["result_at_ms"] = invalid;
        assert_unreadable_kept(row);
    }
    let mut row = recorded.clone();
    row["revoke"]["computers"][0] = without(row["revoke"]["computers"][0].take(), "result_at_ms");
    assert_unreadable_kept(row);
    let mut row = recorded.clone();
    row["revoke"]["computers"][1]["state"] = "pending".into();
    assert_unreadable_kept(row);

    let mut row = recorded;
    row["revoke"]["computers"][0]["result_at_ms"] = 0.into();
    row["revoke"]["computers"].as_array_mut().unwrap().reverse();
    assert!(matches!(
        states(&only(&with_kept_row(row)))[..],
        [PlaceState::Kept(Kept::Everywhere { .. })]
    ));
}

#[test]
fn kept_complete_requires_the_exact_untruncated_fleet_inventory() {
    let recorded = recorded_complete();
    let mut row = recorded.clone();
    let mut additional = row["revoke"]["computers"][0].clone();
    additional["machine_id"] = MACHINES[2].into();
    row["revoke"]["computers"]
        .as_array_mut()
        .unwrap()
        .push(additional);
    assert_unreadable_kept(row);

    for side in ["fleet", "revoke"] {
        let mut row = recorded.clone();
        let duplicate = row[side]["computers"][0].clone();
        row[side]["computers"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        assert_unreadable_kept(row);
    }
    let mut row = recorded.clone();
    row["revoke"]["computers"].as_array_mut().unwrap().pop();
    assert_unreadable_kept(row);
    let mut row = recorded.clone();
    row["fleet"]["states"] = row["fleet"]["computers"].take();
    row["fleet"]["computers"] = "fleet".into();
    assert_unreadable_kept(row);

    let mut row = recorded;
    let machines: Vec<_> = (0..65)
        .map(|index| json!({"machine_id": format!("{index:032x}"), "state": "applied", "result_at_ms": 1}))
        .collect();
    row["fleet"]["computers"] = json!(machines);
    row["revoke"]["computers"] = json!(machines[..64]);
    assert_unreadable_kept(row);
}

#[test]
fn an_old_cached_complete_claim_has_no_proof() {
    let record = recorded_complete();
    let all = with_kept_row(record.clone());
    let mut disk: Value = serde_json::from_slice(&all.to_keep(&key(0)).unwrap()).unwrap();
    disk["reader"] = 4.into();
    assert!(disk["modules"][0]["rows"][0]["kept"]["Everywhere"].is_array());
    let mut restored = paired(1);
    assert!(restored.restore(&key(0), disk.to_string().as_bytes()));
    let row = only(&restored);
    assert_eq!(states(&row), [PlaceState::Kept(Kept::Unreadable)]);
    assert_eq!(row.places[0].seen, Seen::NotSince(Some(NOW)));
    assert!(!row.revoked && restored.press(&row.key).is_empty());
    let ask = restored.ask(&key(0)).unwrap();
    assert!(!ask.params.contains("since_version"));

    let fresh = with(record, json!({"module": "vault"}));
    let _ = restored.heard(ask.id, Came::Answer(&vault("v2", &[fresh])), NOW);
    assert!(matches!(
        states(&only(&restored))[..],
        [PlaceState::Kept(Kept::Everywhere { .. })]
    ));
}

fn offering(states: &[&str]) -> Value {
    let mut row = shared("a", states);
    row["fleet"]["revoke_all"] = true.into();
    row
}

fn refreshed(all: &mut Permissions, asks: Vec<Ask>) -> Question {
    for ask in asks {
        let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    question(all)
}

fn press_only_row(all: &mut Permissions) -> Question {
    let asks = all.press(&only(all).key);
    refreshed(all, asks)
}

fn params(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("JSON parameters")
}

#[test]
fn one_paired_copy_sends_the_recorded_all_computers_request() {
    let recording =
        include_str!("../../fixtures/permissions-last-read-v1/revoke-shared-all-computers.json");
    let sample: Value = serde_json::from_str(recording).expect("recording JSON");
    let grant = &sample["read"]["reply"]["modules"][0]["grants"][3];
    let mut all = paired(1);
    hears(
        &mut all,
        0,
        &answer("v1", &[module("plexus", std::slice::from_ref(grant))]),
        NOW,
    );
    let asked = press_only_row(&mut all);
    assert!(matches!(
        asked.choices.as_slice(),
        [Choice::Everywhere, Choice::Only(_)]
    ));
    let [paired, unpaired] = asked.fleet_targets.as_slice() else {
        panic!("the question must name both recorded fleet targets");
    };
    assert_eq!(paired.paired.as_ref().unwrap().key, key(0));
    assert!(unpaired.paired.is_none());
    assert_eq!(unpaired.name.as_deref(), Some("Cedar Notebook"));
    assert!(!unpaired.short_id.is_empty() && MACHINES[1].starts_with(unpaired.short_id.as_ref()));
    assert_eq!(asked.elsewhere.len(), 1);
    let calls = all.confirm(asked.id, &Choice::Everywhere);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].computer, key(0));
    assert_eq!(params(&calls[0]), sample["revoke"]["request"]);
    let reply = sample["revoke"]["reply"].to_string();
    let ended = all.ended(calls[0].id, End::Answer(reply.as_bytes()));
    assert_eq!(ended.ask.unwrap().computer, key(0));
    let row = only(&all);
    assert!(matches!(
        states(&row).as_slice(),
        [PlaceState::Pending { .. }]
    ));
    assert_eq!(row.elsewhere.len(), 1);
    assert!(!row.revoked);
}

#[test]
fn unavailable_permission_status_keeps_the_targets_but_proves_nothing_about_them() {
    for state in ["removed", "expired", "superseded", "applied"] {
        let mut grant = offering(&["applied", state]);
        grant["fleet_status_unavailable"] = true.into();
        let mut all = one_with(&[grant]);
        let row = only(&all);
        assert!(!row.revoked);
        assert_eq!(row.elsewhere.len(), 1, "{state}");
        assert_eq!(row.elsewhere[0].state, AllowedState::NotConfirmed);
        let question = press_only_row(&mut all);
        assert_eq!(question.fleet_targets.len(), 2);
    }

    // The removal has separate evidence. Missing grant status must neither
    // invalidate this evidence nor supply it when the removal is incomplete.
    let mut row = recorded_complete();
    row["fleet_status_unavailable"] = true.into();
    assert!(matches!(
        states(&only(&with_kept_row(row.clone())))[..],
        [PlaceState::Kept(Kept::Everywhere { .. })]
    ));
    row["revoke"]["complete"] = false.into();
    assert!(matches!(
        states(&only(&with_kept_row(row)))[..],
        [PlaceState::Kept(Kept::Removing { .. })]
    ));
}

#[test]
fn fleet_choice_replaces_these_and_prefers_the_tapped_offering_copy() {
    for tapped_offers in [true, false] {
        let mut all = paired(3);
        let row = offering(&["applied", "applied", "queued"]);
        let mut tapped = with(row.clone(), json!({"id": "on-mbp"}));
        tapped["fleet"]["revoke_all"] = tapped_offers.into();
        hears(&mut all, 0, &vault("v1", std::slice::from_ref(&row)), NOW);
        hears(&mut all, 1, &vault("v1", &[tapped]), NOW);
        hears(&mut all, 2, &vault("v1", &[row]), NOW);
        is_silent(&mut all, 2);
        let asks = all.press_id(&key(1), "vault", "on-mbp");
        assert_eq!(asks.len(), 3);
        let asked = refreshed(
            &mut all,
            asks.into_iter()
                .filter(|ask| ask.computer != key(2))
                .collect(),
        );
        assert!(matches!(
            asked.choices.as_slice(),
            [Choice::Everywhere, Choice::Only(_), Choice::Only(_)]
        ));
        assert_eq!(asked.silent[0].key, key(2));
        let chosen = if tapped_offers { 1 } else { 0 };
        let calls = all.confirm(asked.id, &Choice::Everywhere);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].computer, key(chosen));
        assert_eq!(
            params(&calls[0])["targets"][0]["id"],
            if tapped_offers { "on-mbp" } else { "a" }
        );
        assert_eq!(params(&calls[0])["scope"], "all_computers");
        assert_eq!(
            only(&all).places[2].state,
            PlaceState::Allowed,
            "no synthetic NotReached"
        );
    }
}

#[test]
fn only_this_computer_stays_local_when_fleet_revocation_is_offered() {
    let mut all = one_with(&[offering(&["applied", "queued"])]);
    let asked = press_only_row(&mut all);
    assert!(matches!(
        asked.choices.as_slice(),
        [Choice::Everywhere, Choice::Only(_)]
    ));
    let calls = all.confirm(asked.id, &asked.choices[1]);
    assert_eq!(calls.len(), 1);
    assert_eq!(params(&calls[0])["scope"], "this_computer");
}

#[test]
fn the_fleet_scope_uses_the_selected_inventory_not_the_live_local_choices() {
    let mut all = paired(3);
    let row = offering(&["applied", "queued", "superseded"]);
    for index in 0..3 {
        let mut copy = row.clone();
        if index != 0 {
            copy["fleet"]["computers"][2]["state"] = "applied".into();
        }
        hears(&mut all, index, &vault("v1", &[copy]), NOW);
    }
    let asked = press_only_row(&mut all);
    assert_eq!(asked.choices.len(), 4);
    assert!(matches!(&asked.choices[3], Choice::Only(computer) if computer.key == key(2)));
    let keys: Vec<_> = asked
        .fleet_targets
        .iter()
        .map(|one| one.paired.as_ref().unwrap().key.clone())
        .collect();
    assert_eq!(keys, [key(0), key(1)]);
}

#[test]
fn changing_a_fleet_target_id_invalidates_the_question_even_if_its_label_is_unchanged() {
    let mut row = offering(&["applied", "queued"]);
    let mut all = one_with(std::slice::from_ref(&row));
    let before = press_only_row(&mut all);
    assert_eq!(before.fleet_targets.len(), 2);
    row["fleet"]["computers"][1]["machine_id"] = MACHINES[2].into();
    hears(&mut all, 0, &vault("v2", &[row]), NOW);
    let after = question(&all);
    assert_eq!(
        before.fleet_targets, after.fleet_targets,
        "same name and short id"
    );
    assert_ne!(before.id, after.id);
    assert!(all.confirm(before.id, &Choice::Everywhere).is_empty());
    assert_eq!(all.confirm(after.id, &Choice::Everywhere).len(), 1);
}

#[test]
fn the_fleet_offer_requires_two_distinct_live_members_of_an_explicit_inventory() {
    let valid = offering(&["applied", "queued"]);
    for row in [
        offering(&["applied", "removed", "superseded"]),
        offering(&["expired", "applied"]),
    ] {
        let mut all = one_with(&[row]);
        assert!(matches!(
            press_only_row(&mut all).choices.as_slice(),
            [Choice::Only(_)]
        ));
    }
    let mut sampled = valid.clone();
    sampled["fleet"]["states"] = sampled["fleet"]["computers"].take();
    sampled["fleet"]["computers"] = "fleet".into();
    let mut duplicated = valid.clone();
    duplicated["fleet"]["computers"][1]["machine_id"] = MACHINES[0].into();
    let mut truncated = valid;
    truncated["fleet"]["computers"] = json!(
        (0..65)
            .map(|id| json!({"machine_id": format!("{id:032x}"), "state": "applied"}))
            .collect::<Vec<_>>()
    );
    for row in [sampled, duplicated, truncated] {
        let mut all = one_with(&[row]);
        assert!(matches!(
            press_only_row(&mut all).choices.as_slice(),
            [Choice::Only(_)]
        ));
    }
}

#[test]
fn a_fleet_offer_cannot_remove_an_unknown_effect_or_bypass_the_refusal_signature() {
    let unknown = with(
        offering(&["applied", "queued"]),
        json!({"effect": "new_kind"}),
    );
    let mut all = one_with(&[unknown]);
    assert!(all.press(&only(&all).key).is_empty());

    let mut refusal = shared_refusal("a", &["applied", "queued"]);
    refusal["fleet"]["revoke_all"] = true.into();
    let mut all = one_with(&[refusal]);
    let ask = all.press(&only(&all).key).remove(0);
    let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    assert!(all.to_prepare().is_some());
    assert!(all.confirm(QuestionId(0), &Choice::Everywhere).is_empty());
}

#[test]
fn a_fleet_offer_never_uses_a_stale_or_changed_copy_or_an_old_question() {
    let row = offering(&["applied", "applied"]);
    let mut no_offer = row.clone();
    no_offer["fleet"]["revoke_all"] = false.into();
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", std::slice::from_ref(&row)), NOW);
    hears(&mut all, 1, &vault("v1", &[no_offer.clone()]), NOW);
    let asked = press_only_row(&mut all);
    assert_eq!(asked.choices[0], Choice::Everywhere);
    hears(&mut all, 0, &vault("v2", &[no_offer]), NOW);
    let legacy = question(&all);
    assert!(legacy.fleet_targets.is_empty());
    assert_eq!(
        legacy.choices[0],
        Choice::Everywhere,
        "paired choice still offered"
    );
    assert_ne!(legacy.id, asked.id, "same label, different action");
    assert!(all.confirm(asked.id, &Choice::Everywhere).is_empty());
    let calls = all.confirm(legacy.id, &Choice::Everywhere);
    assert_eq!(calls.len(), 2);
    assert!(
        calls
            .iter()
            .all(|call| params(call)["scope"] == "this_computer")
    );

    let mut all = one_with(std::slice::from_ref(&row));
    let ask = all.press(&only(&all).key).remove(0);
    let mut changed = row.clone();
    changed["fleet"]["grant_id"] = "2".repeat(32).into();
    let _ = all.heard(ask.id, Came::Answer(&vault("v2", &[changed])), NOW);
    assert!(matches!(
        question(&all).choices.as_slice(),
        [Choice::Only(_)]
    ));

    let mut all = one_with(std::slice::from_ref(&row));
    let ask = all.press(&only(&all).key).remove(0);
    let last_read = json!({"module": "vault", "status": "unreachable", "last_read": {"read_at_ms": 1, "grants": [row]}});
    let _ = all.heard(ask.id, Came::Answer(&answer("v2", &[last_read])), NOW);
    assert!(matches!(
        question(&all).choices.as_slice(),
        [Choice::Only(_)]
    ));
}

#[test]
fn a_blind_named_press_and_a_silent_offer_do_not_prove_a_fleet_route() {
    let row = offering(&["applied", "applied"]);
    let mut all = paired(1);
    let ask = all.press_id(&key(0), "vault", "a").remove(0);
    let _ = all.heard(
        ask.id,
        Came::Answer(&vault("v1", std::slice::from_ref(&row))),
        NOW,
    );
    assert!(matches!(
        question(&all).choices.as_slice(),
        [Choice::Only(_)]
    ));

    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", &[row]), NOW);
    hears(
        &mut all,
        1,
        &vault("v1", &[shared("a", &["applied", "applied"])]),
        NOW,
    );
    let asks = all.press(&only(&all).key);
    for ask in asks {
        let unchanged = unchanged("v1");
        let came = if ask.computer == key(0) {
            Came::NoAnswer
        } else {
            Came::Answer(&unchanged)
        };
        let _ = all.heard(ask.id, came, NOW);
    }
    assert!(
        matches!(question(&all).choices.as_slice(), [Choice::Only(computer)] if computer.key == key(1))
    );
}

fn split_copies() -> Permissions {
    let mut all = paired(2);
    let row = offering(&["applied", "applied"]);
    hears(&mut all, 0, &vault("v1", std::slice::from_ref(&row)), NOW);
    let different_text = with(row, json!({"subject_label": "another spelling"}));
    hears(&mut all, 1, &vault("v1", &[different_text]), NOW);
    assert_eq!(all_rows(&all).len(), 2);
    all
}

#[test]
fn fleet_revokes_do_not_overlap_across_split_copies_of_the_exact_grant() {
    let press_at = |all: &mut Permissions, index| {
        let asks = all.press_id(&key(index), "vault", "a");
        refreshed(all, asks)
    };
    let mut all = split_copies();
    let local = press_at(&mut all, 1);
    let only = local
        .choices
        .iter()
        .find(|choice| matches!(choice, Choice::Only(_)))
        .unwrap();
    let local_call = all.confirm(local.id, only).remove(0);
    let other = press_at(&mut all, 0);
    assert!(
        matches!(other.choices.as_slice(), [Choice::Only(_)]),
        "a local revoke is already sending"
    );
    let _ = all.ended(local_call.id, End::NotSent);
    let fleet = press_at(&mut all, 0);
    let fleet_call = all.confirm(fleet.id, &Choice::Everywhere).remove(0);
    let other_key = all_rows(&all)
        .into_iter()
        .find(|row| row.places[0].computer.key == key(1))
        .unwrap()
        .key;
    assert!(all.press(&other_key).is_empty());

    let follow_up = all.ended(fleet_call.id, End::NotKnown).ask.unwrap();
    assert!(
        all.press(&other_key).is_empty(),
        "the fleet outcome is still uncertain"
    );
    let pending = with(
        offering(&["applied", "applied"]),
        json!({"revoke_pending": {"requested_at_ms": 1}}),
    );
    let _ = all.heard(follow_up.id, Came::Answer(&vault("v2", &[pending])), NOW);
    assert!(
        all.press(&other_key).is_empty(),
        "a pending marker does not resolve the fleet action"
    );
    hears(
        &mut all,
        0,
        &vault("v3", &[offering(&["applied", "applied"])]),
        NOW,
    );
    assert_eq!(press_at(&mut all, 1).choices[0], Choice::Everywhere);
}

fn sending_fleet_revoke() -> (Permissions, Call, RowKey) {
    let mut all = split_copies();
    let asks = all.press_id(&key(0), "vault", "a");
    let fleet = refreshed(&mut all, asks);
    let call = all.confirm(fleet.id, &Choice::Everywhere).remove(0);
    let other = all_rows(&all)
        .into_iter()
        .find(|row| row.places[0].computer.key == key(1))
        .unwrap()
        .key;
    (all, call, other)
}

fn assert_later_list_releases_fleet(all: &mut Permissions, other: &RowKey) {
    hears(
        all,
        0,
        &vault("later", &[offering(&["applied", "applied"])]),
        NOW,
    );
    let asks = all.press(other);
    assert_eq!(refreshed(all, asks).choices[0], Choice::Everywhere);
}

#[test]
fn an_incomplete_module_does_not_settle_an_uncertain_or_pending_fleet_revoke() {
    let pending = br#"{"results":[{"module":"vault","id":"a","outcome":"pending"}]}"#;
    for end in [End::NotKnown, End::Answer(pending)] {
        for missing in [
            json!({"incomplete": true}),
            json!({"grants": [offering(&["applied", "applied"]), 1]}),
        ] {
            let (mut all, call, other) = sending_fleet_revoke();
            let follow_up = all.ended(call.id, end).ask.unwrap();
            let module = with(
                module("vault", &[offering(&["applied", "applied"])]),
                missing.clone(),
            );
            let list = answer("incomplete", &[module]);
            let _ = all.heard(follow_up.id, Came::Answer(&list), NOW);
            assert!(
                all.press(&other).is_empty(),
                "the matching row looks allowed, but the list is incomplete: {missing}"
            );
            assert_later_list_releases_fleet(&mut all, &other);
        }
    }
}

#[test]
fn an_unreadable_kept_revoke_cannot_take_over_an_uncertain_fleet_revoke() {
    let (mut all, call, other) = sending_fleet_revoke();
    let follow_up = all.ended(call.id, End::NotKnown).ask.unwrap();
    let unreadable = with(offering(&["applied", "applied"]), json!({"revoke": null}));
    let list = vault("unreadable", &[unreadable]);
    let _ = all.heard(follow_up.id, Came::Answer(&list), NOW);
    assert!(
        all.press(&other).is_empty(),
        "an unreadable kept row says nothing about the fleet request"
    );
    assert_later_list_releases_fleet(&mut all, &other);
}

#[test]
fn a_complete_answer_asked_during_a_fleet_call_cannot_settle_its_outcome() {
    let (mut all, call, other) = sending_fleet_revoke();
    let kept = with(
        offering(&["applied", "applied"]),
        json!({"revoke": {"scope": "this_computer"}}),
    );
    hears(
        &mut all,
        0,
        &vault("while-sending", std::slice::from_ref(&kept)),
        NOW,
    );
    assert!(
        all.press(&other).is_empty(),
        "a list cannot settle a sending call"
    );
    let older = all.ask(&key(0)).unwrap();
    let _ = all.ended(call.id, End::NotKnown);
    let _ = all.heard(older.id, Came::Answer(&vault("older", &[kept])), NOW);
    assert!(
        all.press(&other).is_empty(),
        "the response arrived after the call, but the request did not"
    );
    assert_later_list_releases_fleet(&mut all, &other);
}

#[test]
fn fleet_revoke_success_and_refusal_only_update_the_called_copy() {
    for outcome in ["revoked", "refused"] {
        let row = offering(&["applied", "applied"]);
        let mut all = paired(2);
        for index in 0..2 {
            hears(
                &mut all,
                index,
                &vault("v1", std::slice::from_ref(&row)),
                NOW,
            );
        }
        let asked = press_only_row(&mut all);
        let calls = all.confirm(asked.id, &Choice::Everywhere);
        assert_eq!(calls.len(), 1);
        let reply = json!({"results": [{"module": "vault", "id": "a", "outcome": outcome, "code": "row_changed", "message": "The provider replied."}]}).to_string();
        let ended = all.ended(calls[0].id, End::Answer(reply.as_bytes()));
        assert_eq!(ended.ask.unwrap().computer, key(0));
        let row = only(&all);
        assert_eq!(row.places[1].state, PlaceState::Allowed);
        assert!(!row.revoked);
        if outcome == "revoked" {
            assert_eq!(
                row.places[0].state,
                PlaceState::Revoked {
                    stopping: false,
                    why: None
                }
            );
            assert_eq!(all.page().said.len(), 1);
        } else {
            assert_eq!(
                row.places[0].state,
                PlaceState::NotRevoked(NotRevoked::RowChanged, None)
            );
            assert!(all.page().said.is_empty());
        }
    }
}

#[test]
fn a_pending_removal_blocks_fleet_overlap_but_not_another_row_of_the_grant() {
    let mut all = split_copies();
    let other_row = |all: &Permissions| {
        all_rows(all)
            .into_iter()
            .find(|row| row.places[0].computer.key == key(1))
            .unwrap()
            .key
    };
    let mut pending = with(
        offering(&["applied", "applied"]),
        json!({"revoke_pending": {}}),
    );
    hears(
        &mut all,
        0,
        &vault("v2", std::slice::from_ref(&pending)),
        NOW,
    );
    let asks = all.press(&other_row(&all));
    assert!(matches!(
        refreshed(&mut all, asks).choices.as_slice(),
        [Choice::Only(_)]
    ));

    pending["revoke"] = json!({"scope": "all_computers", "computers": []});
    hears(
        &mut all,
        0,
        &vault("v3", std::slice::from_ref(&pending)),
        NOW,
    );
    assert!(all.press(&other_row(&all)).is_empty());

    pending["fleet"]["row_key"] = "agent:ada|a-different-row|*".into();
    hears(&mut all, 0, &vault("v4", &[pending]), NOW);
    let asks = all.press(&other_row(&all));
    assert_eq!(refreshed(&mut all, asks).choices[0], Choice::Everywhere);
}

#[test]
fn changing_the_pairing_invalidates_the_fleet_question_and_unpairing_drops_the_lock() {
    let row = offering(&["applied", "applied"]);
    let mut all = one_with(std::slice::from_ref(&row));
    let original = press_only_row(&mut all);
    assert_eq!(original.choices[0], Choice::Everywhere);
    all.set_computers(vec![computer(0), computer(1)]);
    assert!(all.confirm(original.id, &Choice::Everywhere).is_empty());
    hears(&mut all, 1, &vault("v1", &[row]), NOW);
    let asked = press_only_row(&mut all);
    let call = all.confirm(asked.id, &Choice::Everywhere).remove(0);
    assert_eq!(call.computer, key(0));
    let _ = all.ended(call.id, End::NotKnown);
    all.set_computers(vec![computer(1)]);
    assert!(all.asking().is_none());
    assert!(!only(&all).revoked);
    assert!(all.ended(call.id, End::NotSent).ask.is_none());
    let asked = press_only_row(&mut all);
    let calls = all.confirm(asked.id, &Choice::Everywhere);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].computer, key(1));
}

#[test]
fn confirm_all_prepares_sixty_four_and_leaves_the_sixty_fifth_waiting() {
    let holder = HolderKey::Fonso("ada".into());
    for (records, remaining) in [(64, 0), (65, 1)] {
        let rows: Vec<_> = (0..records)
            .map(|index| {
                let mut row = waits(&format!("{index:03}"), '1');
                row["fleet"]["grant_id"] = format!("{index:032x}").into();
                row["fleet"]["record_digest"] = format!("{index:064x}").into();
                row
            })
            .collect();
        let mut all = one_with(&rows);
        assert_eq!(all.holder(&holder, NOW).confirm_all[0].count, records);
        let asks = all.press_confirm_all(&holder, &key(0));
        assert_eq!(asks.len(), 1);
        let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
        let prepare = all.to_prepare().expect("a request to prepare");
        let params: Value = serde_json::from_str(&prepare.params).expect("JSON parameters");
        let targets = params["targets"].as_array().expect("targets");
        let ids: Vec<_> = targets.iter().map(|target| &target["id"]).collect();
        let expected: Vec<_> = (0..64).map(|index| json!(format!("{index:03}"))).collect();
        assert_eq!(
            ids,
            expected.iter().collect::<Vec<_>>(),
            "{records} waiting"
        );

        // A subsequent list says the prepared permissions no longer wait for confirmation.
        all.dismiss();
        let updated: Vec<_> = rows
            .into_iter()
            .map(|row| {
                if ids.contains(&&row["id"]) {
                    without(row, "waiting")
                } else {
                    row
                }
            })
            .collect();
        hears(&mut all, 0, &vault("v2", &updated), NOW);
        let page = all.holder(&holder, NOW);
        assert!(page.confirm_all.is_empty());
        let waiting: Vec<_> = page
            .rows
            .iter()
            .filter(|row| row.places[0].can_confirm)
            .collect();
        assert_eq!(waiting.len(), remaining);
        if let Some(row) = waiting.first() {
            assert_eq!(row.subject.as_str(), "key 064");
        }
    }
}
