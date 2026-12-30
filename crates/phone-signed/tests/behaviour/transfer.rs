//! Interoperability with the recorded recovery approval format. Only synthetic public test keys are used.

use crate::support::{decode, sample};
use cingulate_statements::{
    Body, Device, Envelope, RecoveryTransferAnswer, Statement, clean_computer_name,
};
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn cases(name: &str) -> Value {
    sample(&format!(
        "vault-recovery-transfer-statements-v1/{name}.json"
    ))["cases"]
        .take()
}

#[test]
fn the_recorded_answers_verify_over_the_exact_bytes_and_name_the_original_request() {
    let statements = cases("statements");
    let statements = statements.as_array().unwrap();
    assert_eq!(statements.len(), 2);
    let answers = cases("envelopes");
    let answers = answers.as_array().unwrap();
    assert_eq!(answers.len(), 2);
    for kind in ["phone", "local-desktop"] {
        let answer = answers.iter().find(|it| it["name"] == kind).unwrap();
        let bytes = decode(&answer["envelope_b64url"]);
        let public = decode(&answer["public_key_b64url"]);
        let key = VerifyingKey::from_sec1_bytes(&public).unwrap();
        let signature = Signature::from_der(&decode(&answer["signature_b64url"])).unwrap();
        key.verify(&bytes, &signature).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), answer["sha256"]);
        let envelope: Value = serde_json::from_slice(&bytes).unwrap();
        let case = statements
            .iter()
            .find(|it| it["name"] == answer["statement"])
            .unwrap();
        let original = decode(&case["statement_b64url"]);
        let statement: Value = serde_json::from_slice(&original).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(original)), case["sha256"]);
        assert_eq!(envelope["statement_sha256"], case["sha256"]);
        assert_eq!(envelope["request_id"], statement["request_id"]);
        assert_eq!(envelope["device_fingerprint"], answer["device_fingerprint"]);
        assert_eq!(envelope["issued_at_ms"], answer["issued_at_ms"]);
        let issued = envelope["issued_at_ms"].as_i64().unwrap();
        assert!(statement["issued_at_ms"].as_i64().unwrap() <= issued);
        assert!(issued < statement["expires_at_ms"].as_i64().unwrap());
        let parsed = Statement::decode_b64url(case["statement_b64url"].as_str().unwrap()).unwrap();
        let fingerprint = answer["device_fingerprint"].as_str().unwrap();
        let device = if kind == "phone" {
            Device::Pairing(fingerprint)
        } else {
            Device::ApprovalKey(fingerprint)
        };
        let read = RecoveryTransferAnswer::decode_b64url(
            answer["envelope_b64url"].as_str().unwrap(),
            &parsed,
        )
        .unwrap();
        assert_eq!(read.device(), device);
        let made = Envelope::recovery_transfer(&parsed, device, read.issued_at_ms).unwrap();
        assert_eq!(made.bytes(), bytes);
        if kind == "phone" {
            assert_eq!(envelope["device_fingerprint"].as_str().unwrap().len(), 32);
        } else {
            assert_eq!(
                format!("{:x}", Sha256::digest(public)),
                envelope["device_fingerprint"]
            );
        }
    }
}

#[test]
fn signed_names_and_both_display_ids_come_from_the_statement() {
    let rows = cases("statements");
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        let statement =
            Statement::decode_b64url(row["statement_b64url"].as_str().unwrap()).unwrap();
        let Body::RecoveryTransfer(body) = statement.body() else {
            panic!("wrong statement kind")
        };
        let expected = &row["facts"];
        let (sender, receiver) = body.short_ids();
        assert_eq!(sender, expected["sender_display_id"]);
        assert_eq!(receiver, expected["receiver_display_id"]);
        assert_ne!(sender, receiver);
        assert_eq!(body.sender.name, expected["sender"]["name"]);
        assert_eq!(body.receiver.name, expected["receiver"]["name"]);
    }
    let names = cases("names");
    let names = names.as_array().unwrap();
    assert_eq!(names.len(), 6);
    for row in names {
        assert_eq!(
            clean_computer_name(row["before"].as_str().unwrap()).as_deref(),
            row["after"].as_str(),
            "{}",
            row["name"]
        );
    }
}

#[test]
fn the_reader_rejects_each_recorded_invalid_statement_and_answer() {
    let bad = cases("refusals");
    let statements = cases("statements");
    let inputs = bad["statements"].as_array().unwrap();
    assert_eq!(inputs.len(), 13);
    for row in inputs {
        let error =
            Statement::decode_b64url(row["statement_b64url"].as_str().unwrap()).unwrap_err();
        assert_eq!(error.name(), row["error"], "{}", row["name"]);
    }
    let answers = bad["envelopes"].as_array().unwrap();
    assert_eq!(answers.len(), 11);
    for row in answers {
        let case = statements
            .as_array()
            .unwrap()
            .iter()
            .find(|it| it["name"] == row["statement"])
            .unwrap();
        let statement =
            Statement::decode_b64url(case["statement_b64url"].as_str().unwrap()).unwrap();
        let error = RecoveryTransferAnswer::decode_b64url(
            row["envelope_b64url"].as_str().unwrap(),
            &statement,
        )
        .unwrap_err();
        assert_eq!(error.name(), row["error"], "{}", row["name"]);
    }
}
