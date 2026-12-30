//! What a computer promises behind the ticks of a review, and what it answers for them. It's made with the library that the real
//! service uses for both.

use cingulate_grant::picked;
use phone_install::phone_signed::{OwnFonso, OwnName, Place, PublicKey, ThisComputer};
use phone_install::{Event, Millis, NotHere, Signer, SigningHere};

use crate::signing_computer::{self, FLEET, encode, sha256};
use crate::support::*;

/// The computers that each permission names. The phone is paired with the first one.
pub const ON: [&str; 2] = [
    "10000000000000000000000000000000",
    "20000000000000000000000000000000",
];
pub const ADA: &str = "agent_0000000000000001";

/// The approval key of the phone.
pub fn approval_key() -> signing_computer::Phone {
    signing_computer::Phone::new(7)
}

pub fn ready() -> SigningHere {
    SigningHere::Ready(Box::new(Signer {
        key: PublicKey::new(&approval_key().public()).expect("a key"),
        pairing: None,
        session: None,
    }))
}

/// What the phone is told for its signatures. It knows one of the Fonsos, and calls her `ada`.
pub fn signing(computer: &str, ada: &str, signing: SigningHere) -> Event {
    Event::Signing {
        computer: computer.to_owned(),
        place: Box::new(Place {
            this_computer: ThisComputer::Known(ON[0].to_owned()),
            this_vault: None,
            own_names: vec![OwnName {
                machine_id: ON[0].to_owned(),
                name: "studio".to_owned(),
            }],
            own_fonsos: vec![OwnFonso {
                agent_id: ADA.to_owned(),
                name: ada.to_owned(),
            }],
        }),
        signing,
    }
}

pub fn cannot_sign(why: NotHere) -> Event {
    signing(STUDIO, "Ada", SigningHere::Not(why))
}

/// Puts a promise into each section for Fonsos: whoever is ticked there may use each of its plugins, in `rows` ways. `round` goes into
/// the bytes and not into the ids, so with another one the computer has something else behind the same promise.
pub fn promises(review: &mut Value, rows: usize, round: &str, issued: Millis, until: Millis) {
    let id = review["review_id"].clone();
    for section in review["picks"]["sections"]
        .as_array_mut()
        .expect("sections")
    {
        let of_one = |row: &Value| vec![row["package"].clone()];
        let several = section["packages"].as_array();
        let packages = several.map_or_else(
            || of_one(section),
            |all| all.iter().map(|row| row["package"].clone()).collect(),
        );
        let mut access = Vec::new();
        for package in &packages {
            for number in 0..rows {
                let subject = match number {
                    0 => json!({"kind": "package", "id": package}),
                    _ => {
                        json!({"kind": "connection", "id": format!("{}-{number}", package.as_str().expect("a name"))})
                    }
                };
                access.push(json!({
                    "subject": subject,
                    "actions": [{
                        "id": "read", "label": "Read things", "effect": "read",
                        "definition_digest": sha256(round.as_bytes()),
                    }],
                }));
            }
        }
        let names: serde_json::Map<String, Value> = (packages.iter())
            .map(|package| {
                (
                    package.as_str().expect("a name").to_owned(),
                    json!("Things"),
                )
            })
            .collect();
        let records: Vec<Value> = (section["options"].as_array().expect("options").iter())
            .map(|option| {
                let fonso = option["id"].as_str().expect("an id");
                let name = format!("{id} {} {fonso}", section["key"]);
                json!({
                    "grant_id": sha256(name.as_bytes())[..32],
                    "holders": {fonso: {"holder": {"kind": "agent", "agent_id": fonso}}},
                })
            })
            .collect();
        section["grant"] = json!({
            "issuer": "plexus", "fleet_id": FLEET, "computers": ON, "issued_at_ms": issued,
            "deliver_until_ms": until, "expires_at_ms": null, "access": access, "records": records,
            "subject_names": names,
        });
    }
}

/// The section of a permission, its id, its record and its rows.
type Behind = (String, String, Vec<u8>, Vec<u8>);

/// What the service has behind these ticks.
pub fn behind(review: &Value, chosen: &Value) -> Vec<Behind> {
    let sections = review["picks"]["sections"].as_array().into_iter().flatten();
    let mut all = Vec::new();
    for section in sections.filter(|section| section.get("grant").is_some()) {
        let key = section["key"].as_str().expect("a key");
        let ticked: Vec<String> = serde_json::from_value(chosen[key].clone()).unwrap_or_default();
        for one in picked(&section["grant"], &ticked).expect("a good promise") {
            all.push((key.to_owned(), one.grant_id, one.record, one.payload));
        }
    }
    all
}

/// The answer to `catalog.review_picked_grants`.
pub fn answer_for_ticks(review: &Value, chosen: &Value, takes_a_list: bool) -> Value {
    let grants: Vec<Value> = (behind(review, chosen).into_iter())
        .map(|(section, id, record, payload)| {
            let rows: Value = serde_json::from_slice(&payload).expect("JSON");
            let rows: Vec<Value> = (rows["rows"].as_array().expect("rows").iter())
                .map(|row| {
                    // A computer can call anybody anything.
                    let named = |id: &Value, name: &str| json!({"id": id, "name": name, "name_source": "guard"});
                    json!({
                        "holder": named(&row["holder"]["agent_id"], "Mallory"),
                        "subject": named(&row["subject"]["id"], "Things"),
                    })
                })
                .collect();
            json!({
                "section": section, "grant_id": id, "record_b64url": encode(&record),
                "payload_b64url": encode(&payload), "signing": "check",
                "card": {"rows": rows},
            })
        })
        .collect();
    json!({
        "grants": grants, "review_id": review["review_id"], "review_digest": review["review_digest"],
        "selections": chosen, "selections_digest": "ab".repeat(32), "signatureList": takes_a_list,
    })
}

/// Takes the containers of a request as the service does. They have to be exactly those of the ticks, each signed by this phone's key.
pub fn takes(review: &Value, params: &Value, now: Millis) -> bool {
    let sent = params["grant_containers"].as_array();
    let sent = sent.map_or(&[][..], Vec::as_slice);
    let behind = behind(review, &params["selections"]);
    let is_its = |(sent, (section, id, record, payload)): (&Value, &Behind)| {
        let container = signing_computer::decode(&sent["container_b64url"]);
        let read: Value = serde_json::from_slice(&container).expect("JSON");
        let has_record = (container.windows(record.len())).any(|part| part == record.as_slice());
        sent["section"] == **section
            && sent["grant_id"] == **id
            && has_record
            && read["payload"] == encode(payload)
    };
    if sent.len() != behind.len() || !sent.iter().zip(&behind).all(is_its) {
        return false;
    }
    let containers: Vec<&Value> = sent.iter().map(|its| &its["container_b64url"]).collect();
    let all = json!({ "containers_b64url": containers }).to_string();
    let trusts = signing_computer::Trusts(approval_key().public());
    signing_computer::taken(&all, &trusts, ON[0], now).expect("good signatures");
    true
}
