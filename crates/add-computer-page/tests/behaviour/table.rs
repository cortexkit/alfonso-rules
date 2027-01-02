//! Each row of the table of pages.

use add_computer_page::{
    Do, Event, Field, Ground, Link, Member, Network, Place, Press, Sent, TakenBack,
};

use crate::app::{App, COMPUTER, PHONE, REQUEST, frankfurt, kept, number, request, two};

const GIVES: &str = "It can then use your sign-ins, your saved keys and your Fonsos. This phone can use it and answer its questions, and Alfonso there shows your Fonsos.";

#[test]
fn page_1_is_the_scanner() {
    let app = App::new(PHONE);
    assert_eq!(app.adding.page().field, Some(Field::Scanner));
    assert_eq!(
        app.reads(),
        [
            "Add a computer",
            "Point the camera at the code on the new computer.",
            "[Type the code instead]",
            "[Cancel]"
        ]
    );
}

#[test]
fn page_1b_comes_when_the_camera_is_forbidden() {
    let mut app = App::new(PHONE);
    app.give(Event::CameraForbidden);
    assert_eq!(app.adding.page().field, None);
    assert_eq!(
        app.reads(),
        [
            "Add a computer",
            "Alfonso may not use the camera. Allow it in Settings, or type the code.",
            "[Open Settings]",
            "[Type the code]"
        ]
    );
    assert_eq!(app.press(Press::OpenSettings), [Do::OpenSettings]);
    app.give(Event::CameraAllowed);
    assert_eq!(app.adding.page().field, Some(Field::Scanner));
    app.give(Event::CameraForbidden);
    app.press(Press::TypeCode);
    assert_eq!(app.adding.page().field, Some(Field::Digits));
}

#[test]
fn page_2_is_the_field_for_the_digits() {
    let mut app = App::new(PHONE);
    app.press(Press::TypeInstead);
    let digits = [
        "Add a computer",
        "Type the 12 digits that the new computer shows.",
        "[Continue]",
        "[Cancel]",
    ];
    assert_eq!(app.reads(), digits);
    assert_eq!(App::new(COMPUTER).reads(), digits);
}

#[test]
fn page_3_stands_there_until_the_question() {
    let mut app = App::new(PHONE);
    let looks = ["Add a computer", "Looking for the computer…", "[Cancel]"];
    app.exchange();
    assert_eq!(app.reads(), looks);
    let orders = app.press(Press::Cancel);
    number!(orders, Decline);
    assert_eq!(orders.last(), Some(&Do::Close));
}

#[test]
fn page_4_asks_in_the_same_network() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    assert_eq!(app.adding.page().ground, Ground::Usual);
    assert_eq!(
        app.reads(),
        [
            "Add “Test Mac” to your computers?",
            "Only if it’s yours and you’re setting it up right now. It’s in this phone’s network.",
            "It works together with",
            "- mac-studio | on now",
            "- Test VM | when it’s on again",
            "- This phone | ",
            "It also connects with computers that you add later.",
            GIVES,
            "[Add]",
            "[Don’t add]"
        ]
    );
    assert!(app.button(Press::Add).checks);
}

#[test]
fn page_5_warns_about_another_network() {
    let mut app = App::new(PHONE);
    app.ask(Some(frankfurt()), two());
    assert_eq!(app.adding.page().ground, Ground::Warning);
    assert_eq!(
        app.reads(),
        [
            "Add “Test Mac” to your computers?",
            "It isn’t in this phone’s network.",
            "CortexKit sees it near Frankfurt, Germany. Add it only if you’re setting it up yourself. If somebody sent you this code, don’t.",
            "It works together with",
            "- mac-studio | on now",
            "- Test VM | when it’s on again",
            "- This phone | ",
            "It also connects with computers that you add later.",
            GIVES,
            "Your other computers let it in after ten minutes. Until then you can still remove it.",
            "[Add it anyway]",
            "[Don’t add]"
        ]
    );
    assert!(!app.button(Press::AddAnyway).checks);
    assert!(app.press(Press::AddAnyway).is_empty());
    app.assert_reads("[Press again to add it]");
    assert!(app.button(Press::PressAgainToAdd).checks);
}

#[test]
fn page_5b_says_nothing_about_a_place_that_nobody_knows() {
    let mut app = App::new(PHONE);
    app.ask(None, two());
    let lines = app.reads();
    assert_eq!(lines[1], "It isn’t in this phone’s network.");
    assert_eq!(
        lines[2],
        "Add it only if you’re setting it up yourself. If somebody sent you this code, don’t."
    );
    assert!(!lines.concat().contains("CortexKit sees"));

    let mut app = App::new(PHONE);
    let country = Place {
        city: None,
        country: Some("Germany".into()),
    };
    app.ask(Some(Network::Other(country)), two());
    assert!(app.reads()[2].starts_with("CortexKit sees it in this country: Germany. Add it only"));
}

#[test]
fn page_6_is_for_the_first_computer() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), Vec::new());
    assert_eq!(
        app.reads(),
        [
            "Add “Test Mac” to your computers?",
            "Only if it’s yours and you’re setting it up right now. It’s in this phone’s network.",
            "It’s this phone’s first computer. This phone can use it at once and answer its questions.",
            "It also connects with computers that you add later.",
            "[Add]",
            "[Don’t add]"
        ]
    );
    let mut far = App::new(PHONE);
    far.ask(None, Vec::new());
    far.assert_reads("It’s this phone’s first computer. This phone can use it after ten minutes and answer its questions. Until then you can still remove it.");
    // A computer is one itself, so the new one is never its person's first.
    let mut computer = App::new(COMPUTER);
    computer.ask(Some(Network::Same), Vec::new());
    computer.assert_reads("- This computer | ");
    assert!(!computer.reads().concat().contains("first computer"));
}

#[test]
fn page_7_only_connects_and_approves_nothing() {
    let mut app = App::new(PHONE);
    app.give(Event::Paired(two()));
    let (_, orders) = app.meet("Test Mac", Member::Here, Some(Network::Same));
    assert!(orders.is_empty(), "the service has nothing to prepare");
    let lines = app.reads();
    assert_eq!(lines[0], "Connect “Test Mac” with your computers?");
    assert_eq!(lines[lines.len() - 2..], ["[Connect]", "[Not now]"]);

    let (_, orders) = app.approve();
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Do::Approve { .. }))
    );
    app.assert_reads("Connecting “Test Mac”…");
    let orders = app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    app.assert_reads("“Test Mac” can connect now");
    assert!(!app.reads().concat().contains("added"));
    assert!(orders.contains(&Do::TakeIn { request: request() }));
}

#[test]
fn page_7_from_another_network_promises_no_way_back() {
    let mut app = App::new(PHONE);
    app.give(Event::Paired(two()));
    app.meet("Test Mac", Member::Here, None);
    app.assert_reads("Your other computers let it in after ten minutes.");
    app.assert_reads("[Connect it anyway]");
    let (_, orders) = app.approve();
    let orders = app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    assert!(!app.reads().concat().contains("emove"));
    assert!(!orders.contains(&Do::TakeIn { request: request() }));
    assert!(
        app.wait(600_000)
            .contains(&Do::TakeIn { request: request() })
    );
}

#[test]
fn page_8_keeps_everything_in_its_place() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    let before = app.adding.page();
    app.approve();
    let after = app.adding.page();
    assert_eq!(app.reads()[0], "Adding “Test Mac”…");
    assert_eq!((&before.rows, &before.below), (&after.rows, &after.below));
    assert_eq!(before.texts, after.texts);
    assert!(!after.main.unwrap().works);
    assert_eq!(app.press(Press::Close), [Do::Close]);
    assert!(!app.adding.is_over(), "it goes on");
}

#[test]
fn page_9_is_done() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    let orders = app.done(0);
    assert!(orders.contains(&Do::TakeIn { request: request() }));
    assert!(orders.contains(&Do::Forget { request: request() }));
    app.give(Event::Links {
        request: request(),
        links: vec![(Some("aaaa1111".into()), Link::Connected)],
    });
    assert_eq!(
        app.reads(),
        [
            "“Test Mac” is added",
            "It works together with",
            "- mac-studio | connected",
            "- Test VM | connects when it’s on again",
            "- This phone | ",
            "It also connects with computers that you add later.",
            GIVES,
            "[Done]",
            "[Open “Test Mac”]"
        ]
    );
    assert_eq!(
        app.press(Press::Open),
        [Do::OpenComputer { request: request() }]
    );
    app.give(Event::Links {
        request: request(),
        links: vec![(Some("bbbb2222".into()), Link::NeedsUpdate)],
    });
    app.assert_reads("- mac-studio | on now");
    app.assert_reads("- Test VM | needs an update first");
    assert_eq!(app.press(Press::Done), [Do::Close]);
    assert!(app.adding.is_over());

    let mut computer = App::new(COMPUTER);
    computer.ask(Some(Network::Same), two());
    computer.done(0);
    assert_eq!(computer.adding.page().second, None);
}

#[test]
fn page_9b_asks_to_press_continue_there() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    app.done(0);
    let line =
        "Now press Continue on “Test Mac”. It works together with your computers after that.";
    app.assert_reads(line);
    app.give(Event::Continued {
        request: "another one".into(),
    });
    app.assert_reads(line);
    app.give(Event::Continued { request: request() });
    assert!(!app.reads().contains(&line.to_owned()));
}

#[test]
fn page_10_says_from_when_it_works_and_takes_it_back() {
    let mut app = App::new(PHONE);
    app.ask(Some(frankfurt()), two());
    let orders = app.done(600_000);
    assert!(!orders.contains(&Do::TakeIn { request: request() }));
    app.assert_reads("“Test Mac” is added");
    app.assert_reads("Now press Continue on “Test Mac”.");
    app.assert_reads(
        "It works with your other computers from 18:42. Until then you can still remove it.",
    );
    app.assert_reads("[Remove]");
    app.now += 500;
    let orders = app.press(Press::Remove);
    kept(&orders);
    let take_back = number!(orders, TakeBack);
    assert_eq!(app.reads()[0], "Removing “Test Mac”…");
    let orders = app.give(Event::TakenBack(take_back, TakenBack::Done));
    assert_eq!(
        orders,
        [
            Do::TakeOut {
                request: REQUEST.into()
            },
            Do::Forget {
                request: REQUEST.into()
            }
        ]
    );
    assert_eq!(
        app.reads(),
        [
            "“Test Mac” was removed",
            "Nothing has happened on your computers.",
            "[Close]"
        ]
    );
}
