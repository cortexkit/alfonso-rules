//! "Keep these permissions?" for plugins: the recorded cards that Service Connections files when a second computer joins, in the form in
//! which Approvals serves them.

use std::collections::BTreeMap;

use cingulate_grant::{Name, Names};
use phone_signed::{Decision, Facts, OwnFonso, Permission, Place, Reading, SubjectKind, read};
use serde_json::{Value, json, value::to_raw_value};

use crate::support::{grant_card, place, sample, served};

fn name(name: &str, source: &str) -> Name {
    Name {
        name: name.to_owned(),
        source: source.to_owned(),
    }
}

/// The longest card came later than the others, in a folder of its own.
fn recorded(file: &str) -> Value {
    let folder = if file == "card-most" {
        "keep-permissions-64-pretag"
    } else {
        "keep-permissions-v1"
    };
    sample(&format!("{folder}/{file}.json"))
}

/// What Approvals makes of a request: each permission with its picture, all of them under one signature.
fn card(file: &str) -> Value {
    let filed = &recorded(file)["request"]["params"]["grant"];
    let subjects = filed["subject_names"].as_object().unwrap();
    let names = Names {
        agents: BTreeMap::from([
            ("agent_cedar".to_owned(), name("Cedar", "directory")),
            ("agent_birch".to_owned(), name("Birch", "directory")),
        ]),
        subjects: (subjects.iter())
            .map(|(id, its)| (id.clone(), name(its.as_str().unwrap(), "issuer")))
            .collect(),
        ..Names::default()
    };
    let one = |its: &Value| served(&its["record_b64url"], &its["payload_b64url"], &names);
    let grant = match filed["records"].as_array() {
        Some(records) => json!({"records": records.iter().map(one).collect::<Vec<_>>()}),
        None => one(filed),
    };
    let options = json!([
        {"id": "approve", "label": "Approve", "effect": "grant"},
        {"id": "decline", "label": "Decline", "effect": "decline"},
    ]);
    let mut card = grant_card("plexus", &grant, &options);
    card["signatureList"] = json!(true);
    card
}

fn permissions(card: &Value) -> Vec<Permission> {
    let place = Place {
        own_fonsos: [("agent_cedar", "Cedar"), ("agent_birch", "Birch")]
            .map(|(id, name)| OwnFonso {
                agent_id: id.to_owned(),
                name: name.to_owned(),
            })
            .into(),
        ..place()
    };
    let Reading::Here(card) = read(&to_raw_value(card).unwrap(), &place) else {
        panic!("it's a card of this crate");
    };
    assert_eq!(card.only_no(), []);
    assert_eq!(card.choices().count(), 1, "one yes for all of them");
    match card.facts() {
        Some(Facts::Permission(one)) => vec![one.clone()],
        Some(Facts::Permissions(all)) => all.clone(),
        other => panic!("permissions, and not {other:?}"),
    }
}

#[test]
fn each_recorded_card_can_be_allowed_and_names_every_permission() {
    for (file, count) in [
        ("card-one", 1),
        ("card-three", 3),
        ("card-after-one-ended", 2),
        ("card-after-update", 1),
        ("move-card", 3),
        // As many as one signature can be over.
        ("card-most", phone_signed::MAX_THINGS),
    ] {
        let lines = &recorded(file)["lines"];
        let all = permissions(&card(file));
        assert_eq!(
            (all.len(), lines.as_array().unwrap().len()),
            (count, count),
            "{file}"
        );
        for (permission, line) in all.iter().zip(lines.as_array().unwrap()) {
            let line = line.as_str().unwrap();
            assert_eq!(permission.decision, Decision::KeepExisting, "{file}");
            assert_eq!(
                permission.computers.len(),
                2,
                "{file}: here, and on the one that has joined"
            );
            let [row] = &permission.rows[..] else {
                panic!("{file}: one row for each");
            };
            // The names on the page are the ones of the sentence that its owner has recorded.
            let subject = row.subject.name.name.as_deref().unwrap();
            assert!(
                line.contains(&format!("with {subject}")),
                "{file}: {line}, and not {subject}"
            );
            if let Some(resource) = &row.resource {
                assert!(
                    line.ends_with(&format!("to {}.", resource.label)),
                    "{file}: {line}"
                );
                assert_eq!(row.subject.kind, SubjectKind::Connection, "{file}");
            }
        }
    }
}

/// After a plugin's update has asked for more, the next card names the permission that it takes the place of.
#[test]
fn a_changed_permission_names_the_one_before_it() {
    let one = permissions(&card("card-after-update")).remove(0);
    assert_eq!(one.replaces.len(), 1);
    assert!(permissions(&card("card-one"))[0].replaces.is_empty());
}
