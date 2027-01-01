//! The code: what is one, what is said about something else, and that it never comes out again.

use add_computer_page::{Do, Event, Field, Press, typed};

use crate::app::{App, DIGITS, PHONE, SCANNED, number};

#[test]
fn the_digits_stand_in_three_groups() {
    for (text, in_groups, can_continue) in [
        ("", "", false),
        ("4711", "4711", false),
        ("47118", "4711 8", false),
        ("471183025519", "4711 8302 5519", true),
        ("4711-8302-5519", "4711 8302 5519", true),
        (" 4711\u{a0}8302\u{2011}5519\n", "4711 8302 5519", true),
        ("4711 8302 55191", "4711 8302 5519 1", false),
        ("4711 8302 551", "4711 8302 551", false),
        ("code 4711 8302 5519", "code 4711 8302 5519", false),
        ("٤٧١١ ٨٣٠٢ ٥٥١٩", "٤٧١١ ٨٣٠٢ ٥٥١٩", false),
        ("ckpair:AAQx12", "ckpair:AAQx12", true),
        ("ckpair:AAQx12\n", "ckpair:AAQx12\n", true),
        ("ckpair:", "ckpair:", false),
        ("a ckpair:AAQx12", "a ckpair:AAQx12", false),
    ] {
        let seen = typed(text);
        assert_eq!(
            (&*seen.in_groups, seen.can_continue),
            (in_groups, can_continue),
            "{text:?}"
        );
        assert_eq!(
            format!("{seen:?}"),
            format!("Typed {{ can_continue: {can_continue}, .. }}")
        );
    }
}

#[test]
fn only_twelve_digits_begin_a_look_up() {
    let mut app = App::new(PHONE);
    assert!(
        app.give(Event::Typed(DIGITS.into())).is_empty(),
        "the scanner stands there"
    );
    app.press(Press::TypeInstead);
    let before = app.adding.page();
    for text in ["", "4711 8302 551", "4711 8302 5519 1", "4711 8302 551x"] {
        assert!(app.give(Event::Typed(text.into())).is_empty());
        assert_eq!(app.adding.page(), before);
    }
    let orders = app.give(Event::Typed(DIGITS.into()));
    let [Do::LookUp { find, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(find.digits(), "4711");
}

#[test]
fn the_exchange_gets_the_code_once() {
    let mut scanner = App::new(PHONE);
    let mut keys = App::new(PHONE);
    keys.press(Press::TypeInstead);
    for (app, event, text, is_scanned) in [
        (&mut scanner, Event::Scanned(SCANNED.into()), SCANNED, true),
        (
            &mut keys,
            Event::Typed(DIGITS.into()),
            "471183025519",
            false,
        ),
    ] {
        let number = number!(app.give(event), LookUp);
        let orders = app.give(Event::Found(number, crate::app::taken()));
        assert!(
            app.give(Event::Found(number, crate::app::taken()))
                .is_empty()
        );
        assert_eq!(orders.len(), 1);
        let Some(Do::Exchange { code, .. }) = orders.into_iter().next() else {
            panic!("no exchange")
        };
        assert_eq!(code.is_scanned(), is_scanned);
        assert_eq!(code.into_exchange().as_str(), text);
    }
}

#[test]
fn what_is_not_a_code_has_a_sentence_and_is_never_shown() {
    let no_code =
        "That isn’t a code for adding a computer. Use the one that the new computer shows.";
    let other_use = "That code is for something else. Use the one that the new computer shows.";
    let newer = "Update Alfonso on this phone. Then use the code that the new computer shows.";
    let secret = &SCANNED[30..];
    let cases = [
        ("WIFI hunter2".to_owned(), no_code),
        ("4711 8302 5519".to_owned(), no_code),
        (String::new(), no_code),
        ("WIFI:T:WPA;S:den;P:hunter2;;".to_owned(), other_use),
        ("otpauth://totp/a?secret=hunter2".to_owned(), other_use),
        (
            format!("https://cortexkit.io.example/add#4711.{secret}"),
            other_use,
        ),
        (format!("http://cortexkit.io/add#4711.{secret}"), other_use),
        (format!("https://cortexkit.io/add#v2.4711.{secret}"), newer),
        (format!("https://cortexkit.io/add#4711.{secret}8"), newer),
        (format!("https://cortexkit.io/add#471.{secret}"), newer),
        // Its last character says more than 32 bytes have.
        (
            format!("https://cortexkit.io/add#4711.{}9", &secret[..42]),
            newer,
        ),
    ];
    for (scanned, line) in cases {
        let mut app = App::new(PHONE);
        assert!(app.give(Event::Scanned(scanned.as_str().into())).is_empty());
        app.assert_reads(line);
        assert_eq!(
            app.adding.page().field,
            Some(Field::Scanner),
            "it goes on scanning"
        );
        let all = format!("{:?} {:?} {:?}", app.adding, app.adding.page(), app.reads());
        assert!(!all.contains("hunter2") && !all.contains("AAEC"), "{all}");
        let page = app.adding.page();
        app.give(Event::Scanned(scanned.as_str().into()));
        assert_eq!(
            app.adding.page(),
            page,
            "the camera reads it many times in a second"
        );
    }
}

#[test]
fn a_used_code_before_the_camera_is_not_another_try() {
    let mut app = App::new(PHONE);
    let number = app.exchange();
    app.give(Event::Exchanged(
        number,
        add_computer_page::Exchanged::NoMatch,
    ));
    for _ in 0..50 {
        assert!(app.give(Event::Scanned(SCANNED.into())).is_empty());
    }
    let another = SCANNED.replace("4711", "4712");
    number!(app.give(Event::Scanned(another.into())), LookUp);
}

/// Neither the digits nor the 32 bytes stand in anything that can be logged or stored, from the first step to the last.
#[test]
fn the_code_is_nowhere() {
    for (event, secrets) in [
        (Event::Scanned(SCANNED.into()), ["AAECAwQ", "4711."]),
        (Event::Typed(DIGITS.into()), ["471183025519", "83025519"]),
    ] {
        let mut app = App::new(PHONE);
        if matches!(event, Event::Typed(_)) {
            app.press(Press::TypeInstead);
        }
        let mut seen = format!("{event:?}");
        let mut look = |app: &App, orders: &[Do]| {
            seen += &format!(
                "{:?}{orders:?}{:?}{:?}",
                app.adding,
                app.adding.page(),
                app.reads()
            );
        };
        let orders = app.give(event);
        look(&app, &orders);
        let orders = app.give(Event::Found(number!(orders, LookUp), crate::app::taken()));
        look(&app, &orders);
        let met = add_computer_page::Exchanged::Met {
            name: "Test Mac".into(),
            member: add_computer_page::Member::New,
            network: None,
        };
        let orders = app.give(Event::Exchanged(number!(orders, Exchange), met));
        look(&app, &orders);
        app.give(Event::Paired(crate::app::two()));
        app.give(Event::Prepared(
            number!(orders, Prepare),
            add_computer_page::Prepared::Ready,
        ));
        let (kept, orders) = app.approve();
        look(&app, &orders);
        seen += &kept.to_text();
        for secret in secrets {
            assert!(!seen.contains(secret), "{secret} is in {seen}");
        }
        assert!(
            !format!("{:?}", app.adding).contains("Test Mac"),
            "a name isn't logged"
        );
    }
}

/// A computer that has Alfonso already shows another code under “Add a phone”. It's the right one for it, so the person goes on with it.
#[test]
fn the_code_of_a_pairing_goes_to_the_pairing_and_ends_the_page() {
    const PAIRS: &str = "ckpair:AAQx12_4711-8302-5519";
    for by_keys in [false, true] {
        let give = |app: &mut App, text: &str| {
            app.give(if by_keys {
                Event::Typed(text.into())
            } else {
                Event::Scanned(text.into())
            })
        };
        let mut app = App::new(PHONE);
        if by_keys {
            app.press(Press::TypeInstead);
        }
        let mut orders = give(&mut app, &format!(" {PAIRS}\n"));
        assert_eq!(format!("{orders:?}"), "[PairInstead(PairingCode)]");
        let Some(Do::PairInstead(code)) = orders.pop() else {
            panic!("it's the only order")
        };
        assert_eq!(*code.into_pairing(), PAIRS);
        // The camera still reads it, and nothing comes of this page any more.
        assert!(give(&mut app, PAIRS).is_empty());
        assert!(give(&mut app, if by_keys { DIGITS } else { SCANNED }).is_empty());
    }

    // Once a code was taken, the page belongs to that computer.
    let mut app = App::new(PHONE);
    number!(app.give(Event::Scanned(SCANNED.into())), LookUp);
    assert!(app.give(Event::Scanned(PAIRS.into())).is_empty());
}
