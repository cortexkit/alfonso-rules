//! A computer that prepares records for the phone and takes the signed ones, with the owners' own libraries.

use std::collections::BTreeMap;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::{
    DenyComputers, DenyPayload, DenyRecordFacts, GrantPayload, Name, Names, RecordFacts,
    canonicalize, permission_lines, render, render_deny,
};
use cortexkit_fleet_records::{
    Computers, Context, DeviceKey, KeyBook, Kind, Record, Verified, fingerprint, verify,
};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The fleet that all of these computers belong to.
pub const FLEET: &str = "12121212121212121212121212121212";
const WEEK: i64 = 7 * 24 * 60 * 60 * 1_000;

/// The checksum as the services write it, in small hexadecimal digits.
pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Bytes as they stand in an answer: base64 for addresses, without padding.
pub fn encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// The bytes behind such a text.
pub fn decode(text: &Value) -> Vec<u8> {
    let text = text.as_str().expect("a text");
    URL_SAFE_NO_PAD.decode(text).expect("base64")
}

/// The one form of this JSON that is signed: its members sorted, without blanks.
pub fn canonical(value: &Value) -> Vec<u8> {
    canonicalize(&serde_json::to_vec(value).expect("JSON")).expect("canonical")
}

/// The key of a phone.
#[derive(Clone)]
pub struct Phone(SigningKey);

impl Phone {
    /// The same number always gives the same key.
    pub fn new(seed: u8) -> Self {
        Self(SigningKey::from_slice(&[seed; 32]).expect("a key"))
    }

    /// Its public half, as 65 bytes in SEC1 form.
    pub fn public(&self) -> Vec<u8> {
        let point = self.0.verifying_key().to_encoded_point(false);
        point.as_bytes().to_vec()
    }

    /// A signature in DER form, as Android's and Apple's key stores make it.
    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {
        let signature: Signature = self.0.sign(bytes);
        signature.to_der().as_bytes().to_vec()
    }
}

/// The public half of the only key whose signatures the computers take.
pub struct Trusts(pub Vec<u8>);

impl KeyBook for Trusts {
    fn device(&self, name: &str) -> Option<DeviceKey> {
        (fingerprint(&self.0) == name).then(|| DeviceKey {
            public_key: self.0.clone(),
            registered_at_ms: 0,
            removed_after: None,
        })
    }

    fn computer(&self, _: &str) -> Vec<[u8; 32]> {
        Vec::new()
    }
}

/// A permission or a refusal as a module holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// What is signed.
    pub record: Vec<u8>,
    /// What the record names by its checksum: who may do what.
    pub payload: Vec<u8>,
}

/// The names that an honest computer sends.
pub fn names(computers: &BTreeMap<String, String>) -> Names {
    let named = |id: &str, name: &str, source: &str| {
        let name = Name {
            name: name.into(),
            source: source.into(),
        };
        (id.to_owned(), name)
    };
    let agents = [("ada", "Ada"), ("bo", "Bo"), ("agent-cedar", "Cedar")];
    Names {
        computers: (computers.iter())
            .map(|(id, name)| named(id, name, "paired"))
            .collect(),
        agents: agents.map(|(id, name)| named(id, name, "directory")).into(),
        subjects: [named("connection:gmail-1", "Gmail", "guard")].into(),
        ..Names::default()
    }
}

fn mail_to(address: &str) -> (Value, Value) {
    let resource = json!({"kind": "email", "key": format!("exact:{address}"), "label": address});
    (
        resource,
        json!({"kind": "connection", "id": "connection:gmail-1"}),
    )
}

/// Each of these Fonsos may write to each of these addresses.
pub fn permission(
    (id, issuer): (&str, &str),
    computers: &[&str],
    (fonsos, to): (&[&str], &[&str]),
    (issued, ends): (i64, Option<i64>),
    replaces: &[String],
) -> Held {
    let mut rows = Vec::new();
    for fonso in fonsos {
        for to in to {
            let (resource, subject) = mail_to(to);
            rows.push(json!({
                "holder": {"kind": "agent", "agent_id": fonso}, "subject": subject, "resource": resource,
                "actions": [{"id": "mail.send", "label": "Send email", "effect": "send", "definition_digest": "3".repeat(64)}],
            }));
        }
    }
    grant(
        (id, issuer),
        &json!(computers),
        &json!(rows),
        (issued, ends),
        replaces,
    )
}

fn grant(
    (id, issuer): (&str, &str),
    computers: &Value,
    rows: &Value,
    (issued, ends): (i64, Option<i64>),
    replaces: &[String],
) -> Held {
    let mut replaces = replaces.to_vec();
    replaces.sort_unstable();
    replaces.dedup();
    let payload = canonical(&json!({
        "kind": "grant-payload/v1", "grant_id": id, "issuer": issuer, "computers": computers, "decision": "use",
        "expires_at_ms": ends, "replaces": replaces, "rows": rows,
    }));
    let record = canonical(&json!({
        "kind": "fleet-grant/v1", "id": id, "fleet_id": FLEET, "issuer": issuer, "computers": computers,
        "payload_digest": sha256(&payload), "issued_at_ms": issued, "deliver_until_ms": issued + WEEK,
    }));
    Held { record, payload }
}

/// No Fonso may write to these addresses. Without `computers` it's for all.
pub fn refusal(
    (id, issuer): (&str, &str),
    computers: Option<&[&str]>,
    to: &[&str],
    issued: i64,
) -> Held {
    let computers = computers.map_or(json!("fleet"), |ids| json!(ids));
    let rows: Vec<Value> = (to.iter())
        .map(|to| {
            let (resource, subject) = mail_to(to);
            json!({
                "holder": {"kind": "every_agent"}, "subject": subject, "resource": resource,
                "actions": [{"id": "mail.send", "label": "Send email"}],
            })
        })
        .collect();
    let payload = canonical(&json!({
        "kind": "deny-payload/v1", "deny_id": id, "issuer": issuer, "computers": computers, "rows": rows,
    }));
    let record = canonical(&json!({
        "kind": "fleet-deny/v1", "id": id, "fleet_id": FLEET, "issuer": issuer, "computers": computers,
        "payload_digest": sha256(&payload), "issued_at_ms": issued,
    }));
    Held { record, payload }
}

impl Held {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.record).expect("JSON")
    }

    /// Its id.
    pub fn id(&self) -> String {
        self.json()["id"].as_str().expect("an id").to_owned()
    }

    /// The checksum of its record, by which the others name it.
    pub fn digest(&self) -> String {
        sha256(&self.record)
    }

    /// Whether it forbids something.
    pub fn is_refusal(&self) -> bool {
        self.json()["kind"] == "fleet-deny/v1"
    }

    fn grant_payload(&self) -> GrantPayload {
        let Ok(Record::Grant(grant)) = Record::decode(&self.record) else {
            panic!("not a permission");
        };
        let Computers::Listed(computers) = &grant.computers else {
            panic!("a permission for all computers");
        };
        let facts = RecordFacts {
            id: &grant.id,
            computers,
            payload_digest: &grant.payload_digest,
            issued_at_ms: i64::try_from(grant.issued_at_ms).expect("a time"),
        };
        GrantPayload::decode(&self.payload, facts).expect("a payload")
    }

    fn deny_payload(&self) -> DenyPayload {
        let Ok(Record::Deny(deny)) = Record::decode(&self.record) else {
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
        DenyPayload::decode(&self.payload, facts).expect("a payload")
    }

    /// The names of its rows, in their order.
    pub fn row_keys(&self) -> Vec<String> {
        if self.is_refusal() {
            let payload = self.deny_payload();
            payload
                .rows()
                .iter()
                .map(|row| row.row_key().into())
                .collect()
        } else {
            let payload = self.grant_payload();
            payload
                .rows()
                .iter()
                .map(|row| row.row_key().into())
                .collect()
        }
    }

    /// The sentences that a computer shows for it.
    pub fn lines(&self) -> Vec<String> {
        self.lines_with(&names(&BTreeMap::new()))
    }

    fn lines_with(&self, names: &Names) -> Vec<String> {
        if self.is_refusal() {
            let rows = render_deny(&self.deny_payload(), names).rows;
            rows.into_iter().map(|row| row.line).collect()
        } else {
            permission_lines(&self.grant_payload(), names)
        }
    }

    /// The member `fleet` of its rows in a list, one for each row. `states` has the computers in their order.
    pub fn fleets(&self, states: &[Value]) -> Vec<Value> {
        let record = self.json();
        let one = |row_key: String| {
            let mut fleet = json!({"record_digest": self.digest(), "row_key": row_key});
            let id = if self.is_refusal() {
                "deny_id"
            } else {
                "grant_id"
            };
            fleet[id] = record["id"].clone();
            if record["computers"] == "fleet" {
                fleet["computers"] = "fleet".into();
                fleet["states"] = states.into();
            } else {
                fleet["computers"] = states.into();
            }
            fleet
        };
        self.row_keys().into_iter().map(one).collect()
    }
}

/// The permission that confirms this one.
pub fn confirmed(old: &Held, now: i64) -> Held {
    let mut id = sha256(format!("ck-confirm/v1:{}", old.digest()).as_bytes());
    id.truncate(32);
    let payload: Value = serde_json::from_slice(&old.payload).expect("JSON");
    let mut replaces: Vec<String> =
        serde_json::from_value(payload["replaces"].clone()).expect("ids");
    replaces.push(old.id());
    let issuer = payload["issuer"].as_str().expect("an issuer");
    let when = (now, payload["expires_at_ms"].as_i64());
    grant(
        (&id, issuer),
        &payload["computers"],
        &payload["rows"],
        when,
        &replaces,
    )
}

/// The answer to `permissions.prepare` that confirms these.
pub fn prepare_confirm(old: &[Held], names_of: &BTreeMap<String, String>, now: i64) -> Value {
    prepare_confirm_called(old, &names(names_of), now)
}

/// The same from a computer that gives the ids these names.
pub fn prepare_confirm_called(old: &[Held], names: &Names, now: i64) -> Value {
    let records: Vec<Value> = (old.iter())
        .map(|old| {
            let new = confirmed(old, now);
            json!({
                "record_b64url": encode(&new.record), "payload_b64url": encode(&new.payload),
                "card": render(&new.grant_payload(), names), "lines": new.lines_with(names),
            })
        })
        .collect();
    reply(&records, names)
}

/// The one that lifts these, which are for the same computers.
pub fn prepare_lift(
    id: &str,
    old: &[Held],
    names_of: &BTreeMap<String, String>,
    now: i64,
) -> Value {
    let names = names(names_of);
    let mut old = old.to_vec();
    old.sort_by_key(Held::id);
    let first = old[0].json();
    let latest = old
        .iter()
        .filter_map(|one| one.json()["issued_at_ms"].as_i64());
    let lifts: Vec<Value> = (old.iter())
        .map(|one| json!({"deny_id": one.id(), "deny_digest": one.digest()}))
        .collect();
    let lift = canonical(&json!({
        "kind": "fleet-deny-lift/v1", "id": id, "fleet_id": FLEET, "issuer": first["issuer"],
        "computers": first["computers"], "lifts": lifts, "issued_at_ms": latest.fold(now, i64::max),
    }));
    let denies: Vec<Value> = (old.iter())
        .map(|one| {
            json!({
                "deny_id": one.id(), "record_b64url": encode(&one.record), "payload_b64url": encode(&one.payload),
                "lines": one.lines_with(&names),
            })
        })
        .collect();
    let lines: Vec<String> = old.iter().flat_map(|one| one.lines_with(&names)).collect();
    let record = json!({"record_b64url": encode(&lift), "denies": denies, "lines": lines});
    reply(&[record], &names)
}

/// The answer to `plugin_access.prepare`: this Fonso may use this plugin on all of these computers. `label` stands in its line, and
/// another one is another version of the plugin.
pub fn prepare_plugin(
    id: &str,
    (fonso, package): (&str, &str),
    label: &str,
    names_of: &BTreeMap<String, String>,
    now: i64,
) -> Value {
    let rows = json!([{
        "holder": {"kind": "agent", "agent_id": fonso}, "subject": {"kind": "package", "id": package},
        "actions": [{"id": "plugin.read", "label": label, "effect": "read", "definition_digest": sha256(label.as_bytes())}],
    }]);
    let computers: Vec<&String> = names_of.keys().collect();
    let new = grant((id, "plexus"), &json!(computers), &rows, (now, None), &[]);
    let name = package.rsplit('/').next().unwrap_or(package);
    let mut names = names(names_of);
    names.subjects = [(
        package.to_owned(),
        Name {
            name: name.into(),
            source: "guard".into(),
        },
    )]
    .into();
    names.agents = [(
        fonso.to_owned(),
        Name {
            name: "Ada".into(),
            source: "directory".into(),
        },
    )]
    .into();
    let record = json!({
        "record_b64url": encode(&new.record), "payload_b64url": encode(&new.payload),
        "card": render(&new.grant_payload(), &names), "lines": new.lines_with(&names), "signing": "check",
    });
    let mut reply = reply(&[record], &names);
    reply["publish_accepts"] = json!(["subject_names"]);
    reply
}

/// What a signed permission says.
pub fn payload_of(container: &str) -> Value {
    let container: Value = serde_json::from_slice(&decode(&container.into())).expect("JSON");
    serde_json::from_slice(&decode(&container["payload"])).expect("JSON")
}

fn reply(records: &[Value], names: &Names) -> Value {
    let texts = |all: &BTreeMap<String, Name>| -> Value {
        all.iter()
            .map(|(id, name)| (id.clone(), name.name.clone().into()))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let computers: serde_json::Map<String, Value> = (names.computers.iter())
        .map(|(id, name)| {
            (
                id.clone(),
                json!({"name": name.name, "name_source": name.source}),
            )
        })
        .collect();
    json!({
        "records": records, "names": texts(&names.agents), "subject_names": texts(&names.subjects), "computers": computers,
    })
}

/// Takes the containers of a `fleet.record_publish` as a computer does that applies them: with the check of `cortexkit-fleet-records`,
/// which every computer uses. Gives the records, or the first refusal.
pub fn taken(params: &str, by: &Trusts, on: &str, now: i64) -> Result<Vec<Verified>, String> {
    let params: Value = serde_json::from_str(params).expect("JSON");
    let containers = params["containers_b64url"].as_array().expect("containers");
    let context = Context {
        expected_kinds: &[Kind::Grant, Kind::DenyLift],
        fleet_id: FLEET,
        machine_id: on,
        now_ms: u64::try_from(now).expect("a time"),
        keys: by,
        first_apply: true,
    };
    (containers.iter())
        .map(|one| verify(&decode(one), &context).map_err(|why| format!("{why:?}")))
        .collect()
}
