//! Samples, keys and chance.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::{GrantPayload, Names, RecordFacts, render};
use cortexkit_fleet_records::{Computers, Record};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use phone_signed::{
    ApprovalKey, Clock, Now, OwnFonso, Pairing, Place, PublicKey, Reading, Session, SignedCard,
    SignsAs, ThisComputer, read,
};
use serde_json::{Map, Value, json, value::to_raw_value};

/// When the recorded cards were made.
pub const FILED: i64 = 1_800_000_000_000;
pub const MINUTE: i64 = 60_000;

pub fn sample(path: &str) -> Value {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(path);
    serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap()
}

pub fn decode(text: &Value) -> Vec<u8> {
    URL_SAFE_NO_PAD.decode(text.as_str().unwrap()).unwrap()
}

pub fn encode(bytes: &[u8]) -> Value {
    URL_SAFE_NO_PAD.encode(bytes).into()
}

/// A phone that knows two Fonsos by itself, and no computer.
pub fn place() -> Place {
    Place {
        this_computer: ThisComputer::NotKnown,
        this_vault: None,
        own_names: Vec::new(),
        own_fonsos: [("agent-cedar", "Cedar"), ("agent-marble", "Marble")]
            .map(|(id, name)| OwnFonso {
                agent_id: id.to_owned(),
                name: name.to_owned(),
            })
            .into(),
    }
}

/// The vault of the computer that this card was made for, by its first statement. The samples come from several computers. What
/// happens to a card that comes from another one is in `vaults.rs`.
pub fn home_of(card: &Value) -> Option<String> {
    fn first(value: &Value) -> Option<String> {
        match value {
            Value::Object(members) => members.iter().find_map(|(name, value)| {
                let is_one = name.ends_with("statement_b64url") && value.is_string();
                let says = if is_one { parts(value) } else { Value::Null };
                let names = ["asking_member_id", "member_id", "computer"];
                let home = names.iter().find_map(|name| says[*name].as_str());
                home.map(str::to_owned).or_else(|| first(value))
            }),
            Value::Array(entries) => entries.iter().find_map(first),
            _ => None,
        }
    }
    first(card)
}

/// Reads a card that comes from the computer that it was made for.
pub fn reading(card: &Value) -> Reading {
    let place = Place {
        this_vault: home_of(card),
        ..place()
    };
    read(&to_raw_value(card).unwrap(), &place)
}

/// Reads a card that has to be one of this crate's.
pub fn signed(card: &Value) -> SignedCard {
    match reading(card) {
        Reading::Here(card) => *card,
        Reading::NotHere(why) => panic!("not here: {why:?}"),
    }
}

pub fn at(ms: i64) -> Now {
    Now {
        ms,
        by: Clock::Computer,
    }
}

/// A key as it would lie in the phone.
pub struct Phone(SigningKey);

impl Phone {
    pub fn new(seed: u8) -> Self {
        Self(SigningKey::from_slice(&[seed; 32]).unwrap())
    }

    pub fn public(&self) -> PublicKey {
        PublicKey::new(&self.public_bytes()).unwrap()
    }

    pub fn public_bytes(&self) -> Vec<u8> {
        self.0
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec()
    }

    pub fn key(&self) -> ApprovalKey {
        self.public().fingerprint().clone()
    }

    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {
        let signature: Signature = self.0.sign(bytes);
        signature.to_der().as_bytes().to_vec()
    }
}

pub fn session() -> Session {
    let pairing = Pairing::new("75877bb41d393b5fb8455ce60ecd8dda").unwrap();
    Session::new(
        &"01".repeat(32),
        pairing,
        "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0:3",
    )
    .unwrap()
}

/// The phone of the vault's own samples, as each of their computers knows it.
static PAIRED: LazyLock<Pairing> = LazyLock::new(|| Pairing::new(&"1".repeat(32)).unwrap());
static SESSION: LazyLock<Session> = LazyLock::new(session);

/// A phone with this key and with all else that a signature can name it by.
pub fn by(key: &ApprovalKey) -> SignsAs<'_> {
    SignsAs {
        key,
        pairing: Some(&PAIRED),
        session: Some(&SESSION),
    }
}

/// The same with nothing but its key.
pub fn bare(key: &ApprovalKey) -> SignsAs<'_> {
    SignsAs {
        key,
        pairing: None,
        session: None,
    }
}

/// The public keys that the recorded signatures were made with, by fingerprint. The RSA key of a desktop isn't one of them.
pub fn recorded_keys() -> BTreeMap<String, PublicKey> {
    fn collect(value: &Value, found: &mut BTreeMap<String, PublicKey>) {
        match value {
            Value::Object(members) => {
                for (name, value) in members {
                    if name.contains("public_key") && name.ends_with("sec1_b64url") {
                        for key in value.as_array().unwrap_or(&vec![value.clone()]) {
                            if let Some(key) = PublicKey::new(&decode(key)) {
                                found.insert(key.fingerprint().as_str().to_owned(), key);
                            }
                        }
                    }
                    collect(value, found);
                }
            }
            Value::Array(entries) => entries.iter().for_each(|entry| collect(entry, found)),
            _ => {}
        }
    }
    let mut found = BTreeMap::new();
    for path in [
        "grant-card-v2.3/cases.json",
        "grant-card-secrets-v1/cases.json",
        "flow-install-grants-v1/two-keys.json",
        "secret-rule-port-v1/permission-card.json",
        "config-consent-v3/statements.json",
    ] {
        collect(&sample(path), &mut found);
    }
    found
}

/// A card that asks for one permission, as Approvals would serve it.
pub fn permission_card(record: &[u8], payload: &[u8], names: &Names) -> Value {
    let rows: Option<Value> = serde_json::from_slice(payload).ok();
    let issuer = rows.and_then(|rows| Some(rows["issuer"].as_str()?.to_owned()));
    let grant = served(&encode(record), &encode(payload), names);
    let options = json!([
        {"id": "approve", "label": "Approve", "effect": "grant"},
        {"id": "decline", "label": "Decline", "effect": "decline"},
    ]);
    grant_card(issuer.as_deref().unwrap_or("claustrum"), &grant, &options)
}

/// The frame that Approvals puts around what this service has filed.
pub fn grant_card(issuer: &str, grant: &Value, options: &Value) -> Value {
    json!({
        "elicitationId": "el_1", "kind": "grant", "state": "pending",
        "requesterLabel": format!("reserved:{issuer}"), "target": {"kind": "grant", "label": "Grant"},
        "default": "decline", "grant": grant, "options": options,
    })
}

/// A record and its rows with the picture that Approvals draws of them. The picture is empty if they can't be read.
pub fn served(record: &Value, payload: &Value, names: &Names) -> Value {
    let card = draw(record, payload, names).unwrap_or_else(|| json!({}));
    json!({"record_b64url": record, "payload_b64url": payload, "card": card})
}

fn draw(record: &Value, payload: &Value, names: &Names) -> Option<Value> {
    let bytes = |text: &Value| URL_SAFE_NO_PAD.decode(text.as_str()?).ok();
    let Record::Grant(grant) = Record::decode(&bytes(record)?).ok()? else {
        return None;
    };
    let Computers::Listed(computers) = &grant.computers else {
        return None;
    };
    let facts = RecordFacts {
        id: &grant.id,
        computers,
        payload_digest: &grant.payload_digest,
        issued_at_ms: i64::try_from(grant.issued_at_ms).ok()?,
    };
    let payload = GrantPayload::decode(&bytes(payload)?, facts).ok()?;
    serde_json::to_value(render(&payload, names)).ok()
}

/// A record around these rows, with the right digest.
pub fn record_for(payload: &[u8], issued_at_ms: i64, deliver_until_ms: i64) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let payload_json: Value = serde_json::from_slice(payload).unwrap();
    let record = json!({
        "kind": "fleet-grant/v1",
        "id": payload_json["grant_id"],
        "fleet_id": "12121212121212121212121212121212",
        "issuer": payload_json["issuer"],
        "computers": payload_json["computers"],
        "payload_digest": format!("{:x}", Sha256::digest(payload)),
        "issued_at_ms": issued_at_ms,
        "deliver_until_ms": deliver_until_ms,
    });
    canonical(&record)
}

pub fn canonical(value: &Value) -> Vec<u8> {
    cingulate_grant::canonicalize(&serde_json::to_vec(value).unwrap()).unwrap()
}

/// The card with a choice of how long, as Approvals would serve it for what the vault has filed.
pub fn alternatives_card(filed: &Value) -> Value {
    let mut grant = filed.clone();
    let mut options = Vec::new();
    for choice in filed["local_choices"].as_array().into_iter().flatten() {
        options.push(json!({"id": choice, "label": "", "effect": "grant"}));
    }
    if let Some(id) = filed["hour"]["grant_id"].as_str() {
        options.push(json!({
            "id": format!("grant:{id}"), "label": "", "effect": "grant", "grant_id": id,
            "duration": "hour", "workers": false,
        }));
    }
    let entries = filed["alternatives"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut served_entries = Vec::new();
    for entry in &entries {
        let mut one = served(
            &entry["record_b64url"],
            &entry["payload_b64url"],
            &Names::default(),
        );
        // What the filing has beyond the two members stays, because a test is about it.
        for (name, value) in entry.as_object().unwrap() {
            one[name] = value.clone();
        }
        let payload = entry["payload_b64url"]
            .as_str()
            .and_then(|text| URL_SAFE_NO_PAD.decode(text).ok());
        if let Some(payload) =
            payload.and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        {
            let duration = if payload["expires_at_ms"].is_null() {
                "lasting"
            } else {
                "hour"
            };
            options.push(json!({
                "id": format!("grant:{}", payload["grant_id"].as_str().unwrap_or("")),
                "label": "", "effect": "grant", "grant_id": payload["grant_id"], "duration": duration,
                "workers": payload["rows"][0]["holder"]["workers"],
            }));
        }
        served_entries.push(one);
    }
    options.push(json!({"id": "decline", "label": "Decline", "effect": "decline"}));
    if filed.get("alternatives").is_some() {
        grant["alternatives"] = served_entries.into();
    }
    grant_card("claustrum", &grant, &options.into())
}

/// The card for a change of settings, as Approvals would serve it.
pub fn settings_card(plan: &Value) -> Value {
    json!({
        "elicitationId": "el_1", "kind": "config_plan", "state": "pending",
        "createdAtMs": FILED, "expiresAtMs": FILED + 5 * MINUTE,
        "configPlan": plan,
        "options": [
            {"id": "approve", "label": "Approve", "effect": "choose"},
            {"id": "decline", "label": "Decline", "effect": "decline"},
        ],
    })
}

/// What a statement says, or `Null` if it isn't JSON at all.
pub fn parts(encoded: &Value) -> Value {
    let bytes = URL_SAFE_NO_PAD.decode(encoded.as_str().unwrap_or_default());
    serde_json::from_slice(&bytes.unwrap_or_default()).unwrap_or_default()
}

/// The text of a statement that says this.
pub fn statement(parts: &Value) -> Value {
    encode(&canonical(parts))
}

/// A card's entry for a statement, with the id that the statement itself names.
pub fn item(encoded: &Value) -> Value {
    json!({"request_id": parts(encoded)["request_id"], "statement_b64url": encoded})
}

fn vault_card(kind: &str, member: &str, body: Value) -> Value {
    json!({
        "elicitationId": "el_1", "kind": kind, "state": "pending", member: body,
        "options": [
            {"id": "allow", "label": "Allow", "effect": "grant"},
            {"id": "decline", "label": "Decline", "effect": "decline"},
        ],
    })
}

/// A Fonso's card with these entries, as Approvals would serve it.
pub fn use_card(items: &[Value]) -> Value {
    vault_card("secret_use", "secretUse", json!({"items": items}))
}

/// The card of an automation with these entries. It's about the one that `flow` names.
pub fn install_card(flow: &Value, entries: &[Value]) -> Value {
    vault_card(
        "flow_install",
        "flowInstall",
        json!({"flow_identity": flow, "secrets": entries}),
    )
}

pub fn access_card(encoded: &Value) -> Value {
    vault_card(
        "vault_access",
        "vaultAccess",
        json!({"statement_b64url": encoded}),
    )
}

/// The card that a statement belongs on, alone.
pub fn card_of_statement(encoded: &Value) -> Value {
    let says = parts(encoded);
    let version = says["v"].as_str().unwrap_or_default();
    if version.starts_with("ck-vault-access") {
        access_card(encoded)
    } else if version.starts_with("ck-secret-flow") {
        install_card(&says["flow"], &[item(encoded)])
    } else {
        use_card(&[item(encoded)])
    }
}

/// What a recorded answer holds besides what the caller adds.
pub fn without_features(params: &Value) -> Map<String, Value> {
    let mut params = params.as_object().unwrap().clone();
    params.remove("clientFeatures");
    params
}

/// Chance that is the same in each run.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// A number below `end`.
    pub fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(end).unwrap()).unwrap()
    }
}
