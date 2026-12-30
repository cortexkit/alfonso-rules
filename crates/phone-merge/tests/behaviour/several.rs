//! The iPhone's cases about which computer a thing belongs to, under the same names, from `AskSeveralComputersTests`,
//! `ElicitationSeveralComputersTests` and `RoomsSeveralComputersTests`.
//!
//! The other cases of these files concern reading, sending and drawing, which this crate doesn't do. One of them is
//! left out because the rule is another one: `aSharedCardIdOpensTheNewestPendingCard`. Here a notification always names
//! its computer, so nothing is looked up by the number alone.

use phone_merge::{Keyed, SilentComputer};

use crate::support::*;

fn asked(id: &str, asked_at: i64) -> AQuestion {
    AQuestion {
        asked_at: Some(asked_at),
        ..ask(id, "ada")
    }
}

// Questions

#[test]
fn every_computers_asks_are_listed_in_asked_order() {
    let phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000), asked("ask_c", 3_000)]),
        computer("vm").asks([asked("ask_b", 2_000)]),
    ]);
    assert_eq!(phone.questions(), ["ask_a", "ask_b", "ask_c"]);
    assert_eq!(phone.list.bell.silent, []);
}

#[test]
fn an_answer_goes_to_the_computer_that_listed_the_ask() {
    let phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000)]),
        computer("vm").asks([asked("ask_b", 2_000)]),
    ]);
    assert_eq!(phone.question("ask_a").computer, "studio".into());
    assert_eq!(phone.question("ask_b").computer, "vm".into());
}

#[test]
fn a_computer_that_cant_be_read_keeps_its_last_asks() {
    let mut phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000)]),
        computer("vm").asks([asked("ask_b", 2_000)]),
    ]);
    phone.hears("vm", |vm| vm.silent(5_000));
    assert_eq!(phone.questions(), ["ask_a", "ask_b"]);
    assert_eq!(phone.question("ask_a").silent_since, None);
    assert_eq!(
        phone.question("ask_b").silent_since,
        Some(5_000),
        "an answer to it can't be sent now"
    );
    assert_eq!(
        phone.list.bell.silent,
        [SilentComputer {
            computer: "vm".into(),
            since: 5_000
        }]
    );
}

#[test]
fn no_computer_readable_keeps_the_list_and_leaves_the_status() {
    let mut phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000)]),
        computer("vm").asks([asked("ask_b", 2_000)]),
    ]);
    phone
        .hears("studio", |studio| studio.silent(4_000))
        .hears("vm", |vm| vm.silent(5_000));
    assert_eq!(phone.questions(), ["ask_a", "ask_b"]);
    assert_eq!(phone.list.bell.silent.len(), 2);
}

#[test]
fn an_ask_two_computers_list_is_listed_once() {
    let phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000)]),
        computer("vm").asks([AQuestion {
            revision: 2,
            ..asked("ask_a", 1_000)
        }]),
    ]);
    assert_eq!(phone.questions(), ["ask_a"]);
    assert_eq!(phone.question("ask_a").revision, 2);
    assert_eq!(phone.question("ask_a").computer, "vm".into());
}

#[test]
fn an_ask_is_gone_only_when_no_computer_has_it() {
    let mut phone = Phone::new([
        computer("studio").asks([asked("ask_a", 1_000)]),
        computer("vm").asks([asked("ask_a", 1_000)]),
    ]);
    phone.hears("studio", |studio| studio.asks([]));
    assert_eq!(phone.questions(), ["ask_a"]);
    assert_eq!(phone.question("ask_a").computer, "vm".into());
    phone.hears("vm", |vm| vm.asks([]));
    assert!(phone.questions().is_empty());
}

// Approvals

#[test]
fn cards_with_one_id_on_two_computers_are_both_listed() {
    let phone = Phone::new([
        computer("studio").approvals([card("el_1", "ada")]),
        computer("vm").approvals([card("el_1", "ada"), card("el_2", "ada")]),
    ]);
    let keys: Vec<_> = phone
        .list
        .approvals
        .iter()
        .map(|row| row.key().clone())
        .collect();
    assert_eq!(
        keys,
        [key("studio", "el_1"), key("vm", "el_1"), key("vm", "el_2")]
    );
}

#[test]
fn a_card_is_answered_on_its_own_computer() {
    let mut phone = Phone::new([
        computer("studio").approvals([card("el_1", "ada")]),
        computer("vm").approvals([card("el_1", "ada")]),
    ]);
    phone.hears("vm", |vm| vm.approvals([]));
    let keys: Vec<_> = phone
        .list
        .approvals
        .iter()
        .map(|row| row.key().clone())
        .collect();
    assert_eq!(keys, [key("studio", "el_1")]);
}

#[test]
fn a_computer_that_cant_be_read_keeps_its_last_cards() {
    let mut phone = Phone::new([
        computer("studio").approvals([card("el_1", "ada")]),
        computer("vm").approvals([card("el_7", "ada")]),
    ]);
    phone.hears("vm", |vm| vm.silent(5_000));
    assert_eq!(phone.list.approvals.len(), 2);
    assert_eq!(
        phone
            .list
            .approval(&key("vm", "el_7"))
            .expect("it stays")
            .silent_since,
        Some(5_000)
    );
}

#[test]
fn a_notified_card_id_opens_the_card_of_the_computer_that_sent_it() {
    let words = |text: &str| phone_merge::Approval {
        carry: text.to_owned(),
        ..card("el_1", "ada")
    };
    let phone = Phone::new([
        computer("studio").approvals([words("on studio")]),
        computer("vm").approvals([words("on vm")]),
    ]);
    assert_eq!(
        phone
            .list
            .approval(&key("vm", "el_1"))
            .expect("vm has it")
            .carry,
        "on vm"
    );
    assert_eq!(
        phone
            .list
            .approval(&key("studio", "el_1"))
            .expect("studio has it")
            .carry,
        "on studio"
    );
}

#[test]
fn a_notified_card_id_doesnt_open_another_computers_card_with_that_id() {
    let phone = Phone::new([
        computer("studio").approvals([card("el_1", "ada")]),
        computer("vm").approvals([]),
    ]);
    assert_eq!(phone.list.approval(&key("vm", "el_1")), None);
}

#[test]
fn a_card_that_comes_back_is_another_round() {
    let mut phone = Phone::new([computer("studio").approvals([card("el_1", "ada")])]);
    phone.hears("studio", |studio| {
        studio.approvals([phone_merge::Approval {
            round: Some(2),
            ..card("el_1", "ada")
        }])
    });
    assert_eq!(
        phone
            .list
            .approval(&key("studio", "el_1"))
            .expect("it's there")
            .round,
        Some(2)
    );
}

// Rooms

fn rooms(phone: &Phone) -> Vec<(&str, &str)> {
    phone
        .list
        .rooms
        .iter()
        .map(|row| (row.room.as_str(), row.computer.as_str()))
        .collect()
}

#[test]
fn lists_interleave_by_activity_and_keep_each_computers_order() {
    let phone = Phone::new([
        computer("home").rooms([room("a1", 1, Some(100)), room("a2", 1, Some(40))]),
        computer("studio").rooms([room("b1", 1, Some(90)), room("b2", 1, None)]),
    ]);
    assert_eq!(
        rooms(&phone),
        [
            ("a1", "home"),
            ("b1", "studio"),
            ("a2", "home"),
            ("b2", "studio")
        ]
    );
    for activity in [None, Some(5)] {
        let tied = Phone::new([
            computer("home").rooms([room("x", 1, activity)]),
            computer("studio").rooms([room("y", 1, activity)]),
        ]);
        assert_eq!(rooms(&tied), [("x", "home"), ("y", "studio")]);
    }
}

#[test]
fn a_room_two_computers_list_is_listed_once_from_the_busier_copy() {
    let phone = Phone::new([
        computer("home").rooms([room("shared", 5, Some(10)), room("mine", 1, Some(9))]),
        computer("studio").rooms([room("shared", 9, Some(8))]),
    ]);
    assert_eq!(rooms(&phone), [("mine", "home"), ("shared", "studio")]);
    assert_eq!(phone.list.rooms[1].head_seq, 9);
}

#[test]
fn one_computers_list_is_kept_as_served() {
    let phone =
        Phone::new(
            [computer("home").rooms([room("late", 1, Some(1)), room("early", 1, Some(99))])],
        );
    assert_eq!(rooms(&phone), [("late", "home"), ("early", "home")]);
}

#[test]
fn an_unreachable_computer_keeps_its_rooms() {
    let mut phone = Phone::new([
        computer("home").rooms([room("kitchen", 3, Some(50))]),
        computer("studio").rooms([room("ops", 3, Some(60))]),
    ]);
    phone.hears("studio", |studio| studio.silent(7_000));
    assert_eq!(rooms(&phone), [("ops", "studio"), ("kitchen", "home")]);
    assert_eq!(phone.list.rooms[0].silent_since, Some(7_000));
}

// Different from the iPhone: the computer that serves a room stays the same.

#[test]
fn a_rooms_computer_stays_the_same_while_it_answers_and_lists_the_room() {
    let mut phone = Phone::new([
        computer("home").rooms([room("shared", 9, Some(1))]),
        computer("studio").rooms([room("shared", 5, Some(1))]),
    ]);
    phone.hears("studio", |studio| {
        studio.rooms([room("shared", 12, Some(1))])
    });
    assert_eq!(
        rooms(&phone),
        [("shared", "home")],
        "the higher number took over"
    );
    phone.starts_again();
    assert_eq!(
        rooms(&phone),
        [("shared", "home")],
        "the end of the app moved the room"
    );

    phone.hears("home", |home| home.silent(100));
    assert_eq!(rooms(&phone), [("shared", "studio")]);
    phone.hears("home", |mut home| {
        home.silent_since = None;
        home.rooms([room("shared", 20, Some(1))])
    });
    assert_eq!(
        rooms(&phone),
        [("shared", "studio")],
        "the first computer took it back"
    );
    phone.hears("studio", |studio| studio.rooms([]));
    assert_eq!(rooms(&phone), [("shared", "home")]);
}

#[test]
fn a_room_that_only_a_silent_computer_lists_stays_there() {
    let mut phone = Phone::new([
        computer("home").rooms([room("shared", 9, None)]),
        computer("studio")
            .rooms([room("shared", 12, None)])
            .silent(1),
    ]);
    assert_eq!(
        rooms(&phone),
        [("shared", "home")],
        "a silent computer was chosen though another one answers"
    );
    phone.hears("home", |home| home.silent(2));
    assert_eq!(
        rooms(&phone),
        [("shared", "home")],
        "with all silent there's no reason to change"
    );
    phone.unpairs("home");
    assert_eq!(rooms(&phone), [("shared", "studio")]);
    assert_eq!(phone.memory.saved().rooms[0].computer, "studio");
}
