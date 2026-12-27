use super::*;
use crate::{notices, wake};

fn pinned(index: usize) -> WakeItem {
    let records = wake::decode(&wake::sample("02-wake-records.json")).unwrap();
    records["msg_1"].items[index].clone()
}

#[test]
fn a_peer_message_opens_at_its_message_id() {
    let dest = opens(&pinned(0), None);
    assert_eq!(
        dest,
        Opens::Conversation {
            from: "agent_7b6a5f4e3d2c1b0a".into(),
            to: "agent_0a1b2c3d4e5f6a7b".into(),
            message: "pm_0123456789abcdef".into()
        }
    );
    assert_eq!(
        dest.spoken_label(Some("Abel"), None, crate::Language::English),
        "Open the conversation with Abel"
    );
}

#[test]
fn a_sent_message_names_its_recipient_and_its_id_from_the_send_reply() {
    assert_eq!(
        sent_message_id("queued pmid=pm_0123456789abcdef"),
        Some("pm_0123456789abcdef")
    );
    assert_eq!(
        sent_message_id("queued pmid=pm_0123456789abcdef (the peer is busy)"),
        Some("pm_0123456789abcdef")
    );
    // A reply worded another way, or one that names no message, gives none.
    assert_eq!(sent_message_id("The message was sent."), None);
    assert_eq!(sent_message_id("queued pmid="), None);
    assert_eq!(sent_message_id("queued pmid=pm_"), None);
    assert_eq!(sent_message_id("queued pmid=42"), None);

    let sent = Opens::Sent {
        to: Some("Abel".into()),
        message: None,
    };
    // The card is the sender's own, so its label names the recipient.
    assert_eq!(
        sent.spoken_label(Some("Clio"), None, crate::Language::English),
        "Open the conversation with Abel"
    );
    let unknown = Opens::Sent {
        to: None,
        message: None,
    };
    assert_eq!(
        unknown.spoken_label(None, None, crate::Language::English),
        "Open the conversation"
    );
}

#[test]
fn a_message_without_either_party_opens_its_words() {
    let mut peer = pinned(0);
    peer.to = None;
    assert_eq!(opens(&peer, None), Opens::Words);
    let mut peer = pinned(0);
    peer.from = None;
    assert_eq!(opens(&peer, None), Opens::Words);
}

#[test]
fn a_fold_of_posts_opens_at_the_first_post() {
    let dest = opens(&pinned(1), None);
    assert_eq!(
        dest,
        Opens::Room {
            room: "rm_example".into(),
            seq: 40
        }
    );
    assert_eq!(
        dest.spoken_label(None, Some("#builds"), crate::Language::English),
        "Open #builds at post 40"
    );
}

#[test]
fn a_workers_question_opens_work_by_execution() {
    assert_eq!(
        opens(&pinned(2), None),
        Opens::Work {
            item: None,
            task: Some("bg_example".into())
        }
    );
}

#[test]
fn delivered_work_keeps_both_work_references() {
    let dest = opens(&pinned(3), None);
    assert_eq!(
        dest,
        Opens::Work {
            item: Some("wi_example".into()),
            task: Some("bg_example".into())
        }
    );
    assert_eq!(
        dest.spoken_label(None, None, crate::Language::English),
        "Open the worker’s window"
    );

    let calls = notices::decode(&wake::sample("03-notices-riding-wake.json")).unwrap();
    let riding = calls["ck_one"][0].wake.as_ref().unwrap();
    assert_eq!(
        opens(&riding.items[0], None),
        Opens::Work {
            item: None,
            task: Some("bg_example".into())
        }
    );
}

#[test]
fn a_sidekick_answer_keeps_the_request_id() {
    assert_eq!(
        opens(&pinned(4), None),
        Opens::Sidekick {
            id: "sk_example".into()
        }
    );
}

#[test]
fn an_approval_keeps_the_card_id() {
    assert_eq!(
        opens(&pinned(5), None),
        Opens::Approval {
            id: "acc_example".into()
        }
    );
}

#[test]
fn a_notice_or_digest_opens_its_words() {
    assert_eq!(opens(&pinned(6), None), Opens::Words);
    let mut digest = pinned(6);
    digest.refs = WakeRefs::Notice {
        family: "flow_digest".into(),
        title: "Daily review".into(),
    };
    assert_eq!(opens(&digest, None), Opens::Words);
    assert_eq!(
        Opens::Words.spoken_label(None, None, crate::Language::English),
        "Read the notice"
    );
}

#[test]
fn an_ask_answer_keeps_the_ask_id_from_a_default_or_a_person() {
    let records = wake::decode(include_bytes!(
        "../../../fixtures/phone-reader-wake-ask-answer-v1/02-wake-records.json"
    ))
    .unwrap();
    let items = &records["msg_1"].items;
    for (i, id) in [
        "ask_review",
        "ask_heading",
        "ask_preferences",
        "ask_preferences",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(opens(&items[i], None), Opens::Ask { id: id.into() });
    }
}

#[test]
fn an_unfamiliar_kind_opens_its_words() {
    let mut value: serde_json::Value = serde_json::to_value(pinned(0)).unwrap();
    value["kind"] = "kind_added_later".into();
    let item = serde_json::from_value(value).unwrap();
    assert_eq!(opens(&item, None), Opens::Words);
}

#[test]
fn an_ended_command_opens_the_record_for_its_task() {
    let bytes =
        include_bytes!("../../../fixtures/phone-reader-wake-notice-record-v2/02-wake-records.json");
    let item = &wake::decode(bytes).unwrap()["msg_2"].items[0];
    let notices = wake::decode_notices(bytes).unwrap();
    assert_eq!(
        opens(item, Some(&notices["msg_2"])),
        Opens::Command {
            task: "bash-0123456789abcdef".into()
        }
    );
    assert_eq!(opens(item, None), Opens::Words);
    let mut other = notices["msg_2"].clone();
    other.sender = "another-module".into();
    assert_eq!(opens_notice(&other), Opens::Words);
}

#[test]
fn a_running_command_opens_the_record_for_its_task() {
    let calls = notices::decode(include_bytes!(
        "../../../fixtures/phone-reader-notice-records-aft-v6/03-notices-riding.json"
    ))
    .unwrap();
    let record = calls["ck_one"][0].notice_record.as_ref().unwrap();
    assert_eq!(
        opens_notice(record),
        Opens::Command {
            task: "bash-0123456789abcdef".into()
        }
    );
}

#[test]
fn a_watch_opens_the_record_for_the_task_it_watched() {
    let bytes =
        include_bytes!("../../../fixtures/phone-reader-wake-notice-record-v2/02-wake-records.json");
    let records = wake::decode(bytes).unwrap();
    let notices = wake::decode_notices(bytes).unwrap();
    assert_eq!(
        opens(&records["msg_5"].items[0], Some(&notices["msg_5"])),
        Opens::Command {
            task: "bash-4123456789abcdef".into()
        }
    );
}
