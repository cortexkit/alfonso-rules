//! One press, one commit, and never anything that didn't stand on the page.

use mail_page::{Do, Event, Lost, Page, Standing, facts::Field, page::Press};
use serde_json::{Value, json};

use crate::{
    app::{App, BIRCH, OAK, all_new, body, name},
    pages::with_two,
    services::{CEDAR, MIRA},
};

fn commits(orders: &[Do]) -> usize {
    orders
        .iter()
        .filter(|order| name(order) == "mail.commit")
        .count()
}

/// The page of a new address, with everything seen that stands there.
fn ready() -> App {
    let mut app = App::opened();
    app.pick("billing@example.com");
    app.answer_all();
    app.see_end();
    app
}

fn is_list(app: &App) -> bool {
    matches!(app.page(), Page::List(_))
}

#[test]
fn one_press_assigns_if_the_page_has_said_everything() {
    let mut app = ready();
    app.give(Event::AddRule(Field::Subject));
    app.give(Event::TypedSubject("Invoice".into()));
    assert!(app.asked.is_empty(), "typing orders nothing");
    app.press(Press::LimitAndAssign);
    let prepare = app.take("mail.prepare");
    assert_eq!(
        body(&prepare)["params"]["change"]["rule"],
        json!({"subject_contains": "Invoice"})
    );
    let said = app.say(&prepare);
    let orders = app.reply(&prepare, Ok(said));
    assert_eq!(commits(&orders), 1, "the first press was enough");
    assert!(matches!(&orders[0], Do::Ask { checks: true, .. }));
    app.answer("mail.commit");
    assert!(!is_list(&app), "the page waits for the new list");
    app.answer_all();
    assert!(is_list(&app));
    app.assert_reads("- billing@example.com >");
    app.assert_reads("  “Invoice” in the subject");
    assert_eq!(app.services.book.len(), 1);
}

#[test]
fn the_early_review_is_never_committed() {
    let mut app = App::opened();
    app.pick("billing@example.com");
    let early = app.take("mail.prepare");
    assert_eq!(body(&early)["params"]["change"]["rule"], all_new());
    let said = app.say(&early);
    let id = said["result"]["review_id"].clone();
    let orders = app.reply(&early, Ok(said));
    assert_eq!(commits(&orders), 0);
    app.see_end();
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    let commit = app.take("mail.commit");
    assert_ne!(body(&commit)["params"]["review_id"], id);
}

/// Somebody presses before the page knows that access gets limited. Then the page says it, and nothing has happened.
#[test]
fn a_review_that_says_more_needs_a_second_press_and_its_end_in_sight() {
    let mut app = App::opened();
    app.pick("billing@example.com");
    app.take("mail.prepare");
    app.press(Press::Assign);
    let orders = app.answer("mail.prepare");
    assert_eq!(commits(&orders), 0);
    let button = app.button(Press::LimitAndAssign);
    assert!(!button.works && button.checks, "the box wasn't seen");
    app.assert_reads("  until the end was seen: [Scroll down to assign]");
    assert!(app.press_key(&button.key).is_empty());
    app.see_end();
    assert!(!app.reads().iter().any(|line| line.contains("Scroll down")));
    let orders = app.press(Press::LimitAndAssign);
    assert_eq!(commits(&orders), 1, "the review that stands there counts");
    app.answer_all();
    assert_eq!(app.done(), 1);
}

#[test]
fn a_wider_rule_says_so_first_and_a_narrower_one_is_saved_at_once() {
    let mut app = with_two();
    app.open("repairs@example.com");
    app.give(Event::AddRule(Field::From));
    app.give(Event::TypedFrom("ada@example.org".into()));
    app.give(Event::EndedFrom);
    app.press(Press::Save);
    let orders = app.answer("mail.prepare");
    assert!(matches!(&orders[..], [Do::Ask { checks: false, .. }]));
    app.answer_all();
    app.open("billing@example.com");
    app.give(Event::RemoveFrom("ada@example.org".into()));
    app.press(Press::Save);
    assert_eq!(commits(&app.answer("mail.prepare")), 0);
    app.assert_reads("The wider rule counts for mail that arrives after you save.");
    assert!(app.button(Press::Save).checks);
    let orders = app.press(Press::Save);
    assert!(matches!(&orders[..], [Do::Ask { checks: true, .. }]));
    app.answer_all();
    assert_eq!(app.done(), 2);
}

#[test]
fn an_edit_ends_the_review() {
    let mut app = with_two();
    app.open("billing@example.com");
    app.give(Event::RemoveRule(Field::From));
    app.press(Press::Save);
    app.answer("mail.prepare");
    let old = app.button(Press::Save).key;
    app.give(Event::TypedSubject("Inv".into()));
    app.assert_silent("The wider rule");
    assert!(app.press_key(&old).is_empty(), "it's another page now");
    app.press(Press::Save);
    assert!(app.is_asked("mail.prepare") && !app.is_asked("mail.commit"));
    // The same while the review is on its way.
    let prepare = app.take("mail.prepare");
    app.give(Event::TypedSubject("In".into()));
    let said = app.say(&prepare);
    assert!(app.reply(&prepare, Ok(said)).is_empty());
    assert!(app.button(Press::Save).works);
    assert!(app.services.book.is_empty());
}

#[test]
fn a_review_ends_by_its_own_time_and_a_new_one_takes_its_place() {
    let mut app = with_two();
    app.open("billing@example.com");
    app.give(Event::RemoveRule(Field::From));
    app.press(Press::Save);
    app.answer("mail.prepare");
    app.now.wall += 300_000;
    let orders = app.press(Press::Save);
    assert_eq!(commits(&orders), 0);
    // It says what stood there already, so the same press goes on with it.
    assert_eq!(commits(&app.answer("mail.prepare")), 1);
    app.answer_all();
    assert_eq!(app.done(), 1);
}

#[test]
fn another_device_changes_the_address_and_what_was_typed_stays() {
    let mut app = with_two();
    app.open("billing@example.com");
    app.give(Event::RemoveRule(Field::From));
    app.press(Press::Save);
    app.answer("mail.prepare");
    let old = app.button(Press::Save).key;
    let held = app.services.get("billing@example.com");
    held.revision += 1;
    held.rule = all_new();
    app.signal();
    app.assert_reads("This assignment changed while you were editing.");
    app.assert_reads("Subject contains: Invoice");
    assert!(app.press_key(&old).is_empty());
    // Nobody has heard of it yet when it changes once more.
    app.services.get("billing@example.com").revision += 1;
    app.press(Press::Save);
    app.answer("mail.prepare");
    app.assert_reads("Something changed. Check it before trying again.");
    app.answer_all();
    app.assert_reads("Subject contains: Invoice");
    app.press(Press::Save);
    app.answer_all();
    assert_eq!(app.done(), 1);
    assert_eq!(app.services.get("billing@example.com").revision, 4);
}

#[test]
fn an_address_that_another_fonso_gets_meanwhile_is_moved_only_after_the_box_says_so() {
    let mut app = ready();
    let account = app.services.accounts[0].clone();
    app.services.assign(CEDAR, &account, all_new());
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    app.assert_reads("Cedar has this address now.");
    app.answer_all();
    assert!(!app.button(Press::Move).works, "another box stands there");
    app.assert_reads("| Cedar gets this mail today. When you move the address, Cedar no longer gets or opens it. What’s already in Cedar’s chats stays there.");
    app.see_end();
    app.press(Press::Move);
    app.answer_all();
    assert!(is_list(&app));
    assert_eq!(app.services.book[0].change["kind"], "move");
    assert_eq!(app.services.get("billing@example.com").agent, MIRA);
}

fn press_and_lose(app: &mut App, press: Press, arrives: bool) -> Do {
    app.press(press);
    app.answer("mail.prepare");
    let commit = app.take("mail.commit");
    if arrives {
        app.say(&commit);
    }
    app.reply(&commit, Err(Lost::MayHaveArrived));
    commit
}

#[test]
fn a_lost_answer_is_asked_for_and_nothing_is_committed_again() {
    let mut app = ready();
    press_and_lose(&mut app, Press::LimitAndAssign, false);
    let start = app.now.steady;
    let mut asked = Vec::new();
    for _ in 0..200 {
        while app.is_asked("mail.result") {
            let order = app.take("mail.result");
            asked.push((app.now.steady - start) / 1_000);
            app.reply(&order, Err(Lost::MayHaveArrived));
        }
        app.answer_all();
        assert!(app.mail.is_changing() || app.now.steady - start >= 120_000);
        assert_eq!(commits(&app.wait(1_000)), 0);
    }
    assert!(!app.mail.is_changing(), "nothing more happens by itself");
    assert_eq!(asked, [0, 1, 3, 7, 15, 31, 47, 63, 79, 95, 111]);
    app.assert_reads("Alfonso doesn’t know whether this change was made.");
    app.press(Press::CheckAgain);
    assert!(app.is_asked("mail.result"));
    app.answer_all();
    app.assert_reads("Alfonso doesn’t know whether this change was made.");
    assert!(!app.button(Press::LimitAndAssign).works);
    assert!(app.services.book.is_empty(), "it never arrived");
    // Whoever opens Mail anew reads what is true, and can go on from there.
    app.give(Event::Closed);
    app.give(Event::Opened);
    app.answer_all();
    assert!(app.button(Press::AssignAddress).works);
}

#[test]
fn the_result_of_a_lost_answer_ends_it() {
    for (arrives, done) in [(true, 1), (false, 0)] {
        let mut app = ready();
        press_and_lose(&mut app, Press::LimitAndAssign, arrives);
        app.assert_reads("This change may not have been made. Alfonso is checking.");
        assert!(app.is_asked("mail.result"));
        app.answer_all();
        assert_eq!(app.done(), done);
        assert_eq!(is_list(&app), arrives);
    }
}

#[test]
fn unassigning_is_one_press_without_a_check_and_isnt_repeated_either() {
    let mut app = with_two();
    // Its key doesn't count here. Taking access away works all the same.
    app.give(Event::Standing {
        computer: BIRCH.into(),
        standing: Standing::NotListed,
    });
    app.open("billing@example.com");
    app.press(Press::AskUnassign);
    let commit = press_and_lose(&mut app, Press::Unassign, true);
    assert!(matches!(commit, Do::Ask { checks: false, .. }));
    assert!(!app.button(Press::Unassign).works);
    let order = app.take("mail.result");
    app.reply(&order, Err(Lost::NotSent));
    assert_eq!(commits(&app.wait(600_000)), 0);
    app.answer_all();
    assert_eq!(app.services.book.len(), 1);
    assert_eq!(app.services.assigned.len(), 1);
}

/// If the app knows that the commit never left the phone, the press is over and nothing has happened.
#[test]
fn a_commit_that_wasnt_sent_needs_a_new_press_and_a_new_review() {
    let mut app = ready();
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    let first = app.take("mail.commit");
    app.reply(&first, Err(Lost::NotSent));
    app.assert_reads("The change couldn’t be made.");
    app.answer_all();
    assert!(app.services.book.is_empty());
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    let second = app.take("mail.commit");
    assert_ne!(
        body(&first)["params"]["request_id"],
        body(&second)["params"]["request_id"]
    );
}

#[test]
fn a_commit_without_any_answer_is_lost_after_a_while() {
    let mut app = ready();
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    let commit = app.take("mail.commit");
    let said = app.say(&commit);
    app.wait(299_000);
    assert!(
        !app.is_asked("mail.result"),
        "the person stands before the check"
    );
    app.wait(2_000);
    assert!(app.is_asked("mail.result"));
    // Its answer comes after all, and it still counts.
    app.reply(&commit, Ok(said));
    app.answer_all();
    assert!(is_list(&app) && app.done() == 1);
}

#[test]
fn a_refusal_that_proves_nothing_is_asked_for_like_a_lost_answer() {
    for detail in [json!({}), json!({"retryable": true})] {
        let mut app = ready();
        app.press(Press::LimitAndAssign);
        app.answer("mail.prepare");
        let commit = app.take("mail.commit");
        app.say(&commit);
        let refusal =
            json!({"error": {"code": "computer_unreachable", "message": "", "detail": detail}});
        app.reply(&commit, Ok(refusal));
        app.assert_reads("This change may not have been made. Alfonso is checking.");
        app.assert_silent("nothing was changed");
        app.answer_all();
        assert!(is_list(&app));
    }
}

#[test]
fn back_closes_the_page_and_the_list_shows_what_became_of_it() {
    let mut app = ready();
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    app.give(Event::Back);
    app.assert_reads("Waiting for the change…");
    assert!(!app.button(Press::AssignAddress).works);
    app.answer_all();
    app.assert_reads("- billing@example.com >");
    app.assert_silent("Waiting");

    let mut app = ready();
    app.services.declines = true;
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    app.give(Event::Back);
    app.answer_all();
    app.assert_reads("You weren’t verified. Nothing changed.");
    assert!(app.button(Press::AssignAddress).works);
    assert_eq!(app.done(), 0);
}

#[test]
fn back_before_the_review_is_there_takes_the_press_back() {
    let mut app = ready();
    app.press(Press::LimitAndAssign);
    let prepare = app.take("mail.prepare");
    app.give(Event::Back);
    assert!(matches!(app.page(), Page::Pick(_)));
    let said = app.say(&prepare);
    assert!(app.reply(&prepare, Ok(said)).is_empty());
    app.wait(600_000);
    assert!(app.services.book.is_empty());
}

/// Nobody else knows what became of it. But everybody's list shows what is true.
#[test]
fn the_computer_with_the_commit_goes_and_another_ones_list_ends_the_wait() {
    for arrives in [true, false] {
        let mut app = ready();
        press_and_lose(&mut app, Press::LimitAndAssign, arrives);
        app.set_answers(BIRCH, false);
        assert!(!app.is_asked("mail.result"));
        app.assert_reads("This change may not have been made. Alfonso is checking.");
        let order = app.take("mail.assignments_read");
        assert!(matches!(&order, Do::Ask { computer, .. } if computer == OAK));
        let said = app.say(&order);
        let orders = app.reply(&order, Ok(said));
        assert_eq!(commits(&orders), 0, "the review goes nowhere else");
        assert!(is_list(&app));
        let line = "- billing@example.com >";
        assert_eq!(app.reads().iter().any(|one| one == line), arrives);
        app.assert_silent("Alfonso is checking");
        app.set_answers(BIRCH, true);
        app.answer_all();
        assert_eq!(app.services.book.len(), usize::from(arrives));
    }
}

#[test]
fn the_computer_comes_back_in_time_and_is_asked_at_once() {
    let mut app = ready();
    app.computers.retain(|one| one.key == BIRCH);
    app.meet();
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    let commit = app.take("mail.commit");
    app.say(&commit);
    app.set_answers(BIRCH, false);
    app.wait(50_000);
    assert!(app.asked.is_empty());
    app.set_answers(BIRCH, true);
    assert!(app.is_asked("mail.result"));
    app.answer_all();
    assert!(is_list(&app) && app.services.book.len() == 1);
}

#[test]
fn a_computer_that_goes_before_the_review_is_there_leaves_everything_as_it_was() {
    let mut app = ready();
    app.press(Press::LimitAndAssign);
    app.set_answers(BIRCH, false);
    app.assert_reads("Alfonso can’t reach Birch.");
    assert!(!app.button(Press::LimitAndAssign).works);
    app.answer_all();
    app.set_answers(BIRCH, true);
    app.answer_all();
    assert!(app.services.book.is_empty());
    app.see_end();
    app.press(Press::LimitAndAssign);
    app.answer_all();
    assert_eq!(app.done(), 1);
}

#[test]
fn a_computer_without_the_others_refuses_and_nothing_is_kept_for_later() {
    let mut app = ready();
    app.services.apart.insert(BIRCH.into());
    app.press(Press::LimitAndAssign);
    app.answer("mail.prepare");
    app.assert_reads(
        "Birch can’t reach your other computers right now, so nothing was changed. Try again later.",
    );
    assert_eq!(commits(&app.wait(600_000)), 0);
}

#[test]
fn a_yes_that_doesnt_count_has_no_button() {
    for standing in [Standing::Waits, Standing::NotListed] {
        let mut app = App::opened();
        app.give(Event::Standing {
            computer: app.mail.asks().unwrap().to_owned(),
            standing,
        });
        app.pick("billing@example.com");
        assert!(app.find(Press::Assign).is_none());
        // The owner says yes on the computer.
        app.give(Event::Standing {
            computer: BIRCH.into(),
            standing: Standing::Counts,
        });
        app.answer_all();
        app.see_end();
        assert!(app.button(Press::LimitAndAssign).works);
    }
    // A wider rule needs the check, too, and nobody knows that before the review. A narrower one doesn't.
    let mut app = with_two();
    app.give(Event::Standing {
        computer: BIRCH.into(),
        standing: Standing::Waits,
    });
    app.open("billing@example.com");
    app.give(Event::RemoveRule(Field::From));
    app.press(Press::Save);
    assert_eq!(commits(&app.answer("mail.prepare")), 0);
    assert!(app.find(Press::Save).is_none());
    app.assert_reads("! Confirm this on Birch");
    app.give(Event::AddRule(Field::From));
    app.give(Event::TypedFrom("ada@example.org, bo@example.org".into()));
    app.give(Event::RemoveFrom("bo@example.org".into()));
    app.give(Event::TypedSubject("Invoice 2026".into()));
    app.give(Event::TypedFrom(String::new()));
    app.press(Press::Save);
    app.answer_all();
    assert_eq!(app.done(), 1);
}

#[test]
fn what_cant_be_read_as_a_review_commits_nothing() {
    let strange: [(&str, Value); 6] = [
        ("needs_presence", json!(false)),
        ("needs_presence", Value::Null),
        ("digest", Value::Null),
        ("agent_id", json!(CEDAR)),
        ("limits_now", Value::Null),
        (
            "change",
            json!({"kind": "unassign", "assignment_id": "x", "expected_revision": "1"}),
        ),
    ];
    for (member, value) in strange {
        let mut app = ready();
        app.press(Press::LimitAndAssign);
        let prepare = app.take("mail.prepare");
        let mut said = app.say(&prepare);
        said["result"][member] = value.clone();
        let orders = app.reply(&prepare, Ok(said));
        assert_eq!(commits(&orders), 0, "{member} {value}");
    }
}

#[test]
fn a_second_tap_on_the_same_button_does_nothing() {
    let mut app = ready();
    let key = app.button(Press::LimitAndAssign).key;
    assert_eq!(app.press_key(&key).len(), 1);
    assert!(app.press_key(&key).is_empty());
    app.answer("mail.prepare");
    assert!(app.press_key(&key).is_empty());
    app.answer_all();
    assert!(app.press_key(&key).is_empty());
    assert_eq!(app.services.book.len(), 1);
}

/// Somebody types a sender and presses the button at once. Leaving the field comes before the press, after it, or not at all.
#[test]
fn a_press_right_after_typing_counts_with_what_was_typed() {
    for order in 0..3 {
        let mut app = ready();
        app.give(Event::AddRule(Field::From));
        app.give(Event::TypedFrom("press@harbour.exam".into()));
        app.give(Event::TypedFrom("press@harbour.example".into()));
        app.answer_all();
        let button = app.button(Press::LimitAndAssign);
        assert!(button.works);
        if order == 0 {
            app.give(Event::EndedFrom);
        }
        app.press_key(&button.key);
        if order == 1 {
            app.give(Event::EndedFrom);
        }
        app.answer_all();
        assert_eq!(app.done(), 1, "order {order}");
        let change = &app.services.book[0].change;
        assert_eq!(
            change["rule"]["from"],
            json!(["press@harbour.example"]),
            "order {order}"
        );
    }
}

/// What isn't an address yet is never left out in silence.
#[test]
fn no_button_works_while_half_an_address_stands_in_the_field() {
    let mut app = ready();
    app.give(Event::AddRule(Field::From));
    app.give(Event::TypedFrom("press@".into()));
    app.answer_all();
    assert!(!app.button(Press::LimitAndAssign).works);
}
