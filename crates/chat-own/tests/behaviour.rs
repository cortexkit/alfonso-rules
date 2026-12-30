//! Reconciliation rules and their recorded service answers.

mod support;
#[path = "support/world.rs"]
mod world;

use chat_outbox::{NotRun, Outcome, Shows, State, Stays, TakingBack, Why};
use chat_own::{Call, List, Own, Renamed};
use occipital_chat_list::{Held, calls};
use serde_json::{Value, json};

use support::{Feed, WAITS, answer, chat, id, ids, sent};

fn one(own: &mut Own, list: &impl List, now: i64, operation: &str) -> Call {
    let [call]: [Call; 1] = own.asks(list, now).try_into().expect("exactly one call");
    assert_eq!(call.service, "occipital");
    assert_eq!(call.operation, operation);
    call
}

#[test]
fn a_retry_reads_both_ids_even_if_the_watch_still_has_the_refusal() {
    let mut list = Feed::default();
    list.entries
        .insert(id("old"), Shows::Refused(Default::default()));
    let mut own = Own::new(chat());
    own.read_retry(id("old"), id("new"));
    let first = one(&mut own, &list, 0, "session.chat_read");
    assert_eq!(ids(&first), [id("old"), id("new")]);
    own.is_new_session();
    own.has_ended(first.number, &answer("log", 2, &[], &["old", "new"]), 0);
    assert!(own.list_shows(&list).news.is_empty());
    let again = one(&mut own, &list, 1, "session.chat_read");
    own.has_ended(again.number, &answer("log", 3, &[], &["old", "other"]), 1);
    assert!(own.list_shows(&list).news.is_empty());
    let again = one(&mut own, &list, 1001, "session.chat_read");
    let waiting =
        json!({"id":"new","kind":"person","rev":4,"place":"p","state":"waiting","content":{}});
    own.has_ended(again.number, &answer("log", 4, &[waiting], &["old"]), 1001);
    assert_eq!(
        own.list_shows(&list).news,
        [(id("old"), Shows::NeverSeen), (id("new"), WAITS)]
    );
    assert!(own.list_shows(&list).news.is_empty());
    assert!(own.asks(&list, 1002).is_empty());
}

#[test]
fn an_entry_wins_over_a_read_and_the_old_answer_does_not_return() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    own.outbox_has(&[sent("first")], &[], Some(&list));
    let call = one(&mut own, &list, 0, "session.chat_read");
    own.has_ended(call.number, &answer("log", 1, &[], &["first"]), 0);
    assert_eq!(
        own.list_shows(&list).news,
        [(id("first"), Shows::NeverSeen)]
    );
    list.entries.insert(id("first"), WAITS);
    assert_eq!(own.list_shows(&list).news, [(id("first"), WAITS)]);
    assert!(own.list_shows(&list).news.is_empty());
    list.entries.clear();
    assert!(own.list_shows(&list).news.is_empty());
}

#[test]
fn arrived_by_read_counts_only_at_or_beyond_its_position_in_the_same_log() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    own.outbox_has(&[sent("first")], &[], Some(&list));
    let call = one(&mut own, &list, 0, "session.chat_read");
    let entry = json!({"id":"first","kind":"person","rev":1,"place":"p","content":{}});
    own.has_ended(call.number, &answer("log", 5, &[entry], &[]), 0);
    for behind in [None, Some(("other".into(), 9)), Some(("log".into(), 4))] {
        list.end = behind;
        assert!(own.list_shows(&list).news.is_empty());
    }
    list.end = Some(("log".into(), 6));
    assert_eq!(own.list_shows(&list).news, [(id("first"), Shows::Arrived)]);
    assert!(own.list_shows(&list).news.is_empty());
    own.is_opened();
    let heard = own.list_shows(&list);
    assert_eq!(heard.news, [(id("first"), Shows::Arrived)]);
    assert_eq!(heard.gives_back, Some(true));
}

#[test]
fn only_missing_sent_messages_are_read_at_the_end_once_per_watch_unless_failed() {
    let mut list = Feed {
        end: None,
        ..Feed::default()
    };
    list.entries.insert(id("has-entry"), WAITS);
    list.entries.insert(id("withdrawn"), Shows::TakenBack);
    let mut unsent = sent("unsent");
    unsent.went_to = None;
    let mut moved = sent("at-the-old-chat");
    moved.went_to.as_mut().unwrap().session = "old-chat".into();
    let mut own = Own::new(chat());
    own.outbox_has(
        &[sent("has-entry"), sent("withdrawn"), unsent, moved],
        &[],
        Some(&list),
    );
    assert!(own.asks(&list, 0).is_empty());
    list.end = Feed::default().end;
    let call = one(&mut own, &list, 0, "session.chat_read");
    assert_eq!(ids(&call), [id("at-the-old-chat")]);
    assert!(own.asks(&list, 0).is_empty());
    own.has_ended(call.number, &Outcome::Answered("invalid".into()), 0);
    assert!(own.asks(&list, 999).is_empty());
    let retry = one(&mut own, &list, 1_000, "session.chat_read");
    assert_eq!(ids(&retry), ids(&call));
    own.has_ended(
        retry.number,
        &answer("log", 1, &[], &["at-the-old-chat"]),
        1_000,
    );
    assert!(own.asks(&list, 2_000).is_empty());
    own.is_opened();
    assert_eq!(
        ids(&one(&mut own, &list, 2_000, "session.chat_read")),
        ids(&call)
    );
}

#[test]
fn settled_refused_and_unknown_entries_hide_immediately_and_are_taken_back() {
    let mut list = Feed {
        end: None,
        ..Feed::default()
    };
    list.entries = [
        (id("refused"), Shows::Refused(Default::default())),
        (id("unknown"), Shows::Unknown),
        (id("waiting"), WAITS),
        (id("delivered"), Shows::Arrived),
    ]
    .into();
    let settled: Vec<_> = list
        .entries
        .keys()
        .cloned()
        .chain([id("not-listed")])
        .collect();
    let mut own = Own::new(chat());
    own.outbox_has(&[], &settled, Some(&list));
    assert_eq!(
        own.hidden(Some(&list), true),
        [id("refused"), id("unknown")].into()
    );
    let call = one(&mut own, &list, 0, "session.chat_take_back");
    assert_eq!(ids(&call), [id("refused"), id("unknown")]);
    own.has_ended(
        call.number,
        &Outcome::Answered(r#"{"gone":["refused","unknown"]}"#.into()),
        0,
    );
    assert_eq!(
        own.hidden(Some(&list), true),
        [id("refused"), id("unknown")].into()
    );
    assert!(own.asks(&list, 0).is_empty());
    list.entries.insert(id("refused"), Shows::TakenBack);
    list.entries.remove(&id("unknown"));
    own.list_shows(&list);
    assert!(own.hidden(Some(&list), true).is_empty());
}

#[test]
fn a_refused_cleanup_restores_the_row_and_only_a_new_delete_tries_again() {
    let mut list = Feed::default();
    list.entries.insert(id("first"), Shows::Unknown);
    let mut own = Own::new(chat());
    own.outbox_has(&[], &[id("first")], Some(&list));
    let call = one(&mut own, &list, 0, "session.chat_take_back");
    own.has_ended(
        call.number,
        &Outcome::Answered(r#"{"stays":{"first":"unavailable"}}"#.into()),
        0,
    );
    own.list_shows(&list);
    assert!(own.hidden(Some(&list), true).is_empty());
    assert!(own.asks(&list, 1_000).is_empty());
    own.deletes_other(&id("first"), &list, 1_000);
    assert!(own.hidden(Some(&list), true).contains(&id("first")));
    assert_eq!(
        ids(&one(&mut own, &list, 1_000, "session.chat_take_back")),
        [id("first")]
    );
}

#[test]
fn an_outbox_delete_can_hide_a_wait_before_the_watch_says_it_is_gone() {
    let mut list = Feed::default();
    list.entries.insert(id("first"), WAITS);
    let mut message = sent("first");
    message.taking_back = Some(TakingBack::Delete);
    let mut own = Own::new(chat());
    own.outbox_has(&[message], &[], Some(&list));
    assert!(own.hidden(Some(&list), true).is_empty());
    own.outbox_has(&[], &[id("first")], Some(&list));
    assert_eq!(own.hidden(Some(&list), true), [id("first")].into());
    assert!(own.asks(&list, 0).is_empty());
    list.entries.insert(id("first"), Shows::Arrived);
    assert!(own.hidden(Some(&list), true).is_empty());
}

#[test]
fn a_kept_copy_hides_settled_waits_but_not_delivered_messages() {
    let list = Feed {
        entries: [
            (id("settled-wait"), WAITS),
            (id("not-settled"), WAITS),
            (id("arrived"), Shows::Arrived),
        ]
        .into(),
        ..Feed::default()
    };
    let mut own = Own::new(chat());
    own.outbox_has(&[], &[id("settled-wait"), id("arrived")], Some(&list));
    assert_eq!(own.hidden(Some(&list), false), [id("settled-wait")].into());
    assert!(own.hidden(Some(&list), true).is_empty());
}

#[test]
fn stopped_words_without_an_entry_are_still_here_until_an_entry_comes() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let mut stopped = sent("first");
    stopped.state = State::Stopped {
        why: Why::TakenBack,
        code: None,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    own.outbox_has(&[stopped.clone()], &[], Some(&list));
    assert!(own.without_entry(&stopped.id));
    list.entries.insert(stopped.id.clone(), WAITS);
    own.list_shows(&list);
    assert!(!own.without_entry(&stopped.id));
    list.entries.insert(stopped.id.clone(), Shows::TakenBack);
    own.list_shows(&list);
    assert!(own.without_entry(&stopped.id));
    own.outbox_has(&[], &[stopped.id.clone()], Some(&list));
    assert!(!own.without_entry(&stopped.id));
}

#[test]
fn a_message_that_goes_again_keeps_the_name_of_its_row_until_an_entry_comes() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let mut message = sent("first");
    message.state = State::Stopped {
        why: Why::NotChecked,
        code: None,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    own.outbox_has(&[message.clone()], &[], Some(&list));
    assert!(own.without_entry(&message.id));
    // "Send again" under the same id. The list can still refuse to draw this name.
    message.state = State::OnItsWay;
    own.outbox_has(&[message.clone()], &[], Some(&list));
    own.list_shows(&list);
    assert!(own.without_entry(&message.id));
    list.entries.insert(message.id.clone(), WAITS);
    own.list_shows(&list);
    assert!(!own.without_entry(&message.id));
}

#[test]
fn an_unknown_list_says_nothing_about_entries() {
    let list = Feed::default();
    let mut own = Own::new(chat());
    let mut stopped = sent("first");
    stopped.state = State::Stopped {
        why: Why::NotChecked,
        code: None,
        since: 0,
        causes: None,
        account_reset_at_ms: None,
    };
    own.outbox_has(&[stopped.clone()], &[], None::<&Feed>);
    assert!(!own.without_entry(&stopped.id));
    own.outbox_has(&[stopped.clone()], &[], Some(&list));
    own.outbox_has(&[stopped.clone()], &[], None::<&Feed>);
    assert!(own.without_entry(&stopped.id));
}

#[test]
fn failure_doubles_the_pause_to_a_minute_and_opening_or_a_session_resets_it() {
    let list = Feed::default();
    let mut own = Own::new(chat());
    own.outbox_has(&[sent("first")], &[], Some(&list));
    let mut now = 0;
    for pause in [1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 60_000, 60_000] {
        let call = one(&mut own, &list, now, "session.chat_read");
        own.has_ended(call.number, &Outcome::Unknown, now);
        now += pause;
        assert_eq!(own.wake_at(), Some(now));
        assert!(own.asks(&list, now - 1).is_empty());
        assert!(!own.tick(now));
        assert_eq!(own.wake_at(), None);
    }
    for reset in [Own::is_opened, Own::is_new_session] {
        let call = one(&mut own, &list, now, "session.chat_read");
        own.has_ended(call.number, &Outcome::Unknown, now);
        assert!(own.wake_at().unwrap() > now + 1_000);
        reset(&mut own);
        let call = one(&mut own, &list, now, "session.chat_read");
        own.has_ended(call.number, &Outcome::Unknown, now);
        now += 1_000;
        assert_eq!(own.wake_at(), Some(now));
    }
}

#[test]
fn a_call_never_names_more_than_one_hundred_ids_in_either_lane() {
    let mut list = Feed::default();
    let messages: Vec<_> = (0..103).map(|i| sent(&format!("own-{i:03}"))).collect();
    let mut settled = Vec::new();
    let mut own = Own::new(chat());
    for i in 0..103 {
        let other = id(&format!("other-{i:03}"));
        list.entries.insert(other.clone(), WAITS);
        own.deletes_other(&other, &list, 0);
        let old = id(&format!("old-{i:03}"));
        list.entries.insert(old.clone(), Shows::Unknown);
        settled.push(old);
    }
    own.outbox_has(&messages, &settled, Some(&list));
    let calls = own.asks(&list, 0);
    assert_eq!(calls.len(), 2);
    assert!(
        calls
            .iter()
            .all(|call| call.operation == "session.chat_take_back" && ids(call).len() == 100)
    );
    assert_ne!(calls[0].number, calls[1].number);
    assert!(own.asks(&list, 0).is_empty());
    for call in &calls {
        let gone: Vec<_> = ids(call).iter().map(ToString::to_string).collect();
        own.has_ended(
            call.number,
            &Outcome::Answered(json!({"gone": gone}).to_string()),
            0,
        );
    }
    let calls = own.asks(&list, 0);
    assert_eq!(calls.len(), 2);
    for call in &calls {
        let gone: Vec<_> = ids(call).iter().map(ToString::to_string).collect();
        assert_eq!(gone.len(), 3);
        own.has_ended(
            call.number,
            &Outcome::Answered(json!({"gone": gone}).to_string()),
            0,
        );
    }
    let read = one(&mut own, &list, 0, "session.chat_read");
    let all: Vec<_> = messages.iter().map(|message| message.id.clone()).collect();
    assert_eq!(ids(&read), all[..100]);
    own.has_ended(read.number, &answer("log", 1, &[], &[]), 0);
    assert_eq!(
        ids(&one(&mut own, &list, 0, "session.chat_read")),
        all[100..]
    );
}

#[test]
fn other_devices_keep_the_others_offers_wishes_and_timers() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let other = id("other");
    list.entries.insert(other.clone(), WAITS);
    assert!(!own.deletes(Some(&list), false).is_offered);
    assert!(own.deletes(Some(&list), true).is_offered);
    assert_eq!(own.list_shows(&list).gives_back, Some(true));
    own.deletes_other(&other, &list, 0);
    assert_eq!(
        own.deletes(Some(&list), true).wanted,
        [(other.clone(), None)].into()
    );
    assert!(own.hidden(Some(&list), true).is_empty());
    let call = one(&mut own, &list, 0, "session.chat_take_back");
    own.has_ended(call.number, &Outcome::DidNotRun(NotRun::NotOffered), 0);
    let deletes = own.deletes(Some(&list), true);
    assert!(!deletes.is_offered);
    assert_eq!(
        deletes.wanted,
        [(other.clone(), Some(Stays::CannotBe))].into()
    );
    assert_eq!(own.list_shows(&list).gives_back, None);
    assert!(!own.deletes(Some(&list), true).is_offered);
    own.is_opened();
    own.list_shows(&list);
    assert!(own.deletes(Some(&list), true).is_offered);
    own.deletes_other(&other, &list, 0);
    let call = one(&mut own, &list, 0, "session.chat_take_back");
    own.has_ended(call.number, &Outcome::DidNotRun(NotRun::NotReady), 0);
    assert_eq!(own.wake_at(), Some(5_000));
    assert!(!own.tick(5_000));
    assert!(own.tick(30_000));
    assert_eq!(
        own.deletes(Some(&list), true).wanted,
        [(other.clone(), Some(Stays::StillWaits))].into()
    );
    list.entries.insert(other, Shows::Arrived);
    own.list_shows(&list);
    assert!(own.deletes(Some(&list), true).wanted.is_empty());
}

#[test]
fn a_listed_retry_observes_the_original_without_taking_it_back() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let old = id("another-phone");
    own.set_retry_pairs([(old.clone(), id("next"))].into());
    list.entries.insert(old.clone(), Shows::Unknown);
    assert_eq!(own.list_shows(&list).news, [(old.clone(), Shows::Unknown)]);
    own.outbox_has(&[], &[], Some(&list));
    assert!(own.list_shows(&list).news.is_empty());
    own.deletes_other(&old, &list, 0);
    assert!(own.hidden(Some(&list), true).is_empty());
    assert!(own.asks(&list, 0).is_empty());
    list.entries.insert(old.clone(), Shows::Arrived);
    assert_eq!(own.list_shows(&list).news, [(old.clone(), Shows::Arrived)]);
    own.set_retry_pairs(Default::default());
    list.entries.insert(old.clone(), Shows::Unknown);
    assert!(own.list_shows(&list).news.is_empty());
    own.deletes_other(&old, &list, 1);
    one(&mut own, &list, 1, "session.chat_take_back");
}

#[test]
fn the_watch_can_show_the_replacement_while_the_outbox_keeps_the_original() {
    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let old = id("first");
    let new = id("second");
    list.entries
        .insert(old.clone(), Shows::Refused(Default::default()));
    own.outbox_has(&[sent("first")], &[], Some(&list));
    own.set_retry_pairs([(old.clone(), new.clone())].into());
    assert_eq!(own.list_shows(&list).news.len(), 1);
    assert_eq!(own.shown_under(&old), None);
    list.entries.insert(new.clone(), WAITS);
    assert!(own.list_shows(&list).news.is_empty());
    assert_eq!(own.shown_under(&old), Some(&new));
    assert_eq!(own.hidden(Some(&list), true), [old.clone()].into());
    own.deletes_other(&new, &list, 0);
    assert!(own.asks(&list, 0).is_empty());
    list.entries.insert(old.clone(), Shows::TakenBack);
    assert_eq!(
        own.list_shows(&list).news,
        [(old.clone(), Shows::TakenBack)]
    );
    assert_eq!(own.shown_under(&old), Some(&new));
    assert!(!own.without_entry(&old));
    own.set_retry_pairs(Default::default());
    assert_eq!(own.shown_under(&old), None);
}

#[test]
fn a_new_message_id_keeps_its_row_but_a_failed_takeover_does_not_settle_it() {
    let mut list = Feed::default();
    let original = sent("original");
    let mut renamed = original.clone();
    renamed.id = id("new");
    list.entries.insert(original.id.clone(), Shows::Unknown);
    let mut own = Own::new(chat());
    own.outbox_has(std::slice::from_ref(&original), &[], Some(&list));
    let moved = own.outbox_has(&[renamed], std::slice::from_ref(&original.id), Some(&list));
    assert_eq!(
        moved,
        [Renamed {
            from: original.id.clone(),
            to: id("new")
        }]
    );
    assert!(own.hidden(Some(&list), true).contains(&original.id));

    let mut own = Own::new(chat());
    let mut takeover = original;
    takeover.taking_back = Some(TakingBack::Edit);
    own.outbox_has(&[takeover], &[], Some(&list));
    assert!(own.outbox_has(&[], &[], Some(&list)).is_empty());
    assert!(own.hidden(Some(&list), true).is_empty());
    assert!(own.asks(&list, 0).is_empty());
}

#[test]
fn a_late_end_from_an_old_session_does_not_end_the_new_call() {
    let list = Feed::default();
    let mut own = Own::new(chat());
    own.outbox_has(&[sent("first")], &[], Some(&list));
    let old = one(&mut own, &list, 0, "session.chat_read");
    own.is_new_session();
    let new = one(&mut own, &list, 0, "session.chat_read");
    own.has_ended(old.number, &answer("log", 1, &[], &["first"]), 0);
    assert!(own.list_shows(&list).news.is_empty());
    assert!(own.asks(&list, 0).is_empty());
    own.has_ended(new.number, &answer("log", 1, &[], &["first"]), 0);
    assert_eq!(
        own.list_shows(&list).news,
        [(id("first"), Shows::NeverSeen)]
    );
}

#[test]
fn a_recorded_read_reports_delivery_and_the_shared_list_knows_that_entry() {
    let body = include_str!("../../alfonso-chat/fixtures/chat-list-account-wait-v1/delivered.json");
    let answer = calls::answer(body.as_bytes()).unwrap();
    let mut held = Held::default();
    held.opened(&answer);
    let name = id("c-1");
    assert_eq!(held.shows(&name), Some(Shows::Arrived));
    assert_eq!(held.end(), Some((answer.log.as_str(), answer.as_of)));
    let mut own = Own::new(chat());
    let mut list = Feed {
        end: Some((answer.log, answer.as_of - 1)),
        ..Feed::default()
    };
    own.outbox_has(&[sent(name.as_str())], &[], Some(&list));
    let call = one(&mut own, &list, 0, "session.chat_read");
    let params: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(
        params,
        json!({"harness": chat().harness, "session": chat().session, "ids":[name.as_str()]})
    );
    own.has_ended(call.number, &Outcome::Answered(body.into()), 0);
    assert!(own.list_shows(&list).news.is_empty());
    list.end.as_mut().unwrap().1 += 1;
    assert_eq!(own.list_shows(&list).news, [(name, Shows::Arrived)]);
}

#[test]
fn recorded_take_backs_settle_each_id_for_cleanup_and_for_other_devices() {
    macro_rules! outbox_answer {
        ($file:literal) => {
            include_str!(concat!(
                "../../chat-outbox/fixtures/phone-chat-take-back-v1/",
                $file,
                ".json"
            ))
        };
    }
    macro_rules! chat_answer {
        ($file:literal) => {
            include_str!(concat!(
                "../../alfonso-chat/fixtures/phone-chat-take-back-v2/",
                $file,
                ".json"
            ))
        };
    }
    for (name, stays, bodies) in [
        (
            "c-1",
            None,
            [outbox_answer!("02-gone"), chat_answer!("03-asked-again")],
        ),
        (
            "c-2",
            Some(Stays::StillWaits),
            [
                outbox_answer!("05-unavailable"),
                chat_answer!("05-unavailable"),
            ],
        ),
        (
            "c-2",
            Some(Stays::CannotBe),
            [
                outbox_answer!("06-unsupported"),
                chat_answer!("06-unsupported"),
            ],
        ),
        (
            "c-2",
            Some(Stays::HasArrived),
            [outbox_answer!("08-delivered"), chat_answer!("08-delivered")],
        ),
    ] {
        let name = id(name);
        let mut list = Feed::default();
        let mut own = Own::new(chat());
        list.entries.insert(name.clone(), Shows::Unknown);
        own.outbox_has(&[], std::slice::from_ref(&name), Some(&list));
        let call = one(&mut own, &list, 0, "session.chat_take_back");
        own.has_ended(call.number, &Outcome::Answered(bodies[0].into()), 0);
        assert_eq!(
            own.hidden(Some(&list), true).contains(&name),
            stays.is_none()
        );
        assert!(own.asks(&list, 1_000).is_empty());

        let mut own = Own::new(chat());
        list.entries.insert(name.clone(), WAITS);
        own.deletes_other(&name, &list, 0);
        let call = one(&mut own, &list, 0, "session.chat_take_back");
        own.has_ended(call.number, &Outcome::Answered(bodies[1].into()), 0);
        assert_eq!(
            own.deletes(Some(&list), true).wanted.get(&name).copied(),
            stays.map(Some)
        );
        assert_eq!(
            own.hidden(Some(&list), true).contains(&name),
            stays.is_none()
        );
    }

    let mut list = Feed::default();
    let mut own = Own::new(chat());
    let name = id("c-2");
    list.entries.insert(name.clone(), Shows::Unknown);
    own.outbox_has(&[], std::slice::from_ref(&name), Some(&list));
    let call = one(&mut own, &list, 0, "session.chat_take_back");
    own.has_ended(
        call.number,
        &Outcome::Answered(outbox_answer!("07-unknown").into()),
        0,
    );
    assert!(own.hidden(Some(&list), true).contains(&name));
    assert!(own.asks(&list, 999).is_empty());
    assert_eq!(
        ids(&one(&mut own, &list, 1_000, "session.chat_take_back")),
        [name]
    );
}
