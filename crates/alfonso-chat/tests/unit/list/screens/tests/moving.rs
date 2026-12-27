//! Rule 5: a screen moves from one part of a chat to another without a change in
//! what it has in sight.

use super::*;

/// The rows in sight, whole.
fn in_sight(desk: &mut Desk, screen: u64) -> Vec<Row> {
    let pane = desk.pane(screen);
    let (first, last) = pane.in_sight().expect("it shows something");
    pane.list[first..=last].to_vec()
}

/// Polls, scrolling the screen before each, until it moves. Holds that its rows
/// in sight are the same before and after it.
fn until_it_moves(desk: &mut Desk, screen: u64, by: isize) {
    for _ in 0..200 {
        desk.pane(screen).scrolls(by);
        // It asks for more, and gets it, before the pass that takes it in.
        let before = in_sight(desk, screen);
        let passed = desk.polls();
        if passed.moved == [Screen(screen)] {
            let after = in_sight(desk, screen);
            let keys = |rows: &[Row]| -> Vec<Arc<str>> {
                rows.iter().map(|row| row.key.clone()).collect()
            };
            assert_eq!(keys(&before), keys(&after));
            for (before, after) in before.iter().zip(&after) {
                // The line of a fold says more when the rest of it comes in.
                if !matches!(before.what, steps::What::Line { .. }) {
                    assert_eq!(before.what, after.what, "{}", before.key);
                }
            }
            return;
        }
        assert_eq!(passed.moved, []);
    }
    panic!("it never moved");
}

fn part(desk: &Desk, screen: u64) -> &Part {
    &desk.screens.draws(Screen(screen)).unwrap().part
}

#[test]
fn rule_5_a_part_that_has_grown_together_with_the_end_is_the_ends_part() {
    for level in [Level::Everything, Level::Activity, Level::Conversation] {
        // Alone, beside a screen at the end, and after one that left it.
        for (beside, leaves) in [(false, false), (true, false), (true, true)] {
            let mut desk = Desk::of(history(80));
            if beside {
                desk.shows(1, "a", level, Part::End);
                desk.polls();
            }
            let first = if level == Level::Conversation {
                "h10"
            } else {
                "h12"
            };
            desk.goes(2, "a", level, first);
            if leaves {
                desk.leaves(1);
                desk.panes.remove(&Screen(1));
            }
            assert_eq!(*part(&desk, 2), Part::Around(first.into()));
            // It comes to the end's part by what it reads, not by standing there.
            desk.pane(2).height = 2;
            let before = desk.drawn(2).number();
            until_it_moves(&mut desk, 2, 2);
            assert_eq!(*part(&desk, 2), Part::End);
            assert_eq!(desk.drawn(2).shown().below(), Edge::Whole);
            desk.is_whole(2);
            if beside && !leaves {
                assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)));
            } else {
                // Nobody was at the end, so nothing of the part is made again.
                assert!(desk.drawn(2).number() > before);
                assert_eq!(desk.pane(2).missed, 0);
            }
            // What comes now is written at the pace.
            desk.changes(vec![simple(writes("w", 90, "Some words that take "))]);
            assert!(desk.polls().due.is_some());
        }
    }
}

/// The other screen is in the middle of a word when the two parts meet, and
/// before that the end held nothing but words of the person's.
#[test]
fn rule_5_nothing_goes_when_the_end_is_at_its_beginning() {
    let mut entries = history(40);
    let mine = (41..=50).map(|at| person(&format!("p{at}"), at, "And then?"));
    entries.extend(mine);
    let mut desk = Desk::of(entries);
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.goes(2, "a", Level::Everything, "h25");
    desk.changes(vec![writes("w", 60, "Some words that ")]);
    desk.polls();
    until_it_moves(&mut desk, 2, 1);
    assert_eq!(*part(&desk, 2), Part::End);
    desk.is_whole(2);
}

/// A chat of which only so much is held that something goes when somebody reads
/// far up.
fn narrow() -> Desk {
    let mut room = ROOM;
    room.chat.held = 40;
    let mut desk = Desk::new(room);
    desk.has("a", Computer::new(history(200)));
    desk
}

#[test]
fn rule_5_a_screen_stands_apart_when_what_is_below_it_was_let_go() {
    for level in [Level::Everything, Level::Activity] {
        let mut desk = narrow();
        desk.shows(1, "a", level, Part::End);
        // One at the end stays there, whatever it has in sight.
        desk.shows(2, "a", level, Part::End);
        desk.polls();
        until_it_moves(&mut desk, 1, -1);
        let Part::Around(around) = part(&desk, 1).clone() else {
            panic!("it stands apart");
        };
        assert!(desk.ids(1).contains(&around));
        let drawn = desk.drawn(1);
        assert_eq!(drawn.shown().below(), Edge::More);
        assert_eq!(desk.drawn(2).shown().below(), Edge::Whole);
        assert_eq!(*part(&desk, 2), Part::End);
        assert_eq!(desk.ids(2).last().unwrap(), "h200");
        desk.is_whole(1);

        // The words at the end and what the Fonso does there aren't for it.
        let known = desk.known();
        known.unsent = vec![unsent("u", "Hurry")];
        known.ending = Some(ended("You stopped it."));
        desk.changes(vec![writes("w", 300, "Some words "), stands("working")]);
        desk.polls();
        assert!(desk.drawn(2).works() && !desk.drawn(1).works());
        assert_eq!(desk.ids(2).last().unwrap(), "u");
        assert!(!desk.ids(1).contains(&"u".to_owned()));

        // Reading on, it comes to the end again.
        until_it_moves(&mut desk, 1, 1);
        assert_eq!(*part(&desk, 1), Part::End);
        desk.rests();
        desk.is_whole(1);
        assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)));
    }
}

/// So much comes before the screen says again what it has in sight that what is
/// between that and the newest entries is let go.
#[test]
fn rule_5_a_screen_at_the_end_isnt_held_by_what_it_has_named() {
    let mut desk = narrow();
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    desk.polls();
    let sees = desk.panes[&Screen(1)].sees(desk.drawn(1));
    assert!(sees.at_end && sees.between.is_some());
    for at in 1..=60 {
        let id = format!("n{at}");
        desk.changes(vec![call(&id, at, "read", json!({"filePath": "/a"}))]);
    }
    let runs = desk.chats.of(&chat("a")).unwrap().held().runs(View::Full);
    assert_eq!(stretches(&runs).count(), 2);
    // What it had in sight goes, which the check after a pass doesn't allow.
    desk.checks = false;
    desk.looks();
    assert_eq!(desk.passes().moved, []);
    assert_eq!(*part(&desk, 1), Part::End);
    assert_eq!(desk.ids(1).last().unwrap(), "n60");
}

/// Nobody stays at the end, so the part goes along with the one who reads, and
/// nothing of it is made again.
#[test]
fn rule_5_the_ends_part_goes_along_with_its_only_reader() {
    let mut desk = narrow();
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let id = desk.drawn(1).id;
    desk.pane(1).missed = 0;
    until_it_moves(&mut desk, 1, -1);
    assert!(matches!(part(&desk, 1), Part::Around(_)));
    until_it_moves(&mut desk, 1, 1);
    assert_eq!(*part(&desk, 1), Part::End);
    assert_eq!((desk.drawn(1).id, desk.pane(1).missed), (id, 0));
    // Who goes to the end from there finds it.
    until_it_moves(&mut desk, 1, -1);
    desk.shows(1, "a", Level::Everything, Part::End);
    assert_eq!(desk.passes().moved, [], "it was asked for");
    assert_eq!(desk.ids(1).last().unwrap(), "h200");
    desk.is_whole(1);
}

/// The first entry in sight is withdrawn by the notice that is taken in with the
/// hole.
#[test]
fn rule_5_the_part_is_named_after_the_first_entry_in_sight_that_is_held() {
    let mut desk = narrow();
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    for _ in 0..200 {
        desk.pane(1).scrolls(-1);
        desk.now += FRAME;
        desk.looks();
        let runs = desk.chats.of(&chat("a")).unwrap().held().runs(View::Full);
        if runs.len() > 1 {
            break;
        }
        desk.passes();
    }
    let top = desk.pane(1).top.clone().unwrap();
    let ids = desk.ids(1);
    let parts = desk.drawn(1).shown().making().parts();
    let first = parts.get(&top).unwrap().entry.clone().unwrap();
    let below = ids.iter().position(|id| **id == *first).unwrap() + 1;
    let below = ids[below].clone();
    let pane = &desk.panes[&Screen(1)];
    let next = pane.list[pane.place(&top) + 1].key.clone();
    desk.changes(vec![withdrawn(&first)]);
    desk.pane(1).top = Some(next);
    let passed = desk.passes();
    assert_eq!(passed.moved, [Screen(1)]);
    assert_eq!(*part(&desk, 1), Part::Around(below));
}

/// The entry that a screen went to is let go when it has read on from there, and
/// so the part gets another name.
#[test]
fn rule_5_a_part_outlives_the_entry_it_was_named_after() {
    let mut desk = narrow();
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.goes(2, "a", Level::Everything, "h30");
    let mut names = BTreeSet::new();
    for _ in 0..60 {
        desk.pane(2).scrolls(1);
        assert_eq!(desk.polls().moved, [], "it is the same part");
        if let Part::Around(name) = part(&desk, 2) {
            names.insert(name.clone());
            assert!(desk.ids(2).contains(name));
        }
    }
    assert!(names.len() > 1, "{names:?}");
    let first = desk.ids(2).first().cloned();
    assert_ne!(first.as_deref(), Some("h30"));

    // Withdrawn, it is no hole either. Nor is it for one that comes back.
    let Part::Around(name) = part(&desk, 2).clone() else {
        panic!("it stands around an entry");
    };
    desk.changes(vec![withdrawn(&name)]);
    assert_eq!(desk.polls().moved, []);
    assert_ne!(*part(&desk, 2), Part::Around(name));
    let draws = desk.screens.draws(Screen(2)).unwrap().clone();
    let before = desk.ids(2);
    desk.leaves(2);
    let Part::Around(name) = &draws.part else {
        panic!("it stands around an entry");
    };
    desk.answers = false;
    desk.changes(vec![withdrawn(name)]);
    desk.returns(2, draws.clone());
    desk.passes();
    let mut left = before;
    left.retain(|id| id != name);
    assert_eq!(desk.ids(2), left);
}

/// Two screens read in one part, and what is between them is let go.
#[test]
fn rule_5_two_screens_in_one_part_can_come_to_stand_in_two() {
    let mut desk = narrow();
    desk.goes(1, "a", Level::Everything, "h30");
    desk.goes(2, "a", Level::Everything, "h31");
    assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)), "it is one part");
    until_it_moves(&mut desk, 2, 1);
    assert_eq!(*part(&desk, 1), Part::Around("h30".into()));
    assert!(desk.ids(1).contains(&"h30".to_owned()));
    assert!(!desk.ids(2).contains(&"h30".to_owned()));
}

/// Entries have other names on another computer, so what a screen has in sight is
/// found there by the stored messages.
#[test]
fn rule_5_a_screen_keeps_its_place_when_the_chat_has_moved() {
    let mut desk = Desk::of(history(200));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Everything, Part::End);
    desk.goes(3, "a", Level::Everything, "h20");
    for _ in 0..30 {
        desk.pane(1).scrolls(-1);
        desk.polls();
    }
    assert_eq!(*part(&desk, 1), Part::End);
    let first = |desk: &mut Desk, screen: u64| {
        let top = in_sight(desk, screen)[0].key.clone();
        let parts = desk.drawn(screen).shown().making().parts();
        parts.get(&top).and_then(|part| part.origin.clone())
    };
    let before = [1, 3].map(|screen| first(&mut desk, screen).unwrap());
    desk.a().moves();
    desk.opens_again();
    let mut moved = BTreeSet::new();
    for _ in 0..3 {
        moved.extend(desk.polls().moved);
    }
    assert_eq!(Vec::from_iter(moved), [Screen(1)]);
    for (screen, message) in [1, 3].into_iter().zip(before) {
        let Part::Around(around) = part(&desk, screen) else {
            panic!("it stands apart from the newest entries");
        };
        assert_eq!(*around, format!("{message}'"));
        assert_eq!(desk.drawn(screen).shown().below(), Edge::More);
    }
    assert_eq!(*part(&desk, 2), Part::End);
    assert_eq!(desk.ids(2).last().unwrap(), "h200'");
}
