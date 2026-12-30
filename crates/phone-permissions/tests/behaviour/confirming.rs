//! Permissions that wait for the person on one computer, refusals of several computers, and the way to what is signed for them.

use crate::support::*;

fn read(file: &str) -> Value {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/permissions-sign-v1");
    let sample = std::fs::read(root.join(file)).expect("a sample");
    serde_json::from_slice(&sample).expect("JSON")
}

fn list_is(all: &mut Permissions, asks: Vec<Ask>, body: &[u8]) -> Option<Prepare> {
    for ask in asks {
        let _ = all.heard(ask.id, Came::Answer(body), NOW);
    }
    all.to_prepare()
}

fn on_two(first: &[Value], second: &[Value]) -> Permissions {
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", first), NOW);
    hears(&mut all, 1, &vault("v1", second), NOW);
    all
}

fn targets(prepare: &Prepare) -> Vec<String> {
    let params: Value = serde_json::from_str(&prepare.params).expect("JSON");
    let targets = params["targets"].as_array().expect("targets");
    let id = |one: &Value| one["id"].as_str().expect("an id").to_owned();
    targets.iter().map(id).collect()
}

fn refused(code: &str, ids: &[&str]) -> Vec<u8> {
    let targets: Vec<Value> = (ids.iter())
        .map(|id| json!({"module": "vault", "id": id}))
        .collect();
    let refusal = json!({"outcome": "refused", "code": code, "targets": targets});
    refusal.to_string().into_bytes()
}

// The rows

#[test]
fn a_permission_that_waits_says_so_at_its_computer() {
    let one = waits("a", '1');
    let all = on_two(
        std::slice::from_ref(&one),
        &[without(one.clone(), "waiting")],
    );
    let row = only(&all);
    let waiting: Vec<_> = (row.places.iter())
        .map(|place| (place.waiting, place.can_confirm))
        .collect();
    assert_eq!(waiting, [(Some(Waiting::NeedsCheck), true), (None, false)]);
    assert_eq!(
        (row.counts, row.offer),
        (true, Offer::Revoke),
        "it can go like any other"
    );
    assert_eq!(all.page().holders[0].count, 1, "it counts on the other one");

    // Nobody says that it counts anywhere.
    let mut alone = one;
    alone["fleet"]["computers"][1]["state"] = "removed".into();
    let all = one_with(&[alone, row_b()]);
    let rows = all_rows(&all);
    assert_eq!((rows[0].counts, rows[1].counts), (false, true));
    assert_eq!(all.page().holders[0].count, 1);
}

fn row_b() -> Value {
    row("b")
}

#[test]
fn only_what_this_version_understands_can_be_confirmed() {
    let one = waits("a", '1');
    let with_fleet = |change: Value| {
        let fleet = with(one["fleet"].clone(), change);
        with(one.clone(), json!({"fleet": fleet}))
    };
    let other = Some(Waiting::Other);
    let check = Some(Waiting::NeedsCheck);
    for (row, waiting) in [
        (
            with(one.clone(), json!({"waiting": {"reason": "tomorrow"}})),
            other,
        ),
        (with(one.clone(), json!({"waiting": {}})), other),
        (with(one.clone(), json!({"waiting": true})), other),
        (with(one.clone(), json!({"waiting": null})), None),
        (with_fleet(json!({"record_digest": "short"})), check),
        (without(one.clone(), "fleet"), check),
        (with(one.clone(), json!({"revoke_pending": {}})), check),
        (
            with(
                shared_refusal("a", &["applied"]),
                json!({"waiting": {"reason": "needs_check"}}),
            ),
            check,
        ),
        (
            with(one.clone(), json!({"effect": "hold_for_review"})),
            check,
        ),
    ] {
        let mut all = one_with(std::slice::from_ref(&row));
        let place = &only(&all).places[0];
        assert_eq!(
            (place.waiting, place.can_confirm),
            (waiting, false),
            "{row}"
        );
        assert!(
            all.press_confirm(&only(&all).key, &key(0)).is_empty(),
            "{row}"
        );
    }
}

/// The page would say that something is forbidden where it isn't.
#[test]
fn a_refusal_says_where_it_is_not_there_yet() {
    let of_all = |states: Value| {
        let mut row = shared_refusal("a", &[]);
        row["fleet"]["computers"] = "fleet".into();
        row["fleet"]["states"] = states;
        row
    };
    let state = |index: usize, state: &str| json!({"machine_id": MACHINES[index], "name": NAMES[index], "state": state});
    let missing = |all: &Permissions| -> Vec<(String, AllowedState, NotHere)> {
        let row = only(all);
        assert!(row.everywhere);
        let name = |one: &Elsewhere| {
            one.computer
                .paired
                .as_ref()
                .expect("paired")
                .name
                .to_string()
        };
        let its = row.elsewhere.iter();
        its.map(|one| (name(one), one.state, one.why)).collect()
    };
    let not_there = |state| vec![("mbp".to_owned(), state, NotHere::NotThereYet)];
    for (states, expected) in [
        (json!([]), not_there(AllowedState::NotConfirmed)),
        (json!([state(1, "queued")]), not_there(AllowedState::Queued)),
        (
            json!([state(1, "refused")]),
            not_there(AllowedState::Refused),
        ),
        // Its own list knows better.
        (
            json!([state(1, "applied")]),
            not_there(AllowedState::NotConfirmed),
        ),
        (json!([state(1, "superseded")]), Vec::new()),
    ] {
        let mut all = on_two(&[of_all(states.clone())], &[]);
        assert_eq!(missing(&all), expected, "{states}");
        // Without that module there's nothing that could be forbidden.
        hears(&mut all, 1, &answer("v2", &[module("browser", &[])]), NOW);
        let still: Vec<_> = missing(&all)
            .into_iter()
            .filter(|one| one.2 == NotHere::NotThereYet)
            .collect();
        assert!(still.is_empty(), "{still:?}");
    }
    // A permission that a computer doesn't have needs no warning.
    let all = on_two(&[shared("a", &["applied", "queued"])], &[]);
    assert!(only(&all).elsewhere.is_empty());
}

/// Its module hasn't confirmed the removal, so it may still count.
#[test]
fn a_kept_row_that_waits_for_its_module_is_a_pending_revoke() {
    let kept = json!({"revoke": {"scope": "all_computers", "computers": []}, "revoke_pending": {"requested_at_ms": 5}});
    let all = one_with(&[with(shared("a", &["pending", "applied"]), kept)]);
    let row = only(&all);
    let pending = PlaceState::Pending {
        since: Some(5),
        message: None,
        why: None,
    };
    assert_eq!(
        (states(&row), row.revoked, row.offer),
        (vec![pending], false, Offer::Nothing)
    );
    assert_eq!(all.page().holders[0].count, 1);
}

// The press

/// Rows like those of the recorded permissions, for this call of a computer.
fn recorded_rows(prepare: &Value) -> Vec<Value> {
    let lift = prepare["params"]["action"] == "lift";
    let targets = prepare["params"]["targets"].as_array().unwrap();
    let row = |(index, target): (usize, &Value)| {
        let mut fleet = json!({
            "record_digest": target["record_digest"], "row_key": format!("row {index}"), "computers": "fleet", "states": [],
        });
        fleet[if lift { "deny_id" } else { "grant_id" }] = "a".repeat(32).into();
        let mut row = json!({
            "id": target["id"], "module": target["module"], "holder": {"kind": "every_agent"}, "subject_label": "Send email",
            "scope": "target_rule", "scope_label": format!("row {index}"), "fleet": fleet,
        });
        match lift {
            true => row["effect"] = "deny".into(),
            false => row["waiting"] = json!({"reason": "needs_check"}),
        }
        row
    };
    targets.iter().enumerate().map(row).collect()
}

fn by_module(rows: &[Value]) -> Vec<u8> {
    let mut names: Vec<&str> = rows
        .iter()
        .map(|row| row["module"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    names.dedup();
    let modules: Vec<Value> = (names.iter())
        .map(|name| {
            let its = rows.iter().filter(|row| row["module"] == **name);
            module(name, &its.cloned().collect::<Vec<_>>())
        })
        .collect();
    answer("v1", &modules)
}

#[test]
fn what_a_computer_prepares_is_asked_for_as_it_was_recorded() {
    let any = HolderKey::AnyFonso;
    let confirmed = read("confirm.json");
    let lifted = read("lift.json");
    let refusals = read("refusals.json");
    let mut calls: Vec<(String, &Value)> = Vec::new();
    for (name, case) in confirmed.as_object().unwrap() {
        calls.push((name.clone(), &case["prepare"]));
    }
    let second = &confirmed["one_permission"]["confirmed_on_a_second_device"]["prepare"];
    calls.push(("on a second device".to_owned(), second));
    for name in ["prepare_not_a_provider", "prepare_module_does_not_answer"] {
        calls.push((name.to_owned(), &refusals[name]));
    }
    for (name, call) in &calls {
        let rows = recorded_rows(call);
        let list = by_module(&rows);
        let mut all = paired(1);
        hears(&mut all, 0, &list, NOW);
        let page = all.holder(&any, NOW);
        let asks = match page.confirm_all.first() {
            Some(several) => {
                assert_eq!(*several.computer.name, *"studio");
                all.press_confirm_all(&any, &key(0))
            }
            None => all.press_confirm(&page.rows[0].key, &key(0)),
        };
        let prepare = list_is(&mut all, asks, &list).expect("something is prepared");
        let mut sent: Value = serde_json::from_str(&prepare.params).unwrap();
        // The order of the page isn't that of the samples, and it means nothing.
        let sort = |params: &mut Value| {
            let targets = params["targets"].as_array_mut().unwrap();
            targets.sort_by_key(|one| (one["id"].to_string(), one["module"].to_string()));
        };
        let mut recorded = call["params"].clone();
        sort(&mut sent);
        sort(&mut recorded);
        assert_eq!(sent, recorded, "{name}");
    }
    assert_eq!(calls.len(), 7);

    // One press lifts one refusal, so each of the recorded targets is a call of its own here.
    let recorded = &lifted["denials_of_other_computers"]["prepare"];
    for row in recorded_rows(recorded) {
        let list = by_module(std::slice::from_ref(&row));
        let mut all = paired(1);
        hears(&mut all, 0, &list, NOW);
        let asks = all.press(&only(&all).key);
        let prepare = list_is(&mut all, asks, &list).unwrap();
        assert_eq!(
            all.asking(),
            Some(&Asking::Reading),
            "nothing is asked before the sheet"
        );
        let (id, digest) = (&row["id"], &row["fleet"]["record_digest"]);
        assert_eq!(
            prepare.params,
            format!(
                r#"{{"action":"lift","clientFeatures":["permissions-sign"],"targets":[{{"module":"plexus","id":{id},"record_digest":{digest}}}]}}"#
            )
        );
        let targets = recorded["params"]["targets"].as_array().unwrap();
        assert!(
            targets
                .iter()
                .any(|one| one["id"] == *id && one["record_digest"] == *digest)
        );
    }
}

#[test]
fn the_list_is_read_first_and_only_what_was_pressed_is_prepared() {
    let mut all = one_with(&[waits("a", '1')]);
    let row = only(&all).key;
    let asks = all.press_confirm(&row, &key(0));
    assert_eq!((asks.len(), all.to_prepare()), (1, None));
    assert!(
        all.press_confirm(&row, &key(1)).is_empty(),
        "it doesn't wait there"
    );

    let one = waits("a", '1');
    for other in [
        vec![],
        vec![without(one.clone(), "waiting")],
        vec![waits("a", '2')],
        vec![with(
            one.clone(),
            json!({"scope_label": "use it for everything"}),
        )],
        vec![with(one.clone(), json!({"revoke_pending": {}}))],
    ] {
        let mut all = one_with(std::slice::from_ref(&one));
        let asks = all.press_confirm(&row, &key(0));
        assert_eq!(list_is(&mut all, asks, &vault("v2", &other)), None);
        let Some(Asking::NothingLeft(left_out)) = all.asking() else {
            panic!("{:?}", all.asking());
        };
        assert_eq!(left_out[0].why, WhyLeftOut::Changed);
        assert_eq!(left_out[0].row.words.as_str(), "use a for the weather");
        assert!(all.again().len() == 1, "the person can look once more");
    }
    // How far it is elsewhere is another thing.
    let mut further = one.clone();
    further["fleet"]["computers"][1]["state"] = "queued".into();
    let mut all = one_with(&[one]);
    let asks = all.press_confirm(&row, &key(0));
    assert!(list_is(&mut all, asks, &vault("v2", &[further])).is_some());
}

#[test]
fn what_was_allowed_together_is_confirmed_together() {
    let marble = with(
        waits("b", '1'),
        json!({"agent_id": "bo", "holder": {"kind": "agent", "agent_id": "bo"}}),
    );
    let rows = [waits("a", '1'), marble, waits("c", '2'), row("d")];
    let mut all = one_with(&rows);
    let ada = HolderKey::Fonso("ada".into());
    let asks = all.press_confirm(&all.holder(&ada, NOW).rows[0].key, &key(0));
    let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(targets(&prepare), ["a", "b"]);
    // For Bo there's only one, and he needs no second button.
    let count = |all: &Permissions, holder: &str| {
        let page = all.holder(&HolderKey::Fonso(holder.into()), NOW);
        page.confirm_all.first().map(|one| one.count)
    };
    assert_eq!((count(&all, "ada"), count(&all, "bo")), (Some(2), None));
    let asks = all.press_confirm_all(&ada, &key(0));
    let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(targets(&prepare), ["a", "c", "b"]);
}

/// `count` records of one row each.
fn many_that_wait(count: usize, rows_of_each: usize) -> Vec<Value> {
    let one = |index: usize| {
        let mut row = waits(&format!("{index:03}"), '1');
        let record = index / rows_of_each;
        row["fleet"]["grant_id"] = format!("{record:032x}").into();
        row["fleet"]["record_digest"] = format!("{record:064x}").into();
        row
    };
    (0..count * rows_of_each).map(one).collect()
}

#[test]
fn an_oversized_preparation_never_authorizes_a_smaller_set() {
    for (name, body) in [
        (
            "too_many_permissions",
            include_str!("../../fixtures/causes-cingulate-v1/too_many_permissions.json"),
        ),
        (
            "permission_too_large",
            include_str!("../../fixtures/causes-cingulate-v1/permission_too_large.json"),
        ),
    ] {
        let refusal: Value = serde_json::from_str(body).unwrap();
        assert_eq!(refusal["detail"]["causes"][0]["code"], name);
        let code = refusal["code"].as_str().unwrap();
        assert_eq!(code, "elicitation_request_too_large");
        let mut all = one_with(&many_that_wait(4, 1));
        let ada = HolderKey::Fonso("ada".into());
        let asks = all.press_confirm_all(&ada, &key(0));
        let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
        assert_eq!(targets(&prepare).len(), 4);
        let result = all.prepared(prepare.id, Came::Refused(code, None));
        assert!(result.ask.is_none());
        assert!(matches!(all.asking(), Some(Asking::CantSign { .. })));
        assert!(all.to_prepare().is_none());
    }
}

#[test]
fn one_press_abbreviates_targets_without_splitting_records() {
    let ada = HolderKey::Fonso("ada".into());
    let all_of = |rows: &[Value]| {
        let mut all = one_with(rows);
        let count = all.holder(&ada, NOW).confirm_all[0].count;
        let asks = all.press_confirm_all(&ada, &key(0));
        (
            count,
            targets(&list_is(&mut all, asks, &unchanged("v1")).unwrap()),
        )
    };
    // All rows of 32 records fit; one more record needs one row for each.
    let (count, asked) = all_of(&many_that_wait(32, 2));
    assert_eq!((count, asked.len()), (32, 64));
    let (count, asked) = all_of(&many_that_wait(33, 2));
    assert_eq!((count, asked.len()), (33, 33));
    assert_eq!(asked[1], "002");
}

/// It counts already, and its signature takes some seconds more.
#[test]
fn a_refusal_that_is_not_signed_yet_can_be_lifted_in_a_moment() {
    let mut all = one_with(&[shared_refusal("a", &["applied"; 2])]);
    let asks = all.press(&only(&all).key);
    let first = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    let not_yet = refused("record_not_ready", &["a"]);
    let _ = all.prepared(first.id, Came::Answer(&not_yet));
    assert!(
        matches!(all.asking(), Some(Asking::NothingLeft(left)) if left.len() == 1 && left[0].why == WhyLeftOut::NotReady)
    );
    let asks = all.again();
    let second = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(second.params, first.params);
}

/// The device that signed it has a clock that is two hours fast.
#[test]
fn a_refusal_that_is_dated_ahead_says_from_when_it_can_be_lifted() {
    for (sent, moment) in [
        (json!(1_798_210_800_000_i64), Some(1_798_210_800_000)),
        (Value::Null, None),
    ] {
        let mut all = one_with(&[shared_refusal("a", &["applied"; 2])]);
        let asks = all.press(&only(&all).key);
        let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
        let mut ahead: Value = serde_json::from_slice(&refused("dated_ahead", &["a"])).unwrap();
        ahead["from_ms"] = sent;
        let _ = all.prepared(prepare.id, Came::Answer(ahead.to_string().as_bytes()));
        let Some(Asking::NothingLeft(left)) = all.asking() else {
            panic!("{:?}", all.asking());
        };
        assert_eq!(left[0].why, WhyLeftOut::NotBefore(moment));
    }
}

/// The others go on, after another look at the list.
#[test]
fn a_row_that_a_computer_refuses_to_prepare_is_left_out_with_its_whole_record() {
    let mut second = waits("b", '1');
    second["fleet"]["row_key"] = "agent:ada|b|*".into();
    let rows = [waits("a", '1'), second, waits("c", '2'), waits("d", '3')];
    let ada = HolderKey::Fonso("ada".into());
    let mut all = one_with(&rows);
    let asks = all.press_confirm_all(&ada, &key(0));
    let first = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(targets(&first).len(), 4);
    let prepared = all.prepared(first.id, Came::Answer(&refused("row_changed", &["b"])));
    assert_eq!(all.to_prepare(), None, "the list comes first");
    assert_eq!(all.asking(), Some(&Asking::Reading));
    let second = list_is(
        &mut all,
        prepared.ask.into_iter().collect(),
        &unchanged("v1"),
    )
    .unwrap();
    assert_eq!(targets(&second), ["c", "d"]);
    assert_eq!(
        all.prepared(first.id, Came::NoAnswer),
        Prepared::default(),
        "that one is over"
    );
    let prepared = all.prepared(
        second.id,
        Came::Answer(&refused("module_unreachable", &["c", "d"])),
    );
    assert!(prepared.ask.is_some());
    let Some(Asking::NothingLeft(left_out)) = all.asking() else {
        panic!("{:?}", all.asking());
    };
    let why: Vec<bool> = (left_out.iter())
        .map(|one| matches!(&one.why, WhyLeftOut::ModuleAway { module, computer } if *module.name == *"Credential Vault" && *computer.name == *"studio"))
        .collect();
    assert_eq!(why, [false, false, true, true]);
    // It begins with the list again, and with everything that was pressed.
    let asks = all.again();
    assert_eq!(all.asking(), Some(&Asking::Reading));
    let third = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(targets(&third).len(), 4);
}

#[test]
fn every_recorded_refusal_of_a_preparation_has_its_state() {
    let samples = read("refusals.json");
    let mut count = 0;
    for (name, sample) in samples.as_object().unwrap() {
        if sample["method"] != "permissions.prepare" {
            continue;
        }
        count += 1;
        let ids: Vec<&str> = (sample["reply"]["targets"].as_array().into_iter().flatten())
            .map(|one| one["id"].as_str().unwrap())
            .collect();
        // The row that the computer names is the one that was pressed.
        let id = ids.first().copied().unwrap_or("mail-1-agent-cedar");
        let name_of_module = sample["reply"]["targets"][0]["module"]
            .as_str()
            .unwrap_or("plexus");
        let row = with(waits(id, '1'), json!({"module": name_of_module}));
        let list = by_module(std::slice::from_ref(&row));
        let mut all = paired(1);
        hears(&mut all, 0, &list, NOW);
        let asks = all.press_confirm(&only(&all).key, &key(0));
        let prepare = list_is(&mut all, asks, &list).unwrap();
        let reply = sample["reply"].to_string();
        let came = match sample["error"]["code"].as_str() {
            Some(code) => Came::Refused(code, None),
            None => Came::Answer(reply.as_bytes()),
        };
        let _ = all.prepared(prepare.id, came);
        let studio = "studio";
        let is_right = match (sample["reply"]["code"].as_str(), all.asking().unwrap()) {
            (Some(code), Asking::NothingLeft(left_out)) => match &left_out[0].why {
                WhyLeftOut::Changed => code == "row_changed",
                WhyLeftOut::ModuleAway { module, computer } => {
                    code == "module_unreachable"
                        && *module.id == *"cerebellum"
                        && *computer.name == *studio
                }
                WhyLeftOut::NotReady => code == "record_not_ready",
                WhyLeftOut::NotBefore(from) => {
                    let recorded = sample["reply"]["from_ms"].as_i64();
                    code == "dated_ahead" && recorded.is_some() && *from == recorded
                }
                WhyLeftOut::NotPossible => code == "not_a_provider",
            },
            (None, Asking::NotAllowed { computer, .. }) => {
                name == "prepare_from_a_module" && *computer.name == *studio
            }
            (None, Asking::CantSign { .. }) => {
                sample["error"]["code"] == "elicitation_invalid_request"
            }
            _ => false,
        };
        assert!(is_right, "{name}: {:?}", all.asking());
    }
    assert_eq!(count, 14);
}

#[test]
fn an_answer_that_makes_no_sense_signs_nothing() {
    let pressed = || {
        let mut all = one_with(&[waits("a", '1')]);
        let asks = all.press_confirm(&only(&all).key, &key(0));
        let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
        (all, prepare.id)
    };
    for body in [
        "[]".to_owned(),
        "{}".to_owned(),
        json!({"outcome": "refused", "code": "row_changed"}).to_string(),
        json!({"outcome": "refused", "code": "a word of tomorrow", "targets": []}).to_string(),
        String::from_utf8(refused("row_changed", &["another"])).unwrap(),
        json!({"outcome": "done", "records": []}).to_string(),
    ] {
        let (mut all, id) = pressed();
        let _ = all.prepared(id, Came::Answer(body.as_bytes()));
        assert!(
            matches!(all.asking(), Some(Asking::CantSign { why: None, .. })),
            "{body}"
        );
    }
    for came in [
        Came::NoAnswer,
        Came::Refused("permissions_unavailable", None),
    ] {
        let (mut all, id) = pressed();
        let _ = all.prepared(id, came);
        assert!(matches!(all.asking(), Some(Asking::NoAnswer { .. })));
        // A list that comes meanwhile doesn't begin anything by itself.
        hears(&mut all, 0, &unchanged("v1"), NOW);
        assert!(matches!(all.asking(), Some(Asking::NoAnswer { .. })));
        assert_eq!(all.to_prepare(), None);
        assert_eq!(all.again().len(), 1);
    }
    let (mut all, id) = pressed();
    all.dismiss();
    assert_eq!(all.prepared(id, Came::Answer(b"{}")), Prepared::default());
    assert_eq!(all.asking(), None);
}

/// All computers that have the refusal are read, and one of them is enough: a lift counts on all.
#[test]
fn a_refusal_of_several_computers_is_lifted_at_the_one_that_answers_first() {
    let no = shared_refusal("a", &["applied"; 2]);
    let mut all = on_two(std::slice::from_ref(&no), std::slice::from_ref(&no));
    let row = only(&all);
    assert_eq!((row.places.len(), row.offer), (2, Offer::AllowAgain));
    let mut asks = all.press(&row.key);
    assert_eq!(asks.len(), 2);
    asks.reverse();
    let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(prepare.computer, key(1));

    is_silent(&mut all, 1);
    let mut asks = all.press(&row.key);
    asks.truncate(1);
    let prepare = list_is(&mut all, asks, &unchanged("v1")).unwrap();
    assert_eq!(
        prepare.computer,
        key(0),
        "nobody waits for the one that was silent before"
    );
}

// A computer that wants a signature, although its list didn't say so

const LIFT: &[u8] = br#"{"outcome":"refused","code":"lift_required"}"#;

/// The person takes a refusal away as if it were one of this computer alone, and the computer wants a signature for it.
fn refused_with_lift() -> (Permissions, Ended) {
    let mut all = one_with(&[with(row("a"), json!({"effect": "deny"}))]);
    let (mut all, call) = taken_away(&mut all);
    let ended = all.ended(call.id, End::Answer(LIFT));
    (all, ended)
}

fn taken_away(all: &mut Permissions) -> (Permissions, Call) {
    let mut all = std::mem::take(all);
    let asks = all.press(&only(&all).key);
    assert_eq!(list_is(&mut all, asks, &unchanged("v1")), None);
    let asked = question(&all);
    let call = all.confirm(asked.id, &asked.choices[0]).remove(0);
    (all, call)
}

#[test]
fn an_old_row_leads_to_the_signed_way_by_itself() {
    let (mut all, ended) = refused_with_lift();
    let ask = ended.ask.unwrap();
    assert!(!ask.params.contains("since_version"), "{}", ask.params);
    assert_eq!(all.asking(), Some(&Asking::Reading));
    assert_eq!(
        states(&only(&all)),
        [PlaceState::Allowed],
        "it's no failure"
    );
    let list = vault("v2", &[shared_refusal("a", &["applied"])]);
    assert_eq!(
        targets(&list_is(&mut all, vec![ask], &list).unwrap()),
        ["a"]
    );
}

#[test]
fn a_computer_that_still_does_not_say_for_what_ends_it() {
    let (mut all, ended) = refused_with_lift();
    let list = vault("v2", &[with(row("a"), json!({"effect": "deny"}))]);
    assert_eq!(
        list_is(&mut all, ended.ask.into_iter().collect(), &list),
        None
    );
    assert_eq!(all.asking(), None);
    let why = NotRevoked::Refused {
        code: Some("lift_required".into()),
    };
    assert_eq!(states(&only(&all)), [PlaceState::NotRevoked(why, None)]);
}

#[test]
fn nothing_opens_by_itself_over_something_else_or_after_the_page_was_left() {
    let rows = [with(row("a"), json!({"effect": "deny"})), row("b")];
    let start = || {
        let mut all = one_with(&rows);
        let first = all_rows(&all)[0].key.clone();
        let asks = all.press(&first);
        assert_eq!(list_is(&mut all, asks, &unchanged("v1")), None);
        let asked = question(&all);
        let call = all.confirm(asked.id, &asked.choices[0]).remove(0);
        (all, call)
    };
    let (mut all, call) = start();
    let _ = all.press(&all_rows(&all)[1].key.clone());
    let _ = all.ended(call.id, End::Answer(LIFT));
    assert!(matches!(
        states(&all_rows(&all)[0])[..],
        [PlaceState::NotRevoked(..)]
    ));

    let (mut all, call) = start();
    all.close();
    assert!(all.ended(call.id, End::Answer(LIFT)).ask.is_some());
    assert_eq!(all.asking(), None);
    assert_eq!(states(&all_rows(&all)[0]), [PlaceState::Allowed]);

    // Only the sheet with the question was left, and the page below it still shows the rule.
    let (mut all, call) = start();
    all.close_over_the_rules();
    assert!(all.ended(call.id, End::Answer(LIFT)).ask.is_some());
    assert_eq!(all.asking(), None);
}
