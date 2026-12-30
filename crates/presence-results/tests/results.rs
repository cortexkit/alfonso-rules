//! Signed answer and watch examples from Connected Devices.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use presence_results::{Answers, Notice, Outcome, Reason, Receipt};
use sentences::{Language, text};
use serde_json::{Value, json};

fn examples() -> Value {
    serde_json::from_str(include_str!(
        "../fixtures/presence-result-v1-pretag/cases.json"
    ))
    .unwrap()
}

fn sent(answers: &mut Answers, case: &Value) -> Receipt {
    let params = &case["answer"]["request"]["params"];
    let signature = STANDARD
        .decode(params["signature"].as_str().unwrap())
        .unwrap();
    answers.sent(
        params["request_id"].as_str().unwrap(),
        params["statement"].as_str().unwrap().as_bytes(),
        &signature,
        20,
    )
}

fn hear(answers: &mut Answers, notice: &Value) -> Notice {
    answers.notice(&serde_json::to_vec(notice).unwrap(), 21)
}

#[test]
fn a_result_belongs_to_the_exact_answer_after_the_ordinary_close() {
    let cases = examples();
    let cases = cases["answers"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let expected = match case["case"].as_str().unwrap() {
            "counted_yes" | "counted_no" => Outcome::Counted,
            "waiting_key_rsa" => Outcome::NotCounted(Reason::KeyWaits),
            "invalid_proof_review" => Outcome::NotCounted(Reason::InvalidProof),
            "answered_elsewhere_review" => Outcome::NotCounted(Reason::AlreadyClosed),
            "unknown_cause" => Outcome::NotCounted(Reason::Unknown),
            _ => panic!("new recording"),
        };
        let mut reader = Answers::default();
        let notices = &case["notices"];
        assert_eq!(hear(&mut reader, &notices[0]), Notice::Ordinary);
        let receipt = sent(&mut reader, case);
        assert_eq!(hear(&mut reader, &notices[1]), Notice::Ordinary);
        if let Some(other) = case.get("other_device_notice") {
            assert_eq!(hear(&mut reader, other), Notice::Ordinary);
        }
        let result = &notices[2];
        assert_eq!(result["result"]["answer_sha256"], case["answer_sha256"]);
        assert_eq!(hear(&mut Answers::default(), result), Notice::Ignored);
        assert_eq!(
            hear(&mut reader, result),
            Notice::Matched {
                receipt,
                outcome: expected
            }
        );
        assert_eq!(sent(&mut reader, case), receipt);
        assert_eq!(hear(&mut reader, result), Notice::Ignored);
        for language in Language::ALL {
            let lines = expected.words(language, "Studio");
            let count = match expected {
                Outcome::Counted => 0,
                Outcome::NotCounted(Reason::Unknown | Reason::AlreadyClosed) => 1,
                _ => 3,
            };
            assert_eq!(lines.len(), count, "{expected:?} {language:?}");
            for line in &lines {
                assert_eq!(line.language, language);
                assert!(!text(line).is_empty());
            }
            if count > 0 && expected != Outcome::NotCounted(Reason::AlreadyClosed) {
                assert!(text(&lines[0]).contains("Studio"));
            }
        }
    }
}

#[test]
fn replay_after_disconnect_and_expiry() {
    let cases = examples();
    let mut reader = Answers::default();
    let mut expired = Answers::default();
    for case in cases["answers"].as_array().unwrap() {
        sent(&mut reader, case);
        sent(&mut expired, case);
    }
    let replay = cases["reconnect"]["notices"].as_array().unwrap();
    assert_eq!(replay.len(), 6);
    for result in &replay[..5] {
        assert!(matches!(hear(&mut reader, result), Notice::Matched { .. }));
        assert_eq!(hear(&mut reader, result), Notice::Ignored);
        assert_eq!(
            expired.notice(&serde_json::to_vec(result).unwrap(), 120_020),
            Notice::Ignored
        );
    }
    assert_eq!(hear(&mut reader, &replay[5]), Notice::Ordinary);
    assert_eq!(
        cases["reconnect_after_120_seconds"]["notices"],
        json!([{"replayed":true}])
    );
}

#[test]
fn an_unmatched_or_broken_result_never_closes_a_question() {
    let case = &examples()["answers"][0];
    let mut reader = Answers::default();
    let receipt = sent(&mut reader, case);
    let ok = &case["notices"][2];
    for (field, value) in [
        ("result", Value::Null),
        ("result", json!({})),
        ("request_id", json!("other")),
        ("ended", json!("withdrawn")),
    ] {
        let mut notice = ok.clone();
        notice[field] = value;
        assert_eq!(hear(&mut reader, &notice), Notice::Ignored);
    }
    for field in ["answer_sha256", "counted"] {
        let mut notice = ok.clone();
        notice["result"][field] = json!("0".repeat(64));
        assert_eq!(hear(&mut reader, &notice), Notice::Ignored);
    }
    assert_eq!(
        hear(&mut reader, ok),
        Notice::Matched {
            receipt,
            outcome: Outcome::Counted
        }
    );
}
