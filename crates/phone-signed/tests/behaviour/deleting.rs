//! Deleting a saved secret: what the vault would delete, and what this phone signs for it.

use phone_signed::{DeleteStatement, NoAnswer, OnlyNo, Pairing, PublicKey, SignsAs};
use serde_json::{Value, json};

use crate::support::{Phone, at, decode, encode, sample};

const SET: &str = "secret-delete-elsewhere-v1/samples.json";

/// The recorded deletions of a password that is saved for another computer. Two of them come from the computer itself, which signs with
/// its own word and not with a phone's key.
fn recorded() -> Vec<(String, Value)> {
    let all = sample(SET);
    let all = all["recorded"].as_object().unwrap();
    (all.iter())
        .filter(|(_, case)| case["statement_utf8"].is_string())
        .map(|(name, case)| (name.clone(), case.clone()))
        .collect()
}

#[test]
fn a_password_of_another_computer_is_read_and_signed_byte_for_byte() {
    let inputs = sample("secret-delete-elsewhere-v1/inputs.json");
    let key = PublicKey::new(&decode(
        &inputs["paired_device_approval_public_key_sec1_b64url"],
    ))
    .unwrap();
    let mut signed = 0;
    let recorded = recorded();
    for (name, case) in &recorded {
        let result = &case["prepare"]["body"]["result"];
        let asked = &case["prepare"]["request"]["params"];
        let encoded = result["statement_b64url"].as_str().unwrap();
        let statement = DeleteStatement::read(encoded).unwrap();
        assert_eq!(statement.computer(), asked["computer"].as_str(), "{name}");
        assert_eq!(statement.incarnation(), None);
        assert_eq!(
            (statement.name(), statement.kind()),
            ("sudo", "local_program")
        );
        assert_eq!(statement.vault(), inputs["serving_member_id"]);
        assert_eq!(statement.ends_at_ms(), result["expires_at_ms"]);
        // The request named them in another order.
        let mut asked: Vec<Value> = asked["items"].as_array().unwrap().clone();
        asked.sort_by_key(|item| item["item_id"].to_string());
        let versions: Vec<Value> = (statement.versions().unwrap().iter())
            .map(|one| json!({"item_id": one.item_id, "version": one.version}))
            .collect();
        assert_eq!(versions, asked, "{name}");

        let envelope: Value =
            serde_json::from_str(case["envelope_utf8"].as_str().unwrap()).unwrap();
        let pairing = Pairing::new(envelope["device_fingerprint"].as_str().unwrap()).unwrap();
        let by = SignsAs {
            key: key.fingerprint(),
            pairing: Some(&pairing),
            session: None,
        };
        let now = at(inputs["clock_ms"].as_i64().unwrap());
        let to_sign = statement.prepare(by, now).unwrap();
        assert_eq!(
            std::str::from_utf8(to_sign.bytes()).unwrap(),
            case["envelope_utf8"],
            "{name}"
        );
        let params = &case["commit"]["request"]["params"];
        if params["signature_b64url"].is_string() {
            let signature = decode(&params["signature_b64url"]);
            let ours: Value =
                serde_json::from_str(&to_sign.params(&signature, &key).unwrap()).unwrap();
            assert_eq!(ours["envelope_b64url"], params["envelope_b64url"]);
            let other = Phone::new(9).public();
            assert_eq!(to_sign.params(&signature, &other), Err(NoAnswer::OtherKey));
            signed += 1;
        }
    }
    assert_eq!((recorded.len(), signed), (7, 5));
}

/// The vault itself refuses to sign for such a name. A person can't see what stands in it.
#[test]
fn a_name_with_a_character_that_nobody_sees_is_refused() {
    let all = sample(SET);
    let case = &all["derived"]["invisible_character_in_password_name"];
    let statement = case["statement_utf8"].as_str().unwrap();
    let encoded = encode(statement.as_bytes());
    assert_eq!(
        DeleteStatement::read(encoded.as_str().unwrap()),
        Err(OnlyNo::HiddenCharacters)
    );
}

type Change = fn(&mut Value, &str);

/// The three forms are never mixed: each has exactly its own members.
#[test]
fn a_statement_that_mixes_the_forms_is_refused() {
    let (_, case) = recorded().remove(0);
    let good: Value = serde_json::from_str(case["statement_utf8"].as_str().unwrap()).unwrap();
    let read = |statement: &Value| {
        let bytes = cingulate_grant::canonicalize(&serde_json::to_vec(statement).unwrap()).unwrap();
        DeleteStatement::read(encode(&bytes).as_str().unwrap())
    };
    assert!(read(&good).is_ok());
    let life = "0".repeat(31) + "1";
    let changes: [(&str, Change); 6] = [
        ("a life beside the computer", |of, life| {
            of["secret"]["incarnation"] = life.into()
        }),
        ("a life in place of the computer", |of, life| {
            of["secret"].as_object_mut().unwrap().remove("computer");
            of["secret"]["incarnation"] = life.into();
        }),
        ("another kind", |of, _| {
            of["secret"]["kind"] = "value".into()
        }),
        ("no computer's id", |of, _| {
            of["secret"]["computer"] = "studio".into()
        }),
        ("not on all computers", |of, _| {
            of["all_computers"] = false.into()
        }),
        ("the form of one computer", |of, _| {
            of["v"] = "ck-secret-delete-statement/v1".into()
        }),
    ];
    for (what, change) in changes {
        let mut statement = good.clone();
        change(&mut statement, &life);
        assert_eq!(
            read(&statement),
            Err(OnlyNo::Unreadable("statement_b64url")),
            "{what}"
        );
    }
    let mut newer = good;
    newer["v"] = "ck-secret-delete-statement/v4".into();
    assert_eq!(read(&newer), Err(OnlyNo::NewerVersion));
}
