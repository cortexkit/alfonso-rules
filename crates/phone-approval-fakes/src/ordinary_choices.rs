//! Use these builders to try ordinary approvals whose choices grant permissions on several computers.
//! Build the card, the permissions behind its choices, and the computer's reply for the boxes the person ticks.

use cingulate_grant::{GrantPayload, Name, Names, RecordFacts, render};
use phone_approval::{Action, Event, ReadId, Reading, Sign};
use serde_json::{Value, json};

use crate::phone::{MINUTE, Phone, SECOND, START, answer_of, bytes, card, read_of, with};
use crate::signed_cards::{canonical, digest, encode, sign_of};

/// The first of the computers that these permissions count on.
pub const FIRST: &str = "10000000000000000000000000000000";
/// The other computer that these permissions count on.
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

/// The grant id for this number, as 32 lowercase hexadecimal digits.
pub fn grant_id(number: u64) -> String {
    format!("{number:032x}")
}

/// A permission with these rows, made at this time by the computer's clock, as it's served behind a choice.
/// Panics if the rows don't form a valid grant payload.
pub fn grant(number: u64, rows: &[Value], made: i64) -> Value {
    grant_called(number, rows, made, &names())
}

/// The same from a computer that gives the ids these names.
/// Panics if the rows don't form a valid grant payload.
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
/// Panics if the rows don't form a valid grant payload.
pub fn behind(card: &Value, number: u64, ticked: &[&str], made: i64) -> Value {
    behind_called(card, number, ticked, made, &names())
}

/// The same from a computer that gives the ids these names.
/// Panics if the rows don't form a valid grant payload.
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
/// Panics if the rows don't form a valid grant payload.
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
/// Panics if the call's parameters aren't JSON.
pub fn question_of(actions: &[Action]) -> Option<(ReadId, Value)> {
    actions.iter().find_map(|action| match action {
        Action::Read(number, call) if call.operation == "consent.picked_grants" => {
            let params = serde_json::from_str(&call.params).expect("the parameters are JSON");
            Some((*number, params))
        }
        _ => None,
    })
}

impl Phone {
    /// The computer answers a question for the ticks.
    pub fn is_told(&mut self, number: ReadId, reply: &Value) -> Vec<Action> {
        let end = Reading::Answered(bytes(&json!({ "result": reply })), self.age());
        self.does(Event::Read(number, end))
    }

    /// Ticks these Fonsos one after the other, and waits until the computer is asked for them.
    /// Panics if there's no page, the read comes too soon or not at all, or the parameters aren't JSON.
    pub fn ticks(&mut self, fonsos: &[&str]) -> (ReadId, Value) {
        for fonso in fonsos {
            assert_eq!(question_of(&self.picks("mail", fonso, true)), None);
        }
        question_of(&self.waits(300)).expect("the computer is asked")
    }

    /// A tap on a yes that takes a signature.
    /// Panics unless the page asks for a signature without sending an answer or starting a read.
    pub fn asks_to_sign(&mut self, option: &str) -> Sign {
        let actions = self.taps(option);
        assert_eq!(answer_of(&actions), None, "nothing leaves without it");
        assert_eq!(read_of(&actions), None);
        sign_of(&actions).unwrap_or_else(|| panic!("no signature: {:#?}", self.page()))
    }

    /// The tap, the finger on the sensor, and what leaves.
    /// Panics if the tap doesn't ask for a signature or giving it doesn't send a consent answer.
    pub fn taps_and_signs(&mut self, option: &str) -> (phone_approval::AnswerId, Value) {
        let sign = self.asks_to_sign(option);
        self.passes(SECOND);
        let actions = self.gives(&sign);
        answer_of(&actions).unwrap_or_else(|| panic!("{actions:?}\n{:#?}", self.page()))
    }
}
