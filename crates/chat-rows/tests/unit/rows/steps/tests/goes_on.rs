//! A stretch's line that goes on under a new key, because the stretch begins
//! with another part now, and streamed words that go on as their saved copy.

use super::limits::{call, user, work};
use super::*;
use crate::rows::items::Said;

fn calls(names: &[&str]) -> Item {
    work(names.iter().map(|name| call(name, true)).collect())
}

/// A chat of `items` where each stretch is one line.
fn chat(items: Vec<Item>) -> Bench {
    let mut bench = Bench::new([Level::Activity.view()]);
    change(&mut bench, items);
    bench
}

/// The lines that go on, as "new was old".
fn change(bench: &mut Bench, items: Vec<Item>) -> Vec<String> {
    let touched = bench.take(items, &|_| false);
    let changes = bench.changes(&touched).unwrap().remove(0);
    let on = goes_on(&changes);
    on.iter()
        .map(|(key, was)| format!("{key} was {was}"))
        .collect()
}

fn choose(bench: &mut Bench, line: &str, open: bool) {
    let key = line.into();
    bench.set(0, ViewChange::Opened { key, open }).unwrap();
}

/// Each line, and whether it is open.
fn lines(bench: &Bench) -> Vec<(String, bool)> {
    let line = |row: &Row| match row.what {
        What::Line { open, .. } => Some((row.key.to_string(), open)),
        _ => None,
    };
    bench.views[0].view.rows().filter_map(line).collect()
}

#[test]
fn an_opened_stretch_an_older_page_makes_longer_stays_open() {
    let mut bench = chat(vec![calls(&["c", "d"]), user("u"), calls(&["e"])]);
    choose(&mut bench, "run:c", true);
    let on = change(
        &mut bench,
        vec![
            user("t"),
            calls(&["a", "b"]),
            calls(&["c", "d"]),
            user("u"),
            calls(&["e"]),
        ],
    );
    assert_eq!(on, ["run:a was run:c"]);
    assert_eq!(
        lines(&bench),
        [("run:a".into(), true), ("run:e".into(), false)]
    );
    // The rows under it name the line they stand under.
    let view = &bench.views[0].view;
    let under = view
        .rows()
        .filter(|row| row.stretch.as_deref() == Some("run:a"));
    assert_eq!(under.count(), 4);
}

#[test]
fn an_opened_stretch_whose_first_part_is_let_go_stays_open() {
    let mut bench = chat(vec![
        user("t"),
        calls(&["a", "b", "c"]),
        user("u"),
        calls(&["e"]),
    ]);
    choose(&mut bench, "run:a", true);
    let on = change(
        &mut bench,
        vec![calls(&["b", "c"]), user("u"), calls(&["e"])],
    );
    assert_eq!(on, ["run:b was run:a"]);
    assert_eq!(
        lines(&bench),
        [("run:b".into(), true), ("run:e".into(), false)]
    );
    // Shut under its new key, it stays shut when the part comes back.
    choose(&mut bench, "run:b", false);
    let on = change(
        &mut bench,
        vec![user("t"), calls(&["a", "b", "c"]), user("u"), calls(&["e"])],
    );
    assert_eq!(on, ["run:a was run:b"]);
    assert_eq!(lines(&bench)[0], ("run:a".into(), false));
}

#[test]
fn of_two_stretches_that_become_one_the_first_goes_on() {
    let mut bench = chat(vec![calls(&["b"]), user("u"), calls(&["c"])]);
    choose(&mut bench, "run:c", true);
    assert_eq!(
        change(&mut bench, vec![calls(&["a", "b", "c"])]),
        ["run:a was run:b"]
    );
    assert_eq!(lines(&bench), [("run:a".into(), false)]);
}

#[test]
fn of_a_stretch_that_becomes_two_the_first_half_goes_on() {
    let mut bench = chat(vec![calls(&["a", "b", "c"])]);
    choose(&mut bench, "run:a", true);
    let halves = vec![calls(&["b"]), user("u"), calls(&["c"])];
    assert_eq!(change(&mut bench, halves), ["run:b was run:a"]);
    assert_eq!(
        lines(&bench),
        [("run:b".into(), true), ("run:c".into(), false)]
    );
}

#[test]
fn a_line_that_keeps_its_key_goes_on_as_itself() {
    // The first half keeps the key, so the second is new.
    let mut bench = chat(vec![calls(&["a", "b"])]);
    let halves = vec![calls(&["a"]), user("u"), calls(&["b"])];
    assert!(change(&mut bench, halves).is_empty());
    // The part before moved behind: the line of the other stretch is there
    // still, and the reader's place with it.
    let mut bench = chat(vec![calls(&["a"]), user("u"), calls(&["b"])]);
    choose(&mut bench, "run:a", true);
    assert!(change(&mut bench, vec![calls(&["b", "a"]), user("u")]).is_empty());
    assert_eq!(lines(&bench), [("run:b".into(), false)]);
}

// A note alone has no line, so the line of the calls it joins goes on, though
// the stretch has the note's key now.
#[test]
fn a_line_goes_on_in_a_stretch_that_had_none() {
    let note = Item::Commentary {
        id: "note".into(),
        text: "Now the tests.".into(),
    };
    let mut view = Level::Work.view();
    view.kind_mut(Kind::Commentary).group = true;
    let mut bench = Bench::new([view]);
    change(
        &mut bench,
        vec![note.clone(), user("u"), calls(&["a", "b"])],
    );
    choose(&mut bench, "run:a", false);
    assert_eq!(
        change(&mut bench, vec![note, calls(&["a", "b"])]),
        ["run:note was run:a"]
    );
    assert_eq!(lines(&bench), [("run:note".into(), false)]);
}

// And the other way round: a message comes between the note and the calls.
#[test]
fn a_line_goes_on_with_the_calls_when_the_note_before_them_stands_alone() {
    let note = Item::Commentary {
        id: "note".into(),
        text: "Now the tests.".into(),
    };
    let mut view = Level::Work.view();
    view.kind_mut(Kind::Commentary).group = true;
    let mut bench = Bench::new([view]);
    change(&mut bench, vec![note.clone(), calls(&["a", "b"])]);
    choose(&mut bench, "run:note", false);
    assert_eq!(
        change(&mut bench, vec![note, user("u"), calls(&["a", "b"])]),
        ["run:a was run:note"]
    );
    assert_eq!(lines(&bench), [("run:a".into(), false)]);
}

#[test]
fn a_choice_the_new_key_has_of_its_own_counts() {
    let mut bench = chat(vec![calls(&["b", "c"])]);
    choose(&mut bench, "run:a", false);
    choose(&mut bench, "run:b", true);
    let on = change(&mut bench, vec![calls(&["a", "b", "c"])]);
    assert_eq!(on, ["run:a was run:b"]);
    assert_eq!(lines(&bench), [("run:a".into(), false)]);
}

// The settings show another first part, so the same stretch has another key.
#[test]
fn a_choice_goes_along_to_another_level() {
    let thought = Entry::Reasoning(crate::rows::items::Reasoning {
        id: "t".into(),
        text: "First the tests.".into(),
        dropped: None,
    });
    let mut bench = chat(vec![
        work(vec![thought, call("a", true)]),
        user("u"),
        calls(&["b"]),
    ]);
    choose(&mut bench, "run:a", true);
    bench.set(0, ViewChange::Level(Level::Work.view())).unwrap();
    assert_eq!(lines(&bench)[0], ("run:t".into(), true));
    bench
        .set(0, ViewChange::Level(Level::Activity.view()))
        .unwrap();
    assert_eq!(lines(&bench)[0], ("run:a".into(), true));
}

// A stream that had a gap sends the reply being written again from its
// start: the reply's parts go, and come back under the same keys.
#[test]
fn a_stretch_that_leaves_the_chat_comes_back_as_the_person_left_it() {
    let items = || vec![user("u"), calls(&["a", "b"])];
    let mut bench = chat(items());
    choose(&mut bench, "run:a", true);
    change(&mut bench, vec![user("u")]);
    assert_eq!(lines(&bench), []);
    // Its first part alone comes first.
    change(&mut bench, vec![user("u"), calls(&["a"])]);
    assert_eq!(lines(&bench), [("run:a".into(), true)]);
    change(&mut bench, items());
    assert_eq!(lines(&bench), [("run:a".into(), true)]);
}

#[test]
fn a_forgotten_choice_counts_no_more_also_for_a_stretch_that_is_away() {
    let mut bench = chat(vec![calls(&["a"]), user("u"), calls(&["b"])]);
    choose(&mut bench, "run:a", true);
    choose(&mut bench, "run:b", true);
    let forget = |bench: &mut Bench, line: &str| {
        let change = ViewChange::Forgotten(vec![line.into()]);
        bench.set(0, change).unwrap()
    };
    assert_eq!(forget(&mut bench, "run:a"), (0, 2), "the line and its call");
    assert_eq!(
        lines(&bench),
        [("run:a".into(), false), ("run:b".into(), true)]
    );
    change(&mut bench, vec![calls(&["a"]), user("u")]);
    forget(&mut bench, "run:b");
    change(&mut bench, vec![calls(&["a"]), user("u"), calls(&["b"])]);
    assert_eq!(
        lines(&bench),
        [("run:a".into(), false), ("run:b".into(), false)]
    );
}

#[test]
fn the_newest_choices_for_stretches_away_are_kept() {
    let mut bench = chat(vec![]);
    let name = |nth: usize| format!("c{nth:02}");
    for nth in 0..65 {
        change(&mut bench, vec![calls(&[&name(nth)])]);
        choose(&mut bench, &format!("run:{}", name(nth)), true);
        // The first one goes and comes again, so it isn't the oldest.
        if nth == 1 {
            change(&mut bench, vec![calls(&["c00"])]);
        }
    }
    change(&mut bench, vec![]);
    let chosen = bench.views[0].view.chosen();
    let mut keys: Vec<&str> = chosen.keys().map(|key| &**key).collect();
    keys.sort_unstable();
    assert_eq!(keys.len(), 64);
    assert_eq!(keys[..2], ["run:c00", "run:c02"]);
}

fn said(id: &str, words: &str) -> Item {
    Item::Said(Said {
        id: id.into(),
        markdown: words.into(),
        rich: None,
        quote: None,
        about: None,
        time: String::new(),
    })
}

/// The rows of words that go on, as "new was old".
fn words_that_go_on(bench: &mut Bench, items: Vec<Item>) -> Vec<String> {
    let touched = bench.take(items, &|_| false);
    let changes = bench.changes(&touched).unwrap().remove(0);
    let on = changes.changes.iter().filter_map(|change| match change {
        Change::Put { row, was, .. } => Some(format!("{} was {}", row.key, was.as_ref()?)),
        _ => None,
    });
    on.collect()
}

/// The saved copy brings the calls with it, under the words. The words keep
/// their rows, or a chat that ends there would first shrink by them.
#[test]
fn streamed_words_go_on_as_their_saved_copy_under_another_key() {
    let mut bench = chat(vec![
        user("u"),
        said("m:o0", "Checking."),
        said("m:o1", "Four checks are running."),
    ]);
    let on = words_that_go_on(
        &mut bench,
        vec![
            user("u"),
            said("m:0", "Checking."),
            said("m:1", "Four checks are running."),
            calls(&["a", "b"]),
        ],
    );
    assert_eq!(on, ["m:0 was m:o0", "m:1 was m:o1"]);
}

/// Words said twice go on one for one, and other words are a row of their own.
#[test]
fn only_a_row_with_the_same_words_goes_on() {
    let mut bench = chat(vec![said("m:o0", "Done."), said("m:o1", "Done.")]);
    let on = words_that_go_on(
        &mut bench,
        vec![
            said("m:0", "Done."),
            said("m:1", "Not yet."),
            said("m:2", "Done."),
            said("m:3", "Done."),
        ],
    );
    assert_eq!(on, ["m:0 was m:o0", "m:2 was m:o1"]);
}
