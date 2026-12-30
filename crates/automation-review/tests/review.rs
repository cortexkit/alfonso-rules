//! Typed operation traces for a paired computer, without transport or clock.

#[path = "cases/projections.rs"]
mod projections;
#[path = "cases/receipts.rs"]
mod receipts;

use automation_review::{
    Buttons, Card, Choice, End, Event, Key, Notice, Offered, Order, RESUME, Review, STATUS, Status,
};
use serde_json::{Value, json};

const BOTH: Offered = Offered {
    status: true,
    resume: true,
};
const SWITCH: Choice = Choice::SwitchBackOn;
const KEEP: Choice = Choice::KeepAllOff;

fn one(review: &mut Review, event: Event, operation: &str, params: Value) -> Order {
    let orders = review.event(event);
    assert_eq!(orders.len(), 1, "expected {operation} {params}: {orders:?}");
    let order = orders.into_iter().next().unwrap();
    assert_eq!(order.operation, operation);
    assert_eq!(order.params, params);
    assert_eq!(order.needs_resume_check(), operation == RESUME);
    order
}

fn none(review: &mut Review, event: Event) {
    let orders = review.event(event);
    assert!(orders.is_empty(), "unexpected orders: {orders:?}");
}

fn complete(order: &Order, end: End) -> Event {
    Event::Answer {
        number: order.number,
        end,
    }
}

fn json_end(payload: &Value) -> End {
    End::Answer(payload.to_string().into_bytes())
}

fn raw(payload: &str) -> End {
    End::Answer(payload.as_bytes().to_owned())
}

fn refused(code: &str) -> End {
    End::Refused {
        code: code.to_owned(),
        causes: None,
    }
}

fn pick(key: &Key, choice: Choice) -> Event {
    Event::Choose {
        key: key.clone(),
        choice,
    }
}

fn pending(run: &str, revision: &str, count: usize, missed: usize) -> Value {
    json!({"restore": {"run": run, "review_id": revision, "count": count, "missed": missed}})
}

fn card(review: &Review) -> &Card {
    let Status::Pending(card) = &review.page().status else {
        panic!("expected a pending card, got {:?}", review.page());
    };
    card
}

fn open_with(payload: &Value) -> Review {
    let mut review = Review::default();
    none(&mut review, Event::Connected(BOTH));
    let order = one(&mut review, Event::Open, STATUS, json!({}));
    none(&mut review, complete(&order, json_end(payload)));
    review
}

#[test]
fn discovery_does_not_depend_on_rows_and_distinguishes_the_empty_facts() {
    let mut review = Review::default();
    assert_eq!(review.page().status, Status::NeverAsked);
    none(
        &mut review,
        Event::Connected(Offered {
            status: false,
            resume: true,
        }),
    );
    none(&mut review, Event::Open);
    none(&mut review, Event::Refresh);
    assert_eq!(review.page().status, Status::Unavailable);

    let query = one(
        &mut review,
        Event::Connected(Offered {
            status: true,
            resume: false,
        }),
        STATUS,
        json!({}),
    );
    none(
        &mut review,
        complete(&query, raw(r#"{"result":{"restore":null}}"#)),
    );
    assert_eq!(review.page().status, Status::Empty);
    let query = one(&mut review, Event::Refresh, STATUS, json!({}));
    none(
        &mut review,
        complete(&query, json_end(&pending("A", "a", 3, 1))),
    );
    assert_eq!(card(&review).buttons, None);
    let read_only = card(&review).key.clone();
    none(&mut review, pick(&read_only, KEEP));
    let reminder = one(
        &mut review,
        Event::OpenReminders(read_only),
        STATUS,
        json!({"run":"A","review_id":"a","offset":0}),
    );
    none(&mut review, complete(&reminder, End::MayHaveRun));
    one(&mut review, Event::Refresh, STATUS, json!({}));
}

#[test]
fn superseded_and_consumed_status_numbers_never_change_a_card() {
    let mut review = Review::default();
    none(&mut review, Event::Connected(BOTH));
    let prior_open = one(&mut review, Event::Open, STATUS, json!({}));
    none(&mut review, Event::Close);
    let prior_connection = one(&mut review, Event::Open, STATUS, json!({}));
    let superseded = one(&mut review, Event::Connected(BOTH), STATUS, json!({}));
    none(
        &mut review,
        complete(&prior_open, raw(r#"{"restore":null}"#)),
    );
    none(
        &mut review,
        complete(&prior_connection, raw(r#"{"restore":null}"#)),
    );
    assert_eq!(review.page().status, Status::NeverAsked);

    let current = one(&mut review, Event::Refresh, STATUS, json!({}));
    none(
        &mut review,
        complete(&superseded, raw(r#"{"restore":null}"#)),
    );
    none(
        &mut review,
        complete(&current, json_end(&pending("new", "r", 6, 0))),
    );
    let page = review.page().clone();
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    none(&mut review, complete(&current, raw(r#"{"restore":null}"#)));
    assert_eq!(review.page(), &page);
    none(&mut review, Event::Check);
}

#[test]
fn reconnect_and_refresh_keep_the_buttons_but_retire_the_press() {
    let status = pending("r", "old", 2, 1);
    let mut review = open_with(&status);
    let first = card(&review).key.clone();
    let refresh = one(&mut review, Event::Refresh, STATUS, json!({}));
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    none(&mut review, pick(&first, SWITCH));
    none(&mut review, Event::Disconnected);
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    none(&mut review, pick(&first, SWITCH));
    let current = one(&mut review, Event::Connected(BOTH), STATUS, json!({}));
    none(&mut review, complete(&refresh, json_end(&status)));
    assert_eq!(card(&review).buttons, Some(Buttons::Choices));
    none(&mut review, pick(&first, KEEP));
    none(
        &mut review,
        complete(&current, json_end(&pending("r", "new", 0, 1))),
    );
    assert_eq!(card(&review).buttons, Some(Buttons::Done));
    assert_eq!(review.page().notice, Some(Notice::Changed));
    none(&mut review, pick(&first, SWITCH));
}

#[test]
fn status_failure_can_only_be_retried_as_discovery() {
    let mut review = Review::default();
    none(&mut review, Event::Connected(BOTH));
    let query = one(&mut review, Event::Open, STATUS, json!({}));
    none(&mut review, complete(&query, End::MayHaveRun));
    assert_eq!(review.page().status, Status::Unavailable);
    assert_eq!(review.page().notice, None);
    none(&mut review, Event::Check);
    let retry = one(&mut review, Event::Refresh, STATUS, json!({}));
    none(&mut review, complete(&retry, raw(r#"{"restore":null}"#)));
    assert_eq!(review.page().status, Status::Empty);
}
