use super::*;

#[test]
#[should_panic(expected = "the requested wake recording exists and is readable")]
fn a_missing_wake_recording_fails_the_test() {
    sample("missing-wake-recording.json");
}

#[test]
fn wake_records_decode_the_pinned_reply() {
    let records = decode(&sample("02-wake-records.json")).unwrap();
    assert_eq!(records.len(), 3);
    assert!(!records.contains_key("msg_4"));
    assert!(!records.contains_key("msg_5"));
    let items = &records["msg_1"].items;
    assert_eq!(items.len(), 7);
    assert_eq!(
        items[0].refs,
        WakeRefs::PeerMessage {
            id: "pm_0123456789abcdef".into()
        }
    );
    assert_eq!(
        items[1].refs,
        WakeRefs::RoomPost {
            room: "rm_example".into(),
            first_seq: 40,
            last_seq: 44
        }
    );
    assert_eq!(
        items[2].refs,
        WakeRefs::WorkerQuestion {
            ask: "ask_example".into(),
            task: "bg_example".into()
        }
    );
    assert_eq!(
        items[3].refs,
        WakeRefs::WorkResult {
            task: "bg_example".into(),
            run: Some("run_example".into()),
            item: Some("wi_example".into())
        }
    );
    assert_eq!(
        items[4].refs,
        WakeRefs::SidekickAnswer {
            id: "sk_example".into()
        }
    );
    assert_eq!(
        items[5].refs,
        WakeRefs::ApprovalCard {
            id: "acc_example".into()
        }
    );
    assert_eq!(
        items[6].refs,
        WakeRefs::Notice {
            family: "consult_result".into(),
            title: "Design review finished".into()
        }
    );
    assert_eq!(items[0].at, 1793599990000);
    assert_eq!(
        items[0].from.as_ref().unwrap().agent_id,
        "agent_7b6a5f4e3d2c1b0a"
    );
    assert_eq!(
        items[0].to.as_ref().unwrap().display_name.as_deref(),
        Some("Example head")
    );
    assert_eq!(records["msg_3"].omitted_items, Some(38));
    assert_eq!(records["msg_6"].items.len(), 1);
    assert_eq!(
        records["msg_6"].items[0].refs,
        WakeRefs::SidekickAnswer {
            id: "sk_moved".into()
        }
    );
    let encoded = serde_json::to_vec(&json!({"result":{"messages": records}})).unwrap();
    assert_eq!(decode(&encoded).unwrap(), records);
}

/// The person's answers to asks (`phone-reader-wake-ask-answer-v1`):
/// a default that applied, the person's own words, a form, and a form's
/// second round. One that can't be read is kept as an unfamiliar kind,
/// beside the answers that can.
#[test]
fn ask_answers_read_and_an_unreadable_one_stays_beside_them() {
    let body = std::fs::read(format!(
        "{}/fixtures/phone-reader-wake-ask-answer-v1/02-wake-records.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let records = decode(&body).unwrap();
    let refs: Vec<_> = records["msg_1"].items.iter().map(|i| &i.refs).collect();
    assert_eq!(
        refs,
        [
            &WakeRefs::AskAnswer {
                ask: "ask_review".into(),
                question: "Should the optional review run?".into(),
                answer: Answer::Option("Skip the optional review".into()),
                by_person: false,
                round: None,
            },
            &WakeRefs::AskAnswer {
                ask: "ask_heading".into(),
                question: "What heading should the report use?".into(),
                answer: Answer::Text("June highlights".into()),
                by_person: true,
                round: None,
            },
            &WakeRefs::AskAnswer {
                ask: "ask_preferences".into(),
                question: "Report preferences".into(),
                answer: Answer::Form {
                    answered: 1,
                    total: 2
                },
                by_person: true,
                round: None,
            },
            &WakeRefs::AskAnswer {
                ask: "ask_preferences".into(),
                question: "Report preferences".into(),
                answer: Answer::Form {
                    answered: 2,
                    total: 2
                },
                by_person: true,
                round: Some(2),
            },
        ]
    );
    // What the app saves reads back the same.
    let encoded = serde_json::to_vec(&json!({"result":{"messages": records}})).unwrap();
    assert_eq!(decode(&encoded).unwrap(), records);
    let value: Value = serde_json::from_slice(&body).unwrap();
    for (key, bad) in [
        ("by", json!("robot")),
        ("ask", json!("review")),
        ("question", json!(" ")),
        ("answer", json!({"option": "A", "text": "B"})),
    ] {
        let mut broken = value.clone();
        broken["result"]["messages"]["msg_1"]["items"][1]["refs"][key] = bad;
        let read = decode(&serde_json::to_vec(&broken).unwrap()).unwrap();
        let items = &read["msg_1"].items;
        assert!(
            matches!(&items[1].refs, WakeRefs::Unknown { kind, .. } if kind == "ask_answer"),
            "{key}: an unreadable answer drew as one"
        );
        assert!(
            matches!(items[2].refs, WakeRefs::AskAnswer { .. }),
            "{key}: its neighbour was lost"
        );
    }
}

/// One wake record this app can't read is left out, so its message
/// keeps its plain row, and the reply's other records still draw.
#[test]
fn an_unreadable_wake_record_leaves_only_itself_out() {
    let mut value: Value = serde_json::from_slice(&sample("02-wake-records.json")).unwrap();
    value["result"]["messages"]["msg_3"]["items"] = json!("not a list");
    let records = decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(!records.contains_key("msg_3"));
    assert_eq!(records["msg_1"].items.len(), 7);
}

#[test]
fn wake_unknown_kind_keeps_raw_refs_and_siblings() {
    let mut value: Value = serde_json::from_slice(&sample("02-wake-records.json")).unwrap();
    value["result"]["messages"]["msg_1"]["items"][0]["kind"] = json!("future_kind");
    let records = decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(records["msg_1"].items.len(), 7);
    assert_eq!(
        records["msg_1"].items[0].refs,
        WakeRefs::Unknown {
            kind: "future_kind".into(),
            refs: json!({"id":"pm_0123456789abcdef"})
        }
    );
    assert!(matches!(
        records["msg_1"].items[1].refs,
        WakeRefs::RoomPost { .. }
    ));
    assert_eq!(records.len(), 3);
    assert_eq!(
        decode(&serde_json::to_vec(&json!({"result":{"messages":records}})).unwrap()).unwrap(),
        records
    );
}

#[test]
fn wake_riding_notice_keeps_its_record() {
    let calls = super::super::notices::decode(&sample("03-notices-riding-wake.json")).unwrap();
    let record = calls["ck_one"][0].wake.as_ref().unwrap();
    assert_eq!(record.items.len(), 1);
    assert_eq!(
        record.items[0].refs,
        WakeRefs::WorkResult {
            task: "bg_example".into(),
            run: None,
            item: None
        }
    );
}
