//! What a pass costs, counted and never timed.

use super::*;
use crate::list::cost::visited;

/// How many chats the passes compared so far, and how many of those took
/// something in.
fn looks(desk: &Desk) -> (usize, usize) {
    let looks = desk.screens.chats.values().map(|chat| chat.looks);
    looks.fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1))
}

/// A chat of 3,000 entries, all of them held, with two screens at each view.
fn long() -> Desk {
    of(3_000)
}

/// The same with so many entries.
fn of(count: u32) -> Desk {
    let entries = (1..=count).map(|at| {
        let id = format!("m{at}");
        match at {
            _ if at == count => simple(writes(&id, at, "It ")),
            _ if at % 10 == 1 => simple(person(&id, at, "And then?")),
            _ => call(&id, at, "read", json!({"filePath": format!("/{at}.rs")})),
        }
    });
    let mut desk = Desk::of(entries.collect());
    desk.a().brings = count as usize;
    desk.checks = false;
    desk.screens.is_alone();
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Everything, Part::End);
    desk.shows(3, "a", Level::Conversation, Part::End);
    desk.polls();
    assert_eq!(desk.ids(1).len(), count as usize);
    desk
}

#[test]
fn rule_3_a_poll_with_nothing_new_makes_nothing() {
    let mut desk = long();
    let numbers = |desk: &Desk| [1, 2, 3].map(|screen| desk.drawn(screen).number());
    let before = numbers(&desk);
    let (compared, taken) = looks(&desk);
    for _ in 0..100 {
        assert_eq!(desk.polls(), Passed::default());
    }
    assert_eq!(numbers(&desk), before);
    let after = (compared + 100, taken);
    assert_eq!(looks(&desk), after, "it was only compared");
}

#[test]
fn one_more_word_in_a_chat_of_3000_entries_makes_one_part() {
    let mut desk = long();
    let mut words = 0;
    for more in ["is one ", "more word ", "after another. "] {
        desk.grows("m3000", more);
        let mut due = Some(Duration::ZERO);
        while let Some(wait) = due {
            desk.now += wait;
            let before = [1, 3].map(|screen| desk.drawn(screen).number());
            due = desk.passes().due;
            for (screen, before) in [1, 3].into_iter().zip(before) {
                let (touched, all) = desk.drawn(screen).since(before);
                assert!(all && touched.messages <= 1 && touched.parts() <= 1);
                words += touched.parts();
            }
        }
    }
    assert_eq!(words, 12, "one part for each word and each view");
}

/// How many entries all passes for one more word go over, until it shows.
fn visits(count: u32, always_whole: bool) -> usize {
    let mut desk = of(count);
    if always_whole {
        desk.screens.goes_the_whole_way();
    }
    let mut visits = Vec::new();
    for _ in 0..5 {
        desk.grows(&format!("m{count}"), "word ");
        let before = visited();
        while let Some(wait) = desk.passes().due {
            desk.now += wait;
        }
        visits.push(visited() - before);
    }
    assert!(visits.iter().all(|one| *one == visits[0]), "{visits:?}");
    visits[0]
}

#[test]
fn a_word_visits_as_many_entries_in_a_long_chat_as_in_a_short_one() {
    let few = visits(15, false);
    for count in [15, 970, 3_000] {
        let (visits, whole) = (visits(count, false), visits(count, true));
        println!("{count} entries: {visits} visited for a word, {whole} by the whole way");
        assert_eq!(visits, few, "{count}");
        assert!(whole >= 4 * count as usize, "{whole}: the count is right");
    }
    assert!(few <= 12, "{few}");
}

#[test]
fn rule_3_a_pass_over_20_held_chats_of_which_two_are_shown_looks_at_two() {
    let room = Room {
        watched: 20,
        held: 20,
        ..ROOM
    };
    let mut desk = Desk::new(room);
    let names: Vec<String> = (0..20).map(|at| format!("c{at}")).collect();
    for name in &names {
        desk.has(name, Computer::new(history(20)));
        desk.shows(1, name, Level::Everything, Part::End);
        desk.polls();
    }
    desk.shows(2, "c3", Level::Conversation, Part::End);
    desk.polls();
    assert_eq!(desk.screens.chats.len(), 20);
    let one_poll = |desk: &mut Desk| {
        let before = looks(desk);
        desk.polls();
        let after = looks(desk);
        (after.0 - before.0, after.1 - before.1)
    };
    assert_eq!(one_poll(&mut desk), (2, 0));
    for name in &names {
        let computer = desk.computers.get_mut(&chat(name)).unwrap();
        let notice = computer.changes(vec![simple(person("new", 90, "Hello"))], Vec::new());
        desk.notices(name, &notice);
    }
    assert_eq!(one_poll(&mut desk), (2, 2), "something came in all of them");
    assert_eq!(one_poll(&mut desk), (2, 0));
    // What came for a chat that nobody saw is there when somebody does.
    desk.shows(1, "c7", Level::Everything, Part::End);
    desk.polls();
    assert_eq!(desk.ids(1).last().unwrap(), "new");
    // One that leaves with others there costs nothing more.
    desk.leaves(2);
    desk.panes.remove(&Screen(2));
    desk.polls();
    assert_eq!(one_poll(&mut desk), (1, 0));
}

/// Reading far up costs what comes in, not what is there.
#[test]
fn a_page_that_comes_in_makes_the_entries_it_brings() {
    let mut desk = Desk::of(history(400));
    desk.a().brings = 300;
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let before = desk.drawn(1).number();
    let (had, read) = (desk.ids(1).len(), 6);
    for _ in 0..had {
        desk.pane(1).scrolls(-20);
        desk.polls();
        if desk.ids(1).len() > had {
            break;
        }
    }
    let (touched, all) = desk.drawn(1).since(before);
    assert!(all);
    assert_eq!(touched.messages, read, "one page of them");
}
