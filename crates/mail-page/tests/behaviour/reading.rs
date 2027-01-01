//! What is asked and when, what counts of it, and what is kept.

use mail_page::{Do, Event, Lost, Mail, On, Page, Watched, facts::WhyNot, page::Press};
use serde_json::json;

use crate::{
    app::{App, BIRCH, OAK, STUDIO, account, all_new, body, computer, fonso, name, part},
    pages::{with_everything, with_two},
    services::{CEDAR, MIRA},
};

fn asked(app: &App) -> Vec<(&str, &str)> {
    app.asked
        .iter()
        .map(|order| match order {
            Do::Ask { computer, .. } => (computer.as_str(), name(order)),
            _ => panic!(),
        })
        .collect()
}

fn watched(app: &App) -> Vec<(&str, &str)> {
    let mut all: Vec<_> = app
        .watches
        .iter()
        .map(|order| match order {
            Do::Watch {
                computer,
                operation,
                ..
            } => (computer.as_str(), operation.part),
            _ => panic!(),
        })
        .collect();
    all.sort_unstable();
    all
}

#[test]
fn the_row_is_there_only_if_one_computer_has_everything() {
    let mut app = App::new();
    app.meet();
    assert!(app.mail.row().is_shown);
    let whole = app.computers[0].clone();
    let without = |id: &str, operation: Option<&str>| {
        let mut one = whole.clone();
        match operation {
            None => one.parts.retain(|part| part.id != id),
            Some(operation) => {
                for part in one.parts.iter_mut().filter(|part| part.id == id) {
                    part.operations.retain(|held| held != operation);
                }
            }
        }
        one
    };
    let mut old_gmail = without("cerebellum", None);
    for part in &mut old_gmail.parts {
        part.features.retain(|held| held != "gmail-addresses/v1");
    }
    let mut lacking = vec![
        without("basal", None),
        without("prefrontal", None),
        without("entorhinal", None),
        old_gmail,
    ];
    lacking.extend(crate::app::REGISTRY.map(|one| without("entorhinal", Some(one))));
    for one in lacking {
        let mut app = App::new();
        app.computers = vec![one.clone()];
        app.meet();
        assert!(!app.mail.row().is_shown, "{:?}", one.parts);
        assert!(app.asked.is_empty());
        // It only takes that computer out.
        let mut other = whole.clone();
        other.key = STUDIO.into();
        app.computers.push(other);
        app.meet();
        assert!(app.mail.row().is_shown);
        assert_eq!(asked(&app), [(STUDIO, "mail.assignments_read")]);
    }
    for id in ["plexus", "cerebellum"] {
        let mut app = App::new();
        app.computers = vec![without(id, None)];
        app.meet();
        assert!(app.mail.row().is_shown, "one source is enough");
    }
}

#[test]
fn the_fonsos_own_computer_is_asked_or_else_the_next_one_that_answers() {
    let mut app = App::new();
    app.give(Event::Home(Some(OAK.into())));
    app.computers.push(computer(STUDIO, "studio", true));
    let account = app.services.accounts[0].clone();
    app.services.assign(MIRA, &account, all_new());
    app.start();
    assert_eq!(app.mail.asks(), Some(OAK));
    app.set_answers(OAK, false);
    assert_eq!(app.mail.asks(), Some(BIRCH));
    assert!(
        !app.button(Press::AssignAddress).works,
        "it has to answer first"
    );
    app.answer_all();
    assert!(app.button(Press::AssignAddress).works);
    // An open page stays with its computer, and the list goes back to the Fonso's.
    app.open("billing@example.com");
    app.set_answers(OAK, true);
    assert_eq!(app.mail.asks(), Some(BIRCH));
    app.give(Event::Back);
    assert_eq!(app.mail.asks(), Some(OAK));
}

#[test]
fn a_computer_without_a_current_list_is_passed_over_and_asked_again_later() {
    let mut app = App::new();
    app.services.apart.insert(BIRCH.into());
    app.start();
    assert_eq!(app.mail.asks(), Some(OAK));
    app.services.apart.insert(OAK.into());
    app.signal();
    assert_eq!(app.mail.asks(), None);
    assert!(!app.button(Press::AssignAddress).works);
    app.assert_reads("Not checked since 14:06");
    let asks = app.mail.wakes_at().unwrap() - app.now.steady;
    assert!((1..=60_000).contains(&asks));
    app.services.apart.clear();
    app.press(Press::TryAgain);
    app.answer_all();
    assert_eq!(app.mail.asks(), Some(BIRCH));
    assert!(app.button(Press::AssignAddress).works);
}

#[test]
fn the_list_is_read_for_the_row_and_watched_only_while_mail_is_open() {
    let mut app = with_two();
    app.give(Event::Closed);
    assert!(app.watches.is_empty() && app.mail.page().is_none());
    assert_eq!(app.mail.row().addresses, Some(2));
    app.give(Event::Opened);
    // The registry tells about all Fonsos, and each source about its own computer.
    assert_eq!(watched(&app), [(BIRCH, "entorhinal")]);
    app.answer_all();
    assert_eq!(
        watched(&app),
        [
            (BIRCH, "cerebellum"),
            (BIRCH, "entorhinal"),
            (BIRCH, "plexus")
        ]
    );
    app.press(Press::AssignAddress);
    app.answer_all();
    assert_eq!(watched(&app).len(), 5, "Oak's sources, too");
    app.give(Event::Back);
    assert_eq!(watched(&app).len(), 3);
    assert!(app.give(Event::Back).contains(&Do::Close));
    assert!(app.watches.is_empty());
}

#[test]
fn a_watch_that_ended_reads_once_more_and_is_opened_again_after_a_pause() {
    let mut app = App::opened();
    let Some(Do::Watch { number, .. }) = app.watches.pop() else {
        panic!()
    };
    app.give(Event::Changed(Watched::Ended(number)));
    assert_eq!(asked(&app), [(BIRCH, "mail.assignments_read")]);
    assert!(app.watches.is_empty());
    app.answer_all();
    app.wait(1_000);
    assert_eq!(app.watches.len(), 1);
    // The old one has nothing to say any more.
    assert!(app.give(Event::Changed(Watched::New(number))).is_empty());
}

/// A list that was read before a watch has said that something is new can lack just that.
#[test]
fn an_answer_from_before_a_signal_doesnt_count() {
    let mut app = App::opened();
    let Do::Watch { number, .. } = app.watches[0] else {
        panic!()
    };
    app.give(Event::Changed(Watched::New(number)));
    let old = app.take("mail.assignments_read");
    let said = app.say(&old);
    let account = app.services.accounts[0].clone();
    app.services.assign(MIRA, &account, all_new());
    app.give(Event::Changed(Watched::New(number)));
    app.reply(&old, Ok(said));
    app.answer_all();
    app.assert_reads("- billing@example.com >");
}

#[test]
fn a_mailbox_is_only_asked_for_on_the_computer_that_looks() {
    let mut app = App::new();
    let all = app.services.accounts.clone();
    for one in &all {
        app.services.assign(MIRA, one, all_new());
    }
    app.meet();
    app.answer_all();
    app.give(Event::Opened);
    app.answer("mail.assignments_read");
    let mut states = asked(&app);
    states.retain(|(_, name)| *name == "mail.source_state");
    states.sort_unstable();
    assert_eq!(
        states,
        [
            (BIRCH, "mail.source_state"),
            (BIRCH, "mail.source_state"),
            (OAK, "mail.source_state")
        ]
    );
    app.answer_all();
    app.set_answers(OAK, false);
    app.assert_reads("  ! Oak isn’t answering, and Alfonso looks from there.");
    assert_eq!(
        app.reads()
            .iter()
            .filter(|line| line.contains("Last checked"))
            .count(),
        2
    );
    assert!(app.button(Press::AssignAddress).works);
}

#[test]
fn a_computer_that_couldnt_say_how_it_looks_is_asked_again() {
    let mut app = with_two();
    for number in app
        .watches
        .iter()
        .filter_map(|order| match order {
            Do::Watch {
                number, operation, ..
            } if operation.part == "plexus" => Some(*number),
            _ => None,
        })
        .collect::<Vec<_>>()
    {
        app.give(Event::Changed(Watched::New(number)));
    }
    let order = app.take("mail.source_state");
    app.assert_silent("can’t be checked");
    app.reply(&order, Err(Lost::MayHaveArrived));
    app.assert_reads("  ! This address can’t be checked right now.");
    app.wait(30_000);
    app.answer_all();
    app.assert_silent("can’t be checked");
}

#[test]
fn what_is_kept_has_the_assigned_addresses_and_never_the_list_to_pick_from() {
    let mut app = with_everything();
    app.pick("studio@example.com");
    app.answer_all();
    app.see_end();
    app.press(Press::Move);
    app.answer_all();
    let kept = app.kept.clone().unwrap();
    assert!(kept.contains("repairs@example.com") && kept.contains("studio@example.com"));
    for account in &app.services.accounts {
        let is_hers =
            ["repairs@example.com", "studio@example.com"].contains(&account.address.as_str());
        assert_eq!(kept.contains(&account.address), is_hers);
    }
    assert!(!kept.contains("Office") && !kept.contains("Birch"));

    // After a restart without a connection.
    let mut again = App::new();
    again.services = app.services;
    again.give(Event::Kept(Some(kept)));
    assert!(again.mail.row().is_shown);
    assert_eq!(again.mail.row().addresses, Some(2));
    again.now.steady = 5;
    again.now.wall += 86_400_000;
    again.give(Event::Opened);
    again.assert_reads("Not checked since 29 Dec, 14:06");
    again.assert_reads("- repairs@example.com");
    again.assert_silent("Last checked");
    assert!(again.page().buttons().iter().all(|button| !button.works));
    for button in again.page().buttons() {
        assert!(again.press_key(&button.key).is_empty());
    }
    assert!(again.asked.is_empty());
}

#[test]
fn what_cant_be_read_is_deleted() {
    let mut app = with_two();
    app.meet();
    let kept = app.kept.clone().unwrap();
    for text in ["", "{}", &kept.replace("\"v\":1", "\"v\":2"), &kept[..40]] {
        let mut app = App::new();
        assert_eq!(app.give(Event::Kept(Some(text.into()))), [Do::Forget]);
    }
    // It belongs to another Fonso.
    let on = On {
        device: mail_page::Device::IPhone,
    };
    let mut cedar = Mail::new(fonso(CEDAR, "Cedar"), on);
    assert_eq!(cedar.handle(app.now, Event::Kept(Some(kept))), [Do::Forget]);
}

#[test]
fn nothing_works_while_no_computer_answers() {
    let mut app = with_two();
    app.services.get("billing@example.com").gap = Some("gap-1".into());
    app.signal();
    let keys: Vec<_> = app
        .page()
        .buttons()
        .iter()
        .map(|button| button.key.clone())
        .collect();
    assert!(keys.len() >= 5);
    app.set_answers(BIRCH, false);
    app.set_answers(OAK, false);
    app.other.clear();
    assert!(app.page().buttons().iter().all(|button| !button.works));
    for key in &keys {
        assert!(app.press_key(key).is_empty());
    }
    assert!(app.other.is_empty() && matches!(app.page(), Page::List(_)));
}

#[test]
fn only_an_address_on_the_fonsos_computer_opens_its_page() {
    let mut app = with_everything();
    app.press(Press::AssignAddress);
    app.answer_all();
    let Page::Pick(page) = app.page() else {
        panic!()
    };
    let free: Vec<_> = page
        .rows
        .iter()
        .filter(|row| row.why_not.is_none())
        .collect();
    assert!(free.len() == 4 && free.iter().all(|row| row.mailbox.computer.id == BIRCH));
    for row in page.rows.iter().filter(|row| row.why_not.is_some()) {
        app.give(Event::Picked(row.key.clone()));
        assert!(matches!(app.page(), Page::Pick(_)), "{:?}", row.why_not);
    }
    // While nobody knows on which computer Mira works, no address can be taken.
    let key = free[0].key.clone();
    app.give(Event::Home(None));
    app.give(Event::Picked(key.clone()));
    let Page::Pick(page) = app.page() else {
        panic!()
    };
    assert!(page.rows.iter().all(|row| matches!(
        row.why_not,
        Some(WhyNot::HomeUnknown | WhyNot::Has | WhyNot::UseGmail)
    )));
    app.give(Event::Home(Some(BIRCH.into())));
    app.give(Event::Picked(key));
    assert!(matches!(app.page(), Page::Rule(_)));
}

#[test]
fn the_fonso_moves_while_the_page_stands_there() {
    let mut app = App::opened();
    app.pick("billing@example.com");
    app.answer_all();
    app.see_end();
    app.give(Event::Home(Some(OAK.into())));
    assert!(!app.button(Press::LimitAndAssign).works);
    app.assert_reads("Mira works on Oak. This mail is only in Gmail on Birch.");
}

#[test]
fn a_row_doesnt_move_under_a_finger() {
    let mut app = App::opened();
    app.press(Press::AssignAddress);
    app.answer("mail.assignments_read");
    let gmail = app.take("mail.source_addresses");
    let said = app.say(&gmail);
    app.reply(&gmail, Ok(said));
    app.services
        .accounts
        .push(account(BIRCH, "apple_mail", "a@example.com"));
    app.give(Event::Touching(true));
    let before = app.pick_keys();
    app.answer_all();
    assert_eq!(app.pick_keys(), before);
    app.give(Event::Touching(false));
    assert_eq!(app.pick_keys()[0].0, "a@example.com");
    // What the row says now counts, whatever stands under the finger.
    app.give(Event::Touching(true));
    let (_, key) = app.pick_keys().remove(0);
    app.services.accounts[3].reason = Some("not_readable".into());
    app.signal();
    assert!(app.reads().contains(&"- a@example.com >".to_owned()));
    app.give(Event::Picked(key));
    assert!(matches!(app.page(), Page::Pick(_)));
}

#[test]
fn a_computer_that_goes_takes_its_addresses_with_it_and_is_named() {
    let mut app = App::opened();
    app.press(Press::AssignAddress);
    app.answer_all();
    app.assert_reads("- garden@example.net");
    app.set_answers(OAK, false);
    app.assert_silent("garden@example.net");
    app.assert_reads("Oak isn’t answering, so its addresses aren’t listed.");
    app.assert_reads("- billing@example.com >");
}

#[test]
fn a_source_that_gives_nothing_yet_sends_nobody_there() {
    for by_feature in [true, false] {
        let mut app = App::new();
        let mut google = account(BIRCH, "apple_mail", "billing@example.com");
        google.reason = Some("use_gmail".into());
        app.services.accounts = vec![google];
        if by_feature {
            app.computers[0].parts[1] = part("plexus", &crate::app::SOURCE, &[]);
        } else {
            app.services.not_yet.insert((BIRCH.into(), "gmail".into()));
        }
        app.start();
        app.press(Press::AssignAddress);
        app.answer_all();
        app.assert_reads("  Comes with a later version");
        app.assert_silent("from Gmail");
    }
}

#[test]
fn a_press_belongs_to_the_page_it_was_made_on() {
    let mut app = with_two();
    let open = app.button(Press::Open).key;
    let assign = app.button(Press::AssignAddress).key;
    app.open("repairs@example.com");
    let unassign = app.button(Press::AskUnassign).key;
    for key in [&open, &assign] {
        assert!(app.press_key(key).is_empty());
        assert!(matches!(app.page(), Page::Rule(_)));
    }
    app.give(Event::Back);
    app.open("billing@example.com");
    app.press_key(&unassign);
    assert!(
        matches!(app.page(), Page::Rule(_)),
        "that was another address"
    );
    app.give(Event::Back);
    app.press_key(&open);
    assert!(matches!(app.page(), Page::List(_)), "and another visit");
}

#[test]
fn a_warning_about_missed_mail_stays_until_exactly_that_one_was_acknowledged() {
    let mut app = with_two();
    app.services.get("billing@example.com").gap = Some("gap-1".into());
    app.signal();
    let warning = "  ! Checks may have missed mail.";
    app.assert_reads(warning);
    let old = app.button(Press::Checked).key;
    // A newer one has taken its place, and the phone hasn't heard of it.
    app.services.get("billing@example.com").gap = Some("gap-2".into());
    app.press(Press::Checked);
    let order = app.take("mail.gap_seen");
    assert!(matches!(&order, Do::Ask { computer, checks: false, .. } if computer == BIRCH));
    assert_eq!(body(&order)["params"]["gap_id"], "gap-1");
    app.assert_reads("  ([I’ve checked …])".replace(['[', ']'], "").as_str());
    let said = app.say(&order);
    app.reply(&order, Ok(said));
    app.assert_reads("Something changed. Check it before trying again.");
    app.answer_all();
    app.assert_reads(warning);
    assert!(app.press_key(&old).is_empty(), "the button of the old one");
    // Something worse hides the line, and the warning is still there afterwards.
    app.services.get("billing@example.com").state = json!({"code": "sign_in_needed"});
    app.signal();
    app.assert_silent("missed mail");
    app.services.get("billing@example.com").state = json!({"code": "ok"});
    app.signal();
    app.press(Press::Checked);
    app.answer("mail.gap_seen");
    app.assert_reads(warning);
    app.answer_all();
    app.assert_silent("missed mail");
    assert_eq!(app.services.get("billing@example.com").gap, None);
}

#[test]
fn buttons_open_what_a_phone_can_open() {
    let mut app = with_two();
    app.services.get("billing@example.com").state =
        json!({"code": "sign_in_needed", "credential_id": "oauth:work", "home_computer_id": OAK});
    app.services.get("repairs@example.com").state = json!({"code": "mail_closed"});
    app.signal();
    assert!(matches!(
        &app.press(Press::SignIn)[..],
        [Do::OpenSignIns { computer, credential: Some(id) }] if computer == OAK && *id == "oauth:work"
    ));
    // That computer doesn't take a sign-in from here, so there's only the sentence.
    app.computers[1].signs_in = false;
    app.meet();
    assert!(app.find(Press::SignIn).is_none());
    app.services.get("billing@example.com").state = json!({"code": "sign_in_needed"});
    app.signal();
    assert!(matches!(
        &app.press(Press::ConnectGmail)[..],
        [Do::OpenSignIns { computer, credential: None }] if computer == BIRCH
    ));
    app.services.get("billing@example.com").state = json!({"code": "ok"});
    app.services.get("billing@example.com").gap = Some("gap".into());
    app.signal();
    assert!(matches!(
        &app.press(Press::OpenGmail)[..],
        [Do::OpenGmail { address }] if *address == "billing@example.com"
    ));
    app.press(Press::AssignAddress);
    assert!(matches!(
        &app.press(Press::ConnectAccount)[..],
        [Do::OpenSignIns { computer, credential: None }] if computer == BIRCH
    ));
    app.give(Event::Back);
    app.open("billing@example.com");
    assert_eq!(app.press(Press::WhatCounts), [Do::OpenHelp]);
}

#[test]
fn two_computers_of_one_name_are_told_apart() {
    let mut app = App::new();
    app.computers[1].name = "Birch".into();
    let all = app.services.accounts.clone();
    app.services.assign(MIRA, &all[2], all_new());
    app.start();
    app.set_answers(OAK, false);
    app.assert_reads("  ! Birch · 0202 isn’t answering, and Alfonso looks from there.");
    app.computers[1].name = "den".into();
    app.meet();
    app.assert_reads("  ! den isn’t answering, and Alfonso looks from there.");
}

#[test]
fn a_connection_that_is_back_reads_everything_anew() {
    let mut app = with_two();
    app.give(Event::Online);
    assert!(!app.button(Press::AssignAddress).works);
    assert_eq!(asked(&app), [(BIRCH, "mail.assignments_read")]);
    app.answer("mail.assignments_read");
    assert_eq!(asked(&app).len(), 2, "and how each address stands");
    app.answer_all();
    assert!(app.button(Press::AssignAddress).works);
}

#[test]
fn a_late_or_strange_answer_changes_nothing() {
    let mut app = with_two();
    let before = app.reads();
    for number in [0, 1, 999] {
        assert!(
            app.give(Event::Answer {
                number,
                answer: Ok(b"{}".to_vec()),
            })
            .is_empty()
        );
    }
    app.signal();
    assert_eq!(app.reads(), before);
}
