//! What a computer prepares for "Confirm…" and "Allow again…": the recorded ones as they were signed, and everything that a computer
//! could prepare wrongly.

use std::collections::BTreeSet;

use cingulate_grant::{
    DenyComputers, DenyPayload, DenyRecordFacts, Name, Names, permission_lines, render_deny,
};
use cortexkit_fleet_records::{Computers, Record};
use phone_signed::{
    CantSign, ChoiceGrant, Holder, Lift, MAX_PICKED, NoAnswer, OnlyNo, OwnFonso, OwnName, Place,
    PressedRecord, PublicKey, RecordsToSign, SubjectKind, ThisComputer, TimeState, confirmations,
    history_names, lift, sign_confirmations,
};
use serde_json::{Value, json, value::to_raw_value};
use sha2::{Digest, Sha256};

use crate::recorded::small;
use crate::support::{
    self, Phone, at, canonical, decode, encode, parts, place, recorded_keys, served,
};

pub fn sample(file: &str) -> Value {
    support::sample(&format!("permissions-sign-v1/{file}"))
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// What the list says of a record, made from the record itself.
pub fn pressed(record: &[u8], payload: &Value) -> PressedRecord {
    let record_json: Value = serde_json::from_slice(record).unwrap();
    let computers = record_json["computers"].as_array().map(|ids| {
        let ids = ids.iter().map(|id| id.as_str().unwrap().to_owned());
        ids.collect::<BTreeSet<String>>()
    });
    PressedRecord {
        id: record_json["id"].as_str().unwrap().to_owned(),
        digest: sha256(record),
        issuer: record_json["issuer"].as_str().unwrap().to_owned(),
        row_keys: row_keys(record, payload),
        computers,
        ends_at_ms: parts(payload)["expires_at_ms"].as_i64(),
    }
}

fn row_keys(record: &[u8], payload: &Value) -> BTreeSet<String> {
    match Record::decode(record).unwrap() {
        Record::Deny(_) => deny_payload(record, payload)
            .rows()
            .iter()
            .map(|row| row.row_key().to_owned())
            .collect(),
        _ => {
            let drawn = served(&encode(record), payload, &Names::default());
            let rows = drawn["card"]["rows"].as_array().unwrap().iter();
            rows.map(|row| row["row_key"].as_str().unwrap().to_owned())
                .collect()
        }
    }
}

fn deny_payload(record: &[u8], payload: &Value) -> DenyPayload {
    let Record::Deny(deny) = Record::decode(record).unwrap() else {
        panic!("not a refusal");
    };
    let computers = match &deny.computers {
        Computers::Listed(ids) => DenyComputers::Listed(ids.clone()),
        Computers::Fleet => DenyComputers::Fleet,
    };
    let facts = DenyRecordFacts {
        id: &deny.id,
        issuer: &deny.issuer,
        computers: &computers,
        payload_digest: &deny.payload_digest,
    };
    DenyPayload::decode(&decode(payload), facts).unwrap()
}

/// The records that the module had behind the rows that were pressed on. Several rows can have the same one.
fn all_pressed(prepare: &Value) -> Vec<PressedRecord> {
    let mut all: Vec<PressedRecord> = Vec::new();
    for asked in prepare["module_records"].as_array().unwrap() {
        let container = parts(&asked["reply"]["container_b64url"]);
        let one = pressed(&canonical(&container["record"]), &container["payload"]);
        let target =
            json!({"id": asked["params"]["id"], "module": "plexus", "record_digest": one.digest});
        let targets = prepare["params"]["targets"].as_array().unwrap();
        assert!(targets.contains(&target), "{target}");
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all
}

fn confirms(reply: &Value, pressed: &[PressedRecord]) -> Result<Vec<ChoiceGrant>, OnlyNo> {
    confirmations(&to_raw_value(reply).unwrap(), pressed, &place())
}

pub fn lifts(reply: &Value, pressed: &[PressedRecord]) -> Result<Lift, OnlyNo> {
    lift(&to_raw_value(reply).unwrap(), pressed, &place())
}

/// Signs as the recorded device did, and compares the containers.
fn is_as_recorded(
    sign: impl Fn(&PublicKey) -> RecordsToSign,
    publish: &Value,
    which: usize,
    count: usize,
) {
    let signed = publish["signed"].as_array().unwrap();
    let text = decode(&signed[if signed.len() > 1 { which } else { 0 }]["text_b64url"]);
    let containers =
        &publish["params"]["containers_b64url"].as_array().unwrap()[which..which + count];
    let recorded = parts(&containers[0]);
    let signature = decode(&recorded["signature"]);
    let signer = recorded["signer"]["fingerprint"].as_str().unwrap();
    let key = recorded_keys().remove(signer).unwrap();
    let to_sign = sign(&key);
    assert_eq!(to_sign.bytes(), text);
    let published = to_sign.publish(&signature, &key, None).unwrap();
    let made: Value = serde_json::from_str(&published.params).unwrap();
    let made = made["containers_b64url"].as_array().unwrap();
    assert_eq!(made.len(), count);
    for (index, (made, recorded)) in made.iter().zip(containers).enumerate() {
        // Every signature has two forms, and a phone writes the smaller one. All else is the same byte for byte.
        let signature = parts(recorded)["signature"].as_str().unwrap().to_owned();
        let smaller = small(&signature.clone().into());
        let text = String::from_utf8(decode(recorded)).unwrap();
        let expected = text.replace(&signature, smaller.as_str().unwrap());
        assert_eq!(String::from_utf8(decode(made)).unwrap(), expected);
        let answered = &publish["reply"]["records"][which + index];
        assert_eq!(answered["id"], published.ids[index].as_str());
    }
}

#[test]
fn every_recorded_confirmation_is_signed_as_it_was() {
    let all = sample("confirm.json");
    let mut cases: Vec<&Value> = all.as_object().unwrap().values().collect();
    cases.push(&all["one_permission"]["confirmed_on_a_second_device"]);
    for case in &cases {
        let reply = &case["prepare"]["reply"];
        let pressed = all_pressed(&case["prepare"]);
        let grants = confirms(reply, &pressed).unwrap();
        let shown: Vec<&str> = (grants.iter().flat_map(ChoiceGrant::lines))
            .map(|line| line.text.as_str())
            .collect();
        let records = reply["records"].as_array().unwrap();
        let mut lines: Vec<&str> = (records.iter())
            .flat_map(|record| record["lines"].as_array().unwrap())
            .map(|line| line.as_str().unwrap())
            .collect();
        assert_eq!(BTreeSet::from_iter(&shown), BTreeSet::from_iter(&lines));
        // They stand in the order in which they were pressed on, and are signed in that of the computer here.
        let mut grants = grants;
        let ids = case["publish"]["reply"]["records"].as_array().unwrap();
        grants.sort_by_key(|grant| {
            let id = &grant.permission().records[0].grant_id;
            ids.iter().position(|one| one["id"] == id.as_str())
        });
        lines.clear();
        let count = grants.len();
        is_as_recorded(
            |key| sign_confirmations(&grants, key.fingerprint(), at(20_000)).unwrap(),
            &case["publish"],
            0,
            count,
        );
    }
    assert_eq!(cases.len(), 5);
}

/// One press lifts one refusal, or several of the same computers. A lift for other computers comes with a press of its own, so the
/// recorded answer with two of them is refused as a whole here, and each is signed for itself.
#[test]
fn every_recorded_lift_is_signed_as_it_was() {
    let all = sample("lift.json");
    let mut count = 0;
    for case in all.as_object().unwrap().values() {
        let pressed = all_pressed(&case["prepare"]);
        let reply = &case["prepare"]["reply"];
        let records = reply["records"].as_array().unwrap();
        if records.len() > 1 {
            assert_eq!(
                lifts(reply, &pressed),
                Err(OnlyNo::Contradiction("records"))
            );
        }
        for (which, record) in records.iter().enumerate() {
            count += 1;
            let mut one = reply.clone();
            one["records"] = json!([record]);
            let denies = record["denies"].as_array().unwrap();
            let its: Vec<PressedRecord> = (pressed.iter())
                .filter(|old| denies.iter().any(|deny| deny["deny_id"] == *old.id))
                .cloned()
                .collect();
            let lift = lifts(&one, &its).unwrap();
            let lines: Vec<&str> = lift.lines().iter().map(|line| &*line.text).collect();
            assert_eq!(json!(lines), record["lines"]);
            let is_everywhere = parts(&record["record_b64url"])["computers"] == "fleet";
            assert_eq!(lift.computers().is_none(), is_everywhere);
            if let Some(computers) = lift.computers() {
                assert_eq!(computers[0].name.as_deref(), Some("Laptop"));
            }
            is_as_recorded(
                |key| lift.sign(key.fingerprint(), at(20_000)).unwrap(),
                &case["publish"],
                which,
                1,
            );
        }
    }
    assert_eq!(count, 3);
}

// ---- What a computer prepares wrongly ----

fn names() -> Names {
    let named = |id: &str, name: &str, source: &str| {
        let name = Name {
            name: name.into(),
            source: source.into(),
        };
        (id.to_owned(), name)
    };
    Names {
        computers: [
            named(&format!("1{}", "0".repeat(31)), "Studio", "paired"),
            named(&format!("2{}", "0".repeat(31)), "Laptop", "paired"),
        ]
        .into(),
        agents: [named("agent-cedar", "Cedar", "directory")].into(),
        subjects: [named("connection:gmail-1", "Gmail", "guard")].into(),
        ..Names::default()
    }
}

/// The recorded confirmation with something else in it, and everything around it as a computer would make it for that.
fn prepared(change: impl Fn(&mut Value, &mut Value)) -> Value {
    let reply = &sample("confirm.json")["one_permission"]["prepare"]["reply"];
    let old = &reply["records"][0];
    let mut record = parts(&old["record_b64url"]);
    let mut payload = parts(&old["payload_b64url"]);
    change(&mut record, &mut payload);
    let payload = canonical(&payload);
    record["payload_digest"] = sha256(&payload).into();
    let mut one = served(&encode(&canonical(&record)), &encode(&payload), &names());
    let facts = serde_json::from_slice::<Value>(&payload).unwrap();
    let computers: Vec<String> = serde_json::from_value(facts["computers"].clone()).unwrap();
    let read = cingulate_grant::GrantPayload::decode(
        &payload,
        cingulate_grant::RecordFacts {
            id: record["id"].as_str().unwrap(),
            computers: &computers,
            payload_digest: record["payload_digest"].as_str().unwrap(),
            issued_at_ms: record["issued_at_ms"].as_i64().unwrap(),
        },
    );
    one["lines"] =
        json!(read.map_or_else(|_| Vec::new(), |read| permission_lines(&read, &names())));
    let mut reply = reply.clone();
    reply["records"] = json!([one]);
    reply
}

/// So many of them, each for a permission of its own.
fn prepared_many(count: usize) -> (Value, Vec<PressedRecord>) {
    let old = one_pressed().remove(0);
    let one = |number: usize| {
        let mut pressed = old.clone();
        pressed.id = format!("{number:032x}");
        pressed.digest = sha256(pressed.id.as_bytes());
        let mut id = sha256(format!("ck-confirm/v1:{}", pressed.digest).as_bytes());
        id.truncate(32);
        let mut reply = prepared(|record, payload| {
            record["id"] = id.clone().into();
            payload["grant_id"] = id.clone().into();
            payload["replaces"] = json!([pressed.id]);
        });
        (reply["records"][0].take(), pressed)
    };
    let (records, pressed): (Vec<Value>, Vec<_>) = (1..=count).map(one).unzip();
    let mut reply = prepared(|_, _| {});
    reply["records"] = records.into();
    (reply, pressed)
}

fn one_pressed() -> Vec<PressedRecord> {
    all_pressed(&sample("confirm.json")["one_permission"]["prepare"])
}

#[test]
fn a_confirmation_that_is_not_what_was_pressed_on_is_never_signed() {
    let pressed = one_pressed();
    confirms(&prepared(|_, _| {}), &pressed).unwrap();
    // It may take the place of others, too: those that the old one had replaced.
    let others = prepared(|_, payload| {
        payload["replaces"] = json!(["0".repeat(32), "01".repeat(16)]);
    });
    confirms(&others, &pressed).unwrap();

    let both = |record: &mut Value, payload: &mut Value, member: &str, value: Value| {
        record[member] = value.clone();
        payload[member] = value;
    };
    let id = |record: &mut Value, payload: &mut Value, id: String| {
        record["id"] = id.clone().into();
        payload["grant_id"] = id.into();
    };
    let (one, two, three) = (
        format!("1{}", "0".repeat(31)),
        format!("2{}", "0".repeat(31)),
        format!("3{}", "0".repeat(31)),
    );
    for (reply, what) in [
        (
            prepared(|_, payload| {
                payload["rows"][0]["resource"] = json!({"key": "exact:bo@example.com", "kind": "email", "label": "bo@example.com"});
            }),
            "rows",
        ),
        (
            prepared(|_, payload| {
                let mut more = payload["rows"][0].clone();
                more["holder"]["agent_id"] = "agent-marble".into();
                payload["rows"].as_array_mut().unwrap().push(more);
            }),
            "rows",
        ),
        (
            prepared(|record, payload| {
                both(record, payload, "computers", json!([one, two, three]))
            }),
            "computers",
        ),
        (
            prepared(|record, payload| both(record, payload, "computers", json!([one]))),
            "computers",
        ),
        (
            prepared(|_, payload| payload["expires_at_ms"] = 900_000_000.into()),
            "expires_at_ms",
        ),
        (
            prepared(|record, payload| both(record, payload, "issuer", "cerebellum".into())),
            "issuer",
        ),
        (
            prepared(|record, payload| id(record, payload, "a".repeat(32))),
            "grant_id",
        ),
        (
            prepared(|_, payload| payload["replaces"] = json!([])),
            "replaces",
        ),
        (
            prepared(|_, payload| payload["replaces"] = json!(["0".repeat(32)])),
            "replaces",
        ),
        (
            prepared(|_, payload| payload["decision"] = "administer".into()),
            "decision",
        ),
    ] {
        let end = confirms(&reply, &pressed);
        // A payload that the library itself refuses can't be read at all.
        let is_right = end == Err(OnlyNo::Contradiction(what))
            || what == "decision" && matches!(end, Err(OnlyNo::Unreadable("payload")));
        assert!(is_right, "{what}: {end:?}");
    }

    // Without an end and with one is another thing, too.
    let mut ending = pressed.clone();
    ending[0].ends_at_ms = Some(900_000_000);
    assert_eq!(
        confirms(&prepared(|_, _| {}), &ending),
        Err(OnlyNo::Contradiction("expires_at_ms"))
    );
}

/// The recorded answer with the old permission beside the new one, as a newer computer sends it. `change` gets the old record and its
/// payload.
fn with_the_old_one(change: impl Fn(&mut Value, &mut Value)) -> (Value, Vec<PressedRecord>) {
    let prepare = &sample("confirm.json")["one_permission"]["prepare"];
    let container = parts(&prepare["module_records"][0]["reply"]["container_b64url"]);
    let (mut record, mut payload) = (container["record"].clone(), parts(&container["payload"]));
    change(&mut record, &mut payload);
    let payload = canonical(&payload);
    record["payload_digest"] = sha256(&payload).into();
    let record = canonical(&record);
    let old = pressed(&record, &encode(&payload));
    let mut reply = prepared(|record, payload| {
        // The id is made from the old record, whatever stands in it.
        let mut id = sha256(format!("ck-confirm/v1:{}", old.digest).as_bytes());
        id.truncate(32);
        record["id"] = id.clone().into();
        payload["grant_id"] = id.into();
    });
    reply["records"][0]["confirms"] = json!({
        "grant_id": old.id, "record_b64url": encode(&record), "payload_b64url": encode(&payload),
    });
    (reply, vec![old])
}

/// The list names only the rows. So what an older permission allowed in them, and what it had replaced, can be compared only when it
/// comes along.
#[test]
fn a_confirmation_is_compared_with_the_old_permission_when_that_comes_along() {
    let (reply, old) = with_the_old_one(|_, _| {});
    assert_eq!(old, one_pressed());
    let grants = confirms(&reply, &old).unwrap();
    assert_eq!(Ok(grants), confirms(&prepared(|_, _| {}), &old));

    // The new one allows more than the old one did, in the same row.
    let (reply, less) = with_the_old_one(|_, payload| {
        let actions = payload["rows"][0]["actions"].as_array_mut().unwrap();
        actions[0]["label"] = "Look at something else".into();
    });
    assert_eq!(confirms(&reply, &less), Err(OnlyNo::Contradiction("rows")));
    // Another permission would end with it, and only the old one's own may.
    let (mut reply, old) = with_the_old_one(|_, _| {});
    let and_another = prepared(|_, payload| {
        payload["replaces"] = json!(["0".repeat(32), "01".repeat(16)]);
    });
    let old_one = reply["records"][0]["confirms"].clone();
    reply = and_another.clone();
    reply["records"][0]["confirms"] = old_one;
    assert_eq!(
        confirms(&reply, &old),
        Err(OnlyNo::Contradiction("replaces"))
    );
    confirms(&and_another, &old).unwrap();

    // The old one that comes along isn't the one that was pressed on, or can't be read.
    let (reply, old) = with_the_old_one(|_, _| {});
    let mut other = old.clone();
    other[0].digest = with_the_old_one(|record, _| record["issued_at_ms"] = 1.into()).1[0]
        .digest
        .clone();
    assert!(confirms(&reply, &other).is_err());
    for (member, value, what) in [
        (
            "grant_id",
            json!("f".repeat(32)),
            OnlyNo::Contradiction("confirms"),
        ),
        ("record_b64url", json!("e30"), OnlyNo::Unreadable("record")),
        ("note", json!("more"), OnlyNo::Unreadable("confirms")),
    ] {
        let mut reply = reply.clone();
        reply["records"][0]["confirms"][member] = value;
        assert_eq!(confirms(&reply, &old), Err(what), "{member}");
    }
}

#[test]
fn what_the_computer_says_beside_the_bytes_has_to_fit_them() {
    let pressed = one_pressed();
    let good = prepared(|_, _| {});
    // All but what it has drawn. Another version of it draws the same bytes in other words.
    let mut card = good.clone();
    card["records"][0]["card"]["rows"][0]["sends"] = json!(["Read email"]);
    assert_eq!(confirms(&card, &pressed), confirms(&good, &pressed));
    let mut payload = good.clone();
    let other =
        prepared(|_, payload| payload["replaces"] = json!(["01".repeat(16), "f".repeat(32)]));
    payload["records"][0]["payload_b64url"] = other["records"][0]["payload_b64url"].clone();
    assert_eq!(
        confirms(&payload, &pressed),
        Err(OnlyNo::Unreadable("payload"))
    );
    let mut unknown = good.clone();
    unknown["records"][0]["also"] = "something".into();
    assert_eq!(
        confirms(&unknown, &pressed),
        Err(OnlyNo::Unreadable("records"))
    );
    // More or fewer than were pressed on.
    let mut twice = good.clone();
    let one = twice["records"][0].clone();
    twice["records"].as_array_mut().unwrap().push(one);
    let mut none = good.clone();
    none["records"] = json!([]);
    for reply in [&twice, &none] {
        assert_eq!(
            confirms(reply, &pressed),
            Err(OnlyNo::Contradiction("records"))
        );
    }
    let mut two = pressed.clone();
    two.push(PressedRecord {
        digest: "f".repeat(64),
        ..pressed[0].clone()
    });
    assert_eq!(
        confirms(&twice, &two),
        Err(OnlyNo::Contradiction("records"))
    );
}

#[test]
fn a_confirmation_is_signed_only_while_a_computer_would_take_it() {
    let grants = confirms(&prepared(|_, _| {}), &one_pressed()).unwrap();
    let phone = Phone::new(7);
    let end = |ms| sign_confirmations(&grants, &phone.key(), at(ms)).err();
    assert_eq!(end(604_810_000), None);
    assert_eq!(
        end(604_810_001),
        Some(CantSign::Time(TimeState::DeliveryOver))
    );
    let to_sign = sign_confirmations(&grants, &phone.key(), at(10_000)).unwrap();
    let signature = phone.sign(to_sign.bytes());
    let published = to_sign.publish(&signature, &phone.public(), None).unwrap();
    assert_eq!(published.deliver_until_ms, 604_810_000);
    let other = Phone::new(8);
    assert_eq!(
        to_sign.publish(&signature, &other.public(), None),
        Err(NoAnswer::OtherKey)
    );
    let wrong = phone.sign(b"something else");
    assert_eq!(
        to_sign.publish(&wrong, &phone.public(), None),
        Err(NoAnswer::Wrong)
    );
    assert!(!format!("{to_sign:?} {published:?}").contains("signature"));
}

/// The limit is the library's, by which every computer checks the signature. One more is never signed.
#[test]
fn as_many_are_confirmed_at_once_as_every_computer_takes() {
    let phone = Phone::new(7);
    let (reply, pressed) = prepared_many(MAX_PICKED);
    let grants = confirms(&reply, &pressed).unwrap();
    let to_sign = sign_confirmations(&grants, &phone.key(), at(10_000)).unwrap();
    let list: Value = serde_json::from_slice(to_sign.bytes()).unwrap();
    assert_eq!(list["digests"].as_array().unwrap().len(), MAX_PICKED);
    let signature = phone.sign(to_sign.bytes());
    let published = to_sign.publish(&signature, &phone.public(), None).unwrap();
    assert_eq!(published.ids.len(), MAX_PICKED);

    let (reply, pressed) = prepared_many(MAX_PICKED + 1);
    let grants = confirms(&reply, &pressed).unwrap();
    assert_eq!(
        sign_confirmations(&grants, &phone.key(), at(10_000)).err(),
        Some(CantSign::Form)
    );
}

/// The recorded lift of two refusals with something else in it. `denies` changes a refusal, and the lift then names the new digests.
fn lifted(
    denies: impl Fn(usize, &mut Value, &mut Value),
    change: impl Fn(&mut Value),
) -> (Value, Vec<PressedRecord>) {
    let reply = &sample("lift.json")["two_denials_of_the_same_computers"]["prepare"]["reply"];
    let old = &reply["records"][0];
    let mut made = Vec::new();
    let mut named = Vec::new();
    let mut lines: Vec<Value> = Vec::new();
    let mut all = Vec::new();
    for (index, deny) in old["denies"].as_array().unwrap().iter().enumerate() {
        let mut record = parts(&deny["record_b64url"]);
        let mut payload = parts(&deny["payload_b64url"]);
        denies(index, &mut record, &mut payload);
        let payload = canonical(&payload);
        record["payload_digest"] = sha256(&payload).into();
        let record_bytes = canonical(&record);
        let payload = encode(&payload);
        let drawn = render_deny(&deny_payload(&record_bytes, &payload), &names());
        let its: Vec<Value> = drawn.rows.into_iter().map(|row| row.line.into()).collect();
        lines.extend(its.clone());
        named.push(json!({"deny_id": record["id"], "deny_digest": sha256(&record_bytes)}));
        all.push(pressed(&record_bytes, &payload));
        made.push(json!({
            "deny_id": record["id"], "record_b64url": encode(&record_bytes), "payload_b64url": payload, "lines": its,
        }));
    }
    let mut lift = parts(&old["record_b64url"]);
    lift["lifts"] = named.into();
    change(&mut lift);
    let mut reply = reply.clone();
    reply["records"] =
        json!([{"record_b64url": encode(&canonical(&lift)), "denies": made, "lines": lines}]);
    (reply, all)
}

fn nothing(_: usize, _: &mut Value, _: &mut Value) {}

#[test]
fn a_lift_that_is_not_what_was_pressed_on_is_never_signed() {
    let (good, pressed) = lifted(nothing, |_| {});
    let lift = lifts(&good, &pressed).unwrap();
    // One that nobody has pressed on can come along, and then the person reads it, too.
    assert_eq!(lifts(&good, &pressed[..1]), Ok(lift.clone()));
    let ids: Vec<&str> = pressed.iter().map(|old| old.id.as_str()).collect();
    assert_eq!(
        (lift.lines().len(), lift.refusals().collect::<Vec<_>>()),
        (3, ids)
    );
    let on_one = json!([format!("1{}", "0".repeat(31))]);
    let second = |member: &'static str, value: Value| {
        lifted(
            move |index, record, payload| {
                if index == 1 {
                    record[member] = value.clone();
                    if payload.get(member).is_some() {
                        payload[member] = value.clone();
                    }
                }
            },
            |_| {},
        )
    };
    for ((reply, pressed), what) in [
        // It names a refusal that didn't come along, or not all that did, or one by another digest.
        (
            lifted(nothing, |lift| {
                let more = json!({"deny_id": "f".repeat(32), "deny_digest": "f".repeat(64)});
                lift["lifts"].as_array_mut().unwrap().push(more);
            }),
            "lifts",
        ),
        (
            lifted(nothing, |lift| {
                lift["lifts"].as_array_mut().unwrap().pop();
            }),
            "lifts",
        ),
        (
            lifted(nothing, |lift| {
                lift["lifts"][0]["deny_digest"] = "f".repeat(64).into()
            }),
            "lifts",
        ),
        // A guard leaves a refusal in force that is newer than its lift.
        (
            lifted(nothing, |lift| lift["issued_at_ms"] = 11_999.into()),
            "issued_at_ms",
        ),
        (
            lifted(nothing, |lift| lift["computers"] = on_one.clone()),
            "computers",
        ),
        (
            lifted(nothing, |lift| lift["issuer"] = "cerebellum".into()),
            "issuer",
        ),
        (
            lifted(nothing, |lift| lift["fleet_id"] = "3".repeat(32).into()),
            "fleet_id",
        ),
        (second("computers", on_one.clone()), "computers"),
        (second("issuer", "cerebellum".into()), "issuer"),
        (second("fleet_id", "3".repeat(32).into()), "fleet_id"),
    ] {
        assert_eq!(
            lifts(&reply, &pressed),
            Err(OnlyNo::Contradiction(what)),
            "{what}"
        );
    }

    // The list has said something else than what came.
    let one = |change: &dyn Fn(&mut PressedRecord)| {
        let mut all = pressed.clone();
        change(&mut all[0]);
        lifts(&good, &all)
    };
    for (end, what) in [
        (lifts(&good, &[]), "denies"),
        (one(&|old| old.digest = "f".repeat(64)), "denies"),
        (one(&|old| old.id = "f".repeat(32)), "denies"),
        (one(&|old| old.issuer = "cerebellum".into()), "issuer"),
        (
            one(&|old| old.computers = Some(BTreeSet::new())),
            "computers",
        ),
        (
            one(&|old| old.row_keys = ["another".to_owned()].into()),
            "rows",
        ),
    ] {
        assert_eq!(end, Err(OnlyNo::Contradiction(what)));
    }

    // A permission in the place of a refusal, and in the place of the lift.
    let grant = &prepared(|_, _| {})["records"][0]["record_b64url"];
    let mut reply = good.clone();
    reply["records"][0]["denies"][0]["record_b64url"] = grant.clone();
    assert_eq!(lifts(&reply, &pressed), Err(OnlyNo::Unreadable("denies")));
    let mut reply = good.clone();
    reply["records"][0]["record_b64url"] = grant.clone();
    assert_eq!(lifts(&reply, &pressed), Err(OnlyNo::Unreadable("record")));
}

#[test]
fn a_lift_from_the_future_waits_for_the_clock() {
    let (reply, pressed) = lifted(nothing, |lift| lift["issued_at_ms"] = 1_000_000.into());
    let lift = lifts(&reply, &pressed).unwrap();
    let key = Phone::new(7).key();
    assert_eq!(
        lift.sign(&key, at(10_000)).err(),
        Some(CantSign::Time(TimeState::CheckClock))
    );
    let phone = Phone::new(7);
    let to_sign = lift.sign(&key, at(999_000)).unwrap();
    let signature = phone.sign(to_sign.bytes());
    let published = to_sign.publish(&signature, &phone.public(), None).unwrap();
    assert_eq!(
        published.deliver_until_ms,
        1_000_000 + 7 * 24 * 60 * 60 * 1_000
    );
}

/// The names come from the computer and nobody signs them.
#[test]
fn a_name_that_cannot_be_read_gives_way_to_the_id_and_the_phone_names_its_own_computers() {
    let (mut reply, pressed) = lifted(nothing, |_| {});
    let plain = "Gmail";
    let hidden = "Gm\u{200b}ail";
    let text = reply.to_string().replace(plain, hidden);
    reply = serde_json::from_str(&text).unwrap();
    let lift = lifts(&reply, &pressed).unwrap();
    assert_eq!(
        lift.lines()[0].text,
        "No Fonso may send email with connection:gmail-1 to press@example.com."
    );

    let case = &sample("lift.json")["denials_of_other_computers"]["prepare"];
    let mut reply = case["reply"].clone();
    reply["records"] = json!([reply["records"][1]]);
    let its = &all_pressed(case)[2..];
    let own = Place {
        this_computer: ThisComputer::NotKnown,
        this_vault: None,
        own_names: vec![OwnName {
            machine_id: format!("2{}", "0".repeat(31)),
            name: "my laptop".into(),
        }],
        own_fonsos: Vec::new(),
    };
    let lift = phone_signed::lift(&to_raw_value(&reply).unwrap(), its, &own).unwrap();
    assert_eq!(
        lift.computers().unwrap()[0].name.as_deref(),
        Some("my laptop")
    );
}

/// They go back as they came, byte for byte, and only to a computer that wants them.
#[test]
fn names_for_the_history_go_along_only_where_they_are_wanted() {
    let phone = Phone::new(7);
    let grants = confirms(&prepared(|_, _| {}), &one_pressed()).unwrap();
    let to_sign = sign_confirmations(&grants, &phone.key(), at(10_000)).unwrap();
    let signature = phone.sign(to_sign.bytes());
    let sent = |reply: &str| {
        let reply = serde_json::value::RawValue::from_string(reply.to_owned()).unwrap();
        let names = history_names(&reply);
        let published = to_sign.publish(&signature, &phone.public(), names.as_ref());
        published.unwrap().params
    };
    let plain = sent("{}");
    let names = r#"{ "b":"Gm\u0061il",  "a" : "Notion" }"#;
    let with = |accepts: &str, names: &str| {
        sent(&format!(
            r#"{{"records":[],"publish_accepts":{accepts},"subject_names":{names}}}"#
        ))
    };
    let expected = format!("{},\"subject_names\":{names}}}", &plain[..plain.len() - 1]);
    assert_eq!(with(r#"["subject_names"]"#, names), expected);
    assert_eq!(with(r#"["tomorrow","subject_names"]"#, names), expected);
    for accepts in ["[]", r#"["tomorrow"]"#, r#""subject_names""#, "null", "[1]"] {
        assert_eq!(with(accepts, names), plain, "{accepts}");
    }
    let long = |length: usize| format!(r#"{{"a":"{}"}}"#, "x".repeat(length - 8));
    for names in [
        "null",
        "[]",
        r#"{"a":1}"#,
        r#"{"a":"b","c":{}}"#,
        r#"{"a":"b","a":"c"}"#,
        &long(65_537),
    ] {
        assert_eq!(with(r#"["subject_names"]"#, names), plain);
    }
    assert!(with(r#"["subject_names"]"#, &long(65_536)).len() > 65_536);
}

// ---- Sentences and names ----

/// Two versions of the owner's library name the same actions in another order and with other commas. So a computer that is older or
/// newer than the phone has other sentences for the same bytes. The page never shows those, and they don't keep anybody from signing.
#[test]
fn the_sentences_of_a_computer_with_another_version_do_not_count() {
    let reply = prepared(|_, payload| {
        let action = |id: &str, effect: &str, label: &str| json!({"id": id, "effect": effect, "label": label, "definition_digest": "56".repeat(32)});
        payload["rows"][0]["actions"] = json!([
            action("a", "send", "Send email"),
            action("b", "change", "Change things after asking you"),
            action("c", "read", "Read email"),
        ]);
    });
    let record = &reply["records"][0];
    let mut pressed = one_pressed();
    pressed[0].row_keys = row_keys(&decode(&record["record_b64url"]), &record["payload_b64url"]);
    let with = |lines: Option<Value>| {
        let mut reply = reply.clone();
        let one = reply["records"][0].as_object_mut().unwrap();
        one.remove("lines");
        one.extend(lines.map(|lines| ("lines".to_owned(), lines)));
        confirms(&reply, &pressed).unwrap()
    };
    let before = "Cedar may send email, change things after asking you and read email with Gmail to anna@example.com.";
    let phone = Phone::new(7);
    for grants in [
        with(Some(json!([before]))),
        with(Some(json!([]))),
        with(Some(json!(7))),
        with(None),
    ] {
        let lines: Vec<&str> = grants[0].lines().iter().map(|line| &*line.text).collect();
        assert_eq!(
            lines,
            [
                "Cedar may read email, change things after asking you, and send email with Gmail to anna@example.com."
            ]
        );
        sign_confirmations(&grants, &phone.key(), at(10_000)).unwrap();
    }

    let (good, pressed) = lifted(nothing, |_| {});
    let expected = lifts(&good, &pressed).unwrap();
    let mut other = good.clone();
    other["records"][0]["lines"] = json!(["No Fonso may do that."]);
    other["records"][0]["denies"][0]["lines"] = json!(["No Fonso may do that."]);
    let mut none = good;
    let record = none["records"][0].as_object_mut().unwrap();
    record.remove("lines");
    record["denies"][0].as_object_mut().unwrap().remove("lines");
    for reply in [other, none] {
        let lift = lifts(&reply, &pressed).unwrap();
        assert_eq!(lift, expected);
        lift.sign(&phone.key(), at(20_000)).unwrap();
    }
}

/// What a person confirms or allows again is named by the phone's own names, too, and by the id where it has none.
#[test]
fn a_prepared_record_can_not_put_another_name_beside_an_id() {
    let knows = |fonsos: &[(&str, &str)]| Place {
        own_fonsos: (fonsos.iter())
            .map(|(id, name)| OwnFonso {
                agent_id: (*id).to_owned(),
                name: (*name).to_owned(),
            })
            .collect(),
        ..Place::default()
    };
    let both = [("agent-cedar", "Birch"), ("agent-marble", "Cedar")];
    let reply = to_raw_value(&prepared(|_, _| {})).unwrap();
    let confirmed = |place: &Place| {
        let grants = confirmations(&reply, &one_pressed(), place).unwrap();
        grants[0].lines()[0].text.clone()
    };
    // The computer says "Cedar" for the first one.
    let rest = "may send email with Gmail to anna@example.com.";
    assert_eq!(confirmed(&knows(&both)), format!("Birch {rest}"));
    assert_eq!(
        confirmed(&knows(&both[1..])),
        format!("Cedar ‹agent-cedar› {rest}")
    );

    let (mut reply, pressed) = lifted(
        |index, _, payload| {
            if index == 0 {
                payload["rows"][0]["holder"] = json!({"kind": "agent", "agent_id": "agent-cedar"});
            }
        },
        |_| {},
    );
    reply["names"] = json!({"agent-cedar": "Cedar"});
    let reply = to_raw_value(&reply).unwrap();
    let lifted = |place: &Place| {
        let lift = phone_signed::lift(&reply, &pressed, place).unwrap();
        // The facts stand beside the sentences, row by row.
        assert_eq!(lift.rows().len(), lift.lines().len());
        assert!(lift.rows()[1..].iter().all(|row| row.holder.is_none()));
        for row in lift.rows() {
            assert_eq!(row.subject.kind, SubjectKind::Connection);
            assert_eq!(row.subject.name.id, "connection:gmail-1");
            assert_eq!(row.subject.name.name.as_deref(), Some("Gmail"));
        }
        let Some(Holder::Fonso { name, workers }) = &lift.rows()[0].holder else {
            panic!("a Fonso")
        };
        assert_eq!((&*name.id, *workers), ("agent-cedar", Some(true)));
        let text = lift.lines()[0].text.clone();
        assert!(text.starts_with(name.name.as_deref().unwrap()), "{text}");
        assert_eq!(text.contains(&name.id), name.needs_id);
        text
    };
    let rest = "may not send email with Gmail to press@example.com.";
    assert_eq!(lifted(&knows(&both)), format!("Birch {rest}"));
    assert_eq!(
        lifted(&knows(&both[1..])),
        format!("Cedar ‹agent-cedar› {rest}")
    );
}

/// Names beside refusals that aren't names count as none.
#[test]
fn a_lift_without_names_can_be_signed() {
    let (mut reply, pressed) = lifted(nothing, |_| {});
    for (names, subjects) in [
        (json!(7), json!([])),
        (json!({"agent-cedar": 7}), json!({"connection:gmail-1": {}})),
    ] {
        reply["names"] = names;
        reply["subject_names"] = subjects;
        reply["computers"] = json!([1]);
        let lift = lifts(&reply, &pressed).unwrap();
        assert!(lift.lines()[0].text.contains(" with connection:gmail-1 "));
    }
}
