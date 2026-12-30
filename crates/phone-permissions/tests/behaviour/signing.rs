//! From the prepared records to the signature, and what the page says afterwards.

use std::collections::BTreeMap;

use p256::ecdsa::Signature;
use phone_permissions::phone_signed::{Clock, Now as Time, PublicKey, TimeState};

use crate::signing_computer::{
    Held, Phone, Trusts, decode, encode, permission, prepare_confirm, prepare_confirm_called,
    prepare_lift, refusal, taken,
};
use crate::support::*;

const DAY: i64 = 24 * HOUR;

fn read(file: &str) -> Value {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/permissions-sign-v1");
    serde_json::from_slice(&std::fs::read(root.join(file)).expect("a sample")).expect("JSON")
}

pub fn at(ms: i64) -> Time {
    Time {
        ms,
        by: Clock::Computer,
    }
}

fn trusts() -> Trusts {
    Trusts(phone().public())
}

pub fn phone() -> Phone {
    Phone::new(7)
}

pub fn public(phone: &Phone) -> PublicKey {
    PublicKey::new(&phone.public()).expect("a key")
}

fn sheet(all: &Permissions) -> Sheet {
    match all.asking() {
        Some(Asking::Sign(sheet)) => (**sheet).clone(),
        other => panic!("no sheet: {other:?}"),
    }
}

pub fn lines(sheet: &Sheet) -> Vec<&str> {
    let lines = sheet.parts.iter().flat_map(|part| &part.lines);
    lines.map(|line| line.text.as_str()).collect()
}

/// The computers by their ids, with their names.
pub fn names() -> BTreeMap<String, String> {
    let all = MACHINES.into_iter().zip(NAMES);
    all.map(|(id, name)| (id.into(), name.into())).collect()
}

fn states_of(states: &[&str]) -> Vec<Value> {
    let all = states.iter().zip(MACHINES).zip(NAMES);
    all.map(|((state, id), name)| {
        json!({"machine_id": id, "name": name, "name_source": "paired", "state": state, "revision": 1})
    })
    .collect()
}

/// The rows of a record in the list of its module.
pub fn rows_of(held: &Held, states: &[&str], waits: bool) -> Vec<Value> {
    let lines = held.lines();
    let fleets = held.fleets(&states_of(states)).into_iter();
    let row = |((index, fleet), line): ((usize, Value), String)| {
        let fonso = fleet["row_key"]
            .as_str()
            .unwrap()
            .split(['|', ':'])
            .nth(1)
            .unwrap();
        let mut row = json!({
            "id": format!("{}-{index}", held.id()), "module": "plexus", "agent_id": fonso,
            "holder": {"kind": "agent", "agent_id": fonso}, "subject_label": "Send email", "scope": "target_rule",
            "scope_label": line, "fleet": fleet,
        });
        if held.is_refusal() {
            row = with(
                without(row, "agent_id"),
                json!({"holder": {"kind": "every_agent"}, "effect": "deny"}),
            );
        }
        if waits {
            row["waiting"] = json!({"reason": "needs_check"});
        }
        row
    };
    fleets.enumerate().zip(lines).map(row).collect()
}

pub fn list(version: &str, rows: &[Value]) -> Vec<u8> {
    answer(version, &[module("plexus", rows)])
}

const ON_TWO: &[&str] = &[MACHINES[0], MACHINES[1]];

fn one() -> Held {
    let id = "a".repeat(32);
    permission(
        (&id, "plexus"),
        ON_TWO,
        (&["ada"], &["cy@post.test"]),
        (NOW - DAY, None),
        &[],
    )
}

fn no(id: char, to: &[&str]) -> Held {
    refusal(
        (&id.to_string().repeat(32), "plexus"),
        Some(ON_TWO),
        to,
        NOW - DAY,
    )
}

/// The first computer has this list, and has read it a moment ago for a press on the only thing that can be signed.
fn pressed(rows: &[Value], press: impl Fn(&mut Permissions) -> Vec<Ask>) -> (Permissions, Prepare) {
    let mut all = paired(2);
    hears(&mut all, 0, &list("v1", rows), NOW);
    let asks = press(&mut all);
    for ask in asks {
        let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    let prepare = all.to_prepare().expect("something to prepare");
    (all, prepare)
}

fn confirms_the_first(all: &mut Permissions) -> Vec<Ask> {
    let row = all_rows(all)[0].key.clone();
    all.press_confirm(&row, &key(0))
}

fn takes_the_first_away(all: &mut Permissions) -> Vec<Ask> {
    let row = all_rows(all)[0].key.clone();
    all.press(&row)
}

/// The sheet of a permission that waits on the first computer.
fn confirming() -> Permissions {
    let (mut all, prepare) = pressed(
        &rows_of(&one(), &["pending", "applied"], true),
        confirms_the_first,
    );
    let reply = prepare_confirm(&[one()], &names(), NOW).to_string();
    assert_eq!(
        all.prepared(prepare.id, Came::Answer(reply.as_bytes())),
        Prepared::default()
    );
    all
}

/// The sheet of a refusal of the first two computers.
fn lifting() -> Permissions {
    let held = no('d', &["press@post.test"]);
    let (mut all, prepare) = pressed(
        &rows_of(&held, &["applied", "applied"], false),
        takes_the_first_away,
    );
    let reply = prepare_lift(&"f".repeat(32), &[held], &names(), NOW).to_string();
    assert_eq!(
        all.prepared(prepare.id, Came::Answer(reply.as_bytes())),
        Prepared::default()
    );
    all
}

/// The person says yes, and it was them.
fn signed(all: &mut Permissions) -> Publish {
    let question = sheet(all).id;
    let to_sign = all
        .sign(question, &public(&phone()), at(NOW))
        .expect("it can be signed");
    assert_eq!(sheet(all).state, SheetState::Signing);
    let signature = phone().sign(&to_sign.bytes);
    let publish = all.signed(to_sign.id, SignEnd::Signature(&signature));
    assert_eq!((all.asking(), all.signing()), (None, None));
    publish.expect("it goes out")
}

fn signed_state(all: &Permissions) -> Vec<Option<SignedState>> {
    let row = &all_rows(all)[0];
    let state = |place: &Place| match place.state {
        PlaceState::Signed { state, .. } => Some(state),
        _ => None,
    };
    row.places.iter().map(state).collect()
}

// ---- The recorded ones ----

/// The list that the recorded computer has, made of the records of its module.
fn recorded_list(prepare: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    let targets = prepare["params"]["targets"].as_array().unwrap();
    for asked in prepare["module_records"].as_array().unwrap() {
        let container: Value =
            serde_json::from_slice(&decode(&asked["reply"]["container_b64url"])).unwrap();
        let held = Held {
            record: crate::signing_computer::canonical(&container["record"]),
            payload: decode(&container["payload"]),
        };
        let computers: Vec<Value> = (container["record"]["computers"]
            .as_array()
            .into_iter()
            .flatten())
        .map(|id| json!({"machine_id": id, "name": "x", "state": "applied"}))
        .collect();
        let digest = held.digest();
        let its = targets
            .iter()
            .filter(|target| target["record_digest"] == *digest);
        let ids: Vec<&Value> = its.map(|target| &target["id"]).collect();
        for (index, fleet) in held.fleets(&computers).into_iter().enumerate() {
            let mut row = json!({
                "id": ids.get(index).copied().cloned().unwrap_or_else(|| format!("{}-{index}", asked["params"]["id"]).into()),
                "module": "plexus", "holder": {"kind": "every_agent"}, "subject_label": "Send email", "scope": "target_rule",
                "scope_label": format!("row {}", rows.len()), "fleet": fleet,
            });
            match held.is_refusal() {
                true => row["effect"] = "deny".into(),
                false => row["waiting"] = json!({"reason": "needs_check"}),
            }
            rows.push(row);
        }
    }
    rows
}

/// Each signature has two forms, and a phone writes the smaller one.
fn small(container: &Value) -> Vec<u8> {
    let text = String::from_utf8(decode(container)).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    let signature = Signature::from_der(&decode(&value["signature"])).unwrap();
    let signature = signature.normalize_s().unwrap_or(signature);
    let small = encode(signature.to_der().as_bytes());
    text.replace(value["signature"].as_str().unwrap(), &small)
        .into_bytes()
}

#[test]
fn every_recorded_press_ends_in_the_recorded_containers() {
    let confirmed = read("confirm.json");
    let lifted = read("lift.json");
    let mut cases: Vec<(&Value, u8)> = confirmed
        .as_object()
        .unwrap()
        .values()
        .map(|case| (case, 7))
        .collect();
    cases.push((
        &confirmed["one_permission"]["confirmed_on_a_second_device"],
        8,
    ));
    cases.push((&lifted["two_denials_of_the_same_computers"], 7));
    for (case, seed) in &cases {
        let any = HolderKey::AnyFonso;
        let is_lift = case["prepare"]["params"]["action"] == "lift";
        let (mut all, prepare) = pressed(&recorded_list(&case["prepare"]), |all| {
            let page = all.holder(&any, NOW);
            match page.confirm_all.is_empty() {
                true if is_lift => all.press(&page.rows[0].key),
                true => all.press_confirm(&page.rows[0].key, &key(0)),
                false => all.press_confirm_all(&any, &key(0)),
            }
        });
        // The recorded sentences have these two alone, so the phone has to know them.
        all.set_fonsos(vec![
            fonso("agent-cedar", "Cedar", 0),
            fonso("agent-marble", "Marble", 0),
        ]);
        let reply = &case["prepare"]["reply"];
        let prepared = all.prepared(prepare.id, Came::Answer(reply.to_string().as_bytes()));
        assert_eq!(prepared, Prepared::default());
        let sheet = sheet(&all);
        let mut recorded: Vec<&str> = (reply["records"].as_array().unwrap().iter())
            .flat_map(|record| record["lines"].as_array().unwrap())
            .map(|line| line.as_str().unwrap())
            .collect();
        let mut shown = lines(&sheet);
        recorded.sort_unstable();
        shown.sort_unstable();
        assert_eq!(shown, recorded);
        for part in &sheet.parts {
            let named = part
                .computers
                .iter()
                .flatten()
                .map(|one| one.name.as_deref().unwrap());
            let named: Vec<&str> = named.collect();
            assert_eq!(
                named,
                if is_lift {
                    vec![]
                } else {
                    vec!["Studio", "Laptop"]
                }
            );
        }

        let device = Phone::new(*seed);
        let to_sign = all.sign(sheet.id, &public(&device), at(20_000)).unwrap();
        assert_eq!(
            to_sign.bytes,
            decode(&case["publish"]["signed"][0]["text_b64url"])
        );
        let recorded = case["publish"]["params"]["containers_b64url"]
            .as_array()
            .unwrap();
        let container: Value = serde_json::from_slice(&decode(&recorded[0])).unwrap();
        let signature = decode(&container["signature"]);
        let publish = all
            .signed(to_sign.id, SignEnd::Signature(&signature))
            .unwrap();
        let params: Value = serde_json::from_str(&publish.params).unwrap();
        // The recorded device was older, and this computer wants the names for its history back.
        assert_eq!(params.as_object().unwrap().len(), 2);
        assert_eq!(params["subject_names"], reply["subject_names"]);
        let sorted = |mut all: Vec<Vec<u8>>| {
            all.sort();
            all
        };
        let made = params["containers_b64url"]
            .as_array()
            .unwrap()
            .iter()
            .map(decode)
            .collect();
        assert_eq!(sorted(made), sorted(recorded.iter().map(small).collect()));
    }
    assert_eq!(cases.len(), 6);
}

// ---- The sheet ----

#[test]
fn the_sheet_says_what_is_signed_and_a_computer_takes_it() {
    let mut all = confirming();
    let shown = sheet(&all);
    assert_eq!(
        lines(&shown),
        ["Ada may send email with Gmail to cy@post.test."]
    );
    assert_eq!(
        (
            shown.change,
            &*shown.computer.name,
            shown.holder_name.as_deref()
        ),
        (SignedChange::Confirm, "studio", Some("Ada"))
    );
    assert!(!shown.belongs_together && shown.left_out.is_empty() && shown.waiting.is_none());
    assert!(!shown.asks_again && shown.counts_again.is_empty());
    let publish = signed(&mut all);
    assert_eq!(publish.computer, key(0));
    assert_eq!(publish.deliver_until_ms, NOW + 7 * DAY);
    let taken = taken(&publish.params, &trusts(), MACHINES[1], NOW).unwrap();
    assert_eq!(taken.len(), 1);
    assert!(!format!("{publish:?}").contains("containers"));
    // This computer is older and doesn't take them.
    assert!(!publish.params.contains("subject_names"));

    let mut all = lifting();
    let shown = sheet(&all);
    assert_eq!(
        lines(&shown),
        ["No Fonso may send email with Gmail to press@post.test."]
    );
    assert_eq!(shown.change, SignedChange::AllowAgain);
    let publish = signed(&mut all);
    crate::signing_computer::taken(&publish.params, &trusts(), MACHINES[0], NOW).unwrap();
}

/// The computer's own sentences and names are no more than its word. The sheet has what is signed, by the names that this phone knows.
#[test]
fn the_sheet_has_none_of_the_computers_words_for_what_is_signed() {
    let rows = rows_of(&one(), &["pending", "applied"], true);
    let mut called = crate::signing_computer::names(&names());
    called.agents.get_mut("ada").unwrap().name = "Bo".into();
    let mut reply = prepare_confirm_called(&[one()], &called, NOW);
    reply["records"][0]["lines"][0] = "Bo may read email.".into();
    let sentence = |knows_ada: bool| {
        let (mut all, prepare) = pressed(&rows, confirms_the_first);
        if !knows_ada {
            all.set_fonsos(vec![fonso("bo", "Bo", 0)]);
        }
        let _ = all.prepared(prepare.id, Came::Answer(reply.to_string().as_bytes()));
        let sheet = sheet(&all);
        assert!(!sheet.parts[0].computers.as_ref().unwrap()[0].needs_id);
        lines(&sheet).join("\n")
    };
    let rest = "may send email with Gmail to cy@post.test.";
    assert_eq!(sentence(true), format!("Ada {rest}"));
    assert_eq!(sentence(false), format!("Bo ‹ada› {rest}"));
}

/// Two Fonsos and two addresses behind one answer, and the person has pressed on one of the four rows.
#[test]
fn what_belongs_together_is_said() {
    let id = "a".repeat(32);
    let to = ["cy@post.test", "di@post.test"];
    let held = permission(
        (&id, "plexus"),
        ON_TWO,
        (&["ada", "bo"], &to),
        (NOW - DAY, Some(NOW + DAY)),
        &[],
    );
    let mut rows = rows_of(&held, &["pending", "applied"], true);
    for row in &mut rows {
        row["expires_at_ms"] = (NOW + DAY).into();
    }
    let (mut all, prepare) = pressed(&rows, confirms_the_first);
    let reply = prepare_confirm(std::slice::from_ref(&held), &names(), NOW).to_string();
    let _ = all.prepared(prepare.id, Came::Answer(reply.as_bytes()));
    let shown = sheet(&all);
    assert_eq!((lines(&shown).len(), shown.belongs_together), (4, true));
    assert_eq!(shown.parts[0].ends_at_ms, Some(NOW + DAY));

    // A second refusal comes along with the one that was pressed on.
    let (first, second) = (no('d', &["press@post.test"]), no('e', &["news@post.test"]));
    let (mut all, prepare) = pressed(
        &rows_of(&first, &["applied", "applied"], false),
        takes_the_first_away,
    );
    let reply = prepare_lift(&"f".repeat(32), &[first, second], &names(), NOW).to_string();
    let _ = all.prepared(prepare.id, Came::Answer(reply.as_bytes()));
    let shown = sheet(&all);
    assert_eq!((lines(&shown).len(), shown.belongs_together), (2, true));
}

#[test]
fn all_that_wait_are_signed_with_one_check() {
    let held: Vec<Held> = (0..3)
        .map(|index| {
            let id = format!("{index:032x}");
            let to = format!("{index}@post.test");
            permission(
                (&id, "plexus"),
                ON_TWO,
                (&["ada"], &[&to]),
                (NOW - DAY, None),
                &[],
            )
        })
        .collect();
    let mut rows: Vec<Value> = held
        .iter()
        .flat_map(|one| rows_of(one, &["pending", "applied"], true))
        .collect();
    for (index, row) in rows.iter_mut().enumerate() {
        row["id"] = format!("row {index}").into();
    }
    let ada = HolderKey::Fonso("ada".into());
    let (mut all, prepare) = pressed(&rows, |all| all.press_confirm_all(&ada, &key(0)));
    let refusal = json!({"outcome": "refused", "code": "row_changed", "targets": [{"module": "plexus", "id": "row 1"}]});
    let prepared = all.prepared(prepare.id, Came::Answer(refusal.to_string().as_bytes()));
    let _ = all.heard(
        prepared.ask.unwrap().id,
        Came::Answer(&unchanged("v1")),
        NOW,
    );
    let prepare = all.to_prepare().unwrap();
    let left = [held[0].clone(), held[2].clone()];
    let _ = all.prepared(
        prepare.id,
        Came::Answer(prepare_confirm(&left, &names(), NOW).to_string().as_bytes()),
    );
    let shown = sheet(&all);
    assert_eq!(
        (shown.parts.len(), shown.waiting, shown.left_out.len()),
        (2, Some(3), 1)
    );
    assert!(!shown.belongs_together);
    let publish = signed(&mut all);
    let taken = taken(&publish.params, &trusts(), MACHINES[0], NOW).unwrap();
    assert!(
        taken
            .iter()
            .all(|one| one.digests.as_ref().is_some_and(|all| all.len() == 2))
    );
}

/// The phone believes none of the computer's words. Each single thing that can be wrong is tested where the records are read.
#[test]
fn what_was_not_pressed_on_is_never_on_a_sheet() {
    let rows = rows_of(&one(), &["pending", "applied"], true);
    let other = permission(
        (&"a".repeat(32), "plexus"),
        ON_TWO,
        (&["ada"], &["di@post.test"]),
        (NOW - DAY, None),
        &[],
    );
    let longer = permission(
        (&"a".repeat(32), "plexus"),
        ON_TWO,
        (&["ada"], &["cy@post.test"]),
        (NOW - DAY, Some(NOW + DAY)),
        &[],
    );
    for reply in [
        prepare_confirm(&[other], &names(), NOW),
        prepare_confirm(&[longer], &names(), NOW),
        prepare_lift(
            &"f".repeat(32),
            &[no('d', &["press@post.test"])],
            &names(),
            NOW,
        ),
        json!({"records": []}),
    ] {
        let (mut all, prepare) = pressed(&rows, confirms_the_first);
        let prepared = all.prepared(prepare.id, Came::Answer(reply.to_string().as_bytes()));
        assert!(matches!(
            all.asking(),
            Some(Asking::CantSign { why: None, .. })
        ));
        let why = prepared.unexpected.unwrap().to_string();
        assert!(!why.contains("post.test"), "{why}");
    }

    // A row of the same record that this list has besides, or one that it can't show.
    let two = permission(
        (&"a".repeat(32), "plexus"),
        ON_TWO,
        (&["ada"], &["cy@post.test", "di@post.test"]),
        (NOW - DAY, None),
        &[],
    );
    let mut rows = rows_of(&two, &["pending", "applied"], true);
    rows[1] = json!({"id": "broken", "module": "plexus"});
    let (mut all, prepare) = pressed(&rows, confirms_the_first);
    let _ = all.prepared(
        prepare.id,
        Came::Answer(
            prepare_confirm(&[two], &names(), NOW)
                .to_string()
                .as_bytes(),
        ),
    );
    assert!(matches!(
        all.asking(),
        Some(Asking::CantSign { why: None, .. })
    ));
}

#[test]
fn a_sheet_goes_when_one_of_its_rows_is_another_one() {
    let rows = rows_of(&one(), &["pending", "applied"], true);
    let mut in_force = rows.clone();
    in_force[0].as_object_mut().unwrap().remove("waiting");
    for changed in [Vec::new(), in_force] {
        let mut all = confirming();
        let id = sheet(&all).id;
        let to_sign = all.sign(id, &public(&phone()), at(NOW)).unwrap();
        hears(&mut all, 0, &list("v2", &changed), NOW);
        assert!(
            matches!(all.asking(), Some(Asking::NothingLeft(left)) if left[0].why == WhyLeftOut::Changed)
        );
        assert_eq!(all.signing(), None, "the phone's check is taken back");
        let signature = phone().sign(&to_sign.bytes);
        assert_eq!(
            all.signed(to_sign.id, SignEnd::Signature(&signature)),
            None,
            "and nothing goes out"
        );
    }
    // What says nothing about the row changes nothing.
    let off = json!({"module": "plexus", "status": "unreachable"});
    let mut further = rows.clone();
    further[0]["fleet"]["computers"][1]["state"] = "queued".into();
    let mut all = confirming();
    let before = sheet(&all);
    hears(&mut all, 0, &answer("v2", &[off]), NOW);
    is_silent(&mut all, 0);
    hears(&mut all, 0, &list("v3", &further), NOW);
    all.set_fonsos(vec![fonso("ada", "Eda", 0)]);
    assert_eq!(sheet(&all), before);
    all.set_computers(vec![computer(1)]);
    assert_eq!(all.asking(), None);
}

#[test]
fn a_check_that_does_not_complete_leaves_the_sheet() {
    let mut all = confirming();
    let shown = sheet(&all);
    assert_eq!(
        all.sign(QuestionId(0), &public(&phone()), at(NOW)),
        None,
        "another sheet"
    );
    for (end, why) in [
        (SignEnd::NotVerified, NotSigned::NotVerified),
        (SignEnd::NotPossible, NotSigned::NotPossible),
        (SignEnd::Signature(b"nonsense"), NotSigned::NotPossible),
    ] {
        let to_sign = all.sign(shown.id, &public(&phone()), at(NOW)).unwrap();
        assert_eq!(
            all.sign(shown.id, &public(&phone()), at(NOW)),
            None,
            "one check at a time"
        );
        assert_eq!(all.signed(to_sign.id, end), None);
        assert_eq!(all.signed(to_sign.id, end), None);
        assert_eq!(sheet(&all).state, SheetState::NotSigned(why));
        assert_eq!(signed_state(&all), [None]);
    }
    for (ms, why) in [
        (NOW - DAY, TimeState::CheckClock),
        (NOW + 8 * DAY, TimeState::DeliveryOver),
    ] {
        assert_eq!(all.sign(shown.id, &public(&phone()), at(ms)), None);
        assert_eq!(
            sheet(&all).state,
            SheetState::NotSigned(NotSigned::Time(why))
        );
    }
    let to_sign = all.sign(shown.id, &public(&phone()), at(NOW)).unwrap();
    all.dismiss();
    assert_eq!(all.signing(), None);
    let signature = phone().sign(&to_sign.bytes);
    assert_eq!(all.signed(to_sign.id, SignEnd::Signature(&signature)), None);
}

#[test]
fn an_earlier_permission_that_counts_again_is_on_the_sheet() {
    let held = no('d', &["press@post.test"]);
    let mut rows = rows_of(&held, &["applied", "applied"], false);
    let stopped = json!({
        "id": "stopped", "module": "plexus", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"},
        "subject_label": "Send email", "scope": "target_rule", "scope_label": "to press", "stopped_by": rows[0]["id"],
    });
    rows.push(stopped);
    let (mut all, prepare) = pressed(&rows, |all| {
        let rows = all.holder(&HolderKey::AnyFonso, NOW).rows;
        all.press(&rows[0].key)
    });
    let _ = all.prepared(
        prepare.id,
        Came::Answer(
            prepare_lift(&"f".repeat(32), &[held], &names(), NOW)
                .to_string()
                .as_bytes(),
        ),
    );
    let shown = sheet(&all);
    assert_eq!(shown.counts_again.len(), 1);
    assert_eq!(shown.counts_again[0].words.as_str(), "to press");
}

/// A refusal of two computers is lifted, and only the first has answered. What the second one brings while the sheet is open can be a
/// permission that the refusal holds back. It counts again with the signature, so a yes to the sheet as it was does nothing.
#[test]
fn a_late_computer_changes_what_the_open_sheet_says() {
    let held = no('d', &["press@post.test"]);
    let mut all = lifting();
    let before = sheet(&all);
    let second =
        |note: &Note| matches!(note, Note::NotYetRead { computer, .. } if computer.key == key(1));
    assert!(matches!(&before.not_known[..], [one] if second(one)));
    assert!(!before.asks_again, "nobody can say so yet");
    let to_sign = all
        .sign(before.id, &public(&phone()), at(NOW))
        .expect("the person can say yes");
    assert_eq!(all.signing(), Some(to_sign.id));

    let mut rows = rows_of(&held, &["applied", "applied"], false);
    let refused = rows[0]["id"].clone();
    for one in rows[0]["fleet"]["computers"].as_array_mut().unwrap() {
        let is_second = one["machine_id"] == MACHINES[1];
        one["this_computer"] = is_second.into();
    }
    let stopped = json!({
        "id": "stopped", "module": "plexus", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"},
        "subject_label": "Send email", "scope": "target_rule", "scope_label": "to press", "stopped_by": refused,
    });
    hears(
        &mut all,
        1,
        &list("v1", &[rows, vec![stopped]].concat()),
        NOW,
    );
    let after = sheet(&all);
    assert_ne!(after.id, before.id);
    let again: Vec<_> = (after.counts_again.iter())
        .map(|row| row.words.as_str())
        .collect();
    assert_eq!((again, after.asks_again), (vec!["to press"], false));
    assert_eq!(
        (&after.not_known[..], after.state),
        (&[][..], SheetState::Ready)
    );
    assert_eq!(after.parts, before.parts, "the signature is about the same");

    // The check that was open is taken back, and its end comes too late.
    assert_eq!(all.signing(), None);
    let signature = phone().sign(&to_sign.bytes);
    assert_eq!(all.signed(to_sign.id, SignEnd::Signature(&signature)), None);
    assert_eq!(all.sign(before.id, &public(&phone()), at(NOW)), None);
    assert!(all.sign(after.id, &public(&phone()), at(NOW)).is_some());

    // The same list once more leaves the sheet and an open check as they are.
    let open = all.signing();
    hears(&mut all, 1, &unchanged("v1"), NOW);
    assert_eq!((sheet(&all).id, all.signing()), (after.id, open));
}

/// Without a word about the first computer's other modules: they have nothing to do with the refusal.
#[test]
fn a_computer_without_the_refusal_says_that_the_fonso_asks_again() {
    let mut all = lifting();
    hears(&mut all, 1, &list("v1", &[]), NOW);
    let shown = sheet(&all);
    assert_eq!(
        (&shown.not_known[..], shown.asks_again),
        (&[][..], sheet_is_for_a_fonso(&shown))
    );
    is_silent(&mut all, 1);
    let shown = sheet(&all);
    assert!(matches!(&shown.not_known[..], [Note::Silent { .. }]) && !shown.asks_again);
}

/// The module that watches over the refusal isn't there yet on the second computer, and it can have an older permission that counts
/// again. Once its list names that module, what else is missing there doesn't matter for this sheet.
#[test]
fn a_computer_that_is_still_starting_is_not_known_on_the_sheet() {
    let mut all = lifting();
    hears(&mut all, 1, &starting("v1", &[]), NOW);
    let shown = sheet(&all);
    assert!(
        matches!(&shown.not_known[..], [Note::StillStarting { computer, takes_long: false }] if computer.key == key(1)),
        "{:?}",
        shown.not_known
    );
    assert!(!shown.asks_again);
    // The words of the sheet are other ones after five minutes, so it's another sheet.
    let _ = all.wake(NOW + 5 * MINUTE);
    let later = sheet(&all);
    assert!(matches!(
        &later.not_known[..],
        [Note::StillStarting {
            takes_long: true,
            ..
        }]
    ));
    assert_ne!(later.id, shown.id);
    hears(&mut all, 1, &starting("v2", &[module("plexus", &[])]), NOW);
    assert_eq!(sheet(&all).not_known, []);
}

fn sheet_is_for_a_fonso(sheet: &Sheet) -> bool {
    matches!(
        sheet.holder,
        HolderKey::Fonso(_) | HolderKey::FonsoAndWorkers(_)
    )
}

/// The sheet of the first computer about itself and the machine `MACHINES[2]`, which this phone isn't paired with. Somebody has taken over
/// the second computer, and in its own list it marks that machine as itself. `bound` is the id that came with its pairing.
fn beside_a_liar(bound: Option<usize>, held: &Held, waits: bool, more: &[Value]) -> Permissions {
    beside_a_liar_and(bound, None, held, waits, more)
}

/// The same with one more paired computer.
fn beside_a_liar_and(
    bound: Option<usize>,
    third: Option<Computer>,
    held: &Held,
    waits: bool,
    more: &[Value],
) -> Permissions {
    let mut all = Permissions::new();
    let liar = Computer {
        machine: bound.map(|at| MACHINES[at].into()),
        ..computer(1)
    };
    all.set_computers([computer(0), liar].into_iter().chain(third).collect());
    all.set_fonsos(vec![fonso("ada", "Ada", 0)]);
    let mut claims = shared("claims", &["applied"; 3]);
    claims["fleet"]["computers"][2]["this_computer"] = true.into();
    hears(&mut all, 1, &vault("v1", &[claims]), NOW);
    let first = if waits { "pending" } else { "applied" };
    let mut rows = rows_of(held, &[first, "applied", "applied"], waits);
    for row in &mut rows {
        let computers = row["fleet"]["computers"].as_array_mut().unwrap();
        computers.retain(|one| one["machine_id"] != MACHINES[1]);
    }
    rows.extend_from_slice(more);
    hears(&mut all, 0, &list("v1", &rows), NOW);
    let pressed = all_rows(&all).into_iter();
    let pressed = pressed.filter(|row| *row.module.id == *"plexus" && row.mail.is_none());
    let pressed = pressed.map(|row| row.key).next().expect("its row");
    let asks = match waits {
        true => all.press_confirm(&pressed, &key(0)),
        false => all.press(&pressed),
    };
    for ask in asks {
        let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    let prepare = all.to_prepare().expect("something to prepare");
    let held = std::slice::from_ref(held);
    let reply = match waits {
        true => prepare_confirm(held, &names(), NOW),
        false => prepare_lift(&"f".repeat(32), held, &names(), NOW),
    };
    let prepared = all.prepared(prepare.id, Came::Answer(reply.to_string().as_bytes()));
    assert_eq!(prepared, Prepared::default());
    all
}

const WITH_A_STRANGER: &[&str] = &[MACHINES[0], MACHINES[2]];

/// The person would sign for another machine than they think. So only the id of the pairing gives a name, also when the list says another one.
#[test]
fn a_computer_that_marks_another_machine_as_itself_gives_it_no_name_on_the_sheet() {
    let (allowed, refused) = ("a".repeat(32), "d".repeat(32));
    let to = &["press@post.test"];
    let allowed = permission(
        (&allowed, "plexus"),
        WITH_A_STRANGER,
        (&["ada"], to),
        (NOW - DAY, None),
        &[],
    );
    let refused = refusal((&refused, "plexus"), Some(WITH_A_STRANGER), to, NOW - DAY);
    for (held, waits) in [(&allowed, true), (&refused, false)] {
        // With that id from its pairing it is this machine, so the name could be seen.
        for (bound, expected) in [(Some(2), "mbp"), (None, "attic"), (Some(1), "attic")] {
            let shown = sheet(&beside_a_liar(bound, held, waits, &[]));
            let computers = shown.parts[0].computers.as_ref().expect("a list of them");
            let [own, other] = &computers[..] else {
                panic!("{computers:?}");
            };
            assert_eq!(own.name.as_deref(), Some("studio"));
            assert_eq!(other.machine_id, MACHINES[2]);
            assert_eq!(other.name.as_deref(), Some(expected), "{bound:?}");
            assert_eq!(other.needs_id, bound != Some(2), "{bound:?}");
        }
        // The attic is paired, too, and is really this machine. Now two have its id, and the name that came with the record can be wrong as well.
        let shown = sheet(&beside_a_liar_and(
            Some(2),
            Some(computer(2)),
            held,
            waits,
            &[],
        ));
        let computers = shown.parts[0].computers.as_ref().expect("a list of them");
        assert_eq!(computers[0].name.as_deref(), Some("studio"));
        assert_eq!((&computers[1].name, computers[1].needs_id), (&None, true));
    }
}

/// The sheet of a refusal also says what counts again, and a rule about mail there can name the computer that the mail goes out from.
#[test]
fn a_computer_that_marks_another_machine_as_itself_gives_it_no_name_in_what_counts_again() {
    let held = refusal(
        (&"d".repeat(32), "plexus"),
        Some(WITH_A_STRANGER),
        &["press@post.test"],
        NOW - DAY,
    );
    let refused = format!("{}-0", held.id());
    let mail = json!({
        "id": "stopped", "module": "plexus", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"},
        "scope": "email_send", "scope_label": "Send email", "subject_label": "Gmail", "stopped_by": refused,
        "email_scope": {
            "method": "gmail", "computer": MACHINES[2], "connection_id": "work", "from": ["mila@harbour.example"],
            "account": {"address": "mila@harbour.example", "credential_id": "c", "account_id": "a"},
            "recipients": {"kind": "exact", "value": "press@post.test"},
        },
    });
    let name = |mail: &Option<Mail>| {
        let Some(Mail::Rule(rule)) = mail else {
            panic!("{mail:?}");
        };
        let from = rule.sent_from.as_ref().expect("another computer");
        from.paired.as_ref().map(|its| its.name.to_string())
    };
    for (bound, expected) in [(Some(2), Some("mbp")), (None, None), (Some(1), None)] {
        let all = beside_a_liar(bound, &held, false, std::slice::from_ref(&mail));
        let shown = sheet(&all);
        let [again] = &shown.counts_again[..] else {
            panic!("{shown:?}");
        };
        assert_eq!(name(&again.mail).as_deref(), expected, "{bound:?}");
        // The rows go on with what the list says.
        let rows = all_rows(&all);
        let row = rows
            .iter()
            .find(|row| row.mail.is_some())
            .expect("it's there");
        assert_eq!(name(&row.mail).as_deref(), Some("mbp"), "{bound:?}");
    }
}

// ---- Afterwards ----

#[test]
fn what_was_signed_is_told_and_nothing_counts_before_a_list_says_so() {
    let mut all = confirming();
    let publish = signed(&mut all);
    let tell = |all: &mut Permissions, state| all.published(&key(0), &publish.about, state);
    assert_eq!(signed_state(&all), [Some(SignedState::UnderWay)]);
    assert!(tell(&mut all, Published::Unsure).is_none());
    assert_eq!(signed_state(&all), [Some(SignedState::Unsure)]);
    let ask = tell(&mut all, Published::Taken).expect("the list decides");
    let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    let row = &all_rows(&all)[0];
    assert_eq!(signed_state(&all), [Some(SignedState::Telling)]);
    assert_eq!(
        (row.places[0].waiting, row.places[0].can_confirm),
        (Some(Waiting::NeedsCheck), false)
    );
    assert_eq!(row.offer, Offer::Revoke, "it can go like any other");
    assert!(all.press_confirm(&row.key.clone(), &key(0)).is_empty());

    // The new one takes the place of the old one.
    let new = crate::signing_computer::confirmed(&one(), NOW);
    hears(
        &mut all,
        0,
        &list("v2", &rows_of(&new, &["applied", "applied"], false)),
        NOW,
    );
    let row = only(&all);
    assert_eq!(
        (states(&row), row.places[0].waiting),
        (vec![PlaceState::Allowed], None)
    );

    let mut all = lifting();
    let publish = signed(&mut all);
    let _ = all.published(&key(0), &publish.about, Published::Taken);
    let row = only(&all);
    assert_eq!(
        (signed_state(&all), row.offer),
        (vec![Some(SignedState::Telling)], Offer::Nothing)
    );
    assert!(!row.revoked && all.press(&row.key).is_empty());
    hears(&mut all, 0, &list("v2", &[]), NOW);
    assert!(all_rows(&all).is_empty());
}

#[test]
fn what_comes_to_nothing_gives_the_button_back() {
    for (state, shows, reads) in [
        (
            Published::Refused("elicitation_request_conflict"),
            None,
            true,
        ),
        (
            Published::Refused("consent_unavailable"),
            Some(SignedState::Refused),
            true,
        ),
        (Published::NotSent, Some(SignedState::NotReached), false),
        (Published::MaybeSent, Some(SignedState::NotKnown), true),
    ] {
        let mut all = confirming();
        let publish = signed(&mut all);
        let ask = all.published(&key(0), &publish.about, state);
        assert_eq!((ask.is_some(), signed_state(&all)), (reads, vec![shows]));
        let row = only(&all);
        assert!(row.places[0].can_confirm);
        if let Some(ask) = ask {
            let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
            let stays = shows.filter(|shows| *shows != SignedState::NotKnown);
            assert_eq!(signed_state(&all), [stays]);
        }
        assert_eq!(all.press_confirm(&row.key, &key(0)).len(), 1);
        assert_eq!(signed_state(&all), [None]);
    }
}

#[test]
fn the_page_forgets_what_it_has_told_and_keeps_what_is_on_its_way() {
    let mut all = confirming();
    let publish = signed(&mut all);
    all.close();
    assert_eq!(signed_state(&all), [Some(SignedState::UnderWay)]);
    let _ = all.published(&key(0), &publish.about, Published::Taken);
    all.close();
    assert_eq!(signed_state(&all), [None]);
    assert!(only(&all).places[0].can_confirm);

    // After a start of the app only the storage knows of it.
    let mut all = paired(2);
    hears(
        &mut all,
        0,
        &list("v1", &rows_of(&one(), &["pending", "applied"], true)),
        NOW,
    );
    assert_eq!(
        all.published(&key(0), &publish.about, Published::Unsure),
        None
    );
    assert_eq!(signed_state(&all), [Some(SignedState::Unsure)]);
    assert_eq!(
        all.published(&key(0), "of another version", Published::Taken),
        None
    );
    assert_eq!(
        all.published(&key(2), &publish.about, Published::Taken),
        None
    );
    let words = publish
        .about
        .replace("Confirm", "")
        .replace("AllowAgain", "");
    assert!(!words.contains("ada") && !words.contains("post"), "{words}");
}

/// The page of a connection hands "Remove…" over, and has only this to show.
#[test]
fn the_page_of_a_connection_hears_of_a_lift() {
    let mut all = lifting();
    let removable = |all: &Permissions| all.service_rules(&key(0))[0].1;
    assert_eq!(
        removable(&all),
        Removable::Offered {
            asks_the_person: true
        }
    );
    let publish = signed(&mut all);
    assert_eq!(removable(&all), Removable::Underway);
    let _ = all.published(&key(0), &publish.about, Published::Taken);
    assert_eq!(removable(&all), Removable::Pending);
    // The sheet is gone by now, and nobody may be led to a second removal.
    all.close_over_the_rules();
    assert_eq!(removable(&all), Removable::Pending);
}
