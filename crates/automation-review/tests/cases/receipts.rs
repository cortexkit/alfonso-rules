use super::*;
use automation_review::Causes;

fn begin() -> (Review, Key, Order) {
    let mut review = open_with(&pending("A", "a", 3, 1));
    let key = card(&review).key.clone();
    let change = one(
        &mut review,
        pick(&key, SWITCH),
        RESUME,
        json!({"run":"A","review_id":"a","choice":"switch_back_on"}),
    );
    assert_eq!(review.page().notice, Some(Notice::Waiting));
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    assert!(!card(&review).can_press);
    assert_eq!(card(&review).sending, Some(SWITCH));
    none(&mut review, pick(&key, SWITCH));
    none(&mut review, pick(&key, KEEP));
    none(&mut review, Event::Refresh);
    none(&mut review, Event::Check);
    none(&mut review, Event::OpenReminders(key.clone()));
    (review, key, change)
}

fn receipt_after(review: &mut Review, change: &Order, end: End) -> Order {
    let lookup = one(review, complete(change, end), STATUS, json!({"run":"A"}));
    none(review, complete(change, End::NotSent(None)));
    none(review, Event::Refresh);
    none(review, Event::Check);
    assert_eq!(review.page().notice, Some(Notice::Waiting));
    assert_eq!(card(review).buttons, Some(Buttons::Choices));
    assert!(!card(review).can_press);
    assert_eq!(card(review).sending, Some(SWITCH));
    lookup
}

fn assert_rearmed(
    review: &mut Review,
    previous: &Key,
    expected: Option<Notice>,
    run: &str,
    rev: &str,
) {
    assert_eq!(review.page().notice, expected);
    assert_eq!(card(review).buttons, Some(Buttons::Choices));
    assert!(card(review).can_press);
    assert_eq!(card(review).sending, None);
    let key = card(review).key.clone();
    assert_eq!((key.run(), key.review_id()), (run, rev));
    assert_ne!(&key, previous);
    none(review, pick(previous, SWITCH));
    none(review, Event::OpenCanGoOn(previous.clone()));
    none(review, Event::OpenReminders(previous.clone()));
    one(
        review,
        pick(&key, KEEP),
        RESUME,
        json!({"run":run,"review_id":rev,"choice":"keep_all_off"}),
    );
    none(review, pick(&key, KEEP));
}

#[test]
fn a_queued_change_never_outlives_its_review_or_becomes_a_receipt_query() {
    let (mut review, _, change) = begin();
    assert!(review.may_dispatch(change.number));
    none(&mut review, Event::Close);
    assert!(!review.may_dispatch(change.number));
    let lookup = one(&mut review, Event::Open, STATUS, json!({"run":"A"}));
    assert!(!review.may_dispatch(change.number));
    assert!(!review.may_dispatch(lookup.number));
    none(
        &mut review,
        complete(&lookup, json_end(&pending("A", "a", 3, 1))),
    );
    let fresh = card(&review).key.clone();
    let next = one(
        &mut review,
        pick(&fresh, KEEP),
        RESUME,
        json!({"run":"A","review_id":"a","choice":"keep_all_off"}),
    );
    assert!(!review.may_dispatch(change.number));
    assert!(review.may_dispatch(next.number));
    none(&mut review, Event::Disconnected);
    assert!(!review.may_dispatch(next.number));
}

#[test]
fn definite_not_sent_and_refusal_rearm_with_their_causes() {
    let cause = Causes::of_json(r#"[{"code":"restore_not_verified","group":"other"}]"#).unwrap();
    for (end, notice) in [
        (
            End::NotSent(Some(cause.clone())),
            Notice::NotSent(Some(cause.clone())),
        ),
        (
            End::Refused {
                code: "permission_lost".into(),
                causes: Some(cause.clone()),
            },
            Notice::Refused {
                code: "permission_lost".into(),
                causes: Some(cause),
            },
        ),
    ] {
        let (mut review, previous, change) = begin();
        none(&mut review, complete(&change, end));
        none(&mut review, complete(&change, End::MayHaveRun));
        assert_rearmed(&mut review, &previous, Some(notice), "A", "a");
    }
}

#[test]
fn receipt_pending_rearms_the_same_or_a_replacement_review() {
    for (run, revision, changed) in [
        ("A", "a", None),
        ("A", "b", Some(Notice::Changed)),
        ("B", "a", Some(Notice::Changed)),
    ] {
        let (mut review, previous, change) = begin();
        let lookup = receipt_after(&mut review, &change, End::MayHaveRun);
        none(
            &mut review,
            complete(&lookup, json_end(&pending(run, revision, 3, 1))),
        );
        none(&mut review, complete(&lookup, raw(r#"{"restore":null}"#)));
        assert_rearmed(&mut review, &previous, changed, run, revision);
    }
}

#[test]
fn current_status_after_a_non_confirming_receipt_requires_a_fresh_press() {
    let cases: Value = serde_json::from_str(include_str!(
        "../fixtures/synthetic-negative-transport.json"
    ))
    .unwrap();
    let non_confirming = cases["non_confirming"].as_object().unwrap();
    for (index, end) in non_confirming
        .values()
        .map(json_end)
        .chain([refused("restore_changed")])
        .enumerate()
    {
        let (mut review, previous, change) = begin();
        let lookup = receipt_after(&mut review, &change, refused("restore_changed"));
        let current = one(&mut review, complete(&lookup, end), STATUS, json!({}));
        none(&mut review, complete(&lookup, raw(r#"{"restore":null}"#)));
        none(&mut review, Event::Check);
        none(&mut review, Event::Refresh);
        if index == 0 {
            none(&mut review, complete(&current, raw(r#"{"restore":null}"#)));
            assert_eq!(review.page().status, Status::Empty);
            assert_eq!(
                review.page().notice,
                Some(Notice::Unknown { can_check: false })
            );
            none(&mut review, Event::Check);
            none(&mut review, pick(&previous, KEEP));
        } else {
            let (run, rev, notice) = if index % 2 == 0 {
                ("A", "a", None)
            } else {
                ("B", "b", Some(Notice::Changed))
            };
            none(
                &mut review,
                complete(&current, json_end(&pending(run, rev, 3, 1))),
            );
            assert_rearmed(&mut review, &previous, notice, run, rev);
        }
    }
}

#[test]
fn saved_database_receipts_win_even_against_the_opposite_press() {
    // Recorded in separate synthetic test databases. `conflict_code` is not a recorded reply.
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../fixtures/restore-receipts-v1-pretag.json")).unwrap();
    assert_eq!(rows.len(), 2);
    for (row, winner) in rows.iter().zip([KEEP, SWITCH]) {
        let opposite = if winner == SWITCH { KEEP } else { SWITCH };
        for (tap, params, recorded) in [
            (winner, "submit", "receipt"),
            (opposite, "conflicting_submit", "readback"),
        ] {
            let mut review = open_with(&row["pending"]);
            let key = card(&review).key.clone();
            let change = one(&mut review, pick(&key, tap), RESUME, row[params].clone());
            let order = if tap == winner {
                change
            } else {
                let conflict = refused(row["conflict_code"].as_str().unwrap());
                let lookup = one(
                    &mut review,
                    complete(&change, conflict),
                    STATUS,
                    row["readback_request"].clone(),
                );
                none(&mut review, complete(&change, json_end(&row["receipt"])));
                lookup
            };
            none(&mut review, pick(&key, tap));
            none(&mut review, complete(&order, json_end(&row[recorded])));
            assert_eq!(review.page().status, Status::Empty);
            assert_eq!(review.page().notice, Some(Notice::Confirmed(winner)));
            none(&mut review, complete(&order, End::MayHaveRun));
            none(&mut review, Event::Check);
        }
    }
}

#[test]
fn invalid_raw_transport_cannot_discover_confirm_or_rearm() {
    let cases: Value = serde_json::from_str(include_str!(
        "../fixtures/synthetic-negative-transport.json"
    ))
    .unwrap();
    for (name, example) in cases["malformed"].as_object().unwrap() {
        let example = example.as_str().unwrap();
        let mut discovery = Review::default();
        none(&mut discovery, Event::Connected(BOTH));
        let order = one(&mut discovery, Event::Open, STATUS, json!({}));
        none(&mut discovery, complete(&order, raw(example)));
        assert_eq!(discovery.page().status, Status::Unavailable, "{name}");
        assert_eq!(discovery.page().notice, None, "{name}");

        let (mut review, previous, change) = begin();
        let lookup = receipt_after(&mut review, &change, raw(example));
        none(&mut review, complete(&lookup, raw(example)));
        assert_eq!(
            review.page().notice,
            Some(Notice::Unknown { can_check: true }),
            "{name}"
        );
        assert_eq!(card(&review).buttons, Some(Buttons::Choices), "{name}");
        assert!(!card(&review).can_press, "{name}");
        assert_eq!(card(&review).sending, None, "{name}");
        none(&mut review, pick(&previous, KEEP));
        none(&mut review, Event::Refresh);
        one(&mut review, Event::Check, STATUS, json!({"run":"A"}));
        none(&mut review, Event::Check);
    }
}

#[test]
fn a_lost_or_malformed_current_read_can_retry_only_receipt_recovery() {
    for end in [End::MayHaveRun, raw("{}"), End::NotSent(None)] {
        let (mut review, old, change) = begin();
        let lookup = receipt_after(&mut review, &change, raw(r#"{"restore":null}"#));
        let current = one(
            &mut review,
            complete(&lookup, raw(r#"{"restore":null}"#)),
            STATUS,
            json!({}),
        );
        none(&mut review, complete(&current, end));
        assert_eq!(
            review.page().notice,
            Some(Notice::Unknown { can_check: true })
        );
        assert_eq!(card(&review).buttons, Some(Buttons::Choices));
        assert!(!card(&review).can_press);
        assert_eq!(card(&review).sending, None);
        none(&mut review, Event::Refresh);
        let retried = one(&mut review, Event::Check, STATUS, json!({"run":"A"}));
        none(&mut review, Event::Check);
        none(
            &mut review,
            complete(&retried, json_end(&pending("A", "a", 3, 1))),
        );
        assert_rearmed(&mut review, &old, None, "A", "a");
    }
}

#[test]
fn close_reopen_and_reconnect_preserve_the_obligation_but_not_old_replies() {
    let recorded = || {
        raw(r#"{"restore":null,"released":true,"run":"A","review_id":"a","choice":"keep_all_off"}"#)
    };
    let (mut review, previous, change) = begin();
    none(&mut review, Event::Close);
    none(&mut review, complete(&change, recorded()));
    let lookup = one(&mut review, Event::Open, STATUS, json!({"run":"A"}));
    none(&mut review, Event::Refresh);
    none(&mut review, pick(&previous, KEEP));
    none(&mut review, Event::Disconnected);
    none(&mut review, complete(&lookup, recorded()));
    let recovery = one(
        &mut review,
        Event::Connected(BOTH),
        STATUS,
        json!({"run":"A"}),
    );
    none(&mut review, complete(&lookup, recorded()));
    none(&mut review, complete(&recovery, End::MayHaveRun));
    assert_eq!(
        review.page().notice,
        Some(Notice::Unknown { can_check: true })
    );

    none(&mut review, Event::Close);
    let reopened = one(&mut review, Event::Open, STATUS, json!({"run":"A"}));
    none(&mut review, Event::Close);
    let connected_while_closed = one(
        &mut review,
        Event::Connected(BOTH),
        STATUS,
        json!({"run":"A"}),
    );
    none(&mut review, complete(&reopened, recorded()));
    none(&mut review, Event::Open);
    none(&mut review, complete(&connected_while_closed, recorded()));
    assert_eq!(review.page().notice, Some(Notice::Confirmed(KEEP)));
    assert_eq!(review.page().status, Status::Empty);
}
