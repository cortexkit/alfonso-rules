//! Permissions behind the choices of an ordinary card: on an option, and behind the ticks of a section.

use std::collections::BTreeMap;

use cingulate_grant::{Name, Names};
use phone_signed::{
    CantSign, ChoiceGrant, Computer, Lasts, OnlyNo, OwnName, Place, PublicKey, SectionGrant,
    ThisComputer, TimeState, choice_grants, section_grants, sign_choice,
};
use serde_json::{Value, json, value::to_raw_value};

use crate::recorded::small;
use crate::support::{
    FILED, MINUTE, Phone, at, bare, canonical, decode, place, record_for, sample, served,
};

type Selections = BTreeMap<String, Vec<String>>;

pub fn behind_options(card: &Value, place: &Place) -> Vec<(String, Result<ChoiceGrant, OnlyNo>)> {
    choice_grants(&to_raw_value(card).unwrap(), place)
}

/// What stands behind the only option that has something.
pub fn the_one(card: &Value) -> Result<ChoiceGrant, OnlyNo> {
    let mut all = behind_options(card, &place());
    assert_eq!(all.len(), 1, "{card}");
    all.remove(0).1
}

pub fn behind_ticks(
    reply: &Value,
    card: &Value,
    selections: &Selections,
) -> Result<Vec<SectionGrant>, OnlyNo> {
    let raw = |value: &Value| to_raw_value(value).unwrap();
    section_grants(&raw(reply), &raw(card), selections, &place())
}

pub fn texts(grant: &ChoiceGrant) -> Vec<&str> {
    grant.lines().iter().map(|line| &*line.text).collect()
}

// ---- The recorded ones ----

/// Each recorded yes with a permission: the same bytes as those that the owner's own code has signed, and the same members in the
/// answer.
#[test]
fn every_recorded_choice_is_signed_as_it_was() {
    let all = sample("option-grant-v1/phone.json");
    let mut signed = Vec::new();
    for (name, case) in all.as_object().unwrap() {
        let Some(recorded) = case.get("signed") else {
            continue;
        };
        let card = &case["get"]["reply"]["result"];
        let params = &case["answer"]["params"];
        let mut grants: Vec<ChoiceGrant> = behind_options(card, &place())
            .into_iter()
            .filter(|(id, _)| params["choiceId"] == id.as_str())
            .map(|(_, grant)| grant.unwrap())
            .collect();
        if let Some(asked) = case.get("picked_grants") {
            let selections = serde_json::from_value(asked["params"]["selections"].clone()).unwrap();
            let behind = behind_ticks(&asked["reply"]["result"], card, &selections).unwrap();
            grants.extend(behind.into_iter().map(|one| one.grant));
        }
        let grants: Vec<&ChoiceGrant> = grants.iter().collect();
        let key = PublicKey::new(&decode(&recorded["public_key_b64url"])).unwrap();
        let to_sign = sign_choice(&grants, bare(key.fingerprint()), at(10_000)).unwrap();
        assert_eq!(to_sign.bytes(), decode(&recorded["text_b64url"]), "{name}");

        let form = recorded["form"].as_str().unwrap();
        let mut expected = params[form].clone();
        let one = match form {
            "grantSignatures" => &mut expected[0],
            _ => &mut expected,
        };
        let signature = decode(&one["signature_b64url"]);
        one["signature_b64url"] = small(&one["signature_b64url"]);
        let answer = to_sign.answer(&signature, &key).unwrap();
        assert_eq!(Value::Object(answer), json!({ form: expected }), "{name}");
        signed.push(name.as_str());
    }
    let expected = [
        "filed_again",
        "nine_sections",
        "option",
        "option_that_replaces",
        "option_with_check",
        "option_with_two_rows",
        "section",
    ];
    assert_eq!(signed, expected);
}

#[test]
fn the_words_of_a_recorded_choice_come_from_its_rows() {
    let all = sample("option-grant-v1/phone.json");
    let two = the_one(&all["option_with_two_rows"]["get"]["reply"]["result"]).unwrap();
    assert_eq!(
        texts(&two),
        [
            "Cedar may send an email with example.com.",
            "Cedar may send an email with example.org.",
        ]
    );
    assert_eq!(two.lasts(), Lasts::UntilRevoked);
    let names = |computers: &[Computer]| -> Vec<String> {
        let names = computers.iter().map(|its| its.name.clone().unwrap());
        names.collect()
    };
    assert_eq!(names(&two.permission().computers), ["Studio", "Laptop"]);

    let section = &all["section"];
    let selections = Selections::from([(
        "gmail".to_owned(),
        vec!["cedar".to_owned(), "marble".to_owned()],
    )]);
    let reply = &section["picked_grants"]["reply"]["result"];
    let card = &section["get"]["reply"]["result"];
    let behind = behind_ticks(reply, card, &selections).unwrap();
    assert_eq!(behind.len(), 1);
    assert_eq!(behind[0].section, "gmail");
    assert_eq!(
        texts(&behind[0].grant),
        ["Cedar may read with Gmail.", "Marble may read with Gmail."]
    );

    // An app that doesn't declare the feature gets nothing of it.
    let old = &all["option"]["old_reader_get"]["reply"]["result"];
    assert_eq!(behind_options(old, &place()), []);
    // And a declared one gets no permission where nobody is ticked.
    let nobody = &all["section_nobody"];
    let none = Selections::from([("gmail".to_owned(), Vec::new())]);
    let reply = &nobody["picked_grants"]["reply"]["result"];
    let card = &nobody["get"]["reply"]["result"];
    assert_eq!(behind_ticks(reply, card, &none), Ok(Vec::new()));
}

// ---- Made for one question each ----

fn row(agent: &str, address: &str) -> Value {
    json!({
        "holder": {"kind": "agent", "agent_id": agent},
        "subject": {"kind": "package", "id": "@example/plugin-gmail"},
        "resource": {"kind": "email", "key": format!("exact:{address}"), "label": address},
        "actions": [{"id": "send", "effect": "send", "label": "Send email", "definition_digest": "56".repeat(32)}],
    })
}

fn payload(rows: &[Value]) -> Value {
    json!({
        "kind": "grant-payload/v1", "grant_id": "a1".repeat(16), "issuer": "plexus", "decision": "use",
        "computers": ["10".repeat(16), "20".repeat(16)], "expires_at_ms": null, "replaces": [], "rows": rows,
    })
}

fn names() -> Names {
    let name = |id: &str, name: &str, source: &str| {
        let name = Name {
            name: name.to_owned(),
            source: source.to_owned(),
        };
        (id.to_owned(), name)
    };
    Names {
        agents: [
            name("agent-cedar", "Cedar", "directory"),
            name("agent-marble", "Marble", "directory"),
        ]
        .into(),
        subjects: [name("@example/plugin-gmail", "Gmail", "guard")].into(),
        computers: [name(&"10".repeat(16), "Studio", "paired")].into(),
        ..Names::default()
    }
}

/// What the computer serves of a permission.
pub fn grant(payload: &Value) -> Value {
    let payload = canonical(payload);
    let record = record_for(&payload, FILED, FILED + 10 * MINUTE);
    let encode = crate::support::encode;
    let mut grant = served(&encode(&record), &encode(&payload), &names());
    grant["signing"] = json!("check");
    grant
}

/// An ordinary card with this behind its second option.
pub fn card(grant: Value) -> Value {
    json!({
        "elicitationId": "el_1", "kind": "consent", "state": "pending", "requesterLabel": "reserved:plexus",
        "options": [
            {"id": "send", "label": "Send", "effect": "grant"},
            {"id": "always", "label": "Always allow everything", "effect": "grant", "grant": grant},
            {"id": "decline", "label": "Don't send", "effect": "decline"},
        ],
    })
}

pub fn anna() -> Value {
    payload(&[row("agent-cedar", "anna@example.com")])
}

/// The same Fonso may use the whole plugin. For that a tap can be enough, and for the address it never is.
pub fn whole_plugin() -> Value {
    with(anna(), |payload| {
        payload["rows"][0]
            .as_object_mut()
            .unwrap()
            .remove("resource");
    })
}

pub fn with(mut value: Value, change: impl FnOnce(&mut Value)) -> Value {
    change(&mut value);
    value
}

#[test]
fn the_sentence_says_what_is_signed_and_not_what_the_label_says() {
    let grant = the_one(&card(grant(&anna()))).unwrap();
    assert_eq!(
        texts(&grant),
        ["Cedar may send email with Gmail to anna@example.com."]
    );
    assert_eq!(grant.lines()[0].leaves_out, [""; 0]);
}

/// What may be read comes first, then what changes and what is sent, whatever the order in which it's signed. All of it is in the
/// sentence, so nothing stands below it.
#[test]
fn a_sentence_with_every_action_leaves_nothing_out() {
    let mut mixed = anna();
    let action = |id: &str, effect: &str, label: &str| json!({"id": id, "effect": effect, "label": label, "definition_digest": "56".repeat(32)});
    mixed["rows"][0]["actions"] = json!([
        action("a", "send", "Send email"),
        action("b", "change", "Change things after asking you"),
        action("c", "read", "Read email"),
    ]);
    let grant = the_one(&card(grant(&mixed))).unwrap();
    assert_eq!(
        texts(&grant),
        [
            "Cedar may read email, change things after asking you, and send email with Gmail to anna@example.com."
        ]
    );
    assert_eq!(grant.lines()[0].leaves_out, [""; 0]);
}

/// The same for a row that is too long: what stands below the sentence is exactly what isn't in it.
#[test]
fn a_long_sentence_names_the_rest_in_its_own_order() {
    let mut long = anna();
    let effects = ["send", "change", "read"];
    let label = |number: usize| format!("{} {number} {}", effects[number % 3], "x".repeat(80));
    let actions = (0..9).map(|number| {
        json!({
            "id": format!("a{number}"), "effect": effects[number % 3], "label": label(number),
            "definition_digest": "56".repeat(32),
        })
    });
    long["rows"][0]["actions"] = actions.collect();
    let grant = the_one(&card(grant(&long))).unwrap();
    let line = &grant.lines()[0];
    let all = [2, 5, 8, 1, 4, 7, 0, 3, 6].map(label);
    let (named, left_out) = all.split_at(all.len() - line.leaves_out.len());
    assert!(!named.is_empty() && !left_out.is_empty());
    assert_eq!(line.leaves_out, left_out);
    assert!(named.iter().all(|label| line.text.contains(label)));
    assert!(!left_out.iter().any(|label| line.text.contains(label)));
}

/// A sentence has at most 400 characters. What it leaves out of a long row is named beside it.
#[test]
fn what_a_sentence_leaves_out_is_named() {
    let mut long = anna();
    let actions = (0..9).map(|number| {
        json!({
            "id": format!("a{number}"), "effect": "change", "label": format!("Change {number} {}", "x".repeat(80)),
            "definition_digest": "56".repeat(32),
        })
    });
    long["rows"][0]["actions"] = actions.collect();
    let grant = the_one(&card(grant(&long))).unwrap();
    let line = &grant.lines()[0];
    assert!(line.text.chars().count() <= 400);
    let labels: Vec<&str> = (long["rows"][0]["actions"].as_array().unwrap().iter())
        .map(|action| action["label"].as_str().unwrap())
        .collect();
    let shown = labels.len() - line.leaves_out.len();
    assert!((1..labels.len()).contains(&shown), "{line:?}");
    assert_eq!(line.leaves_out, labels[shown..]);
    for label in &labels[..shown] {
        assert!(line.text.contains(&label[1..]), "{label}: {line:?}");
    }
}

#[test]
fn what_is_not_understood_whole_behind_an_option_cannot_be_signed() {
    let cedar = || row("agent-cedar", "anna@example.com");
    let of_payload = |change: fn(&mut Value)| card(grant(&with(anna(), change)));
    let many: Vec<Value> = (0..17)
        .map(|number| row("agent-cedar", &format!("p{number:02}@example.com")))
        .collect();
    let cases = [
        (
            "another module's",
            of_payload(|its| its["issuer"] = json!("cerebellum")),
            OnlyNo::Contradiction("requesterLabel"),
        ),
        (
            "another decision",
            of_payload(|its| its["decision"] = json!("keep_existing")),
            OnlyNo::Contradiction("decision"),
        ),
        (
            "two Fonsos",
            card(grant(&payload(&[
                cedar(),
                row("agent-marble", "anna@example.com"),
            ]))),
            OnlyNo::Contradiction("rows"),
        ),
        (
            "too many rows",
            card(grant(&payload(&many))),
            OnlyNo::Contradiction("rows"),
        ),
        (
            "a bot",
            of_payload(|its| {
                its["rows"][0]["subject"] = json!({"kind": "bot", "id": "github_app:20418"});
                its["rows"][0]["resource"] = json!({
                    "kind": "repository", "key": "github:example-org/repo-00", "label": "example-org/repo-00",
                });
            }),
            OnlyNo::UnknownWord("rows"),
        ),
        (
            "characters that nobody sees",
            of_payload(|its| its["rows"][0]["actions"][0]["label"] = json!("Send\u{202e} email")),
            // The owner's library may refuse such a label first.
            OnlyNo::HiddenCharacters,
        ),
        (
            "a member that came later",
            card(with(grant(&anna()), |its| its["limits"] = json!({}))),
            OnlyNo::Unreadable("grant"),
        ),
        (
            "a single time",
            with(card(grant(&anna())), |its| {
                its["options"][1]["once"] = json!(true);
            }),
            OnlyNo::Contradiction("once"),
        ),
        (
            "a no",
            with(card(grant(&anna())), |its| {
                its["options"][1]["effect"] = json!("decline");
            }),
            OnlyNo::Contradiction("effect"),
        ),
    ];
    for (name, card, why) in cases {
        let got = the_one(&card).unwrap_err();
        let is_it =
            got == why || (why == OnlyNo::HiddenCharacters && got == OnlyNo::Unreadable("payload"));
        assert!(is_it, "{name}: {got:?}");
    }
}

/// One that can't be read says nothing about the others.
#[test]
fn a_broken_one_stands_alone() {
    let both = with(card(grant(&anna())), |its| {
        its["options"][0]["grant"] = json!({"record_b64url": "?"});
    });
    let all = behind_options(&both, &place());
    assert_eq!(all[0].0, "send");
    assert_eq!(all[0].1, Err(OnlyNo::Unreadable("grant")));
    assert_eq!(all[1].0, "always");
    assert!(all[1].1.is_ok());
}

/// Whether two readings are the same decides whether what was on the screen still counts.
#[test]
fn another_name_or_another_record_is_another_choice() {
    let one = the_one(&card(grant(&anna()))).unwrap();
    assert_eq!(one, the_one(&card(grant(&anna()))).unwrap());
    let later = with(anna(), |its| its["grant_id"] = json!("a2".repeat(16)));
    assert_ne!(one, the_one(&card(grant(&later))).unwrap());

    let own = Place {
        this_computer: ThisComputer::NotKnown,
        this_vault: None,
        own_names: vec![OwnName {
            machine_id: "10".repeat(16),
            name: "workshop".to_owned(),
        }],
        own_fonsos: Vec::new(),
    };
    let named = behind_options(&card(grant(&anna())), &own).remove(0).1;
    let named = named.unwrap();
    assert_ne!(one, named);
    let first = &named.permission().computers[0];
    assert_eq!(first.name.as_deref(), Some("workshop"));
}

#[test]
fn nothing_is_signed_that_is_over_or_not_there() {
    let phone = Phone::new(7);
    let key = phone.key();
    let grant = the_one(&card(grant(&anna()))).unwrap();
    let sign = |grants: &[&ChoiceGrant], now| sign_choice(grants, bare(&key), at(now)).err();
    assert_eq!(sign(&[&grant], FILED), None);
    assert_eq!(sign(&[], FILED), Some(CantSign::NotOffered));
    assert_eq!(
        sign(&[&grant], FILED + 10 * MINUTE + 1),
        Some(CantSign::Time(TimeState::DeliveryOver))
    );
    // One permission twice in a list isn't two.
    assert_eq!(sign(&[&grant, &grant], FILED), Some(CantSign::Form));
}

// ---- Behind ticks ----

fn picking(requester: &str, provider: &str) -> Value {
    json!({
        "elicitationId": "el_1", "kind": "consent", "state": "pending",
        "requesterLabel": format!("reserved:{requester}"), "picksDigest": "picks-1",
        "cardPicks": {"sections": [
            {"key": "mail", "label": "Which Fonsos?", "min": 0, "max": 2, "signsGrants": true, "providerModule": provider,
             "options": [{"id": "cedar", "label": "Cedar"}, {"id": "marble", "label": "Marble"}]},
            {"key": "colour", "label": "Which colour?", "min": 0, "max": 1, "options": [{"id": "red", "label": "Red"}]},
        ]},
    })
}

fn reply(section: &str, payload: &Value) -> Value {
    let mut entry = grant(payload);
    entry["section"] = json!(section);
    entry["grant_id"] = payload["grant_id"].clone();
    json!({"grants": [entry], "picksDigest": "picks-1"})
}

#[test]
fn only_what_belongs_to_the_ticks_can_be_signed() {
    let ticks = |mail: &[&str]| {
        let all = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect();
        Selections::from([
            ("mail".to_owned(), all(mail)),
            ("colour".to_owned(), all(&["red"])),
        ])
    };
    let cedar = ticks(&["cedar"]);
    let own = picking("plexus", "plexus");
    let good = reply("mail", &anna());
    let read = |reply: &Value, card: &Value, ticks: &Selections| {
        behind_ticks(reply, card, ticks).map(|all| all.len())
    };
    assert_eq!(read(&good, &own, &cedar), Ok(1));
    // On a card of Agents and Projects the permission is made by the module that the section names, and by no other.
    assert_eq!(read(&good, &picking("entorhinal", "plexus"), &cedar), Ok(1));
    let from_others = Err(OnlyNo::Contradiction("requesterLabel"));
    for (requester, provider) in [("entorhinal", "cerebellum"), ("cerebellum", "plexus")] {
        let card = picking(requester, provider);
        assert_eq!(read(&good, &card, &cedar), from_others);
    }
    let both = payload(&[
        row("agent-cedar", "anna@example.com"),
        row("agent-marble", "anna@example.com"),
    ]);
    let both = reply("mail", &both);
    assert_eq!(read(&both, &own, &ticks(&["cedar", "marble"])), Ok(1));
    assert_eq!(
        read(&both, &own, &cedar),
        Err(OnlyNo::Contradiction("holder")),
        "one tick can't allow it to two"
    );
    assert_eq!(
        read(&good, &own, &ticks(&[])),
        Err(OnlyNo::Contradiction("holder"))
    );
    for section in ["colour", "else"] {
        assert_eq!(
            read(&reply(section, &anna()), &own, &cedar),
            Err(OnlyNo::Contradiction("section"))
        );
    }
    type Change = fn(&mut Value);
    let changes: [(Change, OnlyNo); 5] = [
        (
            |its| its["picksDigest"] = json!("picks-2"),
            OnlyNo::Contradiction("picksDigest"),
        ),
        (
            |its| its["grants"][0]["grant_id"] = json!("a2".repeat(16)),
            OnlyNo::Contradiction("grant_id"),
        ),
        (
            |its| {
                let first = its["grants"][0].clone();
                its["grants"].as_array_mut().unwrap().push(first);
            },
            OnlyNo::Contradiction("grants"),
        ),
        (
            |its| its["grants"][0]["more"] = json!(1),
            OnlyNo::Unreadable("grants"),
        ),
        (
            |its| its["grants"] = json!(null),
            OnlyNo::Unreadable("grants"),
        ),
    ];
    for (change, why) in changes {
        assert_eq!(read(&with(good.clone(), change), &own, &cedar), Err(why));
    }
}
