use cingulate_statements::{Body, Statement};
use phone_signed::{
    CantSign, Clock, Facts, Now, Place, Reach, Reading, SignedCard, SignsAs, TransferEnd,
    TransferState, read,
};
use serde_json::{Value, json, value::to_raw_value};

use crate::support::{decode, encode, sample};

const VAULT: &str = "fed-computer:9a1b770246dc582398a10d395abc782d";
const PAYLOAD: &str = "vaultRecoveryTransfer";

fn recorded(file: &str, name: &str) -> Value {
    sample(&format!("vault-recovery-transfer-served-v1/{file}.json"))["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["case"] == name)
        .unwrap()
        .clone()
}

fn pending() -> Value {
    recorded("phone-wins", "phone-get")["reply"]["result"].take()
}

fn place() -> Place {
    Place {
        this_vault: Some(VAULT.into()),
        ..Place::default()
    }
}

fn signed(card: &Value, place: &Place) -> Box<SignedCard> {
    let Reading::Here(card) = read(&to_raw_value(card).unwrap(), place) else {
        panic!("a reserved card must not fall through")
    };
    card
}

fn transfer(card: &SignedCard) -> &phone_signed::RecoveryTransfer {
    let Some(Facts::RecoveryTransfer(facts)) = card.facts() else {
        panic!("not transfer facts")
    };
    facts
}

fn cannot_prepare(card: &SignedCard) {
    let key = phone_signed::ApprovalKey::new(&"ab".repeat(32)).unwrap();
    let pairing = phone_signed::Pairing::new(&"ab".repeat(16)).unwrap();
    let by = SignsAs {
        key: &key,
        pairing: Some(&pairing),
        session: None,
    };
    assert_eq!(
        card.prepare(
            "allow",
            by,
            Now {
                ms: 1_700_000_000_100,
                by: Clock::Computer
            }
        )
        .unwrap_err(),
        CantSign::NotOffered
    );
}

#[test]
fn recovery_transfer_reader_matches_recorded_facts_and_prepares_eligible_cards() {
    for (card, ids, receiver) in [
        (pending(), ["5abc782d", "747a14d6"], "Lake Desk 🦆"),
        (
            recorded("local-wins", "get-pending-with-both-full-fingerprints")["reply"]["result"]
                .take(),
            [
                "9a1b770246dc582398a10d395abc782d",
                "cc397b399340c1ac6b296d735abc782d",
            ],
            "Café Oak",
        ),
    ] {
        let statement = &card[PAYLOAD]["statement_b64url"];
        let read = signed(&card, &place());
        let names = transfer(&read).names.as_ref().unwrap();
        assert_eq!((&*names.sender, &*names.receiver), ("Café Oak", receiver));
        assert_eq!([&*names.sender_id, &*names.receiver_id], ids);
        use sha2::{Digest, Sha256};
        assert_eq!(
            transfer(&read).statement_sha256.as_deref(),
            Some(format!("{:x}", Sha256::digest(decode(statement))).as_str())
        );
        let choices: Vec<_> = read.choices().collect();
        let [choice] = choices.as_slice() else {
            panic!("expected exactly one choice")
        };
        assert_eq!(choice.id, "allow");
        assert_eq!(
            choice.reach,
            Reach::OnlyVault {
                vault: VAULT.into()
            }
        );
        assert_eq!(
            (
                &choice.lasts,
                choice.workers,
                &choice.grant_id,
                choice.reaches_far
            ),
            (&None, None, &None, false)
        );
        assert!(transfer(&read).listable);
        assert!(read.vault_first().is_none());
        let key = phone_signed::ApprovalKey::new(&"ab".repeat(32)).unwrap();
        let pairing = phone_signed::Pairing::new(&"ab".repeat(16)).unwrap();
        let by = SignsAs {
            key: &key,
            pairing: Some(&pairing),
            session: None,
        };
        let (issue, expiry) = transfer(&read).window.unwrap();
        for ms in [issue, expiry - 1] {
            assert!(
                read.prepare(
                    "allow",
                    by,
                    Now {
                        ms,
                        by: Clock::Computer
                    }
                )
                .is_ok()
            );
        }
        for ms in [i64::MIN, issue - 1, expiry, i64::MAX] {
            assert!(
                read.prepare(
                    "allow",
                    by,
                    Now {
                        ms,
                        by: Clock::Computer
                    }
                )
                .is_err()
            );
        }
        assert!(
            read.prepare(
                "allow",
                by,
                Now {
                    ms: issue,
                    by: Clock::Phone
                }
            )
            .is_err()
        );
        assert_eq!(
            read.prepare(
                "allow",
                SignsAs {
                    pairing: None,
                    ..by
                },
                Now {
                    ms: issue,
                    by: Clock::Computer
                }
            )
            .unwrap_err(),
            CantSign::NoPairing
        );
        assert!(!format!("{read:?}").contains(statement.as_str().unwrap()));
    }
    let mut reordered = pending();
    reordered["createdAtMs"] = json!(1234);
    reordered["options"].as_array_mut().unwrap().reverse();
    assert_eq!(signed(&reordered, &place()).choices().count(), 1);
}

#[test]
fn recovery_transfer_prepares_and_normalizes_the_recorded_allow() {
    use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
    let official = &sample("vault-recovery-transfer-statements-v1/envelopes.json")["cases"][0];
    let card = signed(&pending(), &place());
    let key = phone_signed::PublicKey::new(&decode(&official["public_key_b64url"])).unwrap();
    let pairing =
        phone_signed::Pairing::new(official["device_fingerprint"].as_str().unwrap()).unwrap();
    let prepared = card
        .prepare(
            "allow",
            SignsAs {
                key: key.fingerprint(),
                pairing: Some(&pairing),
                session: None,
            },
            Now {
                ms: official["issued_at_ms"].as_i64().unwrap(),
                by: Clock::Computer,
            },
        )
        .unwrap();
    assert_eq!(prepared.bytes(), decode(&official["envelope_b64url"]));
    assert_eq!(
        prepared.transfer_envelope_sha256(),
        official["sha256"].as_str()
    );
    assert!(!prepared.is_for_the_vault());
    let signature = decode(&official["signature_b64url"]);
    let compact = Signature::from_der(&signature)
        .unwrap()
        .normalize_s()
        .expect("recording uses high s");
    let mut recorded = recorded("phone-wins", "phone-allow-wins")["request"]["params"]
        .as_object()
        .unwrap()
        .clone();
    recorded.remove("clientFeatures");
    recorded.insert(
        "signature_b64url".into(),
        encode(compact.to_der().as_bytes()),
    );
    let answer = prepared.answer(&signature, &key).unwrap();
    assert_eq!(answer, recorded);
    let normalized = Signature::from_der(&decode(&answer["signature_b64url"])).unwrap();
    VerifyingKey::from_sec1_bytes(&decode(&official["public_key_b64url"]))
        .unwrap()
        .verify(prepared.bytes(), &normalized)
        .unwrap();
    assert!(prepared.answer(&[1, 2, 3], &key).is_err());
    let wrong = &sample("vault-recovery-transfer-statements-v1/envelopes.json")["cases"][1];
    let wrong = phone_signed::PublicKey::new(&decode(&wrong["public_key_b64url"])).unwrap();
    assert!(prepared.answer(&signature, &wrong).is_err());
    assert!(!format!("{prepared:?}").contains(official["envelope_b64url"].as_str().unwrap()));
}

#[test]
fn recovery_transfer_reader_refuses_each_bad_wrapper_without_losing_the_statement() {
    let original = pending();
    let body = &original[PAYLOAD]["statement_b64url"];
    assert!(matches!(
        Statement::decode_b64url(body.as_str().unwrap())
            .unwrap()
            .body(),
        Body::RecoveryTransfer(_)
    ));
    let digest = transfer(&signed(&original, &place()))
        .statement_sha256
        .clone();
    for (member, value) in [
        ("requesterLabel", json!("reserved:another")),
        ("elicitationId", json!("")),
        ("dedupKey", json!("different")),
        ("expiresAtMs", json!(1)),
        ("options", json!([])),
        ("default", json!("allow")),
        ("grant", Value::Null),
        ("configPlan", Value::Null),
        ("flowInstall", Value::Null),
        ("secretUse", Value::Null),
        ("vaultAccess", Value::Null),
        ("cardPicks", Value::Null),
        ("inputs", json!([])),
        ("transientPreview", Value::Null),
        ("requirePresence", json!(true)),
        ("answeredChoiceId", json!("allow")),
        ("answeredDevice", json!("ab".repeat(16))),
        ("answeredSurface", json!("operator_app")),
        ("answeredAtMs", json!(1)),
        ("state", json!("answered")),
        ("state", json!("withdrawn")),
        ("state", json!("expired")),
        ("state", json!("unknown")),
    ] {
        let mut bad = original.clone();
        bad[member] = value;
        let read = signed(&bad, &place());
        assert_eq!(read.choices().count(), 0, "{member}");
        assert_eq!(transfer(&read).statement_sha256, digest, "{member}");
        cannot_prepare(&read);
    }
    for member in [
        "requesterLabel",
        "elicitationId",
        "dedupKey",
        "expiresAtMs",
        "options",
        "default",
        "state",
    ] {
        let mut bad = original.clone();
        bad.as_object_mut().unwrap().remove(member);
        let read = signed(&bad, &place());
        assert_eq!(read.choices().count(), 0, "missing {member}");
        assert_eq!(transfer(&read).statement_sha256, digest);
        cannot_prepare(&read);
    }
    for (member, value) in [
        ("grant", Value::Null),
        ("require_presence", json!(true)),
        ("id", json!("decline")),
        ("effect", json!("choose")),
    ] {
        let mut bad = original.clone();
        bad["options"][0][member] = value;
        let read = signed(&bad, &place());
        assert_eq!(read.choices().count(), 0, "option {member}");
        cannot_prepare(&read);
    }
    let mut bad = original;
    bad[PAYLOAD]["envelope_sha256"] = Value::Null;
    let read = signed(&bad, &place());
    assert_eq!(read.choices().count(), 0);
    assert!(transfer(&read).listable);
    cannot_prepare(&read);
}

#[test]
fn recovery_transfer_reader_refuses_other_statements_and_pairings() {
    let original = pending();
    let source = &original[PAYLOAD]["statement_b64url"];
    let access = sample("vault-access-cards-served-v1/grant-with-computer-get-reply.json");
    let other = &access["result"]["vaultAccess"]["statement_b64url"];
    assert!(matches!(
        Statement::decode_b64url(other.as_str().unwrap())
            .unwrap()
            .body(),
        Body::VaultAccess(_)
    ));
    let mut invalid = vec![json!("bad!"), other.clone()];
    for member in ["computer", "machine_id"] {
        let mut body: Value = serde_json::from_slice(&decode(source)).unwrap();
        body["receiver"][member] = body["sender"][member].clone();
        invalid.push(encode(&serde_json::to_vec(&body).unwrap()));
    }
    for statement in invalid {
        let mut bad = original.clone();
        bad[PAYLOAD]["statement_b64url"] = statement;
        let read = signed(&bad, &place());
        assert_eq!(read.choices().count(), 0);
        assert!(transfer(&read).names.is_none());
        assert!(transfer(&read).statement_sha256.is_none());
        cannot_prepare(&read);
    }
    for this_vault in [
        None,
        Some("fed-computer:cc397b399340c1ac6b296d73747a14d6".into()),
    ] {
        let read = signed(
            &original,
            &Place {
                this_vault,
                ..Place::default()
            },
        );
        assert_eq!(read.choices().count(), 0);
        assert!(transfer(&read).names.is_none());
        assert!(transfer(&read).statement_sha256.is_some());
        cannot_prepare(&read);
    }
}

#[test]
fn recovery_transfer_terminal_reader_checks_markers_and_exact_winner_shapes() {
    let allowed = recorded("phone-wins", "phone-winner-read")["reply"]["result"].take();
    let local = recorded("local-wins", "phone-winner-read")["reply"]["result"].take();
    let decline = recorded("no-release", "phone-read-after-decline")["reply"]["result"].take();
    let withdrawn = recorded("no-release", "phone-get-withdrawn")["reply"]["result"].take();
    let expired = recorded("no-release", "phone-get-expired")["reply"]["result"].take();
    for (card, expected) in [
        (
            &allowed,
            TransferEnd::AllowedByDevice {
                device: phone_signed::Pairing::new("631968a1641a33ad3b7d67095a32da5e").unwrap(),
                envelope_sha256: allowed[PAYLOAD]["envelope_sha256"].as_str().unwrap().into(),
            },
        ),
        (
            &local,
            TransferEnd::AllowedAtComputer {
                envelope_sha256: local[PAYLOAD]["envelope_sha256"].as_str().unwrap().into(),
            },
        ),
        (&decline, TransferEnd::Declined),
        (&withdrawn, TransferEnd::Withdrawn),
        (&expired, TransferEnd::Expired),
    ] {
        let mut card = card.clone();
        card["answeredAtMs"] = json!({"ignored": true});
        let read = signed(&card, &place());
        assert_eq!(transfer(&read).end.as_ref(), Some(&expected));
        assert_eq!(read.choices().count(), 0);
        cannot_prepare(&read);
    }
    for (original, member, value) in [
        (&allowed, "answeredSurface", json!("operator_app")),
        (&allowed, "answeredSurface", Value::Null),
        (&allowed, "answeredDevice", json!("AB".repeat(16))),
        (&allowed, "answeredDevice", json!("abc")),
        (&allowed, "answeredDevice", json!("")),
        (&allowed, "answeredDevice", Value::Null),
        (&allowed, "answeredDevice", json!(1)),
        (&allowed, "answeredChoiceId", json!("approve")),
        (&local, "answeredDevice", Value::Null),
        (&local, "answeredSurface", json!("other")),
        (&local, "answeredSurface", json!("")),
        (&local, "answeredSurface", Value::Null),
        (&decline, "answeredSurface", json!("operator_app")),
        (&decline, "answeredDevice", json!("AB".repeat(16))),
        (&withdrawn, "answeredChoiceId", Value::Null),
        (&expired, "answeredDevice", Value::Null),
        (&withdrawn, "answeredSurface", Value::Null),
        (&expired, "answeredChoiceId", Value::Null),
        (&allowed, "kind", json!("grant")),
        (&allowed, "target", json!({"kind":"consent"})),
        (&allowed, PAYLOAD, Value::Null),
    ] {
        let mut bad = original.clone();
        bad[member] = value;
        assert!(transfer(&signed(&bad, &place())).end.is_none(), "{member}");
    }
    for member in [
        "kind",
        "target",
        PAYLOAD,
        "answeredDevice",
        "answeredChoiceId",
    ] {
        let mut bad = allowed.clone();
        bad.as_object_mut().unwrap().remove(member);
        assert!(
            transfer(&signed(&bad, &place())).end.is_none(),
            "absent {member}"
        );
    }
    for (original, digest) in [
        (&allowed, json!("AB".repeat(32))),
        (&allowed, Value::Null),
        (&allowed, json!("")),
        (&allowed, json!(123)),
        (&allowed, json!("ab")),
        (&decline, Value::Null),
        (&withdrawn, Value::Null),
        (&expired, json!("ab".repeat(32))),
    ] {
        let mut bad = original.clone();
        bad[PAYLOAD]["envelope_sha256"] = digest;
        assert!(transfer(&signed(&bad, &place())).end.is_none());
    }
    let mut decline_on_computer = decline;
    decline_on_computer
        .as_object_mut()
        .unwrap()
        .remove("answeredDevice");
    assert!(
        transfer(&signed(&decline_on_computer, &place()))
            .end
            .is_none()
    );
    decline_on_computer["answeredSurface"] = json!("operator_app");
    assert_eq!(
        transfer(&signed(&decline_on_computer, &place())).end,
        Some(TransferEnd::Declined)
    );

    let mut no_statement = allowed;
    no_statement[PAYLOAD]["statement_b64url"] = json!("unreadable!");
    let read = signed(&no_statement, &place());
    assert!(matches!(
        transfer(&read).end,
        Some(TransferEnd::AllowedByDevice { .. })
    ));
    assert!(transfer(&read).names.is_none() && transfer(&read).statement_sha256.is_none());
    assert_eq!(transfer(&read).state, TransferState::Answered);
}
