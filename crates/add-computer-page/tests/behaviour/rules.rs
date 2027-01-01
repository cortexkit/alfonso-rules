//! The rules that aren't rows of a table.

use add_computer_page::{
    Approved, Checked, Computer, Do, Event, Kept, Link, Member, Network, NotTaken, On, Phase,
    Prepared, Press, Receipt, Refusal, Sent, System, TakenBack, Title, tries,
};

use crate::app::{
    AT_1842, App, COMPUTER, PHONE, added, computer, frankfurt, kept, name, number, request, two,
};

fn near() -> App {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    app
}

fn far() -> App {
    let mut app = App::new(PHONE);
    app.ask(Some(frankfurt()), two());
    app
}

const FAR: &str = "It isn’t in this phone’s network.";

#[test]
fn the_decision_is_exactly_what_stood_there() {
    let mut app = far();
    app.press(Press::AddAnyway);
    app.now += 500;
    let orders = app.press(Press::PressAgainToAdd);
    let [Do::Check { decision, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(decision.request, request());
    assert_eq!(decision.name, name("Test Mac"));
    assert_eq!(decision.computers, ["aaaa1111", "bbbb2222"]);
    assert!(decision.from_other_network && !decision.only_connects);
    assert_eq!(decision.replaces, None);
}

#[test]
fn a_check_for_another_question_does_not_count() {
    let changes: [fn(&mut App, u64); 2] = [
        |app, exchange| {
            app.give(Event::Network(exchange, frankfurt()));
        },
        |app, _| {
            app.give(Event::Paired(two()[..1].to_vec()));
        },
    ];
    for change in changes {
        let mut app = App::new(PHONE);
        let exchange = app.ask(Some(Network::Same), two());
        let check = app.say_yes();
        assert!(!app.adding.page().main.unwrap().works);
        change(&mut app, exchange);
        assert!(
            app.adding.page().main.unwrap().works,
            "the question stands there again"
        );
        assert!(app.give(Event::Checked(check, Checked::Passed)).is_empty());
        assert_eq!(app.adding.page().title, Title::Add);
    }
}

#[test]
fn a_computer_that_is_paired_meanwhile_is_not_in_it() {
    let mut app = near();
    let rows = app.adding.page().rows;
    let mut paired = two();
    paired.insert(0, computer("cccc3333", "den", true));
    app.give(Event::Paired(paired));
    assert_eq!(app.adding.page().rows, rows);
    let (_, orders) = app.approve();
    assert!(!format!("{orders:?}").contains("cccc3333"));
    // Whether one is on is only a word beside its name, and a check that is open still counts.
    let mut app = near();
    let check = app.say_yes();
    let mut paired = two();
    paired[1].on_now = true;
    app.give(Event::Paired(paired));
    app.assert_reads("- Test VM | on now");
    number!(app.give(Event::Checked(check, Checked::Passed)), Store);
}

fn asking() -> Vec<Computer> {
    let mut paired = two();
    paired.iter_mut().for_each(|one| one.asks_there = true);
    paired
}

#[test]
fn a_computer_that_asks_somebody_there_says_so_before_the_yes() {
    let mut app = App::new(COMPUTER);
    app.ask(Some(Network::Same), asking());
    let lines = [
        "- mac-studio | asks somebody there first",
        "- Test VM | asks somebody there first",
    ];
    assert_eq!(app.reads()[3..5], lines, "whether it's on or not");
    // It's one of the computers that get the new one.
    let orders = app.press(Press::Add);
    let [Do::Check { number, decision }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(decision.computers, ["aaaa1111", "bbbb2222"]);
    let orders = app.give(Event::Checked(*number, Checked::Passed));
    assert_eq!(app.adding.page().title, Title::Adding);
    assert_eq!(app.reads()[3..5], lines);
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let receipt = number!(orders, AwaitReceipt);
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let orders = app.and_the_approval(orders);
    app.give(Event::Approved(number!(orders, Approve), added(0)));
    assert_eq!(app.adding.page().title, Title::Added);
    assert_eq!(app.reads()[3..5], lines, "nobody has said anything else");
    // From here on what the computers say counts.
    app.give(Event::Links {
        request: request(),
        links: vec![
            (Some("aaaa1111".into()), Link::Waiting),
            (Some("bbbb2222".into()), Link::Connected),
        ],
    });
    app.assert_reads("- mac-studio | on now");
    app.assert_reads("- Test VM | connected");
    // It was on during the question, and it's off now.
    app.give(Event::Links {
        request: request(),
        links: vec![(Some("aaaa1111".into()), Link::ConnectedWhenOn)],
    });
    app.assert_reads("- mac-studio | connects when it’s on again");
}

#[test]
fn whether_it_asks_somebody_there_is_only_a_word_beside_its_name() {
    let mut app = near();
    let check = app.say_yes();
    app.give(Event::Paired(asking()));
    app.assert_reads("- mac-studio | asks somebody there first");
    app.give(Event::Paired(two()));
    app.assert_reads("- mac-studio | on now");
    app.assert_reads("- Test VM | when it’s on again");
    number!(app.give(Event::Checked(check, Checked::Passed)), Store);
}

#[test]
fn a_computer_that_cannot_take_the_yes_does_not_ask_either() {
    let mut paired = asking();
    paired[0].takes_yes = false;
    let mut app = near();
    app.give(Event::Paired(paired.clone()));
    let mut begun = App::new(PHONE);
    begun.ask(Some(Network::Same), paired);
    for app in [&mut app, &mut begun] {
        app.assert_reads("Not connected with mac-studio. You can do that there later.");
        assert_eq!(app.adding.page().rows.len(), 2);
        app.assert_reads("- Test VM | asks somebody there first");
        let orders = app.press(Press::Add);
        let [Do::Check { decision, .. }] = &orders[..] else {
            panic!("{orders:?}")
        };
        assert_eq!(decision.computers, ["bbbb2222"]);
    }
}

#[test]
fn a_restart_still_knows_who_asks_somebody_there() {
    let mut app = App::new(COMPUTER);
    app.ask(Some(Network::Same), asking());
    let (stored, _) = app.approve();
    let (app, _) = App::restarted(COMPUTER, &stored);
    app.assert_reads("- mac-studio | asks somebody there first");
    // An older version has stored nothing about it.
    let text = stored.to_text().replace(",\"asks_there\":true", "");
    assert!(!text.contains("asks_there"));
    let (app, _) = App::restarted(COMPUTER, &Kept::from_text(&text));
    app.assert_reads("Almost done. This computer still has to reach CortexKit.");
    app.assert_reads("- mac-studio | on now");
}

#[test]
fn far_wins_and_stays() {
    let mut app = App::new(PHONE);
    let exchange = app.ask(Some(Network::Same), two());
    let add = app.button(Press::Add);
    app.give(Event::Network(exchange, frankfurt()));
    app.assert_reads(FAR);
    assert!(
        app.give(Event::Pressed(add.key)).is_empty(),
        "that yes was for another page"
    );
    app.give(Event::Network(exchange, Network::Same));
    app.assert_reads(FAR);
}

#[test]
fn a_late_or_strange_answer_about_the_network_is_another_network() {
    // It comes after the question.
    let mut app = App::new(PHONE);
    let exchange = app.ask(None, two());
    app.give(Event::Network(exchange, Network::Same));
    app.assert_reads(FAR);
    // It was said about the computer before.
    let mut app = App::new(PHONE);
    let first = app.exchange();
    app.give(Event::Exchanged(
        first,
        add_computer_page::Exchanged::NoMatch,
    ));
    app.press(Press::TypeInstead);
    let second = app.exchange();
    app.give(Event::Network(first, Network::Same));
    app.give(Event::Paired(two()));
    let met = add_computer_page::Exchanged::Met {
        name: "Test Mac".into(),
        member: Member::Here,
        network: None,
    };
    app.give(Event::Exchanged(second, met));
    app.assert_reads(FAR);
    // It says both.
    let mut app = App::new(PHONE);
    app.give(Event::Paired(two()));
    let exchange = app.exchange();
    app.give(Event::Network(exchange, frankfurt()));
    let met = add_computer_page::Exchanged::Met {
        name: "Test Mac".into(),
        member: Member::Here,
        network: Some(Network::Same),
    };
    app.give(Event::Exchanged(exchange, met));
    app.assert_reads(FAR);
    for kind in [
        None,
        Some(""),
        Some("SAME"),
        Some("same_proved"),
        Some("other"),
    ] {
        assert_ne!(Network::read(kind, Default::default()), Network::Same);
    }
}

/// The exchange encrypts the decision once, when the check has passed, and can't do it a second time. So no later news changes the decision.
#[test]
fn after_the_check_nothing_brings_the_question_back() {
    let mut app = App::new(PHONE);
    let exchange = app.ask(Some(Network::Same), two());
    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Passed));
    let page = app.adding.page();
    assert!(app.give(Event::Network(exchange, frankfurt())).is_empty());
    assert!(app.give(Event::Paired(two()[..1].to_vec())).is_empty());
    assert_eq!(app.adding.page(), page);
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let receipt = number!(orders, AwaitReceipt);
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let orders = app.and_the_approval(orders);
    // The service compares the networks itself, also after an answer that got lost.
    app.give(Event::Approved(
        number!(orders, Approve),
        Approved::NoAnswer,
    ));
    let orders = app.wait(1_000);
    let refused = Approved::Refused(Refusal::NetworkDiffers);
    let orders = app.give(Event::Approved(number!(orders, Approve), refused));
    number!(orders, Decline);
    app.assert_reads("CortexKit refused this. Start again with a new code.");
}

/// The other computers fetch the signed statements as soon as they hear of the approval. So it's not enough to order both in this sequence: the
/// answer to the statements comes first, or five seconds without one.
#[test]
fn the_approval_waits_until_the_statements_have_arrived() {
    for answer in [
        Sent::Arrived,
        Sent::NoAnswer,
        Sent::Refused(Refusal::Busy),
        Sent::Refused(Refusal::Mistake),
    ] {
        let mut app = near();
        let (_, receipt) = app.send();
        let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
        let orders = app.give(Event::Stored(number!(orders, Store), true));
        let [Do::HandOut { number, .. }] = orders[..] else {
            panic!("{orders:?}")
        };
        let orders = app.give(Event::HandedOut(number, answer));
        assert!(matches!(orders[..], [Do::Approve { .. }]), "{orders:?}");
    }

    let mut app = near();
    let (_, receipt) = app.send();
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    app.give(Event::Stored(number!(orders, Store), true));
    assert!(app.wait(4_999).is_empty());
    assert!(
        app.give(Event::Online).is_empty(),
        "nothing else ends the pause"
    );
    let orders = app.wait(1);
    assert!(matches!(orders[..], [Do::Approve { .. }]), "{orders:?}");
}

#[test]
fn a_network_that_comes_back_sends_at_once() {
    let mut app = near();
    let (_, orders) = app.approve();
    app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    let mut number = number!(orders, Approve);
    assert!(app.give(Event::Online).is_empty(), "it's on its way");
    for _ in 0..8 {
        app.give(Event::Approved(number, Approved::NotSent));
        number = number!(app.wait(30_000), Approve);
    }
    app.give(Event::Approved(number, Approved::NotSent));
    let number = number!(app.give(Event::Online), Approve);
    assert!(app.give(Event::Online).is_empty(), "it's on its way");
    app.give(Event::Approved(number, Approved::NotSent));
    let before = app.now;
    assert_eq!(
        app.adding.wakes_at(),
        Some(before + 1_000),
        "the shortest pause again"
    );
    // It lets no time run out.
    let mut app = near();
    app.now += 3_600_000;
    let page = app.adding.page();
    assert!(app.give(Event::Online).is_empty());
    assert_eq!(app.adding.page(), page);
}

#[test]
fn what_is_stored_says_how_far_it_got() {
    let mut app = far();
    let (deciding, receipt) = app.send();
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    let approving = kept(&orders);
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let orders = app.and_the_approval(orders);
    let orders = app.give(Event::Approved(number!(orders, Approve), added(600_000)));
    let is_added = kept(&orders);
    app.now += 500;
    let removing = kept(&app.press(Press::Remove));
    for (kept, phase) in [
        (deciding, Phase::Deciding),
        (approving, Phase::Approving),
        (is_added, Phase::Added),
        (removing, Phase::Removing),
    ] {
        assert_eq!(kept.phase(), Some(phase));
        assert_eq!(Kept::from_text(&kept.to_text()), kept);
    }
    assert_eq!(Kept::from_text("").phase(), None);
}

#[test]
fn two_presses_are_apart() {
    let mut app = far();
    app.press(Press::AddAnyway);
    app.now += 499;
    assert!(app.press(Press::PressAgainToAdd).is_empty());
    app.now += 1;
    number!(app.press(Press::PressAgainToAdd), Check);
    // Far comes between the two: then both begin anew.
    let mut app = far();
    let first = app.button(Press::AddAnyway);
    app.give(Event::Pressed(first.key));
    app.now += 5_000;
    assert!(
        app.give(Event::Pressed(first.key)).is_empty(),
        "the first button isn't the second"
    );
}

#[test]
fn a_cancelled_check_leads_back_without_a_word() {
    let mut app = near();
    let before = app.reads();
    let check = app.say_yes();
    assert!(
        app.give(Event::Checked(check, Checked::Cancelled))
            .is_empty()
    );
    assert_eq!(app.reads(), before);
    let mut app = far();
    let before = app.reads();
    let check = app.say_yes();
    app.give(Event::Checked(check, Checked::Cancelled));
    assert_eq!(app.reads(), before, "with the first of the two presses");
}

#[test]
fn a_check_that_could_not_be_done_says_why() {
    let mut app = near();
    let check = app.say_yes();
    app.give(Event::Checked(check, Checked::NoAnswer));
    app.assert_reads("This phone can’t reach CortexKit.");
    assert!(app.adding.page().note.is_some());
    let check = app.say_yes();
    assert_eq!(app.adding.page().note, None);
    app.give(Event::Checked(check, Checked::NoScreenLock));
    app.assert_reads(
        "This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.",
    );
    let android = On {
        system: System::Android,
        ..PHONE
    };
    for (on, line) in [
        (
            android,
            "This phone has no screen lock, so it can’t check that it’s you. Set one up in Settings first.",
        ),
        (
            COMPUTER,
            "This computer has no password, so it can’t check that it’s you. Set one up first.",
        ),
    ] {
        let mut app = App::new(on);
        app.ask(Some(Network::Same), two());
        let check = app.say_yes();
        app.give(Event::Checked(check, Checked::NoScreenLock));
        app.assert_reads(line);
    }
    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Refused(Refusal::Elsewhere)));
    number!(orders, Decline);
    app.assert_reads("“Test Mac” belongs to another account. Take it out there first.");
}

#[test]
fn what_the_service_prepared_is_asked_for_anew_after_four_minutes() {
    let mut app = near();
    app.now += 240_000;
    let check = app.say_yes();
    app.give(Event::Checked(check, Checked::Cancelled));
    app.now += 1;
    let orders = app.press(Press::Add);
    let prepare = number!(orders, Prepare);
    assert!(!app.adding.page().main.unwrap().works);
    number!(app.give(Event::Prepared(prepare, Prepared::Ready)), Check);
    // Nobody answers: the question stands there again and says so.
    let mut app = near();
    app.now += 240_001;
    let prepare = number!(app.press(Press::Add), Prepare);
    app.give(Event::Prepared(prepare, Prepared::NoAnswer));
    app.assert_reads("This phone can’t reach CortexKit.");
    assert!(app.adding.page().main.unwrap().works);
    // A refusal replaces it.
    app.now += 240_001;
    let prepare = number!(app.press(Press::Add), Prepare);
    app.give(Event::Prepared(prepare, Prepared::Refused(Refusal::Full)));
    app.assert_reads("Your account has as many computers as it can have. Remove one first.");
}

#[test]
fn the_receipt_has_sixty_seconds() {
    let mut app = near();
    let (_, number) = app.send();
    app.now += 60_000;
    let orders = app.give(Event::Receipt(number, Receipt::Stored));
    number!(orders, Store);
    assert_eq!(app.adding.page().title, Title::Adding);

    let mut app = near();
    let (_, number) = app.send();
    app.now += 60_001;
    let orders = app.give(Event::Receipt(number, Receipt::Stored));
    number!(orders, Decline);
    app.assert_reads("“Test Mac” wasn’t added. It didn’t confirm in time.");

    let mut app = near();
    let (_, number) = app.send();
    number!(app.wait(60_000), Decline);
    app.assert_reads("“Test Mac” wasn’t added. It didn’t confirm in time.");
    assert!(app.give(Event::Receipt(number, Receipt::Stored)).is_empty());
}

#[test]
fn a_restart_before_the_receipt_declines() {
    let mut app = near();
    let (stored, _) = app.send();
    let (mut app, orders) = App::restarted(PHONE, &stored);
    app.assert_reads("“Test Mac” wasn’t added. It didn’t confirm in time.");
    let mut decline = number!(orders, Decline);
    // It says so until the service has heard it, and only then what is stored goes away.
    for _ in 0..3 {
        assert!(
            app.give(Event::Declined(decline, Sent::NoAnswer))
                .is_empty()
        );
        decline = number!(app.wait(4_000), Decline);
    }
    let orders = app.give(Event::Declined(decline, Sent::Arrived));
    assert_eq!(orders, [Do::Forget { request: request() }]);
    assert!(app.adding.is_over());
}

#[test]
fn a_restart_after_the_receipt_brings_it_to_its_end() {
    let mut app = near();
    let (stored, _) = app.approve();
    let (mut app, orders) = App::restarted(PHONE, &stored);
    app.assert_reads("Almost done. This phone still has to reach CortexKit.");
    let orders = app.and_the_approval(orders);
    let orders = app.give(Event::Approved(number!(orders, Approve), added(0)));
    app.assert_reads("“Test Mac” is added");
    assert!(orders.contains(&Do::TakeIn { request: request() }));
}

#[test]
fn a_restart_during_the_ten_minutes_takes_it_in_only_after_them() {
    let mut app = far();
    let orders = app.done(600_000);
    let (mut app, orders) = App::restarted(PHONE, &kept(&orders));
    app.assert_reads("“Test Mac” is added");
    assert!(
        !app.reads().concat().contains("emove"),
        "nobody knows whether that still works"
    );
    let orders = app.give(Event::Approved(number!(orders, Approve), added(1_000)));
    assert!(orders.is_empty());
    app.assert_reads("[Remove]");
    let look = number!(app.wait(1_000), Approve);
    assert_eq!(
        app.give(Event::Approved(look, added(0))),
        [
            Do::TakeIn { request: request() },
            Do::Forget { request: request() }
        ]
    );
    assert!(
        app.adding
            .page()
            .second
            .is_none_or(|button| button.press != Press::Remove)
    );
}

#[test]
fn something_stored_that_cannot_be_read_took_too_long() {
    let good = {
        let mut app = near();
        app.approve().0.to_text()
    };
    for text in [
        "".to_owned(),
        "{}".to_owned(),
        good.replace("\"v\":1", "\"v\":2"),
        good.replace("approving", "a_new_step"),
        good[..good.len() - 1].to_owned(),
    ] {
        let kept = add_computer_page::Kept::from_text(&text);
        assert_eq!(kept.request(), None);
        let mut app = App {
            adding: add_computer_page::Adding::kept(PHONE, kept),
            now: 7,
        };
        assert!(app.give(Event::Woke).is_empty());
        app.assert_reads("It took too long. The new computer shows a new code.");
    }
}

#[test]
fn a_lost_line_sends_the_same_again() {
    let mut app = near();
    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Passed));
    let orders = app.give(Event::Stored(number!(orders, Store), true));
    let decision = |orders: &[Do]| {
        orders
            .iter()
            .find_map(|order| match order {
                Do::Send { decision, .. } => Some(decision.clone()),
                _ => None,
            })
            .unwrap()
    };
    let first = decision(&orders);
    let old = number!(orders, Send);
    app.give(Event::Sent(old, Sent::NoAnswer));
    let orders = app.wait(1_000);
    assert_eq!(decision(&orders), first);
    assert!(
        app.give(Event::Sent(old, Sent::Refused(Refusal::Mistake)))
            .is_empty()
    );
    assert_eq!(
        app.adding.page().title,
        Title::Adding,
        "an old answer changes nothing"
    );
}

#[test]
fn times_run_out_only_when_the_app_says_so() {
    let mut app = App::new(PHONE);
    let number = app.exchange();
    app.now += 3_600_000;
    app.give(Event::Paired(two()));
    let met = add_computer_page::Exchanged::Met {
        name: "Test Mac".into(),
        member: Member::Here,
        network: None,
    };
    app.give(Event::Exchanged(number, met));
    assert_eq!(
        app.adding.page().title,
        Title::Connect,
        "the answer had come while the app slept"
    );
    app.give(Event::Woke);
    app.assert_reads("It took too long. The new computer shows a new code.");
}

#[test]
fn connected_is_only_said_of_a_connection() {
    let mut app = near();
    app.done(0);
    let mut says = |link| {
        app.give(Event::Links {
            request: request(),
            links: vec![(Some("bbbb2222".into()), link)],
        });
        app.reads()
            .into_iter()
            .find(|line| line.starts_with("- Test VM"))
            .unwrap()
    };
    let read = |state, why, at| Link::read(state, why, at).unwrap();
    assert_eq!(
        says(read("granted", None, None)),
        "- Test VM | connects when it’s on again"
    );
    assert_eq!(
        says(read("waiting", Some("account"), None)),
        "- Test VM | connects when it’s on again"
    );
    assert_eq!(
        says(read("waiting", Some("time"), Some(AT_1842))),
        "- Test VM | lets it in at 18:42"
    );
    assert_eq!(
        says(read("waiting", Some("person"), None)),
        "- Test VM | asks somebody there first"
    );
    assert_eq!(
        says(read("refused", Some("ended"), None)),
        "- Test VM | didn’t take it"
    );
    assert_eq!(says(Link::Connected), "- Test VM | connected");
    assert_eq!(Link::read("something new", None, None), None);
}

#[test]
fn a_computer_that_did_not_take_it_says_why_below_the_rows() {
    let mut app = near();
    app.done(0);
    let rows = app.adding.page().rows.len();
    for (why, line) in [
        (
            "removed",
            "Test VM didn’t take “Test Mac”: somebody removed it there.",
        ),
        (
            "machine_already_paired",
            "Test VM didn’t take “Test Mac”: it’s paired with that machine already.",
        ),
        (
            "expired",
            "Test VM didn’t take “Test Mac”: it took too long.",
        ),
        ("ended", "Test VM didn’t take “Test Mac”."),
        ("changed", "Test VM didn’t take “Test Mac”."),
    ] {
        app.give(Event::Links {
            request: request(),
            links: vec![(
                Some("bbbb2222".into()),
                Link::read("refused", Some(why), None).unwrap(),
            )],
        });
        app.assert_reads(line);
        assert_eq!(app.adding.page().rows.len(), rows);
    }
    assert_eq!(
        Link::read("refused", None, None),
        Some(Link::NotTaken(NotTaken::Other))
    );
}

#[test]
fn nothing_about_another_request_counts() {
    let mut app = near();
    app.done(0);
    let page = app.adding.page();
    let another = || "01R0R1N840Q8ZQJ9PJ4BEBPP25".to_owned();
    app.give(Event::Links {
        request: another(),
        links: vec![(Some("aaaa1111".into()), Link::Connected)],
    });
    assert!(
        app.give(Event::RemovedElsewhere { request: another() })
            .is_empty()
    );
    assert_eq!(app.adding.page(), page);
}

#[test]
fn taking_back_never_becomes_added_again_by_itself() {
    let mut app = far();
    app.done(600_000);
    app.now += 499;
    assert!(
        app.press(Press::Remove).is_empty(),
        "“Close” stood there a moment ago"
    );
    app.now += 1;
    let orders = app.press(Press::Remove);
    let stored = kept(&orders);
    let mut number = number!(orders, TakeBack);
    assert_eq!(app.wait(600_000), [], "a person stands before the check");
    for _ in 0..4 {
        assert!(
            app.give(Event::TakenBack(number, TakenBack::NoAnswer))
                .is_empty()
        );
        number = number!(app.wait(20_000), TakeBack);
        assert_eq!(app.adding.page().title, Title::Removing);
        assert!(!app.button(Press::Remove).works);
    }
    // A check that is stopped now doesn't say what became of the tries before it.
    assert!(
        app.give(Event::TakenBack(number, TakenBack::Stopped))
            .is_empty()
    );
    assert_ne!(app.adding.page().title, Title::Added);
    assert!(app.button(Press::Remove).works);

    let (mut app, orders) = App::restarted(PHONE, &stored);
    assert_eq!(app.adding.page().title, Title::Removing);
    let orders = app.give(Event::TakenBack(number!(orders, TakeBack), TakenBack::Done));
    assert!(orders.contains(&Do::TakeOut { request: request() }));
    app.assert_reads("“Test Mac” was removed");
}

#[test]
fn a_check_that_was_stopped_before_taking_back_leaves_it_as_it_was() {
    for (answer, note) in [(TakenBack::Stopped, false), (TakenBack::NoScreenLock, true)] {
        let mut app = far();
        app.done(600_000);
        app.now += 500;
        let number = number!(app.press(Press::Remove), TakeBack);
        app.give(Event::TakenBack(number, answer));
        assert_eq!(app.adding.page().title, Title::Added);
        assert_eq!(app.adding.page().note.is_some(), note);
        assert!(app.button(Press::Remove).works);
    }
}

#[test]
fn it_joined_before_it_was_taken_back() {
    let mut app = far();
    app.done(600_000);
    app.now += 500;
    let number = number!(app.press(Press::Remove), TakeBack);
    let orders = app.give(Event::TakenBack(number, TakenBack::Joined));
    assert_eq!(
        orders,
        [
            Do::TakeIn { request: request() },
            Do::Forget { request: request() }
        ]
    );
    app.assert_reads(
        "“Test Mac” is in your account by now. Remove it in the list of your computers.",
    );
}

#[test]
fn another_device_takes_it_back() {
    let news = || Event::RemovedElsewhere { request: request() };
    let end = [
        Do::TakeOut { request: request() },
        Do::Forget { request: request() },
    ];
    let mut app = far();
    app.done(600_000);
    assert_eq!(app.give(news()), end);
    app.assert_reads("“Test Mac” was removed");
    let mut app = far();
    let (_, orders) = app.approve();
    let approve = number!(orders, Approve);
    assert_eq!(app.give(Event::Approved(approve, Approved::TakenBack)), end);
    app.assert_reads("“Test Mac” was removed");
    assert!(app.wait(86_400_000).is_empty());
}

#[test]
fn no_needs_no_check_and_locks_nothing() {
    let mut app = near();
    let orders = app.press(Press::DontAdd);
    let [
        Do::Decline {
            number,
            request: Some(which),
        },
        Do::Close,
    ] = &orders[..]
    else {
        panic!("{orders:?}")
    };
    assert_eq!(*which, request());
    assert!(
        app.give(Event::Declined(*number, Sent::Arrived)).is_empty(),
        "nothing was stored"
    );
    assert!(app.adding.is_over());
    // Swiping the question away is a no as well.
    let mut app = near();
    number!(app.give(Event::Closed), Decline);
    // Also while the check is open.
    let mut app = near();
    let check = app.say_yes();
    app.press(Press::DontAdd);
    assert!(app.give(Event::Checked(check, Checked::Passed)).is_empty());
}

#[test]
fn a_no_that_comes_after_the_yes_keeps_the_page() {
    let mut app = near();
    let no = app.button(Press::DontAdd);
    app.approve();
    assert!(app.give(Event::Pressed(no.key)).is_empty());
    // Closing goes through on whatever page it arrives, and stops nothing.
    let close = app.button(Press::Close);
    app.give(Event::Closed);
    assert_eq!(app.adding.page().title, Title::Adding);
    assert_eq!(app.give(Event::Pressed(close.key)), [Do::Close]);
}

#[test]
fn a_yes_that_could_not_be_stored_is_not_sent() {
    let mut app = near();
    let check = app.say_yes();
    let orders = app.give(Event::Checked(check, Checked::Passed));
    let orders = app.give(Event::Stored(number!(orders, Store), false));
    number!(orders, Decline);
    assert!(!orders.iter().any(|order| matches!(order, Do::Send { .. })));
    app.assert_reads("This phone couldn’t save it. See whether it has any space left.");
    // The same with the receipt: what a restart wouldn't know can't be approved.
    let mut app = near();
    let (_, receipt) = app.send();
    let orders = app.give(Event::Receipt(receipt, Receipt::Stored));
    let orders = app.give(Event::Stored(number!(orders, Store), false));
    number!(orders, Decline);
    let (_, orders) = App::restarted(PHONE, &kept(&orders));
    number!(orders, Decline);
}

fn with(change: impl Fn(&mut Vec<Computer>)) -> App {
    let mut paired = two();
    paired.push(computer("dddd4444", "server", true));
    change(&mut paired);
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), paired);
    app
}

#[test]
fn a_computer_that_cannot_take_the_yes_stands_apart() {
    let mut app = with(|paired| paired[2].takes_yes = false);
    app.assert_reads("Not connected with server. You can do that there later.");
    assert!(!app.reads().iter().any(|line| line.starts_with("- server")));
    let (_, orders) = app.approve();
    assert!(!format!("{orders:?}").contains("dddd4444"));
    app.assert_reads("Not connected with server. You can do that there later.");
    with(|paired| {
        paired[1].takes_yes = false;
        paired[2].takes_yes = false;
    })
    .assert_reads("Not connected with Test VM and server. You can do that on each of them later.");
    // None of the paired computers takes the yes. Then there's no list, but nobody may call the new one this phone's first computer.
    let app = with(|paired| paired.iter_mut().for_each(|one| one.takes_yes = false));
    assert!(app.adding.page().rows.is_empty());
    app.assert_reads("This phone can use it at once and answer its questions.");
    app.assert_reads(
        "Not connected with mac-studio, Test VM and server. You can do that on each of them later.",
    );
    assert!(!app.reads().concat().contains("first computer"));
}

#[test]
fn one_that_stops_taking_the_yes_leaves_the_list() {
    let mut app = near();
    let check = app.say_yes();
    let mut paired = two();
    paired[0].takes_yes = false;
    app.give(Event::Paired(paired));
    assert!(app.give(Event::Checked(check, Checked::Passed)).is_empty());
    app.assert_reads("Not connected with mac-studio. You can do that there later.");
}

#[test]
fn an_earlier_entry_of_the_same_computer_is_named() {
    let mut app = with(|paired| paired[1].same_machine = true);
    app.assert_reads("It replaces the earlier entry “Test VM”.");
    let orders = app.press(Press::Add);
    let [Do::Check { decision, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    assert_eq!(decision.replaces.as_deref(), Some("bbbb2222"));
    assert_eq!(decision.computers, ["aaaa1111", "dddd4444"]);
}

#[test]
fn a_strangers_name_stays_between_its_marks() {
    let title = |stranger: &str| {
        let mut app = App::new(PHONE);
        app.give(Event::Paired(two()));
        app.meet(stranger, Member::Here, Some(frankfurt()));
        let lines = app.reads();
        // CortexKit's own sentences about the network never have the name in them.
        assert_eq!(lines[1], FAR);
        assert!(lines[2].starts_with("CortexKit sees it near Frankfurt, Germany."));
        lines[0].clone()
    };
    let around = |name: &str| format!("Connect “{name}” with your computers?");
    assert_eq!(title("Test\nMac"), around("Test Mac"));
    assert_eq!(title("a” is yours. Add “b"), around("a’ is yours. Add ‘b"));
    assert_eq!(title("evil\u{202e}caM"), around("evil\\u202ecaM"));
    assert_eq!(title("  \t "), around("?"));
    assert_eq!(title(&"x".repeat(64)), around(&"x".repeat(64)));
    assert_eq!(
        title(&"x".repeat(65)),
        around(&format!("{}…", "x".repeat(63)))
    );
}

#[test]
fn two_of_one_name_have_a_mark() {
    let app = with(|paired| {
        paired[2].name = "Test VM".into();
        paired[2].key = "bbbb2222bbbb2222".into();
        paired[0].key = "aaaa1111aaaa1111".into();
        paired[0].name = "Test\u{200b} VM".into();
    });
    let rows: Vec<String> = app
        .reads()
        .into_iter()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(
        rows,
        [
            "- Test VM · aaaa1111 | on now",
            // The first eight characters of these two are the same.
            "- Test VM · bbbb2222 | when it’s on again",
            "- Test VM · bbbb2222bbbb2222 | on now",
            "- This phone | ",
        ]
    );
}

#[test]
fn a_computer_with_the_name_of_the_new_one_has_a_mark_and_the_page_says_so() {
    let same = "Another one of your computers has the same name.";
    let mut app = App::new(PHONE);
    let mut paired = two();
    paired[0].name = "Test\u{200b} Mac".into();
    app.ask(Some(Network::Same), paired);
    assert_eq!(app.reads()[0], "Add “Test Mac” to your computers?");
    app.assert_reads("- Test Mac · aaaa1111 | on now");
    app.assert_reads("- Test VM | when it’s on again");
    app.assert_reads(same);
    assert!(!near().reads().contains(&same.to_owned()));
    // An entry that the new one replaces isn't another computer.
    let app = with(|paired| {
        paired[1].same_machine = true;
        paired[1].name = "Test Mac".into();
    });
    app.assert_reads("It replaces the earlier entry “Test Mac”.");
    assert!(!app.reads().contains(&same.to_owned()));
}

#[test]
fn a_new_code_begins_from_nothing() {
    let mut app = near();
    app.give(Event::Woke);
    app.press(Press::DontAdd);
    let mut app = App::new(PHONE);
    let first = app.exchange();
    app.give(Event::Exchanged(
        first,
        add_computer_page::Exchanged::TooManyWrong { until: None },
    ));
    let close = app.button(Press::Close);
    assert_eq!(app.give(Event::Pressed(close.key)), [Do::Close]);
}

#[test]
fn ten_in_an_hour_and_thirty_in_a_day() {
    const MINUTE: i64 = 60_000;
    let now = 1_000 * 60 * MINUTE;
    assert_eq!(tries::wait_until(&[], now), None);
    let ten: Vec<i64> = (0..10).map(|at| now - at * MINUTE).collect();
    assert_eq!(tries::wait_until(&ten[..9], now), None);
    let until = now - 9 * MINUTE + 60 * MINUTE;
    assert_eq!(tries::wait_until(&ten, now), Some(until));
    assert_eq!(tries::wait_until(&ten, until), None, "then it works");
    let mut turned = ten.clone();
    turned.reverse();
    assert_eq!(tries::wait_until(&turned, now), Some(until), "in any order");
    // Thirty that lie apart: never ten in an hour.
    let thirty: Vec<i64> = (1..=30).map(|at| now - at * 40 * MINUTE).collect();
    assert_eq!(tries::wait_until(&thirty[..29], now), None);
    assert_eq!(tries::wait_until(&thirty, now), Some(now + 4 * 60 * MINUTE));
    // Somebody has set the clock back.
    let future = vec![now + 1_000 * MINUTE; 10];
    assert_eq!(tries::wait_until(&future, now), Some(now + 60 * MINUTE));
    assert_eq!(tries::wait_until(&[i64::MAX; 40], i64::MAX), None);
}
