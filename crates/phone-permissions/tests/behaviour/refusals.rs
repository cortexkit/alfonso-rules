//! Taking a refusal away: "Allow again", with the check of the person.

use crate::support::*;

fn refusal(id: &str) -> Value {
    with(row(id), json!({"effect": "deny"}))
}

/// The only row is pressed, and its computers say that nothing has changed.
fn press(all: &mut Permissions) -> Question {
    let asks = all.press(&only(all).key);
    assert!(!asks.is_empty());
    for ask in asks {
        let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    question(all)
}

fn sent(all: &mut Permissions) -> Call {
    let asked = press(all);
    let mut calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    calls.remove(0)
}

#[test]
fn a_refusal_can_be_taken_away_and_the_question_says_so() {
    let mut all = one_with(&[refusal("a")]);
    assert_eq!(only(&all).offer, Offer::AllowAgain);
    let asked = press(&mut all);
    assert_eq!(asked.change, Change::AllowAgain);
    assert_eq!(asked.sentence.unwrap().as_str(), "use a for the weather");
    assert!(asked.asks_again);
    assert!(asked.counts_again.is_empty());

    let mut all = one_with(&[row("a")]);
    assert_eq!(press(&mut all).change, Change::Revoke);
}

#[test]
fn the_call_is_that_of_a_revoke_and_the_row_says_that_the_computer_asks() {
    let mut all = one_with(&[refusal("a")]);
    let call = sent(&mut all);
    assert_eq!(call.params, r#"{"module":"vault","id":"a"}"#);
    let row = only(&all);
    let asks_the_person = true;
    assert_eq!(states(&row), [PlaceState::Revoking { asks_the_person }]);
    assert_eq!((row.offer, row.effect), (Offer::Nothing, Effect::Refused));
}

/// Yes, no, too late, and no answer at all. Whatever isn't a yes leaves the refusal where it is.
#[test]
fn each_end_of_the_check_has_its_state() {
    let declined = br#"{"outcome":"refused","code":"operator_confirmation_declined"}"#;
    let envelope = br#"{"error":{"code":"operator_confirmation_declined","message":"x: y"}}"#;
    let not_verified = PlaceState::NotRevoked(NotRevoked::NotVerified, None);
    for (end, state) in [
        (
            End::Answer(br#"{"outcome":"revoked"}"#),
            PlaceState::Revoked {
                stopping: false,
                why: None,
            },
        ),
        (End::Answer(declined), not_verified.clone()),
        (End::Answer(envelope), not_verified.clone()),
        (
            End::Refused("operator_confirmation_declined", None),
            not_verified,
        ),
        (End::NotSent, PlaceState::NotReached),
        (End::NotKnown, PlaceState::NotKnown),
    ] {
        let mut all = one_with(&[refusal("a")]);
        let call = sent(&mut all);
        let ended = all.ended(call.id, end);
        let row = only(&all);
        assert_eq!(states(&row), std::slice::from_ref(&state), "{end:?}");
        let is_done = state
            == PlaceState::Revoked {
                stopping: false,
                why: None,
            };
        assert_eq!((row.revoked, row.effect), (is_done, Effect::Refused));
        let can_try_again = if is_done {
            Offer::Nothing
        } else {
            Offer::AllowAgain
        };
        assert_eq!(row.offer, can_try_again, "{end:?}");
        // A list that still has it is right, whatever was said.
        if let Some(ask) = ended.ask {
            let _ = all.heard(ask.id, Came::Answer(&vault("v2", &[refusal("a")])), NOW);
            assert!(!only(&all).revoked);
            assert_eq!(only(&all).offer, Offer::AllowAgain);
        }
    }
}

/// A list that can't prove it doesn't take a refusal away either.
#[test]
fn a_refusal_leaves_only_with_a_complete_list() {
    let mut all = one_with(&[refusal("a")]);
    let part = json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true});
    hears(&mut all, 0, &answer("v2", &[part]), NOW + HOUR);
    let row = only(&all);
    assert_eq!((row.effect, row.offer), (Effect::Refused, Offer::Nothing));
    hears(&mut all, 0, &vault("v3", &[]), NOW + HOUR);
    assert!(all_rows(&all).is_empty());
}

/// Whoever wanted to end a permission has to read once more what a yes does.
#[test]
fn a_permission_that_becomes_a_refusal_is_another_question() {
    let mut all = one_with(&[row("a")]);
    let first = press(&mut all);
    hears(&mut all, 0, &vault("v2", &[refusal("a")]), NOW);
    let second = question(&all);
    assert_eq!(
        (first.change, second.change),
        (Change::Revoke, Change::AllowAgain)
    );
    assert!(all.confirm(first.id, &first.choices[0]).is_empty());
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);
}

/// Until the computers could sign one, a refusal was never one of several computers. A row that looks so and has no id of a refusal
/// is none that this version understands.
#[test]
fn a_refusal_whose_record_cannot_be_named_stays_with_the_computer() {
    let good = shared_refusal("a", &["applied"]);
    assert_eq!(
        only(&one_with(std::slice::from_ref(&good))).offer,
        Offer::AllowAgain
    );
    let changed = |change: Value| {
        let fleet = with(good["fleet"].clone(), change);
        with(good.clone(), json!({"fleet": fleet}))
    };
    for broken in [
        with(
            refusal("a"),
            json!({"fleet": fleet('1', "agent:ada|a|*", &["applied"])}),
        ),
        changed(json!({"grant_id": "1".repeat(32)})),
        changed(json!({"record_digest": "short"})),
        changed(json!({"deny_id": null})),
        with(good.clone(), json!({"fleet": 5})),
    ] {
        let mut all = one_with(std::slice::from_ref(&broken));
        let row = only(&all);
        assert_eq!(
            (row.effect, row.offer),
            (Effect::Refused, Offer::OnComputer),
            "{broken}"
        );
        assert!(all.press(&row.key).is_empty());
        // It isn't one of this computer alone either.
        all.set_fonsos(vec![fonso("ada", "Ada", 1)]);
        assert_eq!(only(&all).fonso_is_on, None);
    }
    // The other way round it's a permission, and to end it on this computer only makes things narrower.
    let row = without(good, "effect");
    assert_eq!(only(&one_with(&[row])).offer, Offer::Revoke);
}

/// Nobody can agree to something that the phone can't name. To end such a permission only makes things narrower.
#[test]
fn a_refusal_that_cannot_be_read_stays_with_the_computer() {
    let mail = with(
        row("m"),
        json!({"module": "cerebellum", "scope": "email_send", "email_scope": {"method": "pigeon"}}),
    );
    for (row, offer) in [
        (
            with(mail.clone(), json!({"effect": "deny"})),
            Offer::OnComputer,
        ),
        (mail, Offer::Revoke),
    ] {
        let mut all = paired(1);
        hears(
            &mut all,
            0,
            &answer("v1", &[module("cerebellum", &[row])]),
            NOW,
        );
        let row = only(&all);
        assert_eq!(row.mail, Some(Mail::Unreadable { id: "m".into() }));
        assert_eq!(row.offer, offer);
        assert_eq!(all.press(&row.key).is_empty(), offer == Offer::OnComputer);
        // The other way to the question isn't a way around it.
        let asks = all.press_id(&key(0), "cerebellum", "m");
        let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
        assert_eq!(all.asking().is_some(), offer == Offer::Revoke);
    }
}

#[test]
fn a_note_of_the_module_stands_in_the_question() {
    let note = "From now on, your Fonsos see your messages and results without it.";
    let long = "x".repeat(201);
    let cut = format!("{}…", "x".repeat(200));
    for (sent, shown) in [
        (json!(note), Some(note)),
        (json!("two\nlines"), Some("two lines")),
        (json!(long), Some(&*cut)),
        (json!(" "), None),
        (json!(null), None),
        (json!(7), None),
    ] {
        for effect in [json!({}), json!({"effect": "deny"})] {
            let row = with(with(row("a"), json!({"removal_note": sent})), effect);
            let asked = press(&mut one_with(&[row]));
            assert_eq!(asked.removal_note.as_ref().map(TheirWords::as_str), shown);
        }
    }
}

/// The recorded answers to the removal of a refusal, each for the row that it was recorded for.
#[test]
fn every_recorded_answer_belongs_to_its_question() {
    let read = |file: &str| -> Value {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let sample = std::fs::read(root.join(file)).expect("a sample");
        serde_json::from_slice(&sample).expect("JSON")
    };
    // Approvals, with the rows that all of its cases begin with.
    let sample = read("permissions-deny-revoke-v1/cases.json");
    let rows = sample["provider"]["rows"].as_array().expect("rows").clone();
    let mut count = 0;
    for (name, case) in sample["cases"].as_object().expect("cases") {
        let id = &case["request"]["id"];
        let Some(row) = rows.iter().find(|row| row["id"] == *id) else {
            continue;
        };
        let refuses = row["effect"] == "deny";
        if row.get("effect").is_some() && !refuses {
            let all = with_rows("plexus", &rows);
            let theirs = all_rows(&all)
                .into_iter()
                .find(|row| row.effect == Effect::Unknown);
            assert_eq!(theirs.unwrap().offer, Offer::OnComputer, "{name}");
            continue;
        }
        count += 1;
        let state = asks_and_sends(&rows, "plexus", &case["request"], &case["reply"]);
        let expected = match case["reply"]["outcome"].as_str() {
            Some("revoked") => PlaceState::Revoked {
                stopping: false,
                why: None,
            },
            Some("pending") => PlaceState::Pending {
                since: None,
                message: None,
                why: None,
            },
            Some("refused") => PlaceState::NotRevoked(NotRevoked::NotVerified, None),
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(state, expected, "{name}");
        assert_eq!(
            case["operator_confirm"]["operation"] == "permissions.unblock",
            refuses,
            "{name}"
        );
    }
    assert_eq!(count, 11);

    // Service Connections says the same itself, and refuses in another form.
    let sample = read("permissions-deny-revoke-plexus-v1/cases.json");
    let rows = &sample["cases"]["event-allow-unchecked"]["inventory_before"];
    let rows = rows.as_array().expect("rows").clone();
    let mut count = 0;
    for (name, case) in sample["cases"].as_object().expect("cases") {
        let id = &case["request"]["params"]["id"];
        if !rows.iter().any(|row| row["id"] == *id) {
            continue;
        }
        count += 1;
        let reply: Value = serde_json::from_str(case["reply_body"].as_str().unwrap()).unwrap();
        let request = json!({"module": "plexus", "id": id});
        let state = asks_and_sends(&rows, "plexus", &request, &reply);
        let is_gone = case["row_still_listed"] == false;
        let expected = if is_gone {
            PlaceState::Revoked {
                stopping: false,
                why: None,
            }
        } else {
            PlaceState::NotRevoked(NotRevoked::NotVerified, None)
        };
        assert_eq!(state, expected, "{name}");
    }
    assert_eq!(count, 6);

    // An installed module, whose holder isn't a Fonso.
    let list = read("permissions-installed-module-v1/list-all.json");
    let rows = list["reply"]["modules"][0]["grants"].as_array().unwrap();
    for file in ["revoke-allow", "revoke-deny"] {
        let case = read(&format!("permissions-installed-module-v1/{file}.json"));
        let state = asks_and_sends(rows, "prefrontal", &case["request"], &case["reply"]);
        assert_eq!(
            state,
            PlaceState::Revoked {
                stopping: false,
                why: None
            }
        );
    }

    // The rules of a connection, with the id from the page of the connection.
    let sample = read("person-action-rules-v1/rule-id-join.json");
    let before = &sample["permissions_list_before"]["reply"]["body"]["result"]["grants"];
    let rule = &sample["policies_list_before"]["reply"]["body"]["rules"][0]["id"];
    assert_eq!(
        *rule,
        sample["permissions_revoke"]["request"]["params"]["id"]
    );
    let request = json!({"module": "plexus", "id": rule});
    let reply = &sample["permissions_revoke"]["reply"]["body"];
    let state = asks_and_sends(before.as_array().unwrap(), "plexus", &request, reply);
    assert_eq!(
        state,
        PlaceState::Revoked {
            stopping: false,
            why: None
        }
    );
}

fn with_rows(module_id: &str, rows: &[Value]) -> Permissions {
    let mut all = paired(1);
    hears(&mut all, 0, &answer("v1", &[module(module_id, rows)]), NOW);
    all
}

/// Removes the row that the request names, compares what is sent with it, and says what becomes of the row.
fn asks_and_sends(rows: &[Value], module: &str, request: &Value, reply: &Value) -> PlaceState {
    let mut all = with_rows(module, rows);
    let id = request["id"].as_str().expect("an id");
    let recorded = rows.iter().find(|row| row["id"] == id).expect("the row");
    let asks = all.press_id(&key(0), module, id);
    let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
    let asked = question(&all);
    let change = if recorded["effect"] == "deny" {
        Change::AllowAgain
    } else {
        Change::Revoke
    };
    assert_eq!(asked.change, change);
    let words = asked.sentence.as_ref().unwrap_or(&asked.subject);
    assert_eq!(words.as_str(), recorded["scope_label"]);
    // The Fonso doesn't ask again while a "Don't allow" still stops it, nor when a permission that this one stops counts again.
    let is_stopped = recorded["stopped_by"].is_string();
    let stops_one = rows.iter().any(|row| row["stopped_by"] == id);
    assert_eq!(
        asked.asks_again,
        recorded["agent_id"].is_string() && !is_stopped && !stops_one
    );
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(
        calls[0].params,
        format!(r#"{{"module":"{module}","id":"{id}"}}"#)
    );
    let sent: Value = serde_json::from_str(&calls[0].params).expect("JSON");
    assert_eq!(sent, *request);
    let ended = all.ended(calls[0].id, End::Answer(reply.to_string().as_bytes()));
    assert_eq!(ended.unexpected, None);
    let rows = all_rows(&all);
    let row = rows
        .iter()
        .find(|row| row.key == asked.row)
        .expect("the row");
    states(row).remove(0)
}
