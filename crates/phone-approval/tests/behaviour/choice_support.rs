//! Ordinary cards with choices that count on several computers, made for one test, as Approvals serves them.

use cingulate_grant::{GrantPayload, Name, Names, RecordFacts, render};
use phone_approval::{Action, Event, ReadId, Reading, Sign, TicksAllow};
use serde_json::{Value, json};

use crate::signed_support::{canonical, digest, encode, own_key, sign_of};
use crate::support::{MINUTE, Phone, SECOND, START, answer_of, bytes, card, read_of, with};

/// The two computers that these permissions count on.
pub const FIRST: &str = "10000000000000000000000000000000";
pub const SECOND_ONE: &str = "20000000000000000000000000000000";

/// The Fonsos of a section, as the options name them.
pub const FONSOS: [&str; 4] = ["cedar", "marble", "wren", "birch"];

/// The names that an honest computer sends.
pub fn names() -> Names {
    let name = |id: String, name: &str, source: &str| {
        let name = Name {
            name: name.to_owned(),
            source: source.to_owned(),
        };
        (id, name)
    };
    Names {
        agents: (FONSOS.iter())
            .map(|id| {
                name(
                    format!("agent-{id}"),
                    &format!("{}{}", id[..1].to_uppercase(), &id[1..]),
                    "directory",
                )
            })
            .collect(),
        subjects: [
            name("@example/plugin-gmail".to_owned(), "Gmail", "guard"),
            name("mail-1".to_owned(), "Mail", "guard"),
        ]
        .into(),
        computers: [
            name(FIRST.to_owned(), "studio", "paired"),
            name(SECOND_ONE.to_owned(), "home-pc", "paired"),
        ]
        .into(),
        ..Names::default()
    }
}

/// One Fonso may send email to one address.
pub fn row(fonso: &str, address: &str) -> Value {
    json!({
        "holder": {"kind": "agent", "agent_id": format!("agent-{fonso}")},
        "subject": {"kind": "package", "id": "@example/plugin-gmail"},
        "resource": {"kind": "email", "key": format!("exact:{address}"), "label": address},
        "actions": [{"id": "send", "effect": "send", "label": "Send email", "definition_digest": "56".repeat(32)}],
    })
}

/// One Fonso may use all of Gmail. **Only such a permission can take a tap,** and never one to an address.
pub fn everyday_row(fonso: &str) -> Value {
    with(row(fonso, "anna@example.com"), |row| {
        row.as_object_mut().expect("a row").remove("resource");
    })
}

pub fn grant_id(number: u64) -> String {
    format!("{number:032x}")
}

/// A permission with these rows, made at this time by the computer's clock, as it's served behind a choice.
pub fn grant(number: u64, rows: &[Value], made: i64) -> Value {
    grant_called(number, rows, made, &names())
}

/// The same from a computer that gives the ids these names.
pub fn grant_called(number: u64, rows: &[Value], made: i64, names: &Names) -> Value {
    let computers = [FIRST.to_owned(), SECOND_ONE.to_owned()];
    let payload = canonical(&json!({
        "kind": "grant-payload/v1", "grant_id": grant_id(number), "issuer": "plexus", "decision": "use",
        "computers": computers, "expires_at_ms": null, "replaces": [], "rows": rows,
    }));
    let hash = digest(&payload);
    let record = canonical(&json!({
        "kind": "fleet-grant/v1", "id": grant_id(number), "fleet_id": "12".repeat(16), "issuer": "plexus",
        "computers": computers, "payload_digest": hash, "issued_at_ms": made,
        "deliver_until_ms": made + 60 * MINUTE,
    }));
    let facts = RecordFacts {
        id: &grant_id(number),
        computers: &computers,
        payload_digest: &hash,
        issued_at_ms: made,
    };
    let drawn = render(
        &GrantPayload::decode(&payload, facts).expect("it's one"),
        names,
    );
    json!({
        "record_b64url": encode(&record), "payload_b64url": encode(&payload), "card": drawn, "signing": "check",
    })
}

/// "Send this email?", with a yes for always. What the card itself says of that one isn't what is signed.
pub fn asks_always(grant: Value) -> Value {
    with(card(), |card| {
        card["requesterLabel"] = json!("reserved:plexus");
        card["options"] = json!([
            {"id": "once", "label": "Send it once", "effect": "grant"},
            {"id": "always", "label": "UNSIGNED always", "detail": "UNSIGNED detail", "effect": "grant", "grant": grant},
            {"id": "deny", "label": "Don't send", "effect": "decline"},
        ]);
    })
}

/// "Always allow emails to anna@example.com".
pub fn to_anna() -> Value {
    asks_always(grant(1, &[row("cedar", "anna@example.com")], START))
}

/// "Install Gmail?", with "Which Fonsos may use it?".
pub fn asks_who() -> Value {
    let options: Vec<Value> = (FONSOS.iter())
        .map(|id| json!({"id": id, "label": format!("The Fonso {id}")}))
        .collect();
    with(card(), |card| {
        card["requesterLabel"] = json!("reserved:plexus");
        card["picksDigest"] = json!("digest one");
        card["cardPicks"] = json!({"sections": [
            {"key": "mail", "kind": "agents", "label": "Which Fonsos may use it?", "min": 0, "max": 4,
             "options": options, "providerModule": "plexus", "signsGrants": true},
        ]});
    })
}

/// What the computer answers for these ticks: one permission with this number and a row for each. `birch` has none behind it.
pub fn behind(card: &Value, number: u64, ticked: &[&str], made: i64) -> Value {
    behind_called(card, number, ticked, made, &names())
}

/// The same from a computer that gives the ids these names.
pub fn behind_called(
    card: &Value,
    number: u64,
    ticked: &[&str],
    made: i64,
    names: &Names,
) -> Value {
    let to_anna = |id: &str| row(id, "anna@example.com");
    behind_with(card, number, ticked, made, names, to_anna)
}

/// What the computer answers for these ticks, as [`behind`] has it, but `row` makes the row of the permission for each ticked Fonso.
pub fn behind_with(
    card: &Value,
    number: u64,
    ticked: &[&str],
    made: i64,
    names: &Names,
    row: impl Fn(&str) -> Value,
) -> Value {
    let mut all: Vec<&&str> = ticked.iter().filter(|id| **id != "birch").collect();
    all.sort_unstable();
    let rows: Vec<Value> = all.iter().map(|id| row(id)).collect();
    let mut grants = Vec::new();
    if !rows.is_empty() {
        grants.push(with(grant_called(number, &rows, made, names), |grant| {
            grant["section"] = json!("mail");
            grant["grant_id"] = json!(grant_id(number));
        }));
    }
    json!({"grants": grants, "picksDigest": card["picksDigest"]})
}

/// The question for what the ticks allow, with its parameters.
pub fn question_of(actions: &[Action]) -> Option<(ReadId, Value)> {
    actions.iter().find_map(|action| match action {
        Action::Read(number, call) if call.operation == "consent.picked_grants" => {
            let params = serde_json::from_str(&call.params).expect("the parameters are JSON");
            Some((*number, params))
        }
        _ => None,
    })
}

/// The sentences of what the ticks allow.
pub fn said(ticks: Option<&TicksAllow>) -> Vec<String> {
    match ticks {
        Some(TicksAllow::These(grants)) => (grants.iter())
            .flat_map(|its| its.lines.iter())
            .map(|line| line.text.clone())
            .collect(),
        other => panic!("not read: {other:?}"),
    }
}

impl Phone {
    /// The computer answers a question for the ticks.
    pub fn is_told(&mut self, number: ReadId, reply: &Value) -> Vec<Action> {
        let end = Reading::Answered(bytes(&json!({ "result": reply })), self.age());
        self.does(Event::Read(number, end))
    }

    /// Ticks these Fonsos one after the other, and waits until the computer is asked for them.
    pub fn ticks(&mut self, fonsos: &[&str]) -> (ReadId, Value) {
        for fonso in fonsos {
            assert_eq!(question_of(&self.picks("mail", fonso, true)), None);
        }
        question_of(&self.waits(300)).expect("the computer is asked")
    }

    /// A tap on a yes that takes a signature.
    pub fn asks_to_sign(&mut self, option: &str) -> Sign {
        let actions = self.taps(option);
        assert_eq!(answer_of(&actions), None, "nothing leaves without it");
        assert_eq!(read_of(&actions), None);
        sign_of(&actions).unwrap_or_else(|| panic!("no signature: {:#?}", self.page()))
    }

    /// The tap, the finger on the sensor, and what leaves.
    pub fn taps_and_signs(&mut self, option: &str) -> (phone_approval::AnswerId, Value) {
        let sign = self.asks_to_sign(option);
        self.passes(SECOND);
        let actions = self.gives(&sign);
        answer_of(&actions).unwrap_or_else(|| panic!("{actions:?}\n{:#?}", self.page()))
    }
}

/// The signature in an answer with one permission, if it's one of these bytes by the phone's key.
pub fn signature_in(params: &Value, number: u64, bytes: &[u8]) -> Value {
    let [one] = params["grantSignatures"]
        .as_array()
        .expect("one")
        .as_slice()
    else {
        panic!("one permission: {params}")
    };
    assert_eq!(one["grant_id"], json!(grant_id(number)));
    let signature = crate::signed_support::decode(&one["signature_b64url"]);
    assert!(own_key().fits(bytes, &signature));
    assert_eq!(params.get("userPresence"), None, "the signature says it");
    one["signature_b64url"].clone()
}
