//! Projects whose folder is on a Windows computer. The owner's samples have one spelling for each folder, and the page shows just that.

use cingulate_grant::{
    AccessRequest, DenyComputers, DenyPayload, DenyRecordFacts, RequestedSubject, SubjectKind,
    covers,
};
use phone_signed::{ChoiceGrant, Holder, OnlyNo, choice_grants};
use serde_json::{Value, json, value::to_raw_value};

use crate::prepared::{lifts, pressed, sample as prepared, sha256};
use crate::support::{FILED, MINUTE, canonical, encode, parts, place, record_for, sample};

const VALID: &str = "grant-project-folders-v1/valid.json";
const REFUSED: &str = "grant-project-folders-v1/refusals.json";

fn payload_of(sample: &Value) -> Vec<u8> {
    let payload = sample["payload_utf8"].as_str().unwrap().as_bytes().to_vec();
    assert_eq!(sample["record"]["payload_digest"], sha256(&payload));
    payload
}

/// This permission behind an option of an ordinary card, drawn like that.
fn behind_an_option(payload: &[u8], drawn: &Value) -> Result<ChoiceGrant, OnlyNo> {
    let record = record_for(payload, FILED, FILED + 10 * MINUTE);
    let card = json!({
        "elicitationId": "el_1", "kind": "consent", "state": "pending",
        "requesterLabel": "reserved:example-guard",
        "options": [
            {"id": "always", "label": "Always", "effect": "grant", "grant": {
                "record_b64url": encode(&record), "payload_b64url": encode(payload), "card": drawn,
            }},
            {"id": "decline", "label": "No", "effect": "decline"},
        ],
    });
    let mut all = choice_grants(&to_raw_value(&card).unwrap(), &place());
    assert_eq!(all.len(), 1);
    all.remove(0).1
}

/// A refusal as a computer prepares it for "Allow again…", and the bytes of its record. Everything around it is a recorded one.
fn to_lift(payload: &[u8], names: &Value, lines: &Value) -> (Value, Vec<u8>) {
    let mut reply =
        prepared("lift.json")["two_denials_of_the_same_computers"]["prepare"]["reply"].clone();
    let old = reply["records"][0].clone();
    let says: Value = serde_json::from_slice(payload).unwrap();
    let mut record = parts(&old["denies"][0]["record_b64url"]);
    record["id"] = says["deny_id"].clone();
    record["issuer"] = says["issuer"].clone();
    record["computers"] = says["computers"].clone();
    record["payload_digest"] = sha256(payload).into();
    let record = canonical(&record);
    let mut lift = parts(&old["record_b64url"]);
    lift["issuer"] = says["issuer"].clone();
    lift["computers"] = says["computers"].clone();
    lift["lifts"] = json!([{"deny_id": says["deny_id"], "deny_digest": sha256(&record)}]);
    reply["names"] = names.clone();
    reply["records"] = json!([{
        "record_b64url": encode(&canonical(&lift)), "lines": lines,
        "denies": [{
            "deny_id": says["deny_id"], "record_b64url": encode(&record), "payload_b64url": encode(payload),
            "lines": lines,
        }],
    }]);
    (reply, record)
}

/// The recorded sentences. A project's name is only the computer's word, so here the folder stands behind it.
fn with_the_folder(render: &Value, root: &str) -> Value {
    let mut lines = match &render["line"] {
        Value::Array(lines) => lines.clone(),
        line => vec![line.clone()],
    };
    if let Some(name) = render["names"]["projects"][root]["name"].as_str() {
        for line in &mut lines {
            let text = line.as_str().unwrap();
            assert!(text.contains(name), "{text}");
            *line = text.replacen(name, &format!("{name} ‹{root}›"), 1).into();
        }
    }
    lines.into()
}

#[test]
fn a_permission_shows_the_folder_as_it_is_signed() {
    let mut roots = Vec::new();
    for case in sample(VALID)["cases"].as_array().unwrap() {
        let root = case["project_root"].as_str().unwrap();
        let payload = payload_of(&case["permission"]);
        for render in case["permission"]["renders"].as_array().unwrap() {
            let drawn = serde_json::from_str(render["card_jcs"].as_str().unwrap()).unwrap();
            let grant = behind_an_option(&payload, &drawn).unwrap();
            let lines: Vec<&str> = grant.lines().iter().map(|line| &*line.text).collect();
            assert_eq!(json!(lines), with_the_folder(render, root), "{root}");
            // All of them are about the browser that comes with the computer. A sentence has no word for that, and nothing is missing.
            assert!(grant.lines().iter().all(|line| line.leaves_out.is_empty()));
            let Holder::Project(folder) = &grant.permission().rows[0].holder else {
                panic!("a project")
            };
            assert_eq!(folder.id, root);
            let name = render["names"]["projects"][root]["name"].as_str();
            assert_eq!(folder.name.as_deref(), name, "{root}");
            // The page shows the whole folder, whatever the computer calls it.
            assert!(folder.needs_id, "{root}");
        }
        roots.push(root.to_owned());
    }
    let expected = [
        "/Users/zoe/demo",
        r"C:\Users\zoe\demo",
        r"C:\",
        r"\\server\share\demo",
        r"C:\Users\zoe\Größe demo",
    ];
    assert_eq!(roots, expected);
}

#[test]
fn a_refusal_shows_the_folder_as_it_is_signed() {
    for case in sample(VALID)["cases"].as_array().unwrap() {
        let root = case["project_root"].as_str().unwrap();
        let payload = payload_of(&case["refusal"]);
        for render in case["refusal"]["renders"].as_array().unwrap() {
            let name = &render["names"]["projects"][root]["name"];
            let names = if name.is_string() {
                json!({ root: name })
            } else {
                json!({})
            };
            let (reply, record) = to_lift(&payload, &names, &render["line"]);
            let old = pressed(&record, &encode(&payload));
            let keys: Vec<&String> = old.row_keys.iter().collect();
            assert_eq!(json!(keys), json!([case["refusal"]["row_key"]]));
            let lift = lifts(&reply, &[old]).unwrap();
            let lines: Vec<&str> = lift.lines().iter().map(|line| &*line.text).collect();
            assert_eq!(json!(lines), with_the_folder(render, root), "{root}");
            assert!(lift.lines().iter().all(|line| line.leaves_out.is_empty()));
            let Some(Holder::Project(folder)) = &lift.rows()[0].holder else {
                panic!("a project")
            };
            assert!(folder.id == root && folder.needs_id, "{folder:?}");
        }
    }
}

/// A folder in another spelling could be another one than it looks like. So nothing about it can be signed.
#[test]
fn a_folder_in_another_spelling_can_not_be_signed() {
    let (mut permissions, mut refusals) = (0, 0);
    for case in sample(REFUSED)["cases"].as_array().unwrap() {
        let payload = payload_of(case);
        let end = match case["payload_kind"].as_str().unwrap() {
            "grant-payload/v1" => {
                permissions += 1;
                behind_an_option(&payload, &json!({})).map(|_| ())
            }
            "deny-payload/v1" => {
                refusals += 1;
                let (reply, _) = to_lift(&payload, &json!({}), &json!([]));
                lifts(&reply, &[]).map(|_| ())
            }
            other => panic!("{other}"),
        };
        assert_eq!(end, Err(OnlyNo::Unreadable("payload")), "{}", case["case"]);
    }
    assert_eq!((permissions, refusals), (18, 18));
}

/// The phone never decides what a refusal covers. The library that does is the one that makes our sentences, so its answers to the
/// owner's questions are held here, too.
#[test]
fn a_refusal_covers_the_folder_that_it_names() {
    let all = sample(VALID);
    let questions = all["covers"].as_array().unwrap();
    for case in questions {
        let payload = canonical(&json!({
            "kind": "deny-payload/v1", "deny_id": "d1".repeat(16), "issuer": "example-guard",
            "computers": "fleet", "rows": case["rows"],
        }));
        let refusal = DenyPayload::decode(
            &payload,
            DenyRecordFacts {
                id: &"d1".repeat(16),
                issuer: "example-guard",
                computers: &DenyComputers::Fleet,
                payload_digest: &sha256(&payload),
            },
        );
        let asked = &case["request"];
        assert_eq!(asked["subject"]["kind"], "ability");
        let request = AccessRequest {
            agent_id: asked["agent_id"].as_str().unwrap(),
            project_root: asked["project_root"].as_str(),
            subject: RequestedSubject {
                kind: SubjectKind::Ability,
                id: asked["subject"]["id"].as_str().unwrap(),
            },
            resource: None,
            action_id: asked["action_id"].as_str().unwrap(),
        };
        let answer = serde_json::to_value(covers(&refusal.unwrap(), &request)).unwrap();
        assert_eq!(answer, case["covers"], "{}", case["case"]);
    }
    assert_eq!(questions.len(), 26);
}
