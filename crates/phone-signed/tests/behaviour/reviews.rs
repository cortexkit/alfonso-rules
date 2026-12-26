//! Permissions behind the ticks in the review of an installation, with the answers that were recorded.

use std::collections::BTreeMap;

use phone_signed::{
    ChoiceGrant, OnlyNo, OwnFonso, Place, Promise, ReviewGrants, ReviewTicks, containers_size,
    review_grants, sign_confirmations,
};
use serde_json::{Value, json, value::to_raw_value};

use crate::support::{Phone, at, decode, place, sample};

type Selections = BTreeMap<String, Vec<String>>;

const ADA: &str = "agent_000000000000000a";
const GRACE: &str = "agent_000000000000000b";
const SAM: &str = "agent_000000000000000c";

/// The recorded exchange of this name: the parameters of the call, and the answer.
fn recorded(file: &str, case: &str) -> (Value, Value) {
    let all = sample(&format!("catalog-option-grants-v1/{file}"));
    let mut all = all.as_array().unwrap().iter();
    let its = all.find(|its| its["case"] == case).unwrap();
    let read = |name: &str| -> Value { serde_json::from_str(its[name].as_str().unwrap()).unwrap() };
    let mut reply = read("reply_bytes");
    if its["outcome"] == "response" {
        reply = reply["result"].take();
    }
    (read("request_bytes")["params"].clone(), reply)
}

fn cases(file: &str) -> Vec<String> {
    let all = sample(&format!("catalog-option-grants-v1/{file}"));
    let all = all.as_array().unwrap().iter();
    all.map(|its| its["case"].as_str().unwrap().to_owned())
        .collect()
}

fn promise(grant: &Value) -> Result<Promise, OnlyNo> {
    Promise::read(&to_raw_value(grant).unwrap())
}

fn promises(review: &Value) -> BTreeMap<String, Promise> {
    let sections = review["picks"]["sections"].as_array().unwrap().iter();
    let read = |section: &Value| {
        let key = section["key"].as_str().unwrap().to_owned();
        (key, promise(&section["grant"]).unwrap())
    };
    sections.map(read).collect()
}

fn the_review() -> Value {
    recorded("review.json", "two-sections-with-grants").1
}

fn knows_ada() -> Place {
    Place {
        own_fonsos: vec![OwnFonso {
            agent_id: ADA.to_owned(),
            name: "Ada".to_owned(),
        }],
        ..place()
    }
}

/// What stands behind the ticks that were asked for with `params`.
fn behind(params: &Value, reply: &Value) -> Result<ReviewGrants, OnlyNo> {
    let selections: Selections = serde_json::from_value(params["selections"].clone()).unwrap();
    let asked = ReviewTicks {
        review_id: params["review_id"].as_str().unwrap(),
        review_digest: params["review_digest"].as_str().unwrap(),
        selections: &selections,
        promises: &promises(&the_review()),
    };
    review_grants(&to_raw_value(reply).unwrap(), asked, &knows_ada())
}

fn alone(read: ReviewGrants) -> Vec<ChoiceGrant> {
    read.grants.into_iter().map(|its| its.grant).collect()
}

#[test]
fn a_section_says_whose_ticks_can_allow_something() {
    let all = promises(&the_review());
    let options = |key: &str| all[key].options().collect::<Vec<_>>();
    assert_eq!(options("alfonsos"), [ADA, GRACE]);
    assert_eq!(options("assistants"), [SAM]);
    assert_eq!(all["alfonsos"].issuer(), "plexus");
    let count = |ticked: &[&str]| {
        let ticked: Vec<String> = ticked.iter().map(|id| (*id).to_owned()).collect();
        all["alfonsos"].permissions(&ticked)
    };
    assert_eq!([count(&[]), count(&[SAM]), count(&[GRACE])], [0, 0, 1]);
    assert_eq!(count(&[GRACE, SAM, ADA]), 2);
}

#[test]
fn every_recorded_answer_for_ticks_is_read() {
    let mut seen = Vec::new();
    for case in cases("picked-grants.json") {
        let (params, reply) = recorded("picked-grants.json", &case);
        let read = behind(&params, &reply).unwrap();
        let sections: Vec<&str> = read.grants.iter().map(|its| &*its.section).collect();
        let lines: Vec<String> = (read.grants.iter())
            .flat_map(|its| its.grant.lines().iter().map(|line| line.text.clone()))
            .collect();
        if case == "no-ticks" {
            assert!(read.grants.is_empty());
        } else {
            assert_eq!(sections, ["alfonsos", "alfonsos", "assistants"]);
            // Only the first one is known to this phone. The other names are the computer's.
            assert_eq!(
                lines,
                [
                    "Ada may read mail with Mail.".to_owned(),
                    format!("Grace ‹{GRACE}› may read mail with Mail."),
                    format!("Sam ‹{SAM}› may read mail with Mail."),
                ]
            );
        }
        seen.push((case, read.takes_a_list));
    }
    let seen: Vec<_> = seen.iter().map(|(case, takes)| (&**case, *takes)).collect();
    let expected = [
        ("ticked-fonsos", true),
        ("no-ticks", true),
        ("no-signature-list", false),
    ];
    assert_eq!(seen, expected);
}

/// Each recorded request carries exactly the bytes that this phone would send, apart from the key and the signature.
#[test]
fn every_recorded_container_comes_out_byte_for_byte() {
    let phone = Phone::new(7);
    let mut count = 0;
    for case in cases("apply.json") {
        let (params, _) = recorded("apply.json", &case);
        let sent = params["grant_containers"].as_array().unwrap();
        let (_, mut reply) = recorded("picked-grants.json", "ticked-fonsos");
        // The computer was asked for the ticks behind these containers.
        let ids: Vec<&Value> = sent.iter().map(|its| &its["grant_id"]).collect();
        let grants = reply["grants"].as_array_mut().unwrap();
        grants.retain(|its| ids.contains(&&its["grant_id"]));
        let mut ticks = json!({"alfonsos": [], "assistants": []});
        for (at, id) in [ADA, GRACE, SAM].iter().enumerate().take(sent.len()) {
            let key = if at < 2 { "alfonsos" } else { "assistants" };
            ticks[key].as_array_mut().unwrap().push(json!(id));
        }
        reply["selections"] = ticks.clone();
        let mut asked = params.clone();
        asked["selections"] = ticks;
        asked["review_id"] = reply["review_id"].clone();

        let read = behind(&asked, &reply).unwrap();
        let sections: Vec<String> = read.grants.iter().map(|its| its.section.clone()).collect();
        let grants = alone(read);
        let to_sign = sign_confirmations(&grants, &phone.key(), at(200)).unwrap();
        let signature = phone.sign(to_sign.bytes());
        let signed = to_sign.publish(&signature, &phone.public(), None).unwrap();
        let bytes: usize = signed.containers.iter().map(String::len).sum();
        let size = containers_size(&grants);
        assert!(
            bytes <= size && size < bytes + 2_000 * grants.len(),
            "{bytes} {size}"
        );
        assert_eq!(signed.containers.len(), sent.len());
        for (at, theirs) in sent.iter().enumerate() {
            assert_eq!(theirs["section"], *sections[at]);
            assert_eq!(theirs["grant_id"], *signed.ids[at]);
            let text = |container: &Value| String::from_utf8(decode(container)).unwrap();
            let theirs = text(&theirs["container_b64url"]);
            let ours = text(&json!(signed.containers[at]));
            let parts = |text: &str| -> [String; 2] {
                let read: Value = serde_json::from_str(text).unwrap();
                [&read["signer"]["fingerprint"], &read["signature"]]
                    .map(|part| part.as_str().unwrap().to_owned())
            };
            let ([our_key, our_signature], [key, signature]) = (parts(&ours), parts(&theirs));
            let as_theirs = ours
                .replace(&our_key, &key)
                .replace(&our_signature, &signature);
            assert_eq!(as_theirs, theirs, "{case}");
            count += 1;
        }
    }
    assert_eq!(count, 7);
}

/// What a module reads afterwards are the same permissions, also when another device was quicker.
#[test]
fn the_modules_get_what_was_signed() {
    let (_, reply) = recorded("picked-grants.json", "ticked-fonsos");
    let mut count = 0;
    for case in cases("card-status.json") {
        let (_, status) = recorded("card-status.json", &case);
        for its in status["grant_containers"].as_array().into_iter().flatten() {
            let grants = reply["grants"].as_array().unwrap();
            let grant = grants
                .iter()
                .find(|grant| grant["grant_id"] == its["grant_id"]);
            let container: Value =
                serde_json::from_slice(&decode(&its["container_b64url"])).unwrap();
            let grant = grant.unwrap();
            assert_eq!(container["payload"], grant["payload_b64url"]);
            let record: Value = serde_json::from_slice(&decode(&grant["record_b64url"])).unwrap();
            assert_eq!(container["record"], record);
            count += 1;
        }
    }
    assert_eq!(count, 5);
}

/// An answer counts only for exactly this review and these ticks.
#[test]
fn an_answer_for_anything_else_is_refused() {
    let (params, reply) = recorded("picked-grants.json", "ticked-fonsos");
    let changed = |change: fn(&mut Value)| {
        let mut reply = reply.clone();
        change(&mut reply);
        behind(&params, &reply).unwrap_err()
    };
    type Change = fn(&mut Value);
    let all: [(Change, &str); 9] = [
        (|its| its["review_id"] = json!("another"), "review_id"),
        (
            |its| its["review_digest"] = json!("ab".repeat(32)),
            "review_digest",
        ),
        // It was made for other ticks, or doesn't say for which.
        (
            |its| its["selections"]["alfonsos"] = json!([ADA]),
            "selections",
        ),
        (|its| its["selections"] = Value::Null, "selections"),
        // One is missing, and one is there twice.
        (
            |its| drop(its["grants"].as_array_mut().unwrap().pop()),
            "grants",
        ),
        (
            |its| {
                let first = its["grants"][0].clone();
                its["grants"].as_array_mut().unwrap().push(first);
            },
            "grants",
        ),
        // It stands under a section that hasn't promised it, or under one that promises nothing.
        (
            |its| its["grants"][0]["section"] = json!("assistants"),
            "grant_id",
        ),
        (
            |its| its["grants"][0]["section"] = json!("others"),
            "section",
        ),
        (
            |its| its["grants"][0]["grant_id"] = json!("77".repeat(16)),
            "grant_id",
        ),
    ];
    for (change, why) in all {
        assert_eq!(changed(change), OnlyNo::Contradiction(why));
    }
    // The order in which the ticks come back says nothing.
    let mut turned = reply.clone();
    turned["selections"]["alfonsos"] = json!([GRACE, ADA]);
    assert_eq!(behind(&params, &turned), behind(&params, &reply));
}

/// Each permission has to be for the Fonsos that are ticked, and from the service that has promised it.
#[test]
fn a_permission_for_somebody_else_or_from_somebody_else_is_refused() {
    let (params, reply) = recorded("picked-grants.json", "ticked-fonsos");
    let selections: Selections = serde_json::from_value(params["selections"].clone()).unwrap();
    let with = |change: fn(&mut Value)| {
        let mut review = the_review();
        change(&mut review["picks"]["sections"][0]["grant"]);
        let asked = ReviewTicks {
            review_id: params["review_id"].as_str().unwrap(),
            review_digest: params["review_digest"].as_str().unwrap(),
            selections: &selections,
            promises: &promises(&review),
        };
        review_grants(&to_raw_value(&reply).unwrap(), asked, &place())
    };
    assert!(with(|_| {}).is_ok());
    let other_service = with(|grant| grant["issuer"] = json!("cerebellum"));
    assert_eq!(other_service, Err(OnlyNo::Contradiction("issuer")));
    // The two Fonsos have changed places, so each permission is for the other one.
    let other_fonso = with(|grant| {
        let first = grant["records"][0]["holders"].take();
        grant["records"][0]["holders"] = grant["records"][1]["holders"].take();
        grant["records"][1]["holders"] = first;
    });
    assert_eq!(other_fonso, Err(OnlyNo::Contradiction("holder")));
    // Nothing was promised for one of them, and yet there is something.
    let more = with(|grant| drop(grant["records"].as_array_mut().unwrap().pop()));
    assert_eq!(more, Err(OnlyNo::Contradiction("grant_id")));
}

/// A promise that this version doesn't understand whole is none.
#[test]
fn a_promise_is_read_whole_or_not_at_all() {
    let grant = the_review()["picks"]["sections"][0]["grant"].clone();
    let with = |change: fn(&mut Value)| {
        let mut grant = grant.clone();
        change(&mut grant);
        promise(&grant)
    };
    type Change = fn(&mut Value);
    let unreadable: [Change; 6] = [
        |grant| grant["note"] = json!("new"),
        |grant| grant["access"][0]["note"] = json!("new"),
        |grant| grant["records"][0]["holders"] = json!({}),
        |grant| grant["subject_names"] = json!(["Mail"]),
        |grant| grant["subject_names"]["mail"] = json!(7),
        // Saved secrets have cards of their own.
        |grant| grant["access"][0]["subject"]["kind"] = json!("secret"),
    ];
    for change in unreadable {
        assert_eq!(with(change), Err(OnlyNo::Unreadable("grant")));
    }
    // The tick beside one name would allow something to another Fonso.
    let other = with(|grant| {
        grant["records"][0]["holders"][ADA]["holder"]["agent_id"] = json!(SAM);
    });
    assert_eq!(other, Err(OnlyNo::Contradiction("holder")));
    let twice = grant
        .to_string()
        .replacen('{', r#"{"issuer":"cerebellum","#, 1);
    let twice = serde_json::value::RawValue::from_string(twice).unwrap();
    assert_eq!(Promise::read(&twice), Err(OnlyNo::Unreadable("grant")));
}
