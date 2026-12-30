use std::collections::BTreeMap;

use serde_json::value::RawValue;

use crate::signing::{at, list, names, phone, public, rows_of};
use crate::signing_computer::{Phone, Trusts, decode, permission, prepare_confirm, taken};
use crate::support::*;

fn prepared_confirmation() -> (Permissions, Vec<Value>, Value, QuestionId) {
    let held = permission(
        (&"a".repeat(32), "plexus"),
        &MACHINES[..2],
        (&["ada"], &["recipient@example.test"]),
        (NOW - HOUR, None),
        &[],
    );
    let rows = rows_of(&held, &["pending", "applied"], true);
    let body = list("initial", &rows);
    let mut all = paired(2);
    hears(&mut all, 0, &body, NOW);
    let row = only(&all).key;
    let asks = all.press_confirm(&row, &key(0));
    assert_eq!(asks.len(), 1);
    let _ = all.heard(asks[0].id, Came::Answer(&body), NOW);
    let request = all.to_prepare().expect("prepare a confirmation");
    let reply = prepare_confirm(&[held], &names(), NOW);
    assert_eq!(
        all.prepared(request.id, Came::Answer(reply.to_string().as_bytes())),
        Prepared::default()
    );
    let Some(Asking::Sign(shown)) = all.asking() else {
        panic!("a prepared signature sheet")
    };
    let id = shown.id;
    (all, rows, reply, id)
}

fn assert_prepared_publish(device: &Phone, publish: Publish, prepared: &Value, now: Millis) {
    assert_eq!(publish.computer, key(0));
    let params: Value = serde_json::from_str(&publish.params).unwrap();
    let [container] = params["containers_b64url"].as_array().unwrap().as_slice() else {
        panic!("the one prepared record")
    };
    let bytes = decode(container);
    let container: BTreeMap<String, &RawValue> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        container["record"].get().as_bytes(),
        decode(&prepared["records"][0]["record_b64url"])
    );
    let payload: Value = serde_json::from_str(container["payload"].get()).unwrap();
    assert_eq!(
        decode(&payload),
        decode(&prepared["records"][0]["payload_b64url"])
    );
    assert_eq!(
        taken(&publish.params, &Trusts(device.public()), MACHINES[1], now)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn reordering_computers_does_not_change_the_signed_sheet() {
    let (mut all, mut rows, reply, sheet) = prepared_confirmation();
    rows[0]["fleet"]["computers"]
        .as_array_mut()
        .unwrap()
        .reverse();
    hears(&mut all, 0, &list("reordered", &rows), NOW + MINUTE);
    let device = phone();
    let sign = all
        .sign(sheet, &public(&device), at(NOW + MINUTE))
        .expect("the original sheet still works");
    let signature = device.sign(&sign.bytes);
    let publish = all
        .signed(sign.id, SignEnd::Signature(&signature))
        .expect("publish on the original sheet");
    assert_prepared_publish(&device, publish, &reply, NOW + MINUTE);
}

#[test]
fn a_slow_device_check_publishes_only_the_prepared_bytes() {
    let (mut all, rows, reply, sheet) = prepared_confirmation();
    let device = phone();
    let sign = all
        .sign(sheet, &public(&device), at(NOW))
        .expect("start device verification");
    let later = NOW + 10 * MINUTE;
    hears(&mut all, 0, &list("later", &rows), later);
    assert!(
        all.to_prepare().is_none(),
        "do not prepare again while the person verifies"
    );
    let verification = device.sign(&sign.bytes);
    let publish = all
        .signed(sign.id, SignEnd::Signature(&verification))
        .expect("same verification still publishes");
    assert_prepared_publish(&device, publish, &reply, later);
}

#[test]
fn peer_progress_alone_does_not_cancel_a_reviewed_confirmation() {
    let (mut all, mut rows, reply, sheet) = prepared_confirmation();
    let device = phone();
    let sign = all
        .sign(sheet, &public(&device), at(NOW))
        .expect("start device verification");
    let peer = &mut rows[0]["fleet"]["computers"][1];
    peer["state"] = json!("superseded");
    peer["revision"] = json!(2);
    hears(&mut all, 0, &list("peer-moved", &rows), NOW + MINUTE);
    let signature = device.sign(&sign.bytes);
    let publish = all
        .signed(sign.id, SignEnd::Signature(&signature))
        .expect("peer progress does not discard the verification");
    assert_prepared_publish(&device, publish, &reply, NOW + MINUTE);
}
