use super::*;
use automation_review::{Detail, Outcome, Reminder, Reminders, Row};

fn projections() -> Value {
    // These are synthetic projections, not captured service replies.
    serde_json::from_str(include_str!("../fixtures/restore-review-v1-pretag2.json")).unwrap()
}

fn reminders(review: &Review) -> &Reminders {
    let Some(Detail::Reminders(list)) = &card(review).detail else {
        panic!("expected reminder details, got {:?}", review.page());
    };
    list
}

fn page_query(review: &mut Review, event: Event, key: &Key, offset: usize) -> Order {
    one(
        review,
        event,
        STATUS,
        json!({"run": key.run(), "review_id": key.review_id(), "offset": offset}),
    )
}

fn row(projection: &Value) -> Row {
    Row::read(&json!({"restore": projection}).to_string().into_bytes())
}

#[test]
fn mixed_overview_join_and_reminders_are_separate_from_the_button_count() {
    let cases = projections();
    let mixed = &cases["mixed"];
    let mut review = open_with(&mixed["status"]);
    let key = card(&review).key.clone();
    assert_eq!((card(&review).count, card(&review).missed), (1, 2));
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    none(&mut review, Event::OpenCanGoOn(key.clone()));
    assert_eq!(card(&review).detail, Some(Detail::CanGoOn));
    for (name, projection) in mixed["rows"].as_object().unwrap() {
        let row = row(projection);
        assert!(row.restore_pending && review.belongs(&row));
        assert_eq!(review.can_go_on(&row), name == "automation-ready");
        assert_eq!(row.causes.is_some(), name != "automation-ready");
    }
    let normal = Row::read(br#"{"state":"disabled"}"#);
    assert!(!normal.restore_pending && !review.belongs(&normal) && !review.can_go_on(&normal));
    let other = row(&cases["deadline"]["before"]["row"]);
    assert!(other.restore_pending && other.would_resume && !review.can_go_on(&other));
    let absent_rows: [Row; 0] = [];
    assert_eq!(
        absent_rows
            .iter()
            .filter(|row| review.can_go_on(row))
            .count(),
        0
    );
    assert_eq!(card(&review).count, 1);

    let page = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
    none(&mut review, complete(&page, json_end(&mixed["page"])));
    let list = reminders(&review);
    assert!(list.complete);
    assert_eq!(list.rows.len(), 2);
    assert!(matches!(&list.rows[0], Reminder::Readable {
        outcome: Outcome::NotStarted, at_ms: 90, title: Some(title), note: Some(note), ..
    } if title == "Café 🧭 Send a note" && note == "  Café 🧭\nSend a note  "));
    assert!(matches!(
        &list.rows[1],
        Reminder::Readable {
            outcome: Outcome::StartedUnknown,
            at_ms: 91,
            ..
        }
    ));
}

#[test]
fn all_cause_rows_keep_their_explanations_without_becoming_choices() {
    for (name, projection) in projections()["cause_rows"].as_object().unwrap() {
        let row = row(projection);
        assert!(row.restore_pending && !row.would_resume, "{name}");
        let causes: Value = serde_json::from_str(row.causes.unwrap().json()).unwrap();
        assert_eq!(&causes, &projection["causes"], "{name}");
    }
}

#[test]
fn advancing_deadline_changes_the_revision_and_zero_offers_only_done() {
    let cases = projections();
    let before = &cases["deadline"]["before"];
    let after = &cases["deadline"]["after"];
    let mut review = open_with(&before["status"]);
    let was = row(&before["row"]);
    assert!(review.can_go_on(&was));
    let old = card(&review).key.clone();
    let old_page = page_query(&mut review, Event::OpenReminders(old.clone()), &old, 0);
    let read = one(&mut review, Event::Refresh, STATUS, json!({}));
    none(&mut review, complete(&read, json_end(&after["status"])));
    none(&mut review, complete(&old_page, json_end(&before["page"])));
    none(&mut review, Event::OpenReminders(old.clone()));
    none(&mut review, pick(&old, KEEP));
    assert_eq!(review.page().notice, Some(Notice::Changed));
    assert_eq!(card(&review).detail, None);
    assert_eq!((card(&review).count, card(&review).missed), (0, 1));
    assert_eq!(card(&review).buttons, Some(Buttons::Done));
    assert!(was.restore_pending && !review.belongs(&was));
    let now = row(&after["row"]);
    assert!(review.belongs(&now) && now.restore_pending && !review.can_go_on(&now));
    let key = card(&review).key.clone();
    assert_ne!(key, old);
    none(&mut review, pick(&key, SWITCH));
    one(
        &mut review,
        pick(&key, KEEP),
        RESUME,
        json!({"run":key.run(),"review_id":key.review_id(),"choice":"keep_all_off"}),
    );
}

#[test]
fn the_frozen_projection_pages_preserve_all_101_reminders_in_order() {
    let cases = projections();
    let pack = &cases["pagination"];
    let mut review = open_with(&pack["status"]);
    let key = card(&review).key.clone();
    let first = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
    none(&mut review, Event::NextReminders(key.clone()));
    none(&mut review, complete(&first, json_end(&pack["pages"][0])));
    assert_eq!(reminders(&review).rows.len(), 100);
    assert!(!reminders(&review).complete);
    let last = page_query(&mut review, Event::NextReminders(key.clone()), &key, 100);
    none(&mut review, complete(&first, json_end(&pack["pages"][0])));
    none(&mut review, complete(&last, json_end(&pack["pages"][1])));
    let list = reminders(&review);
    assert!(list.complete);
    assert_eq!(list.rows.len(), 101);
    for (at, row) in (0..101).zip(&list.rows) {
        assert!(
            matches!(row, Reminder::Readable { at_ms, flow_id, outcome: Outcome::NotStarted, .. }
            if *at_ms == at && flow_id == "reminder-many")
        );
    }
    none(&mut review, Event::NextReminders(key));
}

#[test]
fn rejected_pages_keep_the_existing_list_and_an_early_end_is_incomplete() {
    let cases = projections();
    let pack = &cases["pagination"];
    let mut review = open_with(&pack["status"]);
    let key = card(&review).key.clone();
    let first = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
    none(&mut review, complete(&first, json_end(&pack["pages"][0])));
    let before = reminders(&review).clone();
    let mut skipped = pack["pages"][1].clone();
    skipped["next_offset"] = json!(102);
    let mut count = pack["pages"][1].clone();
    count["restore"]["count"] = json!(1);
    let mut missed = pack["pages"][1].clone();
    missed["restore"]["missed"] = json!(102);
    for bad in [
        json_end(&skipped),
        json_end(&count),
        json_end(&missed),
        End::MayHaveRun,
    ] {
        let last = page_query(&mut review, Event::NextReminders(key.clone()), &key, 100);
        none(&mut review, complete(&last, bad));
        none(&mut review, Event::Check);
        assert_eq!(reminders(&review), &before);
    }
    let last = page_query(&mut review, Event::NextReminders(key.clone()), &key, 100);
    let mut early = pack["pages"][1].clone();
    early["reminders"] = json!([]);
    none(&mut review, complete(&last, json_end(&early)));
    assert_eq!(reminders(&review).rows.len(), 100);
    assert!(!reminders(&review).complete);
    assert_eq!(reminders(&review).next_offset, None);
}

#[test]
fn another_review_or_changed_refusal_invalidates_the_page_and_reads_discovery() {
    let cases = projections();
    let mixed = &cases["mixed"];
    let after = &cases["deadline"]["after"];
    for end in [json_end(&after["page"]), refused("restore_changed")] {
        let mut review = open_with(&mixed["status"]);
        let key = card(&review).key.clone();
        let page = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
        let current = one(&mut review, complete(&page, end), STATUS, json!({}));
        assert_eq!(card(&review).buttons, Some(Buttons::Choices));
        assert!(!card(&review).can_press);
        assert_eq!(card(&review).detail, None);
        none(&mut review, complete(&page, json_end(&mixed["page"])));
        none(&mut review, Event::NextReminders(key.clone()));
        none(&mut review, complete(&current, json_end(&after["status"])));
        assert_eq!(review.page().notice, Some(Notice::Changed));
        assert_eq!(card(&review).buttons, Some(Buttons::Done));
        none(&mut review, Event::OpenReminders(key));
    }
}

#[test]
fn equal_and_unknown_rows_keep_their_slots_and_the_empty_projection_is_complete() {
    let status = pending("A", "a", 0, 4);
    let mut review = open_with(&status);
    let key = card(&review).key.clone();
    let first = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
    let duplicate = json!({"flow_id":"same","at_ms":5,"outcome":"not_started"});
    let body = json!({"restore": status["restore"], "next_offset":null, "reminders":[
        duplicate, duplicate, 37, {"flow_id":"future","at_ms":7,"outcome":"new_outcome"}
    ]});
    none(&mut review, complete(&first, json_end(&body)));
    let list = reminders(&review);
    assert!(list.complete);
    assert_eq!(list.rows.len(), 4);
    assert_eq!(list.rows[0], list.rows[1]);
    assert_eq!(list.rows[2], Reminder::Unknown);
    assert!(matches!(
        list.rows[3],
        Reminder::Readable {
            outcome: Outcome::Unknown,
            ..
        }
    ));

    let cases = projections();
    let zero = &cases["zero_missed"];
    let mut review = open_with(&zero["status"]);
    let key = card(&review).key.clone();
    let first = page_query(&mut review, Event::OpenReminders(key.clone()), &key, 0);
    none(&mut review, complete(&first, json_end(&zero["page"])));
    assert!(reminders(&review).complete && reminders(&review).rows.is_empty());
}
