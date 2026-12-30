//! Deleting the history of one computer.

use crate::support::*;

/// Two computers with an entry each, and the yes to deleting the first one.
fn confirmed(written: &[Written]) -> (Phone, CallId) {
    let mut phone = Phone::opened(2);
    phone.is_answered(written);
    let can: Vec<_> = (phone.page().can_delete.iter().map(|one| one.key.clone())).collect();
    assert_eq!(can, [key(0), key(1)]);
    phone.history.press_delete(&key(0));
    let question = phone.history.question().expect("a question").clone();
    assert_eq!(question.computer.name.as_ref(), "studio");
    assert!(phone.history.confirm(question.id));
    assert_eq!(state(&phone), Some(Deleting::Verifying));
    let id = is_checked(&mut phone);
    (phone, id)
}

/// The phone has checked that it's the person, and the delete goes out.
fn is_checked(phone: &mut Phone) -> CallId {
    let orders = phone.history.orders();
    let [Order::Check { id, computer }] = &orders[..] else {
        panic!("one check and no delete yet: {orders:?}");
    };
    assert_eq!(computer.key, key(0));
    phone.history.checked(*id, Checked::Verified, phone.now);
    let orders = phone.history.orders();
    let [
        Order::Delete {
            id,
            computer,
            params,
            until,
        },
    ] = &orders[..]
    else {
        panic!("one delete: {orders:?}");
    };
    assert_eq!(computer, &key(0));
    assert_eq!(params, r#"{"userPresence":"verified"}"#);
    assert_eq!(*until, phone.now + 10_000);
    *id
}

fn two() -> [Written; 2] {
    [
        Written::at(0, [NOON - 9, NOON - 5]),
        Written::at(1, [NOON - 7]),
    ]
}

fn state(phone: &Phone) -> Option<Deleting> {
    phone.page().deletions.first().map(|one| one.state.clone())
}

/// What remains after a delete at this moment.
fn remains(at: Millis) -> Written {
    let one = json!({"kind": "history_deleted", "summary": "History deleted", "subject": null, "choice": null});
    Written {
        entries: vec![with(entry("0-2", at), one)],
    }
}

#[test]
fn a_yes_goes_out_once_and_one_entry_remains() {
    let mut written = two();
    let (mut phone, call) = confirmed(&written);
    assert_eq!(state(&phone), Some(Deleting::Sending));
    let is_over = |phone: &Phone| phone.page().deletions[0].is_over;
    assert!(!is_over(&phone));
    phone.history.put_away(&key(0));
    assert_eq!(state(&phone), Some(Deleting::Sending));
    let can: Vec<_> = (phone.page().can_delete.iter().map(|one| one.key.clone())).collect();
    assert_eq!(can, [key(1)], "not while one is under way");
    phone.history.press_delete(&key(0));
    assert_eq!(phone.history.question(), None);
    assert_eq!(phone.ids().len(), 3, "nothing has gone yet");

    let row = phone.page().rows[0].key.clone();
    assert!(phone.history.open_answer(&row));
    // A reading from before the delete is still under way.
    phone.history.refresh(phone.now);
    let old = phone.asks();
    let before = written[0].answer(&old[0].params, 50, NOON);
    written[0] = remains(NOON + 60_000);
    assert_eq!(
        phone
            .history
            .ended(call, End::Answer(br#"{"deleted": 2}"#), phone.now),
        None
    );
    assert_eq!(phone.ids(), ["1-0"]);
    assert_eq!(phone.history.answer(), None);
    phone.hears(&old[0], &before);
    phone.hears(&old[1], &written[1].answer(&old[1].params, 50, NOON));
    assert_eq!(
        phone.ids(),
        ["1-0"],
        "what was read before doesn't come back"
    );
    phone.is_answered(&written);
    assert_eq!(phone.ids(), ["0-2", "1-0"]);
    assert_eq!(phone.page().rows[0].what, What::HistoryDeleted);
    assert_eq!(
        (state(&phone), phone.named().len()),
        (Some(Deleting::Done), 0)
    );
    assert!(is_over(&phone));
    phone.history.put_away(&key(0));
    assert_eq!(state(&phone), None);
    // An end that comes twice changes nothing.
    assert_eq!(phone.history.ended(call, End::NotKnown, phone.now), None);
    assert_eq!((state(&phone), phone.asks().len()), (None, 0));
}

#[test]
fn a_no_deletes_nothing() {
    let written = two();
    for (end, expected) in [
        (End::NotSent, Deleting::NotReached),
        (
            End::Refused("elicitation_presence_required", None),
            Deleting::NotVerified,
        ),
        (
            End::Refused("too_busy", None),
            Deleting::Refused {
                code: Some("too_busy".into()),
                why: None,
            },
        ),
        (
            End::Refused("Zoe’s secret", None),
            Deleting::Refused {
                code: None,
                why: None,
            },
        ),
    ] {
        let (mut phone, call) = confirmed(&written);
        assert_eq!(phone.history.ended(call, end, phone.now), None);
        assert_eq!(state(&phone), Some(expected));
        assert_eq!((phone.ids().len(), phone.asks().len()), (3, 0));
        // The person may try again, and that's another yes.
        phone.history.press_delete(&key(0));
        let question = phone.history.question().unwrap().id;
        assert!(phone.history.confirm(question));
        assert_eq!(state(&phone), Some(Deleting::Verifying));
    }
}

#[test]
fn nothing_goes_out_without_the_check() {
    let asked = || {
        let mut phone = Phone::opened(1);
        phone.is_answered(&two());
        phone.history.press_delete(&key(0));
        let question = phone.history.question().unwrap().id;
        assert!(phone.history.confirm(question));
        let Order::Check { id, .. } = phone.history.orders().remove(0) else {
            panic!("a check");
        };
        (phone, id)
    };
    let no_lock = NoCheck::NoScreenLock;
    for (end, expected) in [
        (Checked::Cancelled, Deleting::NotVerified),
        (Checked::NotPossible(no_lock), Deleting::NoCheck(no_lock)),
    ] {
        let (mut phone, id) = asked();
        phone.history.checked(id, end, phone.now);
        assert_eq!(state(&phone), Some(expected));
        // Its end counts once.
        phone.history.checked(id, Checked::Verified, phone.now);
        assert_eq!((phone.asks().len(), phone.ids().len()), (0, 2));
    }
    // The page is closed, or the computer unpaired, while the phone asks.
    let (mut phone, id) = asked();
    phone.history.close();
    phone.history.checked(id, Checked::Verified, phone.now);
    assert_eq!(phone.asks().len(), 0);
    let (mut phone, id) = asked();
    phone.history.set_computers(Vec::new(), phone.now);
    phone.history.checked(id, Checked::Verified, phone.now);
    assert_eq!(phone.asks().len(), 0);
}

#[test]
fn after_a_lost_answer_the_list_decides() {
    // The person looks at the answers of Marble alone, where the entry that a delete leaves wouldn't stand.
    let mut written = two();
    let (mut phone, call) = confirmed(&written);
    phone.history.choose_fonso(Some("marble".into()), phone.now);
    phone.is_answered(&written);
    phone.history.ended(call, End::NotKnown, phone.now);
    assert_eq!(state(&phone), Some(Deleting::Checking));
    let asks = phone.asks();
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].params, r#"{"limit":50,"answered_by":"person"}"#);
    written[0] = remains(NOON + 1);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON + 2));
    assert_eq!(state(&phone), Some(Deleting::Done));

    let written = two();
    let (mut phone, call) = confirmed(&written);
    let unexpected = phone.history.ended(call, End::Answer(b"{}"), phone.now);
    assert!(
        unexpected.is_some(),
        "it doesn't say that something was deleted"
    );
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(
        (state(&phone), phone.ids().len()),
        (Some(Deleting::StillThere), 3)
    );
    assert_eq!(
        phone.asks().len(),
        0,
        "and it never goes out again by itself"
    );
}

/// Somebody deletes the history on another device while the person has the page open, and then the person does, too. Only what is
/// newer than the yes counts, although the phone has read neither.
#[test]
fn a_delete_from_before_the_yes_is_no_proof() {
    let mut written = two();
    let mut phone = Phone::opened(1);
    phone.is_answered(&written);
    written[0] = remains(NOON + 59_000);
    written[0].entries.push(entry("0-3", NOON + 59_500));
    phone.waits(60_000);
    phone.history.press_delete(&key(0));
    let question = phone.history.question().unwrap().id;
    assert!(phone.history.confirm(question));
    let id = is_checked(&mut phone);
    phone.history.ended(id, End::NotKnown, phone.now);
    phone.is_answered(&written);
    assert_eq!(state(&phone), Some(Deleting::StillThere));
}

/// The entry of a delete from last week says nothing about the one of today.
#[test]
fn an_older_delete_is_no_proof() {
    let written = [remains(NOON - 1), Written::default()];
    let (mut phone, call) = confirmed(&written);
    phone.history.ended(call, End::NotKnown, phone.now);
    phone.is_answered(&written);
    assert_eq!(state(&phone), Some(Deleting::StillThere));
}

#[test]
fn a_look_reads_on_while_everything_is_newer() {
    let mut written = two();
    let (mut phone, call) = confirmed(&written);
    written[0] = remains(NOON + 1);
    let newer = (0..60).map(|one| entry(&format!("0-{}", 3 + one), NOON + 10 + one));
    written[0].entries.extend(newer);
    phone.history.ended(call, End::NotKnown, phone.now);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &written[0].answer(&ask.params, 50, NOON));
    assert_eq!(state(&phone), Some(Deleting::Checking));
    let ask = phone.asks().remove(0);
    assert!(ask.params.contains("before"));
    phone.hears(&ask, &written[0].answer(&ask.params, 50, NOON));
    assert_eq!(state(&phone), Some(Deleting::Done));

    // It's deleted between two parts, so the second one is the end of nothing.
    let (mut phone, call) = confirmed(&two());
    phone.history.ended(call, End::NotKnown, phone.now);
    let ask = phone.asks().remove(0);
    let newer =
        json!({"entries": [entry("0-9", NOON + 9)], "next_before": "x", "servedAtMs": NOON});
    phone.hears(&ask, &newer);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &json!({"entries": [], "servedAtMs": NOON}));
    assert_eq!(state(&phone), Some(Deleting::NotKnown));

    // It leaves an entry of a kind that this version doesn't know. Nobody says "still there" then.
    let (mut phone, call) = confirmed(&two());
    phone.history.ended(call, End::NotKnown, phone.now);
    let other = with(entry("0-2", NOON + 1), json!({"kind": "all_gone"}));
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &json!({"entries": [other], "servedAtMs": NOON}));
    assert_eq!(state(&phone), Some(Deleting::NotKnown));

    // Not for ever.
    let (mut phone, call) = confirmed(&two());
    phone.history.ended(call, End::NotKnown, phone.now);
    for part in 0..4 {
        let ask = phone.asks().remove(0);
        let at = NOON + 100 - part;
        let body = json!({"entries": [entry("0-9", at)], "next_before": "x", "servedAtMs": NOON});
        phone.hears(&ask, &body);
    }
    assert_eq!(
        (state(&phone), phone.asks().len()),
        (Some(Deleting::NotKnown), 0)
    );
}

#[test]
fn while_the_computer_is_away_nobody_knows() {
    let mut written = two();
    let (mut phone, call) = confirmed(&written);
    phone.history.ended(call, End::NotKnown, phone.now);
    let ask = phone.asks().remove(0);
    phone.hears_nothing(&ask);
    assert_eq!(state(&phone), Some(Deleting::NotKnown));
    // The page is closed meanwhile, and the computer comes back.
    phone.history.close();
    phone.history.is_there(&key(0), phone.now);
    assert_eq!(phone.asks().len(), 0);
    written[0] = remains(NOON + 1);
    phone.history.open(None, phone.now);
    assert_eq!(state(&phone), Some(Deleting::Checking));
    phone.is_answered(&written);
    assert_eq!(state(&phone), Some(Deleting::Done));
}

#[test]
fn an_end_counts_also_when_the_page_is_closed() {
    let (mut phone, call) = confirmed(&two());
    phone.history.close();
    assert_eq!(
        phone
            .history
            .ended(call, End::Answer(br#"{"deleted": 2}"#), phone.now),
        None
    );
    assert_eq!(phone.asks().len(), 0);
    phone.history.open(None, phone.now);
    assert_eq!(state(&phone), Some(Deleting::Done));
    phone.history.close();
    phone.history.open(None, phone.now);
    assert_eq!(state(&phone), None, "the person has read it");

    // The order itself goes out although the page is closed right after the yes.
    let mut phone = Phone::opened(1);
    phone.is_answered(&two());
    phone.history.press_delete(&key(0));
    let question = phone.history.question().unwrap().id;
    assert!(phone.history.confirm(question));
    let Order::Check { id, .. } = phone.history.orders().remove(0) else {
        panic!("a check");
    };
    phone.history.checked(id, Checked::Verified, phone.now);
    phone.history.close();
    assert!(matches!(phone.history.orders()[..], [Order::Delete { .. }]));
}

#[test]
fn a_second_delete_press_during_doubt_never_sends_another_delete() {
    let (mut phone, call) = confirmed(&two());
    phone.history.ended(call, End::NotKnown, phone.now);
    let ask = phone.asks().remove(0);
    phone.hears_nothing(&ask);
    assert_eq!(state(&phone), Some(Deleting::NotKnown));
    phone.history.press_delete(&key(0));
    assert_eq!(
        phone.history.question(),
        None,
        "check the original deletion"
    );
    let ask = phone.asks().remove(0);
    phone.hears_nothing(&ask);
    phone.history.put_away(&key(0));
    assert!(phone.page().deletions.is_empty());
    phone.history.press_delete(&key(0));
    assert_eq!(phone.history.question(), None);
    assert_eq!(state(&phone), Some(Deleting::Checking));
    assert_eq!(phone.is_answered(&two()), 1);
    assert_eq!(state(&phone), Some(Deleting::StillThere));
    assert!(phone.history.orders().is_empty());
    phone.history.press_delete(&key(0));
    assert!(phone.history.question().is_some());
}

#[test]
fn a_question_is_only_about_what_stands_there() {
    let mut phone = Phone::opened(2);
    phone.history.press_delete(&key(0));
    assert_eq!(phone.history.question(), None, "before it has answered");
    let asks = phone.asks();
    phone.hears_nothing(&asks[1]);
    phone.hears(&asks[0], &two()[0].answer(&asks[0].params, 50, NOON));
    phone.history.press_delete(&key(1));
    assert_eq!(phone.history.question(), None, "it can't be reached");

    phone.history.press_delete(&key(0));
    let old = phone.history.question().unwrap().id;
    let mut renamed = computer(0, Some(true));
    renamed.name = "workshop".into();
    phone.history.set_computers(vec![renamed], phone.now);
    assert!(!phone.history.confirm(old), "a yes to other words");
    let new = phone.history.question().unwrap().clone();
    assert_eq!(new.computer.name.as_ref(), "workshop");
    phone.history.dismiss();
    assert!(!phone.history.confirm(new.id));

    phone.history.press_delete(&key(0));
    phone.history.set_computers(Vec::new(), phone.now);
    assert_eq!(phone.history.question(), None);
}
