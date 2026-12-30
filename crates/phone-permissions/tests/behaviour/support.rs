//! Computers that answer, and the page that comes out.

use std::sync::Arc;

pub use phone_permissions::*;
pub use serde_json::{Value, json};

/// The moment at which most tests look.
pub const NOW: Millis = 1_800_000_000_000;
pub const MINUTE: Millis = 60_000;
pub const HOUR: Millis = 60 * MINUTE;

/// The ids with which the computers speak about each other.
pub const MACHINES: [&str; 3] = [
    "0000000000000000000000000000000a",
    "0000000000000000000000000000000b",
    "0000000000000000000000000000000c",
];
pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

/// A permission of Ada's in the module `vault`.
pub fn row(id: &str) -> Value {
    json!({
        "id": id, "module": "vault", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"},
        "subject_label": format!("key {id}"), "scope": "api_key", "scope_label": format!("use {id} for the weather"),
        "granted_at_ms": 1,
    })
}

pub fn held_by(id: &str, holder: Value) -> Value {
    without(with(row(id), json!({"holder": holder})), "agent_id")
}

/// The part of a shared row that makes it one. `states` are those of the computers in their order.
pub fn fleet(grant: char, row_key: &str, states: &[&str]) -> Value {
    let computers: Vec<Value> = (states.iter().zip(MACHINES).zip(NAMES))
        .map(|((state, machine), name)| {
            json!({"machine_id": machine, "name": name, "name_source": "paired", "state": state, "revision": 1})
        })
        .collect();
    json!({
        "grant_id": grant.to_string().repeat(32), "record_digest": "d".repeat(64), "row_key": row_key,
        "computers": computers,
    })
}

pub fn shared(id: &str, states: &[&str]) -> Value {
    with(
        row(id),
        json!({"fleet": fleet('1', &format!("agent:ada|{id}|*"), states)}),
    )
}

/// A refusal of the first computers, or of all if there are no `states`.
pub fn shared_refusal(id: &str, states: &[&str]) -> Value {
    let mut fleet = fleet('1', &format!("agent:ada|{id}|*"), states);
    let number: String = id.bytes().map(|byte| format!("{byte:02x}")).collect();
    let digest = format!("{number:e<64}");
    let deny_id = format!("{number:d<32}");
    fleet = without(fleet, "grant_id");
    fleet = with(fleet, json!({"deny_id": deny_id, "record_digest": digest}));
    with(row(id), json!({"effect": "deny", "fleet": fleet}))
}

/// A permission that waits on this computer until the person has confirmed it. Those with the same `record` belong together.
pub fn waits(id: &str, record: char) -> Value {
    let fleet = with(
        fleet(
            record,
            &format!("agent:ada|{id}|*"),
            &["pending", "applied"],
        ),
        json!({"record_digest": record.to_string().repeat(64)}),
    );
    with(
        row(id),
        json!({"fleet": fleet, "waiting": {"reason": "needs_check"}}),
    )
}

pub fn module(id: &str, rows: &[Value]) -> Value {
    json!({"module": id, "status": "ok", "grants": rows})
}

pub fn answer(version: &str, modules: &[Value]) -> Vec<u8> {
    json!({"version": version, "modules": modules})
        .to_string()
        .into_bytes()
}

/// The answer of a computer that has just started: modules are missing in it.
pub fn starting(version: &str, modules: &[Value]) -> Vec<u8> {
    json!({"version": version, "modules": modules, "catalog_incomplete": true})
        .to_string()
        .into_bytes()
}

pub fn vault(version: &str, rows: &[Value]) -> Vec<u8> {
    answer(version, &[module("vault", rows)])
}

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        machine: Some(MACHINES[index].into()),
        modules: [Module {
            id: "vault".into(),
            name: "Credential Vault".into(),
        }]
        .into(),
    }
}

pub fn fonso(id: &str, name: &str, on: usize) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
        on: Some(key(on)),
    }
}

/// So many paired computers that haven't said anything, and Ada on the first one.
pub fn paired(computers: usize) -> Permissions {
    let mut all = Permissions::new();
    all.set_computers((0..computers).map(computer).collect());
    all.set_fonsos(vec![fonso("ada", "Ada", 0), fonso("bo", "Bo", 0)]);
    all
}

/// The computer is asked and answers.
pub fn hears(all: &mut Permissions, computer: usize, body: &[u8], now: Millis) -> Taken {
    let ask = all.ask(&key(computer)).expect("a paired computer");
    all.heard(ask.id, Came::Answer(body), now)
}

pub fn is_silent(all: &mut Permissions, computer: usize) {
    let ask = all.ask(&key(computer)).expect("a paired computer");
    let _ = all.heard(ask.id, Came::NoAnswer, NOW);
}

/// One computer with these rows in the vault.
pub fn one_with(rows: &[Value]) -> Permissions {
    let mut all = paired(1);
    hears(&mut all, 0, &vault("v1", rows), NOW);
    all
}

/// Each row of the page, in its order.
pub fn all_rows(all: &Permissions) -> Vec<Row> {
    let holders = all.page().holders;
    holders
        .iter()
        .flat_map(|holder| all.holder(&holder.key, NOW).rows)
        .collect()
}

/// The only row.
pub fn only(all: &Permissions) -> Row {
    let mut rows = all_rows(all);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    rows.remove(0)
}

pub fn subjects(all: &Permissions) -> Vec<String> {
    all_rows(all)
        .iter()
        .map(|row| row.subject.as_str().to_owned())
        .collect()
}

pub fn states(row: &Row) -> Vec<PlaceState> {
    row.places.iter().map(|place| place.state.clone()).collect()
}

pub fn unchanged(version: &str) -> Vec<u8> {
    json!({"version": version, "unchanged": true})
        .to_string()
        .into_bytes()
}

pub fn question(all: &Permissions) -> Question {
    match all.asking() {
        Some(Asking::Ask(question)) => (**question).clone(),
        other => panic!("no question: {other:?}"),
    }
}

pub fn text(words: &str) -> Arc<str> {
    words.into()
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
