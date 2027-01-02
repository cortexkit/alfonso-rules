//! Answers that get lost, and answers that come too late.

use project_move::{Came, Offers, Order, QUESTIONS};
use sentences::text;
use serde_json::{Value, json};

use crate::{
    computer::{Change, Computer, GARDEN, HOME, ORCHARD, PROJECT, Person},
    phone::{BOTH, Phone, Sent, button, says},
};

const NOT_KNOWN: &str = "It isn’t known yet whether it was moved.";

/// A move to Garden has gone out.
fn under_way() -> (Phone, Sent) {
    let mut phone = Phone::new(Computer::new());
    phone.asks_for(GARDEN);
    let sent = phone.moves();
    (phone, sent)
}

/// The same, its answer got lost, and the list doesn't show it.
fn unknown() -> (Phone, Sent) {
    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::Nothing);
    phone.passes(30);
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
    (phone, sent)
}

fn is_over(phone: &Phone) -> bool {
    let view = phone.view();
    view.sheet.is_none() && view.waits_for.is_none() && !view.row.is_working
}

#[test]
fn the_list_shows_that_it_was_moved() {
    let (mut phone, sent) = under_way();
    let _lost = phone.arrives(&sent);
    phone.ends(&sent, Came::Nothing);
    assert!(phone.sheet().is_working);
    assert_eq!(phone.place(), "Home");
    assert_eq!(phone.passes(1), 0);
    assert_eq!(phone.passes(1), 1);
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");
    assert_eq!(phone.page.wakes_at(), None);
}

#[test]
fn the_list_is_read_after_2_5_10_and_20_seconds_and_then_nobody_knows() {
    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::Nothing);
    let mut when = Vec::new();
    for second in 1..=40 {
        let wakes = phone.page.wakes_at();
        if phone.passes(1) > 0 {
            assert_eq!(wakes, Some(1_000 + second * 1_000));
            when.push(second);
        }
        let is_known = second < 20;
        assert_eq!(phone.sheet().is_working, is_known, "{second}");
        assert_eq!(phone.view().waits_for.is_some(), is_known);
    }
    assert_eq!(when, [2, 5, 10, 20]);
    let sheet = phone.sheet();
    assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
    assert_eq!(says(&sheet), [NOT_KNOWN]);
    assert_eq!(button(&sheet).unwrap(), "Try again");
    assert!(sheet.main.unwrap().asks_check);

    // Only a press sends it once more, with the same key and the same content.
    let again = phone.moves();
    assert_eq!((&again.key, &again.params), (&sent.key, &sent.params));
    assert_ne!(again.id, sent.id);
    assert_eq!(phone.view().waits_for, Some(QUESTIONS[1]));
    phone.goes_well(&again);
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");
    assert_eq!(phone.computer.moves.len(), 1);
}

/// The app was asleep, and all four times have passed.
#[test]
fn after_a_long_sleep_one_reading_is_enough() {
    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::Nothing);
    assert_eq!(phone.page.time(3_600_000), [Order::ReadPlaces]);
    assert!(phone.sheet().is_working);
    phone.page.set_places(Came::Nothing);
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
}

#[test]
fn readings_that_bring_nothing_end_as_well() {
    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::Nothing);
    for now in [3_000, 6_000, 11_000, 21_000] {
        assert_eq!(phone.page.time(now), [Order::ReadPlaces]);
    }
    assert!(phone.page.time(30_999).is_empty());
    assert!(phone.sheet().is_working);
    assert!(phone.page.time(31_000).is_empty());
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
}

#[test]
fn a_third_place_says_nothing_about_this_press() {
    for was_written in [true, false] {
        let (mut phone, sent) = under_way();
        if was_written {
            let _lost = phone.arrives(&sent);
        }
        phone.computer.somebody(&Change::Moves(Some(ORCHARD)));
        phone.ends(&sent, Came::Nothing);
        phone.passes(20);
        assert_eq!(phone.place(), "Orchard");
        assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);

        let again = phone.moves();
        phone.goes_well(&again);
        if was_written {
            // The computer answers as it did the first time. Where the project is, only the list says.
            assert_eq!(phone.computer.repeated, 1);
            assert!(is_over(&phone));
        } else {
            let sheet = phone.sheet();
            assert_eq!(
                text(&sheet.note.unwrap()),
                "Something has changed in the meantime. Look at it again."
            );
        }
        assert_eq!(phone.place(), "Orchard");
        assert_eq!(phone.computer.moves.len(), usize::from(was_written));
    }
}

#[test]
fn the_list_can_show_it_even_after_the_sheet_said_that_nobody_knows() {
    let (mut phone, sent) = unknown();
    let _lost = phone.arrives(&sent);
    phone.reads();
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");
}

#[test]
fn a_list_that_came_before_the_loss_has_said_it_already() {
    // The first sending was carried out late, and the list with it comes while the second one is out.
    for lost in [true, false] {
        let (mut phone, first) = unknown();
        let again = phone.moves();
        let _lost = phone.arrives(&first);
        phone.reads();
        assert!(phone.sheet().is_working);
        if lost {
            phone.ends(&again, Came::Nothing);
        } else {
            let answer = json!({"code": "hub_unavailable", "message": "x"});
            phone.hears(&again, &answer);
        }
        assert!(is_over(&phone));
        assert_eq!(phone.place(), "Garden");
    }
}

#[test]
fn an_answer_that_was_taken_for_lost_still_counts() {
    let (mut phone, sent) = unknown();
    phone.goes_well(&sent);
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");

    // Also while the second sending is out, which then changes nothing any more.
    let (mut phone, first) = unknown();
    let second = phone.moves();
    phone.goes_well(&first);
    assert!(is_over(&phone));
    phone.goes_well(&second);
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");
    assert_eq!(phone.computer.moves.len(), 1);

    // A no to the first says nothing about the second.
    let (mut phone, first) = unknown();
    let second = phone.moves();
    phone.hears(&first, &json!({"code": "operator_declined", "message": ""}));
    assert!(phone.sheet().is_working);
    phone.goes_well(&second);
    assert!(is_over(&phone));
}

/// “Nothing was moved” could be wrong then: the first sending can have done it.
#[test]
fn a_no_after_a_lost_answer_never_says_that_nothing_was_moved() {
    for refusal in [
        json!({"code": "hub_unavailable", "message": "hub unavailable"}),
        json!({"code": "identity_log_contended", "message": "waiting"}),
        json!({"code": "no_idea"}),
        json!({"code": "no_idea", "message": ""}),
    ] {
        let (mut phone, _) = unknown();
        let again = phone.moves();
        phone.hears(&again, &refusal);
        let sheet = phone.sheet();
        if phone.view().row.is_working {
            // Without a message it's no refusal that can be read, so this answer counts as lost, too.
            phone.passes(30);
        } else {
            assert_eq!(says(&sheet), [NOT_KNOWN], "{refusal}");
        }
        assert_eq!(says(&phone.sheet()), [NOT_KNOWN], "{refusal}");
        assert_eq!(button(&phone.sheet()).unwrap(), "Try again");
    }
    let (mut phone, _) = unknown();
    let again = phone.moves();
    phone.ends(&again, Came::NotSent);
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
}

#[test]
fn other_refusals_after_a_lost_answer_end_the_press() {
    let (mut phone, first) = unknown();
    phone.computer.refuses = Some(("caller_forbidden", Some("Not from here.")));
    let again = phone.moves();
    phone.goes_well(&again);
    assert_eq!(says(&phone.sheet()), ["Not from here."]);
    assert!(!phone.view().row.is_working);
    // If the first one has done it all the same, its sheet goes as soon as the list says so.
    phone.computer.refuses = None;
    let _lost = phone.arrives(&first);
    phone.reads();
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");

    // The person says no to the second question: back to a sheet with a new preview and a new key.
    let (mut phone, first) = unknown();
    phone.computer.person = Person::Declines;
    let again = phone.moves();
    phone.goes_well(&again);
    assert_eq!(button(&phone.sheet()).unwrap(), "Move");
    assert_ne!(phone.moves().key, first.key);
}

#[test]
fn these_refusals_are_lost_answers() {
    let started = |started: &str| {
        json!({"code": "odd", "message": "Odd.", "detail": {"causes": [
            {"code": "odd_cause", "group": "other", "started": started}]}})
    };
    for (answer, is_lost) in [
        (
            json!({"code": "hub_write_unsettled", "message": "x", "detail": {"op_id": "1"}}),
            true,
        ),
        (json!({"code": "hub_not_ready", "message": "x"}), true),
        (json!({"error": {"code": "hub_not_ready"}}), true),
        (started("unknown"), true),
        (started("yes"), true),
        (started("no"), false),
        (json!({"code": "hub_unavailable", "message": "x"}), false),
    ] {
        let (mut phone, sent) = under_way();
        phone.hears(&sent, &answer);
        assert_eq!(phone.view().row.is_working, is_lost, "{answer}");
    }
}

#[test]
fn a_closed_sheet_changes_nothing_at_the_computer() {
    let (mut phone, sent) = under_way();
    phone.page.closes();
    let view = phone.view();
    assert!(view.sheet.is_none() && view.row.is_working);
    assert_eq!(view.waits_for, Some(QUESTIONS[1]));
    // “Change” shows the press that is out and no list.
    phone.page.changes();
    assert!(phone.view().list.is_none() && phone.sheet().is_working);
    phone.page.closes();
    phone.goes_well(&sent);
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Garden");

    // A lost answer is followed all the same, and what became of it is asked at the next “Change”.
    let (mut phone, sent) = under_way();
    phone.page.closes();
    phone.ends(&sent, Came::Nothing);
    assert_eq!(phone.passes(30), 4);
    assert!(!phone.view().row.is_working);
    phone.page.changes();
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
    phone.page.closes();
    phone.page.changes();
    assert!(phone.view().list.is_some());

    // A no doesn't call the person back.
    let (mut phone, sent) = under_way();
    phone.page.closes();
    phone.hears(&sent, &json!({"code": "odd", "message": "Odd."}));
    assert!(is_over(&phone));
    assert_eq!(phone.place(), "Home");
}

/// Closes the page and opens it again, as a new object or the same one.
fn opens_anew(phone: &mut Phone, is_new: bool) {
    if is_new {
        phone.page = Phone::new(Computer::new()).page;
    }
    phone.page.leaves();
    let orders = phone.page.opens();
    assert!(phone.does(orders).is_empty());
}

#[test]
fn an_answer_for_the_page_before_only_reads_the_list() {
    for is_new in [true, false] {
        let (mut phone, sent) = under_way();
        opens_anew(&mut phone, is_new);
        assert!(is_over(&phone));
        // On the new page there's another press under way, which that answer isn't about.
        phone.asks_for(ORCHARD);
        let other = phone.presses_as("other");
        phone.goes_well(&sent);
        assert!(phone.sheet().is_working);
        assert_eq!(phone.place(), "Garden");
        phone.goes_well(&other);
        assert_eq!(
            text(&phone.sheet().note.unwrap()),
            "Something has changed in the meantime. Look at it again."
        );

        let (mut phone, sent) = under_way();
        phone.page.leaves();
        let answer = phone.arrives(&sent).to_string();
        assert!(
            (phone.page.ended(1, &sent.id, Came::Said(answer.as_bytes()))).is_empty(),
            "the page is closed"
        );
    }
}

#[test]
fn a_preview_for_the_page_before_opens_nothing() {
    for is_new in [true, false] {
        let mut phone = Phone::new(Computer::new());
        phone.page.changes();
        let old = phone.page.chooses(GARDEN);
        opens_anew(&mut phone, is_new);
        assert!(phone.does(old.clone()).is_empty());
        assert!(phone.view().sheet.is_none());
        phone.page.changes();
        let new = phone.page.chooses(ORCHARD);
        assert!(phone.does(old).is_empty());
        assert!(phone.view().sheet.is_none());
        assert!(phone.does(new).is_empty());
        assert_eq!(
            text(&phone.sheet().title),
            "Move Harbour walk into Orchard?"
        );
    }
}

#[test]
fn try_again_waits_until_the_computer_offers_it_again() {
    let (mut phone, _) = unknown();
    phone.page.set_offers(Offers::default());
    assert_eq!(says(&phone.sheet()), [NOT_KNOWN]);
    assert!(phone.sheet().main.is_none());
    assert!(phone.presses().is_empty());
    phone.page.set_offers(BOTH);
    assert_eq!(button(&phone.sheet()).unwrap(), "Try again");
    let again = phone.moves();
    phone.goes_well(&again);
    assert_eq!(phone.place(), "Garden");
}

/// The service was set up anew, and its numbers begin again.
#[test]
fn a_list_with_other_numbers_counts() {
    let mut phone = Phone::new(Computer::new());
    let mut list: Value = phone.computer.places();
    list["result"]["generation"] = json!(1);
    list["result"]["incarnation"] = json!("fedcba9876543210");
    list["result"]["projects"][0]["workspaceId"] = json!(ORCHARD);
    assert_eq!(list["result"]["projects"][0]["projectId"], PROJECT);
    phone
        .page
        .set_places(Came::Said(list.to_string().as_bytes()));
    assert_eq!(phone.place(), "Orchard");
    assert_ne!(phone.computer.place(), Some(Some(ORCHARD)));
    assert_eq!(phone.computer.place(), Some(Some(HOME)));
}

/// An app sets the sentences about the move apart, and after a loss other sentences stand in their place.
#[test]
fn a_sheet_says_whether_its_sentences_are_about_the_move() {
    let (mut phone, sent) = under_way();
    assert!(phone.sheet().says_what);
    phone.ends(&sent, Came::Nothing);
    assert!(phone.sheet().is_working && phone.sheet().says_what);
    let (phone, _) = unknown();
    assert!(!phone.sheet().says_what && phone.sheet().question.is_some());
}
