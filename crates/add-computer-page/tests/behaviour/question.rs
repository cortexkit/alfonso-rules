//! A beginning at the question, for a new computer whose code is used up.

use add_computer_page::{
    Adding, Asked, Checked, Do, Event, Failure, Field, Member, Network, Prepared, Press, Receipt,
    Refusal, Text, Title,
};

use crate::app::{App, COMPUTER, PHONE, asked, frankfurt, kept, name, number, request, two};

const FAR: &str = "It isn’t in this computer’s network.";

/// The program behind the app refuses the yes, because the new computer isn't the same any more.
#[test]
fn a_yes_is_refused_because_something_changed() {
    let mut old = App::new(COMPUTER);
    old.ask(Some(frankfurt()), two());
    let mut keys = vec![
        old.button(Press::AddAnyway).key,
        old.button(Press::DontAdd).key,
    ];
    let check = old.say_yes();
    keys.extend([old.adding.page().main.unwrap().key]);

    let facts = Asked {
        name: "Test Mac 2".into(),
        computers: two()[..1].to_vec(),
        ..asked(Some(frankfurt()))
    };
    let (mut app, orders) = App::begun(COMPUTER, facts);
    assert!(
        matches!(
            &orders[..],
            [Do::Prepare { request: of, from_other_network: true, .. }] if *of == request()
        ),
        "{orders:?}"
    );
    app.assert_reads("Looking for the computer…");
    let prepare = number!(orders, Prepare);
    assert!(
        app.give(Event::Prepared(prepare, Prepared::Ready))
            .is_empty()
    );
    let before = app.reads();
    assert_eq!(before[0], "Add “Test Mac 2” to your computers?");
    assert_eq!(before[1], FAR);
    app.assert_reads("- mac-studio | on now");
    assert!(!before.concat().contains("Test VM"));
    app.button(Press::AddAnyway);

    // Nothing that belongs to the question before counts for this one: no yes, no no, and no answer.
    app.now += 5_000;
    for key in keys {
        assert!(app.give(Event::Pressed(key)).is_empty(), "{key:?}");
    }
    assert!(app.give(Event::Checked(check, Checked::Passed)).is_empty());
    assert_eq!(app.reads(), before);

    // Both presses, and then the one yes for what stands there now.
    app.press(Press::AddAnyway);
    app.now += 499;
    assert!(app.press(Press::PressAgainToAdd).is_empty());
    app.now += 1;
    let orders = app.press(Press::PressAgainToAdd);
    let [Do::Check { number, decision }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(decision.name, name("Test Mac 2"));
    assert_eq!(decision.computers, ["aaaa1111"]);
    assert!(decision.from_other_network);
    let orders = app.give(Event::Checked(*number, Checked::Passed));
    assert_eq!(kept(&orders).request(), Some(&*request()));
    assert_eq!(app.adding.page().title, Title::Adding);
}

/// The yes has left already, and the clear answer to it is that something has changed.
#[test]
fn a_yes_that_has_left_is_refused_because_something_changed() {
    let mut old = App::new(COMPUTER);
    old.ask(Some(Network::Same), two());
    let (stored, receipt) = old.send();
    assert_eq!(stored.request(), Some(&*request()));
    let facts = Asked {
        name: "Test Mac 2".into(),
        ..asked(Some(Network::Same))
    };
    let (mut app, orders) = App::begun(COMPUTER, facts);
    app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
    app.assert_reads("Add “Test Mac 2” to your computers?");
    // The new yes takes the place of the old one in what is stored, and only its own receipt counts.
    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Passed));
    let now_stored = kept(&orders);
    assert_eq!(now_stored.request(), stored.request());
    assert_ne!(now_stored, stored);
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let awaited = number!(orders, AwaitReceipt);
    assert!(
        app.give(Event::Receipt(receipt, Receipt::Stored))
            .is_empty()
    );
    number!(app.give(Event::Receipt(awaited, Receipt::Stored)), Store);
}

/// The app was closed while the question stood, and opens again.
#[test]
fn an_app_that_opens_again_has_the_question_again() {
    let (mut app, orders) = App::begun(COMPUTER, asked(Some(Network::Same)));
    app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
    let mut first = App::new(COMPUTER);
    first.ask(Some(Network::Same), two());
    assert_eq!(app.reads(), first.reads(), "it's the same question");
    app.done(0);
    app.assert_reads("“Test Mac” is added");

    // It still ends with its request, and the page leads back to the field.
    let (mut app, orders) = App::begun(COMPUTER, asked(Some(Network::Same)));
    app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
    app.wait(399_999);
    assert_eq!(app.adding.page().title, Title::Add);
    app.wait(1);
    app.assert_reads("It took too long. The new computer shows a new code.");
    app.press(Press::TypeAgain);
    assert_eq!(app.adding.page().field, Some(Field::Digits));
    app.exchange();
}

#[test]
fn two_beginnings_with_the_same_facts_have_nothing_in_common() {
    let stands = || {
        let (mut app, orders) = App::begun(COMPUTER, asked(Some(Network::Same)));
        let prepare = number!(orders, Prepare);
        app.give(Event::Prepared(prepare, Prepared::Ready));
        (app, prepare)
    };
    let (one, _) = stands();
    let (mut other, _) = stands();
    for press in [Press::Add, Press::DontAdd] {
        assert!(other.give(Event::Pressed(one.button(press).key)).is_empty());
    }
    // Nor does a button of it work on an adding that begins with a code afterwards.
    let mut new = App::new(COMPUTER);
    new.ask(Some(Network::Same), two());
    for press in [Press::Add, Press::DontAdd] {
        assert!(new.give(Event::Pressed(one.button(press).key)).is_empty());
    }
    let (mut waits, _) = App::begun(COMPUTER, asked(Some(Network::Same)));
    let (_, late) = stands();
    waits.give(Event::Prepared(late, Prepared::Ready));
    waits.assert_reads("Looking for the computer…");
}

#[test]
fn facts_that_lead_to_no_question_lead_to_none_here() {
    // It belongs to another account.
    let (app, orders) = App::begun(
        COMPUTER,
        Asked {
            member: Member::Elsewhere,
            ..asked(Some(Network::Same))
        },
    );
    number!(orders, Decline);
    assert_eq!(orders.len(), 1);
    app.assert_reads("“Test Mac” belongs to another account. Take it out there first.");
    // Its time is over.
    for member in [Member::New, Member::Here] {
        let (app, _) = App::begun(
            COMPUTER,
            Asked {
                ends_in_ms: 0,
                member,
                ..asked(Some(Network::Same))
            },
        );
        app.assert_reads("It took too long. The new computer shows a new code.");
        assert!(app.adding.is_over());
    }
    // It's this computer itself, and whoever prepares the signature says so.
    let (mut app, orders) = App::begun(COMPUTER, asked(Some(Network::Same)));
    let own = Prepared::Refused(Refusal::ThisComputer);
    let orders = app.give(Event::Prepared(number!(orders, Prepare), own));
    number!(orders, Decline);
    assert_eq!(app.adding.page().field, Some(Field::Digits));
    assert_eq!(
        app.adding.page().texts,
        [Text::Failed(Failure::ThisComputer)]
    );
    // The account is full.
    let (mut app, orders) = App::begun(COMPUTER, asked(None));
    let full = Prepared::Refused(Refusal::Full);
    app.give(Event::Prepared(number!(orders, Prepare), full));
    app.assert_reads("Your account has as many computers as it can have. Remove one first.");
}

#[test]
fn a_computer_that_only_gets_connected_has_its_question_at_once() {
    let (app, orders) = App::begun(
        PHONE,
        Asked {
            member: Member::Here,
            ..asked(None)
        },
    );
    assert!(orders.is_empty(), "the service has nothing to prepare");
    app.assert_reads("Connect “Test Mac” with your computers?");
    app.button(Press::ConnectAnyway);
}

#[test]
fn news_come_to_this_question_too() {
    let (mut app, orders) = App::begun(COMPUTER, asked(Some(Network::Same)));
    app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
    app.give(Event::Network(1, frankfurt()));
    app.assert_reads("- Test VM | when it’s on again");
    assert!(!app.reads().contains(&FAR.to_owned()), "another computer");
    app.give(Event::Network(0, frankfurt()));
    app.assert_reads(FAR);
    app.give(Event::Paired(two()[..1].to_vec()));
    assert_eq!(app.adding.page().rows.len(), 2);
    // The person leaves: that's a no, as always.
    let orders = app.press(Press::DontAdd);
    number!(orders, Decline);
    assert_eq!(orders.last(), Some(&Do::Close));
}

#[test]
fn before_the_first_event_it_is_still_looking() {
    let adding = Adding::question(COMPUTER, asked(None));
    assert_eq!(adding.page().texts, [Text::Looking]);
    assert!(!adding.is_over());
    assert!(!format!("{adding:?}").contains("Test Mac"));
}
