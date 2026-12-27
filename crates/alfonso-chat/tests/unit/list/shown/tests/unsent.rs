//! The person's messages that the list doesn't have yet.

use super::*;

fn talking() -> Pane {
    let mut pane = Pane::of(vec![person("p", 1, "Go")]);
    pane.notice(vec![writes("r", 2, "The first words of a long answer ")]);
    pane
}

fn text(pane: &Pane, key: &str) -> String {
    match pane.item(key) {
        Item::User(user) => user.text,
        item => panic!("{item:?}"),
    }
}

#[test]
fn a_message_that_is_taken_keeps_its_row_and_stays_last_until_it_has_its_place() {
    let mut pane = talking();
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.looks();
    let last = |pane: &Pane| pane.keys().last().cloned();
    assert_eq!(last(&pane).as_deref(), Some("u:person"));
    pane.plays(5);
    assert_eq!(last(&pane).as_deref(), Some("u:person"));

    // The same row with the entry's contents. The outbox still has it.
    pane.notice(vec![waiting("u", "Hurry, please")]);
    assert_eq!(text(&pane, "u:person"), "Hurry, please");
    let keys = |pane: &Pane| pane.keys().iter().filter(|key| *key == "u:person").count();
    assert_eq!((last(&pane).as_deref(), keys(&pane)), (Some("u:person"), 1));
    pane.grows("r", "that goes on ");
    pane.plays(5);
    assert_eq!(last(&pane).as_deref(), Some("u:person"));

    // Its place is above what the Fonso says to it.
    let whole = reply("r", 2, "The first words of a long answer that goes on ");
    pane.notice(vec![
        whole,
        person("u", 3, "Hurry"),
        writes("s", 4, "Yes, I "),
    ]);
    pane.plays(ALL);
    let after = ["p:person", "r:passage", "u:person", "s:passage"];
    assert_eq!(pane.keys(), after);
    pane.unsent.clear();
    assert!(pane.looks().touched.is_empty(), "the outbox lets it go");
}

#[test]
fn a_message_that_is_refused_stays_in_its_row() {
    let mut pane = talking();
    pane.unsent = vec![unsent("u", "Hurry"), unsent("v", "And this")];
    pane.looks();
    assert_eq!(pane.keys()[1..], ["u:person", "v:person"]);
    pane.notice(vec![in_state(waiting("u", "Hurry"), State::Refused)]);
    pane.plays(ALL);
    assert_eq!(pane.keys()[2..], ["u:person", "v:person"]);
    let Item::User(refused) = pane.item("u:person") else {
        panic!("the person's words");
    };
    assert_eq!(refused.sending.unwrap().text, "Couldn\u{2019}t be sent");
}

#[test]
fn a_message_that_is_withdrawn_goes_and_doesnt_come_back() {
    // After the list had it, and before a pane ever saw an entry of it.
    for taken in [true, false] {
        let mut pane = talking();
        pane.unsent = vec![unsent("u", "Hurry"), unsent("v", "And this")];
        pane.looks();
        if taken {
            pane.notice(vec![waiting("u", "Hurry")]);
        }
        pane.takes_back("u");
        assert_eq!(pane.keys(), ["p:person", "v:person"], "{taken}");
        // A watch that opens anew says nothing of what is withdrawn.
        let entries = vec![person("p", 1, "Go"), writes("r", 2, "The first words ")];
        pane.opens(None, entries);
        pane.looks();
        assert!(!pane.keys().contains(&"u:person".to_owned()), "{taken}");
        assert_eq!(pane.keys().last().unwrap(), "v:person");
    }
}

/// A name the list never had an entry of isn't taken for a withdrawn one.
#[test]
fn only_an_entry_of_its_name_takes_its_place() {
    let mut pane = talking();
    pane.takes_back("other");
    pane.takes_back("p");
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.looks();
    assert_eq!(pane.keys(), ["u:person"]);
}

/// The list holds its entry for the Simple view alone when the person goes over
/// to the whole list, of which nothing is held yet.
#[test]
fn a_message_whose_entry_isnt_drawn_here_stays() {
    let simple = |mut entry: Entry| {
        entry.simple = true;
        entry
    };
    let first = simple(person("p", 1, "Go"));
    let sent = simple(person("u", 2, "Hurry"));
    let mut pane = Pane::new();
    pane.view = View::Simple;
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.opens_in(View::Simple, 1, None, vec![first.clone(), sent.clone()]);
    pane.looks();
    assert_eq!(pane.keys(), ["p:person", "u:person"]);

    pane.goes_over(View::Full);
    pane.looks();
    assert!(pane.held.entry("u").is_some());
    assert_eq!(pane.shown.below(), Edge::Unknown);
    assert_eq!(pane.keys(), ["u:person"]);

    // The newest entries are read, and its own stands above them.
    let answers = reply("r", 5, "I will.");
    let from = answers.place.clone();
    pane.opens_in(View::Full, 11, Some(&from), vec![answers]);
    pane.looks();
    assert_eq!(pane.keys(), ["r:passage", "u:person"]);
    pane.reads(None, Some(&from), vec![first, sent]);
    pane.looks();
    assert_eq!(pane.keys(), ["p:person", "u:person", "r:passage"]);

    // What is far above is let go, and the message doesn't come back for that.
    pane.held.let_go(&Stretch::new(None, Some(from)));
    pane.changed();
    pane.looks();
    assert_eq!(pane.keys(), ["r:passage"]);
}

/// The outbox can name one that is drawn already.
#[test]
fn a_message_that_is_handed_in_late_isnt_drawn_twice() {
    let mut pane = talking();
    let before = pane.keys();
    pane.unsent = vec![unsent("p", "Go"), unsent("u", "Hurry")];
    pane.looks();
    assert_eq!(pane.keys()[..before.len()], before);
    assert_eq!(pane.keys()[before.len()..], ["u:person"]);
}

#[test]
fn they_stand_in_the_order_given_and_change_alone() {
    let mut pane = talking();
    pane.unsent = ["u", "v", "w"].map(|id| unsent(id, "Words")).to_vec();
    pane.looks();
    assert_eq!(pane.keys()[1..], ["u:person", "v:person", "w:person"]);
    pane.unsent[1] = unsent("v", "Other words");
    let touched = pane.looks().touched;
    assert_eq!((touched.messages, touched.parts()), (0, 1));
    pane.unsent.remove(0);
    pane.looks();
    pane.unsent.reverse();
    pane.looks();
    assert_eq!(pane.keys()[1..], ["w:person", "v:person"]);
}

/// The first message of a new chat, of which nothing can be read yet.
#[test]
fn it_shows_in_a_chat_that_nothing_is_held_of() {
    let mut pane = Pane::new();
    pane.unsent = vec![unsent("u", "Hello")];
    pane.looks();
    assert_eq!(pane.keys(), ["u:person"]);
    assert_eq!(
        (pane.shown.above(), pane.shown.below()),
        (Edge::Unknown, Edge::Unknown)
    );
    pane.opens(None, vec![person("p", 1, "Before")]);
    pane.looks();
    assert_eq!(pane.keys(), ["p:person", "u:person"]);
    assert_eq!(
        (pane.shown.above(), pane.shown.below()),
        (Edge::Whole, Edge::Whole)
    );
}
