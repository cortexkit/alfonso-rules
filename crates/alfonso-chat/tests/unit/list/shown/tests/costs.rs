//! What a look costs, counted and never timed: how many things it makes, and
//! whether it goes over the whole list.

use super::*;

/// A chat of 3,000 entries whose last words are being written.
fn long() -> Pane {
    let entries = (1..=3_000).map(|at| {
        let id = format!("m{at}");
        match at {
            3_000 => writes(&id, at, "It "),
            _ if at % 10 == 1 => person(&id, at, "And then?"),
            _ if at % 10 == 0 => reply(&id, at, "That is all."),
            _ if at % 3 == 0 => entry(&id, Kind::Thinking, at, json!({"text": "Hm."})),
            _ => call(&id, at, "read", json!({"filePath": format!("/{at}.rs")})),
        }
    });
    let mut pane = Pane::new();
    pane.checks = false;
    pane.unsent = vec![unsent("u", "Hurry")];
    pane.opens(None, entries.collect());
    pane.looks();
    pane
}

#[test]
fn a_look_without_a_change_makes_nothing_and_walks_no_list() {
    let mut pane = long();
    assert!(matches!(pane.item("m3000:passage"), Item::Said(said) if said.markdown == "It"));
    let walks = pane.shown.walks;
    for _ in 0..100 {
        pane.now += FRAME;
        let took = pane.looks();
        assert_eq!((took.touched.messages, took.touched.parts()), (0, 0));
        assert!(took.touched.is_empty() && took.due.is_none());
    }
    assert_eq!(pane.shown.walks, walks);
}

#[test]
fn one_more_word_in_a_chat_of_3000_entries_makes_one_thing() {
    let mut pane = long();
    let walks = pane.shown.walks;
    let mut words = 0;
    for more in ["is one ", "more word ", "after another. "] {
        let mut took = pane.grows("m3000", more);
        while let Some(due) = took.due {
            assert!(took.touched.messages <= 1 && took.touched.parts() <= 1);
            pane.now += due;
            took = pane.looks();
            words += took.touched.parts();
        }
        assert_eq!((took.touched.messages, took.touched.parts()), (1, 1));
    }
    assert_eq!(words, 6, "one thing for each word");
    assert_eq!(pane.shown.walks - walks, 3, "once for each notice");
    let Item::Said(said) = pane.item("m3000:passage") else {
        panic!("words to the person");
    };
    assert_eq!(said.markdown, "It is one more word after another.");
}

/// What waits behind the front is made when the front passes it, and the
/// list isn't gone over for it.
#[test]
fn the_front_that_moves_on_makes_only_what_it_passed() {
    let mut pane = long();
    let calls = (3_001..3_004).map(|at| call(&format!("c{at}"), at, "read", json!({})));
    let mut news = vec![reply("m3000", 3_000, "It is one more word.")];
    news.extend(calls);
    let took = pane.notice(news);
    assert_eq!((took.touched.messages, took.touched.parts()), (1, 0));
    let walks = pane.shown.walks;
    let mut made = 0;
    let mut due = took.due;
    while let Some(wait) = due {
        pane.now += wait;
        let took = pane.looks();
        made = took.touched.messages;
        due = took.due;
    }
    assert_eq!(made, 4, "its last word and the three calls");
    assert_eq!(pane.shown.walks, walks);
    pane.is_whole();
}

#[test]
fn an_unsent_message_makes_nothing_of_the_list() {
    let mut pane = long();
    let walks = pane.shown.walks;
    pane.unsent.push(unsent("v", "And this"));
    let touched = pane.looks().touched;
    assert_eq!((touched.messages, touched.parts()), (0, 1));
    assert_eq!(pane.shown.walks, walks);
}
