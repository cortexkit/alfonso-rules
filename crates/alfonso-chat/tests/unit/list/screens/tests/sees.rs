//! What a screen names of what it has in sight ([`Drawn::sees`]): folds,
//! what the settings hide, and a chat that doesn't fill the screen.

use super::*;

fn between(sees: Sees) -> Option<(String, String)> {
    sees.between
}

fn named(first: &str, last: &str) -> Option<(String, String)> {
    Some((first.into(), last.into()))
}

/// What the screen names with the rows from one to another in sight.
fn sees(desk: &Desk, screen: u64, rows: (usize, usize), at_end: bool) -> Option<(String, String)> {
    let pane = &desk.panes[&Screen(screen)];
    let key = |at: usize| &*pane.list[at].key;
    let in_sight = Some((key(rows.0), key(rows.1)));
    between(desk.drawn(screen).sees(&pane.rows, in_sight, at_end))
}

fn keys(desk: &Desk) -> Vec<String> {
    let pane = &desk.panes[&Screen(1)];
    pane.list.iter().map(|row| row.key.to_string()).collect()
}

fn thought(id: &str, at: u32) -> Entry {
    entry(id, Kind::Thinking, at, json!({"text": "Hm."}))
}

fn looks(id: &str, at: u32) -> Entry {
    call(id, at, "read", json!({"filePath": format!("/{at}.rs")}))
}

/// Two folds, and what this level hides above, between and below.
fn folds() -> Desk {
    let mut desk = Desk::of(vec![
        thought("t1", 1),
        looks("a1", 2),
        looks("a2", 3),
        thought("t2", 4),
        person("p", 5, "And then?"),
        thought("t3", 6),
        looks("b1", 7),
        looks("b2", 8),
        thought("t4", 9),
    ]);
    desk.a().brings = 9;
    desk.shows(1, "a", Level::Activity, Part::End);
    desk.polls();
    assert_eq!(
        keys(&desk),
        ["run:a1:call", "p:person", "run:b1:call", "end"]
    );
    desk
}

#[test]
fn rule_7_a_fold_counts_with_its_oldest_entry_at_the_top_and_its_newest_at_the_bottom() {
    let desk = folds();
    // What is hidden beside a row takes no room, so it is in sight, too.
    assert_eq!(sees(&desk, 1, (0, 1), false), named("t1", "t3"));
    assert_eq!(sees(&desk, 1, (1, 2), false), named("t2", "t4"));
    assert_eq!(sees(&desk, 1, (0, 0), false), named("t1", "t2"));
    assert_eq!(sees(&desk, 1, (2, 2), false), named("t3", "t4"));
}

/// The entry a row begins with is one of its own, never what is hidden above
/// it: a thought of last night doesn't put this morning's work under last
/// night's heading.
#[test]
fn a_row_begins_with_its_own_first_entry() {
    let begin = |desk: &Desk| {
        let pane = &desk.panes[&Screen(1)];
        let parts = desk.drawn(1).shown().making().parts();
        let first = |key: String| pane.rows.first_entry(parts, &key).map(str::to_owned);
        keys(desk).into_iter().map(first).collect::<Vec<_>>()
    };
    let own = |ids: &[&str]| -> Vec<_> { ids.iter().map(|id| Some((*id).to_owned())).collect() };
    let mut desk = folds();
    assert_eq!(begin(&desk)[..3], own(&["a1", "p", "b1"]));
    assert_eq!(begin(&desk)[3], None, "the chat's end is no entry");
    open_first(&mut desk);
    assert_eq!(begin(&desk)[..4], own(&["a1", "a1", "a2", "p"]));
}

/// Opens the first of the two folds.
fn open_first(desk: &mut Desk) {
    let open = ViewChange::Opened {
        key: "run:a1:call".into(),
        open: true,
    };
    let pane = desk.panes.get_mut(&Screen(1)).unwrap();
    let parts = desk.screens.of(Screen(1)).unwrap().shown().making().parts();
    pane.rows.set(parts, open);
    pane.list = pane.rows.rows().cloned().collect();
}

#[test]
fn rule_7_an_open_folds_line_counts_with_its_first_entry() {
    let mut desk = folds();
    open_first(&mut desk);
    let opened = ["run:a1:call", "a1:call", "a2:call", "p:person"];
    assert_eq!(keys(&desk)[..4], opened);
    assert_eq!(sees(&desk, 1, (0, 0), false), named("t1", "a1"));
    assert_eq!(sees(&desk, 1, (1, 1), false), named("a1", "a1"));
    assert_eq!(sees(&desk, 1, (2, 3), false), named("a2", "t3"));
}

#[test]
fn a_screen_finds_and_names_visible_work_below_a_shut_line() {
    let mut desk = folds();
    desk.changes(vec![stands("working")]);
    desk.passes();
    assert!(desk.drawn(1).works());
    desk.changes(vec![looks("new", 10)]);
    desk.passes();
    desk.tells(&chat("a"), Event::Find(Target::Entry("new".into())));
    assert_eq!(desk.found.take(), Some(Found::Here("new".into())));

    let pane = &desk.panes[&Screen(1)];
    let drawn = desk.drawn(1);
    let line = pane.place("run:b1:call");
    let new = pane.place("new:call");
    assert!(matches!(
        pane.list[line].what,
        steps::What::Line { open: false, .. }
    ));
    assert_eq!(sees(&desk, 1, (line, line), false), named("t3", "t4"));
    assert_eq!(sees(&desk, 1, (new, new), false), named("t4", "new"));
    assert_eq!(sees(&desk, 1, (line, new), true), named("t3", "new"));

    for (id, row) in [("b2", "run:b1:call"), ("new", "new:call")] {
        let part = drawn.shown().part_of(&Target::Entry(id.into())).unwrap();
        let rows = &pane.rows;
        let parts = drawn.shown().making().parts();
        assert_eq!(&*rows.row_of(parts, part).unwrap().key, row);
    }
}

#[test]
fn rule_7_a_screen_at_the_end_says_so_and_names_what_it_shows() {
    let desk = folds();
    let pane = &desk.panes[&Screen(1)];
    for at_end in [true, false] {
        // Whether or not the chat fills the screen.
        assert_eq!(sees(&desk, 1, (0, 3), at_end), named("t1", "t4"));
        assert_eq!(sees(&desk, 1, (1, 3), at_end), named("t2", "t4"));
        // Nothing before it has drawn.
        let before = desk.drawn(1).sees(&pane.rows, None, at_end);
        assert_eq!((before.at_end, before.between), (at_end, None));
    }
}

/// Sixty entries stand under two folds, and the screen isn't full. It names
/// them, so more is read until it is.
#[test]
fn rule_7_a_screen_that_isnt_full_is_filled() {
    let mut entries: Vec<Entry> = (1..=300).map(|at| looks(&format!("c{at}"), at)).collect();
    for at in [100, 200, 280] {
        entries[at - 1] = person(&format!("c{at}"), at as u32, "And then?");
    }
    let mut desk = Desk::of(entries);
    desk.shows(1, "a", Level::Activity, Part::End);
    for _ in 0..40 {
        desk.polls();
    }
    assert!(desk.pane(1).list.len() > 4, "{:?}", keys(&desk));
}

/// A chat of ten messages is held. Five more come, and then one turn with a
/// sentence and so many calls. The computer has forgotten what changed, so the
/// watch that is opened again brings the calls alone. They make one line, and the
/// last of the old messages stand right above it.
fn with_a_gap_in_sight(calls: u32) -> Desk {
    let message = |at: u32| simple(person(&format!("m{at}"), at, "And then?"));
    let mut room = ROOM;
    room.chat.read = 30;
    let mut desk = Desk::new(room);
    desk.has("a", Computer::new((1..=10).map(message).collect()));
    desk.shows(1, "a", Level::Activity, Part::End);
    desk.polls();
    desk.leaves(1);
    let mut more: Vec<Entry> = (11..=15).map(message).collect();
    more.push(simple(reply("s", 16, "I'll read them all.")));
    more.extend((1..=calls).map(|at| looks(&format!("c{at}"), 16 + at)));
    desk.a().changes(more, Vec::new());
    desk.a().brings = calls as usize;
    desk.opens_again();
    desk.answers = false;
    desk.shows(1, "a", Level::Activity, Part::End);
    desk.passes();
    assert_eq!(
        keys(&desk)[8..],
        ["m9:person", "m10:person", "run:c1:call", "end"]
    );
    assert!(desk.reads.is_empty(), "it hasn't said yet what it shows");
    desk
}

/// The keys of the rows in sight.
fn shown(desk: &mut Desk) -> Vec<String> {
    let pane = desk.pane(1);
    let (first, last) = pane.in_sight().unwrap();
    let rows = pane.list[first..=last].iter();
    rows.map(|row| row.key.to_string()).collect()
}

/// Answers the read that closes the gap. The old messages above the screen are
/// near it, and are read again as they are for a screen that scrolls.
fn closes(desk: &mut Desk) {
    let of = |desk: &Desk| -> Vec<Of> {
        let of = desk.reads.iter().filter_map(|(_, ask)| match &ask.what {
            What::Read { of, .. } => Some(of.clone()),
            What::Watch { .. } => None,
        });
        of.collect()
    };
    let top = desk.a().has.entry("m9").unwrap().place.clone();
    assert_eq!(of(desk), [Of::From(top.clone())]);
    desk.answers_one();
    let held = desk.chats.of(&chat("a")).unwrap().held();
    let missing = ["m11", "m15", "s", "c1"].map(|id| held.entry(id).is_none());
    assert_eq!(missing, [false; 4], "the gap has closed");
    assert_eq!(of(desk), [Of::Before(top)]);
    desk.answers_one();
}

/// Nobody scrolls, and one read brings what is missing, however many entries
/// stand under the line below the gap.
#[test]
fn rule_7_a_gap_in_sight_at_the_chats_end_closes_by_itself() {
    for calls in [30, 200] {
        let mut desk = with_a_gap_in_sight(calls);
        desk.polls();
        closes(&mut desk);
        for _ in 0..5 {
            assert_eq!(desk.polls().moved, []);
        }
        assert!(desk.reads.is_empty(), "{:?}", desk.reads);
        assert_eq!(
            shown(&mut desk),
            ["m15:person", "s:passage", "run:c1:call", "end"]
        );
        assert_eq!(desk.ids(1).len(), 16 + calls as usize);
        desk.is_whole(1);
    }
}

/// What it names doesn't hold it in place, neither before the gap has closed nor
/// after it.
#[test]
fn rule_7_a_screen_at_the_end_goes_along_after_it_has_named_what_it_shows() {
    let mut desk = with_a_gap_in_sight(30);
    desk.polls();
    closes(&mut desk);
    let goes_along = |desk: &mut Desk, newest: &str, key: &str| {
        for _ in 0..3 {
            assert_eq!(desk.polls().moved, []);
        }
        assert!(shown(desk).contains(&key.to_owned()), "{:?}", shown(desk));
        let sees = desk.panes[&Screen(1)].sees(desk.drawn(1));
        assert!(sees.at_end);
        assert_eq!(sees.between.unwrap().1, newest);
        assert_eq!(desk.screens.draws(Screen(1)).unwrap().part, Part::End);
        assert!(desk.reads.is_empty(), "{:?}", desk.reads);
    };
    goes_along(&mut desk, "c30", "run:c1:call");
    for at in 0..6 {
        let id = format!("p{at}");
        desk.changes(vec![simple(person(&id, 100 + at, "And then?"))]);
        goes_along(&mut desk, &id, &format!("{id}:person"));
    }
    desk.changes(vec![simple(writes("w", 200, "Some words "))]);
    for _ in 0..6 {
        desk.grows("w", "that take their time ");
        desk.rests();
        goes_along(&mut desk, "w", "w:passage");
    }
}

#[test]
fn rule_7_only_unsent_messages_are_named_by_nothing() {
    let mut desk = Desk::new(ROOM);
    desk.has("a", Computer::new(Vec::new()));
    desk.known().unsent = vec![unsent("u", "Hello"), unsent("v", "Anybody?")];
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    assert_eq!(keys(&desk), ["u:person", "v:person", "end"]);
    for at_end in [true, false] {
        assert_eq!(sees(&desk, 1, (0, 1), at_end), None);
        assert_eq!(sees(&desk, 1, (0, 2), at_end), None);
    }
}

/// The line that says how the turn ended and an unsent message belong to no
/// entry, so the last one above them is named.
#[test]
fn rule_7_what_belongs_to_no_entry_is_passed_over() {
    let mut desk = folds();
    desk.changes(vec![stands("stopped-by-an-error")]);
    let known = desk.known();
    known.ending = Some(ended("You stopped it."));
    known.unsent = vec![unsent("u", "Hurry")];
    desk.polls();
    let all = keys(&desk);
    assert_eq!(all[2..], ["run:b1:call", "ended", "u:person", "end"]);
    for last in 3..=4 {
        assert_eq!(sees(&desk, 1, (1, last), false), named("t2", "t4"));
        assert_eq!(sees(&desk, 1, (3, last), false), None);
    }
}

/// Where a part around an entry ends, the chat goes on. A screen there names
/// what it has in sight, or nothing more would be read below it.
#[test]
fn rule_7_the_end_of_a_part_around_an_entry_isnt_the_chats_end() {
    let mut desk = Desk::of(history(80));
    desk.goes(1, "a", Level::Everything, "h30");
    let last = desk.pane(1).list.len() - 1;
    let newest = desk.ids(1).last().cloned().unwrap();
    let seen = sees(&desk, 1, (last - 2, last), true);
    assert_eq!(seen.map(|(_, last)| last), Some(newest));
    let pane = &desk.panes[&Screen(1)];
    assert!(!desk.drawn(1).sees(&pane.rows, None, true).at_end);
}

/// Of the rows from the top to the bottom, each begins no later than right below
/// the one before, and together they cover everything.
#[test]
fn rule_7_the_rows_of_a_chat_cover_all_its_entries() {
    let mut desk = Desk::of(history(60));
    desk.a().brings = 60;
    for (screen, level) in (1..).zip(Level::ALL) {
        desk.shows(screen, "a", level, Part::End);
        desk.polls();
        let ids = desk.ids(screen);
        let place = |id: &str| ids.iter().position(|one| one == id).unwrap();
        let pane = &desk.panes[&Screen(screen)];
        let parts = desk.drawn(screen).shown().making().parts();
        let mut next = 0;
        for row in &pane.list {
            let Some((oldest, newest)) = pane.rows.span(parts, &row.key) else {
                assert_eq!(&*row.key, "end");
                continue;
            };
            let (oldest, newest) = (place(oldest), place(newest));
            assert!(oldest <= next && oldest <= newest, "{}", row.key);
            next = newest + 1;
        }
        assert_eq!(next, ids.len(), "{}", level.name(crate::Language::English));
    }
}
