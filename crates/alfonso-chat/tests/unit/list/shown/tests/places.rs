//! Which part of the chat a pane shows, and where it ends.

use super::*;

/// The place of the `at`th entry.
fn place(at: u32) -> String {
    format!("{at:010}.00000")
}

/// The entries from one to another, each a call but for some of the
/// person's words.
fn some(places: std::ops::Range<u32>) -> Vec<Entry> {
    let one = |at| match at % 5 {
        0 => person(&format!("e{at}"), at, "And then?"),
        _ => call(&format!("e{at}"), at, "read", json!({"filePath": "/a.rs"})),
    };
    places.map(one).collect()
}

/// The numbers of the entries that show, from the top.
fn numbers(pane: &Pane) -> Vec<u32> {
    let number = |key: &String| key[1..].split(':').next()?.parse().ok();
    pane.keys().iter().filter_map(number).collect()
}

fn edges(pane: &Pane) -> (Edge, Edge) {
    (pane.shown.above(), pane.shown.below())
}

/// A pane at the end of a chat with a hole in it: entries 5 to 9 are held,
/// and those from 20 on.
fn with_a_hole() -> Pane {
    let mut pane = Pane::new();
    pane.opens(Some(&place(20)), some(20..30));
    pane.reads(Some(&place(5)), Some(&place(10)), some(5..10));
    pane.looks();
    pane
}

#[test]
fn a_pane_goes_to_an_entry_in_another_stretch_and_back() {
    let mut pane = with_a_hole();
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.ending = Some(ended("You stopped it."));
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(20..30));
    assert_eq!(edges(&pane), (Edge::More, Edge::Whole));
    pane.notice(vec![writes("r", 30, "Some words that come in slowly ")]);
    pane.plays(2);

    pane.around = Some("e7".into());
    assert_eq!(pane.looks().due, None);
    assert_eq!(numbers(&pane), Vec::from_iter(5..10));
    assert_eq!(edges(&pane), (Edge::More, Edge::More));
    assert_eq!(pane.shown.part_of(&Target::Entry("e25".into())), None);
    let under = ["u:person", "end"];
    assert!(pane.keys().iter().all(|key| !under.contains(&&**key)));
    assert!(!pane.shown.is_writing(), "what waits is somewhere else");
    // What is written at the end is far away.
    let took = pane.grows("r", "and go on ");
    assert!(took.touched.is_empty() && took.due.is_none());

    pane.around = None;
    assert_eq!(pane.looks().due, None);
    pane.is_whole();
    assert_eq!(numbers(&pane), Vec::from_iter(20..30));
    assert_eq!(pane.keys()[10..], ["r:passage", "end", "u:person"]);
}

#[test]
fn two_stretches_that_grow_together_are_one_at_the_chats_end() {
    let mut pane = with_a_hole();
    pane.around = Some("e7".into());
    pane.looks();
    pane.reads(Some(&place(10)), Some(&place(14)), some(10..14));
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(5..14));
    assert_eq!(edges(&pane), (Edge::More, Edge::More));

    pane.notice(vec![writes("r", 30, "Words from before ")]);
    pane.reads(Some(&place(14)), Some(&place(20)), some(14..20));
    assert_eq!(pane.looks().due, None, "nobody waited for these");
    pane.is_whole();
    assert_eq!(numbers(&pane), Vec::from_iter(5..30));
    assert_eq!(edges(&pane), (Edge::More, Edge::Whole));

    // It stands at the end again: new words come in at the pace.
    assert!(pane.grows("r", "and some more of them ").due.is_some());
    pane.plays(ALL);
    pane.is_whole();
    let before = pane.keys();
    pane.around = None;
    assert!(pane.looks().touched.is_empty());
    assert_eq!(pane.keys(), before);

    pane.reads(None, Some(&place(5)), some(1..5));
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(1..30));
    assert_eq!(edges(&pane), (Edge::Whole, Edge::Whole));
}

/// The watch missed too much, so its opening brings only the newest entries.
/// The older ones stay on the screen, though some between the two may be
/// missing, and those come in at the seam once they are read.
#[test]
fn rows_stay_when_a_watch_opens_anew_with_only_the_newest() {
    let mut pane = Pane::new();
    pane.opens(None, some(1..10));
    pane.looks();
    pane.notice(vec![writes("r", 10, "Half of what is sa")]);
    pane.opens(Some(&place(15)), some(15..18));
    // The words that were being written before aren't waited for: nobody
    // tells of more there until that part is read again.
    pane.looks();
    pane.plays(ALL);
    assert_eq!(pane.held.runs(View::Full).len(), 2, "one is old");
    assert_eq!(numbers(&pane), Vec::from_iter((1..10).chain(15..18)));
    assert_eq!(edges(&pane), (Edge::Whole, Edge::Whole));

    let mut missing = vec![reply("r", 10, "Half of what is said.")];
    missing[0].rev = 12;
    missing.extend(some(11..15));
    pane.reads(Some(&place(8)), Some(&place(15)), {
        let mut seam = some(8..10);
        seam.extend(missing);
        seam
    });
    let took = pane.looks();
    assert_eq!(
        took.due, None,
        "it comes in before the front, as a page does"
    );
    assert_eq!(pane.held.runs(View::Full).len(), 2);
    let all = (1..10).chain(11..18);
    assert_eq!(numbers(&pane), Vec::from_iter(all));
    pane.is_whole();
}

/// A read that renews the middle of an old stretch splits it in three, with
/// nothing missing between them.
#[test]
fn rows_stay_when_the_middle_of_an_old_stretch_is_read_again() {
    for around in [None, Some("e12"), Some("e2"), Some("e25")] {
        let mut pane = Pane::new();
        pane.around = around.map(str::to_owned);
        pane.opens(None, some(1..30));
        pane.looks();
        pane.opens(Some(&place(28)), some(28..30));
        pane.looks();
        pane.reads(Some(&place(10)), Some(&place(15)), some(10..15));
        let took = pane.looks();
        assert_eq!(pane.held.runs(View::Full).len(), 4);
        assert!(took.touched.is_empty(), "{around:?}");
        assert_eq!(numbers(&pane), Vec::from_iter(1..30));
        assert_eq!(edges(&pane), (Edge::Whole, Edge::Whole));
    }
}

#[test]
fn a_gap_ends_what_is_shown() {
    let mut pane = Pane::new();
    pane.opens(None, some(1..30));
    pane.looks();
    pane.held
        .let_go(&Stretch::new(Some(place(10)), Some(place(20))));
    pane.changed();
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(20..30));
    assert_eq!(edges(&pane), (Edge::More, Edge::Whole));
    pane.around = Some("e3".into());
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(1..10));
    assert_eq!(edges(&pane), (Edge::Whole, Edge::More));
}

/// The entry somebody went to can be taken back while they read around it.
#[test]
fn a_pane_stays_where_it_is_without_the_entry_it_went_to() {
    let mut pane = with_a_hole();
    pane.around = Some("e7".into());
    pane.looks();
    pane.takes_back_there("e7");
    assert_eq!(numbers(&pane), [5, 6, 8, 9]);
    assert_eq!(edges(&pane), (Edge::More, Edge::More));
    // Of one that isn't held at all, only the chat's end is known.
    pane.around = Some("nobody".into());
    pane.looks();
    assert_eq!(numbers(&pane), Vec::from_iter(20..30));
}

impl Pane {
    /// As [`Pane::takes_back`]. The rules in the test know the pane's place
    /// only by the entry, so only the rows are looked at.
    fn takes_back_there(&mut self, id: &str) {
        self.hears(vec![withdrawn(id)], Vec::new());
        self.checks = false;
        self.looks();
        self.checks = true;
    }
}

/// Nothing is held where the chat ends: a new list is filled around what
/// somebody reads.
#[test]
fn nothing_shows_at_an_end_that_isnt_held() {
    let mut pane = Pane::new();
    pane.opens(None, some(1..30));
    assert_eq!(pane.held.entry("e29").unwrap().place, place(29));
    let end = Stretch::new(Some(place(20)), None);
    pane.held.let_go(&end);
    pane.changed();
    pane.looks();
    assert!(pane.keys().is_empty());
    assert_eq!(edges(&pane), (Edge::Unknown, Edge::Unknown));
}
