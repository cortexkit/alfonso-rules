//! Each row of the table of what goes wrong, and each refusal of the service.

use add_computer_page::{
    Approved, Do, Event, Exchanged, Failure, Field, Found, Member, Network, Prepared, Press,
    Receipt, Refusal, Sent, Text, TooOld,
};

use crate::app::{
    AT_1842, App, COMPUTER, DIGITS, PHONE, SCANNED, added, frankfurt, number, request, two,
};

/// Up to a look-up that ends in this way.
fn looked(found: Found) -> App {
    let mut app = App::new(PHONE);
    let number = number!(app.give(Event::Scanned(SCANNED.into())), LookUp);
    app.give(Event::Found(number, found));
    app
}

/// Up to an exchange that ends in this way.
fn exchanged(exchanged: Exchanged) -> App {
    let mut app = App::new(PHONE);
    let number = app.exchange();
    let orders = app.give(Event::Exchanged(number, exchanged));
    number!(orders, Decline);
    app
}

/// Up to an answer to the preparation.
fn prepared(prepared: Prepared) -> App {
    let mut app = App::new(PHONE);
    app.give(Event::Paired(two()));
    let (_, orders) = app.meet("Test Mac", Member::New, Some(Network::Same));
    app.give(Event::Prepared(number!(orders, Prepare), prepared));
    app
}

#[test]
fn a_code_that_did_not_match() {
    let app = exchanged(Exchanged::NoMatch);
    app.assert_reads("That code didn’t match. Use the one that the new computer shows now.");
    assert_eq!(app.adding.page().field, Some(Field::Scanner));
}

#[test]
fn a_code_that_nobody_has() {
    let app = looked(Found::Refused(Refusal::NoRequest));
    app.assert_reads("That code is no longer good. The new computer shows a new one.");
    assert_eq!(app.adding.page().field, Some(Field::Scanner));
}

#[test]
fn too_many_tries_here() {
    for app in [
        looked(Found::TooManyWrong {
            until: Some(AT_1842),
        }),
        exchanged(Exchanged::TooManyWrong {
            until: Some(AT_1842),
        }),
    ] {
        app.assert_reads("Too many codes that didn’t match.");
        app.assert_reads("Try again at 18:42.");
    }
    let tomorrow = AT_1842 + 14 * 60 * 60 * 1_000;
    looked(Found::TooManyWrong {
        until: Some(tomorrow),
    })
    .assert_reads("Try again tomorrow at 08:42.");
    looked(Found::TooManyWrong { until: None }).assert_reads("Try again later.");
}

#[test]
fn another_version() {
    looked(Found::TooOld(TooOld::Here)).assert_reads(
        "Update Alfonso on this phone. Then use the code that the new computer shows.",
    );
    exchanged(Exchanged::TooOld(TooOld::There))
        .assert_reads("The new computer needs a newer CortexKit.");
}

#[test]
fn a_full_account_before_the_check() {
    let mut app = prepared(Prepared::Refused(Refusal::Full));
    app.assert_reads("Your account has as many computers as it can have. Remove one first.");
    assert_eq!(app.press(Press::OpenComputers), [Do::OpenComputers]);
    looked(Found::Refused(Refusal::Full)).assert_reads("[Open the list of computers]");
}

#[test]
fn another_account() {
    let line = "“Test Mac” belongs to another account. Take it out there first.";
    prepared(Prepared::Refused(Refusal::Elsewhere)).assert_reads(line);
    exchanged(Exchanged::Met {
        name: "Test Mac".into(),
        member: Member::Elsewhere,
        network: Some(Network::Same),
    })
    .assert_reads(line);
}

#[test]
fn an_account_that_is_being_deleted() {
    looked(Found::Refused(Refusal::Deleting))
        .assert_reads("Your account is being deleted. Cancel that first.");
}

#[test]
fn three_from_other_networks() {
    let app = prepared(Prepared::Refused(Refusal::ThreeFar {
        until: Some(AT_1842),
    }));
    app.assert_reads("You have added three computers from other networks in the last 24 hours.");
    app.assert_reads("Try again at 18:42.");
    app.assert_reads("Or do it in the same network.");
}

#[test]
fn a_phone_that_is_signed_out() {
    let mut app = looked(Found::Refused(Refusal::SignedOut));
    app.assert_reads("Sign in first. Then use the code once more.");
    assert_eq!(app.press(Press::SignIn), [Do::SignIn]);
}

#[test]
fn the_code_works_once_more_after_a_refusal_that_did_not_use_it_up() {
    let mut app = looked(Found::Refused(Refusal::SignedOut));
    assert!(app.give(Event::Scanned(SCANNED.into())).is_empty());
    let mut full = looked(Found::Refused(Refusal::Full));
    assert!(full.give(Event::Scanned(SCANNED.into())).is_empty());
    let mut busy = looked(Found::NoAnswer);
    busy.press(Press::ScanAgain);
    number!(busy.give(Event::Scanned(SCANNED.into())), LookUp);
    // These lead to a page without the camera, so nothing repeats by itself.
    for app in [&mut app, &mut full] {
        assert_eq!(app.adding.page().field, None);
    }
}

#[test]
fn a_receipt_that_says_no() {
    for (receipt, line) in [
        (
            Receipt::AccountNotAccepted,
            "“Test Mac” didn’t accept the account. Start again there.",
        ),
        (
            Receipt::Storage,
            "“Test Mac” couldn’t save it. See whether its disk is full.",
        ),
        (
            Receipt::Expired,
            "It took too long. The new computer shows a new code.",
        ),
    ] {
        let mut app = App::new(PHONE);
        app.ask(Some(Network::Same), two());
        let (_, number) = app.send();
        let orders = app.give(Event::Receipt(number, receipt));
        app.assert_reads(line);
        let decline = number!(orders, Decline);
        assert!(
            !orders
                .iter()
                .any(|order| matches!(order, Do::Approve { .. }))
        );
        assert_eq!(
            app.give(Event::Declined(decline, Sent::Arrived)),
            [Do::Forget { request: request() }]
        );
        assert!(app.adding.is_over());
    }
}

#[test]
fn an_approval_that_does_not_get_through() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    let (_, orders) = app.approve();
    app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    app.give(Event::Approved(number!(orders, Approve), Approved::NotSent));
    app.assert_reads("Almost done. This phone still has to reach CortexKit.");
    let orders = app.wait(1_000);
    app.give(Event::Approved(number!(orders, Approve), added(0)));
    app.assert_reads("“Test Mac” is added");
}

#[test]
fn an_approval_that_never_left_ends_with_the_request() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    let (_, orders) = app.approve();
    let mut number = number!(orders, Approve);
    let begun = app.now;
    while app.now < begun + 700_000
        && !app
            .adding
            .page()
            .texts
            .contains(&Text::Failed(Failure::TooLong))
    {
        app.give(Event::Approved(number, Approved::NotSent));
        app.now = app.adding.wakes_at().unwrap();
        for order in app.give(Event::Woke) {
            if let Do::Approve { number: next, .. } = order {
                number = next;
            }
        }
    }
    app.assert_reads("It took too long. The new computer shows a new code.");
    assert!(app.now <= begun + 600_000);
}

#[test]
fn an_unclear_approval_is_never_called_not_added() {
    let mut app = App::new(PHONE);
    app.ask(Some(Network::Same), two());
    let (_, orders) = app.approve();
    app.give(Event::Approved(
        number!(orders, Approve),
        Approved::NoAnswer,
    ));
    for _ in 0..20 {
        app.wait(3_600_000);
        app.assert_reads("Almost done. This phone still has to reach CortexKit.");
    }
    app.wait(5 * 3_600_000);
    app.assert_reads(
        "It isn’t known whether “Test Mac” was added. Look at the list of your computers.",
    );
}

#[test]
fn a_clear_answer_ends_an_unclear_approval() {
    for refusal in [Refusal::NoRequest, Refusal::ChallengeOver] {
        let mut app = App::new(PHONE);
        app.ask(Some(Network::Same), two());
        let (_, orders) = app.approve();
        app.give(Event::Approved(
            number!(orders, Approve),
            Approved::NoAnswer,
        ));
        let orders = app.wait(1_000);
        app.give(Event::Approved(
            number!(orders, Approve),
            Approved::Refused(refusal),
        ));
        app.assert_reads("It took too long. The new computer shows a new code.");
    }
}

/// Every name in the service's contract. A new one there has to be read here first.
#[test]
fn every_refusal_has_a_sentence_or_cannot_reach_a_person() {
    let names = [
        "add_not_found",
        "enroll_limit",
        "key_limit",
        "account_deletion_pending",
        "device_approval_required",
        "rate_limited",
        "challenge_limit",
        "approval_unavailable",
        "add_busy",
        "enrolled_elsewhere",
        "enroll_conflict",
        "key_retired",
        "add_limit",
        "auth_failed",
        "not_found",
        "add_conflict",
        "bad_request",
        "signature_invalid",
        "challenge_expired",
        "companion_not_allowed",
        "a_name_from_next_year",
    ];
    let mut lines = Vec::new();
    for name in names {
        let app = prepared(Prepared::Refused(Refusal::named(name, None)));
        assert_eq!(app.adding.page().main.map(|one| one.works), Some(true));
        lines.push(format!("{name}: {}", app.reads()[1]));
    }
    assert_eq!(
        lines,
        [
            "add_not_found: It took too long. The new computer shows a new code.",
            "enroll_limit: Your account has as many computers as it can have. Remove one first.",
            "key_limit: Your account has as many computers as it can have. Remove one first.",
            "account_deletion_pending: Your account is being deleted. Cancel that first.",
            "device_approval_required: This phone can’t approve anything for your account yet.",
            "rate_limited: Too many tries in a short time.",
            "challenge_limit: Too many tries in a short time.",
            "approval_unavailable: CortexKit can’t add a computer at the moment.",
            "add_busy: CortexKit can’t add a computer at the moment.",
            "enrolled_elsewhere: “Test Mac” belongs to another account. Take it out there first.",
            "enroll_conflict: “Test Mac” is in your account already.",
            "key_retired: “Test Mac” can’t be added like this. Start again there.",
            "add_limit: You have added three computers from other networks in the last 24 hours.",
            "auth_failed: Sign in first. Then use the code once more.",
            "not_found: Computers can’t be added to your account like this yet.",
            "add_conflict: CortexKit refused this. Start again with a new code.",
            "bad_request: CortexKit refused this. Start again with a new code.",
            "signature_invalid: CortexKit refused this. Start again with a new code.",
            "challenge_expired: It took too long. The new computer shows a new code.",
            "companion_not_allowed: CortexKit refused this. Start again with a new code.",
            "a_name_from_next_year: CortexKit refused this. Start again with a new code.",
        ]
    );
}

#[test]
fn a_service_that_sees_another_network_changes_the_question() {
    let app = {
        let mut app = App::new(PHONE);
        app.give(Event::Paired(two()));
        let (_, orders) = app.meet("Test Mac", Member::New, Some(Network::Same));
        let refusal = Refusal::named("network_differs", None);
        let orders = app.give(Event::Prepared(
            number!(orders, Prepare),
            Prepared::Refused(refusal),
        ));
        assert!(matches!(
            orders[..],
            [Do::Prepare {
                from_other_network: true,
                ..
            }]
        ));
        app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
        app
    };
    app.assert_reads("It isn’t in this phone’s network.");
}

#[test]
fn nobody_answers() {
    let app = looked(Found::NoAnswer);
    app.assert_reads("This phone can’t reach CortexKit.");
    app.assert_reads("Try again later.");
    exchanged(Exchanged::NoAnswer)
        .assert_reads("The new computer didn’t answer. Use the code that it shows now.");
    prepared(Prepared::NoAnswer).assert_reads("This phone can’t reach CortexKit.");
    // And nobody says so.
    let mut app = App::new(COMPUTER);
    app.give(Event::Typed(DIGITS.into()));
    app.wait(30_000);
    app.assert_reads("This computer can’t reach CortexKit.");
    let mut app = App::new(PHONE);
    app.exchange();
    app.wait(60_000);
    app.assert_reads("The new computer didn’t answer. Use the code that it shows now.");
}

#[test]
fn a_question_ends_with_its_request() {
    let mut app = App::new(PHONE);
    app.ask(Some(frankfurt()), two());
    app.wait(600_000);
    app.assert_reads("It took too long. The new computer shows a new code.");
    app.press(Press::ScanAgain);
    assert_eq!(app.adding.page().field, Some(Field::Scanner));
}
