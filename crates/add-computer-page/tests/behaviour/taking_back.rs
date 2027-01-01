//! After “Remove” only three things end it: the service's word, the person themselves while they look at the page, or the end of the day. And
//! nothing is taken in on a guess.

use add_computer_page::{
    Approved, Do, Event, Kept, Link, Phase, Press, Refusal, Sent, TakenBack, Text, Title,
};

use crate::app::{App, COMPUTER, PHONE, added, frankfurt, kept, number, request, two};

const MINUTE: u64 = 60_000;
const DAY: u64 = 24 * 60 * MINUTE;
const NOT_YET: &str = "This phone hasn’t removed it yet. You can try again.";
const MAYBE: &str = "It isn’t known yet whether it was removed. You can try again.";
const ALMOST: &str = "Almost done. This phone still has to reach CortexKit.";

/// An app that has added a computer from another network just now. The other computers let it in after ten minutes.
fn added_far() -> App {
    let mut app = App::new(PHONE);
    app.ask(Some(frankfurt()), two());
    app.done(10 * MINUTE);
    app.now += 500;
    app
}

/// The person has pressed “Remove”. Gives what was stored and the number of the order, too.
fn removing() -> (App, Kept, u64) {
    let mut app = added_far();
    let orders = app.press(Press::Remove);
    let (stored, number) = (kept(&orders), number!(orders, TakeBack));
    app.give(Event::Stored(number!(orders, Store), true));
    (app, stored, number)
}

fn out() -> [Do; 2] {
    [
        Do::TakeOut { request: request() },
        Do::Forget { request: request() },
    ]
}

fn takes_in(orders: &[Do]) -> bool {
    orders
        .iter()
        .any(|order| matches!(order, Do::TakeIn { .. }))
}

#[test]
fn without_a_network_it_goes_on_until_the_service_has_answered() {
    let (mut app, _, mut number) = removing();
    assert_eq!(app.press(Press::Close), [Do::Close]);
    let mut orders = Vec::new();
    // No network while the list is read, and the pauses grow.
    for pause in [1_000, 2_000, 4_000, 8_000, 16_000, 30_000] {
        orders.extend(app.give(Event::TakenBack(number, TakenBack::NotSent)));
        assert_eq!(app.adding.wakes_at(), Some(app.now + pause));
        let next = app.wait(pause);
        number = number!(next, TakeBack);
        orders.extend(next);
        assert_eq!(app.adding.page().title, Title::Removing);
        assert!(!app.adding.is_over());
    }
    // The network is back, but the check can't be shown, and the ten minutes are over.
    orders.extend(app.give(Event::TakenBack(number, TakenBack::NotSent)));
    let next = app.give(Event::Online);
    number = number!(next, TakeBack);
    orders.extend(next);
    for _ in 0..30 {
        orders.extend(app.give(Event::TakenBack(number, TakenBack::NotSent)));
        let next = app.wait(5 * MINUTE);
        number = next
            .iter()
            .find_map(|order| match order {
                Do::TakeBack { number, .. } => Some(*number),
                _ => None,
            })
            .expect("it's tried again");
        orders.extend(next);
    }
    assert!(
        orders
            .iter()
            .all(|order| matches!(order, Do::TakeBack { .. })),
        "nothing else comes: {orders:?}"
    );
    assert_eq!(app.give(Event::TakenBack(number, TakenBack::Done)), out());
    app.assert_reads("“Test Mac” was removed");
}

#[test]
fn what_was_not_sent_leaves_no_doubt() {
    let (mut app, _, number) = removing();
    app.give(Event::TakenBack(number, TakenBack::NotSent));
    let number = number!(app.wait(1_000), TakeBack);
    app.give(Event::TakenBack(number, TakenBack::Stopped));
    assert_eq!(
        app.adding.page().title,
        Title::Added,
        "the person stopped it, and looks at the page"
    );
    assert!(app.button(Press::Remove).works);
}

#[test]
fn a_check_that_was_stopped_behind_a_closed_page_forgets_nothing() {
    for is_swiped in [true, false] {
        let (mut app, stored, number) = removing();
        if is_swiped {
            app.give(Event::Closed);
        } else {
            app.press(Press::Close);
        }
        let orders = app.give(Event::TakenBack(number, TakenBack::Stopped));
        assert!(orders.is_empty(), "{orders:?}");
        assert!(!app.adding.is_over());
        assert_eq!(app.adding.page().title, Title::Remove);
        app.assert_reads("Remove “Test Mac”?");
        app.assert_reads(NOT_YET);
        // The person stopped it, so no check comes by itself. And nothing is taken in, whatever time it is.
        assert!(app.give(Event::Online).is_empty());
        assert!(app.wait(60 * MINUTE).is_empty());
        app.assert_reads("[Remove]");
        app.assert_reads("[Close]");
        let orders = app.press(Press::Remove);
        let number = number!(orders, TakeBack);
        assert_eq!(app.adding.page().title, Title::Removing);
        // Now the person looks at the page, and stops it.
        let orders = app.give(Event::TakenBack(number, TakenBack::Stopped));
        assert_eq!(kept(&orders).phase(), Some(Phase::Added));
        assert_eq!(app.adding.page().title, Title::Added);

        // After a restart the order comes by itself.
        let (mut app, orders) = App::restarted(PHONE, &stored);
        let orders = app.give(Event::TakenBack(
            number!(orders, TakeBack),
            TakenBack::Stopped,
        ));
        assert!(orders.is_empty(), "{orders:?}");
        app.assert_reads(MAYBE);
        assert!(!app.adding.is_over());
    }
}

#[test]
fn a_check_that_is_not_possible_forgets_nothing() {
    let lock = "This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.";
    let (mut app, _, number) = removing();
    app.give(Event::Closed);
    let orders = app.give(Event::TakenBack(number, TakenBack::NoScreenLock));
    assert!(orders.is_empty(), "{orders:?}");
    app.assert_reads(NOT_YET);
    app.assert_reads(lock);
    assert!(app.adding.page().note.is_some());
    let number = number!(
        {
            app.now += 500;
            app.press(Press::Remove)
        },
        TakeBack
    );
    assert_eq!(app.adding.page().note, None);
    app.give(Event::TakenBack(number, TakenBack::Done));
    app.assert_reads("“Test Mac” was removed");
}

#[test]
fn after_a_lost_answer_a_stopped_check_leaves_the_question_open() {
    for answer in [TakenBack::Stopped, TakenBack::NoScreenLock] {
        let (mut app, _, number) = removing();
        app.give(Event::TakenBack(number, TakenBack::NoAnswer));
        let number = number!(app.wait(1_000), TakeBack);
        let before = app.adding.page();
        let orders = app.give(Event::TakenBack(number, answer));
        assert!(orders.is_empty(), "{orders:?}");
        let page = app.adding.page();
        assert_eq!(page.texts, [Text::MaybeRemoved]);
        app.assert_reads(MAYBE);
        assert_eq!(page.note.is_some(), answer == TakenBack::NoScreenLock);
        assert_eq!((&page.rows, &page.below), (&before.rows, &before.below));
        assert_eq!(page.second.unwrap().press, Press::Remove);
        assert!(!app.adding.is_over());
        // “Remove” couldn't be pressed until now, so a press in this same moment isn't meant for it.
        assert!(app.press(Press::Remove).is_empty());
        assert!(app.wait(12 * 60 * MINUTE).is_empty());
        // The order whose answer got lost has arrived after all, and the service says so.
        let mut heard = app;
        assert_eq!(
            heard.give(Event::RemovedElsewhere { request: request() }),
            out()
        );
    }
    let (mut app, _, number) = removing();
    app.give(Event::TakenBack(number, TakenBack::NoAnswer));
    let number = number!(app.wait(1_000), TakeBack);
    app.give(Event::TakenBack(number, TakenBack::Stopped));
    assert_eq!(app.wait(DAY), [Do::Forget { request: request() }]);
    app.assert_reads(
        "It isn’t known whether “Test Mac” was removed. Look at the list of your computers.",
    );
    assert!(app.adding.is_over());
}

/// A restart reads what is stored. If that still says “added”, it would be taken in.
#[test]
fn that_it_is_taken_back_is_stored_until_it_is() {
    let mut app = added_far();
    let orders = app.press(Press::Remove);
    let store = number!(orders, Store);
    assert!(app.give(Event::Stored(store, false)).is_empty());
    let orders = app.wait(1_000);
    assert_eq!(kept(&orders).phase(), Some(Phase::Removing));
    assert!(
        app.give(Event::Stored(number!(orders, Store), true))
            .is_empty()
    );
    assert!(app.wait(60 * MINUTE).is_empty());
}

#[test]
fn after_the_ten_minutes_it_looks_once_more() {
    let mut app = added_far();
    let page = app.adding.page();
    let orders = app.wait(10 * MINUTE);
    let look = number!(orders, Approve);
    assert_eq!(orders.len(), 1, "{orders:?}");
    assert_eq!(app.adding.page(), page, "nothing moves for that moment");
    assert!(!app.adding.is_over());
    assert_eq!(
        app.give(Event::Approved(look, added(0))),
        [
            Do::TakeIn { request: request() },
            Do::Forget { request: request() }
        ]
    );
    app.assert_reads("[Open “Test Mac”]");
    app.assert_reads(
        "Now press Continue on “Test Mac”. It works together with your computers after that.",
    );
}

#[test]
fn what_was_taken_back_while_this_device_slept_is_not_taken_in() {
    for (answer, line) in [
        (Approved::TakenBack, "“Test Mac” was removed"),
        (
            Approved::Expired,
            "It took too long. The new computer shows a new code.",
        ),
        (Approved::Ended(Refusal::Full), "“Test Mac” wasn’t added."),
    ] {
        let mut app = added_far();
        app.now += 90 * MINUTE;
        let look = number!(app.give(Event::Woke), Approve);
        assert_eq!(app.give(Event::Approved(look, answer)), out());
        app.assert_reads(line);
        assert!(!takes_in(&app.wait(DAY)));
        assert!(app.adding.is_over());
    }
}

#[test]
fn without_an_answer_it_is_not_taken_in() {
    let mut app = added_far();
    let mut look = number!(app.wait(10 * MINUTE), Approve);
    let before = app.adding.page();
    for answer in [
        Approved::NoAnswer,
        Approved::NotSent,
        Approved::Refused(Refusal::Busy),
    ] {
        assert!(app.give(Event::Approved(look, answer)).is_empty());
        let page = app.adding.page();
        assert_eq!(
            (&page.title, &page.texts, &page.rows, page.main, page.second),
            (
                &before.title,
                &before.texts,
                &before.rows,
                before.main,
                before.second
            )
        );
        app.assert_reads(ALMOST);
        assert!(!app.reads().concat().contains("18:42"));
        let orders = app.wait(30_000);
        assert!(!takes_in(&orders));
        look = orders
            .iter()
            .rev()
            .find_map(|order| match order {
                Do::Approve { number, .. } => Some(*number),
                _ => None,
            })
            .unwrap();
    }
    // The others may let it in a little later than this device thought.
    assert!(app.give(Event::Approved(look, added(3_000))).is_empty());
    app.assert_reads(
        "It works with your other computers from 18:42. Until then you can still remove it.",
    );
    let look = number!(app.wait(3_000), Approve);
    assert!(takes_in(&app.give(Event::Approved(look, added(0)))));
}

#[test]
fn it_can_be_removed_while_it_looks() {
    let mut app = added_far();
    let look = number!(app.wait(10 * MINUTE), Approve);
    let orders = app.press(Press::Remove);
    let number = number!(orders, TakeBack);
    // The answer to the last look comes while it's being taken back. That nothing has changed is no reason to take it in.
    assert!(app.give(Event::Approved(look, added(0))).is_empty());
    assert!(app.give(Event::Online).is_empty());
    app.give(Event::TakenBack(number, TakenBack::Stopped));
    let orders = app.give(Event::Woke);
    assert!(!takes_in(&orders), "{orders:?}");
    let look = number!(app.wait(30_000), Approve);
    app.press(Press::Remove);
    // But that another device has taken it back is the service's word, and ends it.
    assert_eq!(app.give(Event::Approved(look, Approved::TakenBack)), out());
    app.assert_reads("“Test Mac” was removed");
}

#[test]
fn the_first_computer_waits_for_the_look_too() {
    let mut app = App::new(PHONE);
    app.ask(None, Vec::new());
    app.done(10 * MINUTE);
    let look = number!(app.wait(10 * MINUTE), Approve);
    app.give(Event::Approved(look, Approved::NotSent));
    app.assert_reads(ALMOST);
    assert!(!app.reads().concat().contains("at once"));
}

/// An app of version 0.55.0 has stored these.
#[test]
fn what_an_older_version_has_stored_is_read() {
    let text = |step: &str| {
        format!(
            r#"{{"v":1,"ask":{{"request":"{}","name":"Test Mac","only_connects":false,"far":true,"computers":[{{"key":"aaaa1111","name":"mac-studio","on_now":true}}],"apart":[],"replaces":null}},"step":{step}}}"#,
            request()
        )
    };
    let read = |step: &str| {
        let kept = Kept::from_text(&text(step));
        assert_eq!(kept.request(), Some(&*request()), "{step}");
        App::restarted(COMPUTER, &kept)
    };
    let (_, orders) = read(r#""deciding""#);
    number!(orders, Decline);
    let (mut app, orders) = read(r#""approving""#);
    app.and_the_approval(orders);
    let (mut app, orders) = read(r#"{"added":{"works_at":1798738920000,"handed_out":true}}"#);
    let look = number!(orders, Approve);
    assert!(app.give(Event::Approved(look, added(MINUTE))).is_empty());
    let (mut app, orders) = read(r#"{"removing":{"works_at":1798738920000}}"#);
    let number = number!(orders, TakeBack);
    app.give(Event::TakenBack(number, TakenBack::NotSent));
    assert_eq!(app.adding.page().title, Title::Removing);
}

/// It's in the account already, so the service has no approval of which it could say how it stands.
#[test]
fn one_that_only_gets_connected_has_nothing_to_look_at() {
    let mut app = App::new(PHONE);
    app.give(Event::Paired(two()));
    app.meet("Test Mac", add_computer_page::Member::Here, None);
    let (_, orders) = app.approve();
    app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    app.give(Event::Links {
        request: request(),
        links: vec![(None, Link::Waiting)],
    });
    assert_eq!(
        app.wait(10 * MINUTE),
        [
            Do::TakeIn { request: request() },
            Do::Forget { request: request() }
        ]
    );
}
