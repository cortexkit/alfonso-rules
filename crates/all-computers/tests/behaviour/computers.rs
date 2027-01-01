//! Computers for the tests: three from files, and small ones made of a few parts.

use std::{fs, path::Path};

use all_computers::{FromHere, Reach, Seen, Snapshot};
use serde_json::{Value, json};

/// When the computer that's off was there last.
pub const YESTERDAY: i64 = 1_798_737_600_000;

pub fn folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ck-computer-v1")
}

pub fn body(name: &str) -> Vec<u8> {
    fs::read(folder().join(name)).unwrap()
}

pub fn read(value: &Value) -> Snapshot {
    Snapshot::read(value.to_string().as_bytes()).unwrap()
}

/// The three computers from the files: the app runs on the first one, and the last one is off.
pub struct Three {
    pub birch: Snapshot,
    pub oak: Snapshot,
    pub willow: Snapshot,
}

impl Three {
    pub fn read() -> Self {
        let one = |name| Snapshot::read(&body(name)).unwrap();
        Self {
            birch: one("invented-birch.json"),
            oak: one("invented-oak-server.json"),
            willow: one("invented-willow.json"),
        }
    }

    pub fn seen(&self) -> [Seen<'_>; 3] {
        [
            off("willow", &self.willow),
            on("oak-server", &self.oak),
            Seen {
                here: true,
                ..on("birch", &self.birch)
            },
        ]
    }
}

/// A connected computer that this device may update. Its name is its id with a capital.
pub fn on<'a>(id: &'a str, snapshot: &'a Snapshot) -> Seen<'a> {
    let name = match id {
        "birch" => "Birch",
        "oak-server" => "Oak server",
        "willow" => "Willow",
        id => id,
    };
    Seen {
        id,
        name,
        here: false,
        main: false,
        reach: Reach::Connected,
        snapshot: Some(snapshot),
        updates_from_here: FromHere::Offered,
        counts_there: Some(true),
        clock_ahead_ms: None,
        start_sent: false,
        start_refused: false,
    }
}

pub fn off<'a>(id: &'a str, snapshot: &'a Snapshot) -> Seen<'a> {
    let since_ms = Some(YESTERDAY);
    Seen {
        reach: Reach::Off { since_ms },
        ..on(id, snapshot)
    }
}

/// A part that runs and is well.
pub fn part(id: &str, version: &str) -> Value {
    json!({
        "module_id": id, "name": format!("The {id}"), "version": version,
        "state": "running", "enabled": true, "live": true, "health": "ok", "health_line": "Running normally",
    })
}

/// The same with other members.
pub fn with(mut part: Value, other: Value) -> Value {
    let (Value::Object(members), Value::Object(other)) = (&mut part, other) else {
        panic!("two objects");
    };
    members.extend(other);
    part
}

/// A computer with these parts and nothing to update.
pub fn computer(parts: &[Value]) -> Value {
    json!({
        "schema": "ck.computer/v1", "read_at_ms": 1_798_816_500_000_i64,
        "cortexkit": {"version": "0.25.80"},
        "parts": parts,
        "updates": {"report": report(&[]), "apply": null},
        "update_from_here": {"possible": false, "code": "nothing_to_update", "sentence": "Everything is up to date."},
    })
}

pub fn report(rows: &[(&str, Option<&str>, &str)]) -> Value {
    let rows: Vec<_> = rows
        .iter()
        .map(|(id, from, to)| json!({"id": id, "name": id, "from": from, "to": to}))
        .collect();
    json!({
        "schema": "ck.upgrade.check/v1", "index": {"state": "ok"}, "plan_digest": "ab".repeat(32),
        "updates": rows, "app": {"installed": null},
    })
}

/// A computer with no parts of interest and two updates.
pub fn with_updates() -> Value {
    with(
        computer(&[]),
        json!({
            "updates": {"report": report(&[("core", Some("0.25.79"), "0.25.80"), ("aft", None, "0.88.0")]), "apply": null},
            "update_from_here": {"possible": true},
        }),
    )
}
