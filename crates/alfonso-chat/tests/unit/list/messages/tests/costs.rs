//! What a look costs, counted and never timed.

use super::*;
use crate::list::cost::visited;

/// A chat of 3,000 entries, three to a message, whose last words are being
/// written.
fn long() -> Vec<Entry> {
    of(3_000)
}

/// The same with so many entries.
fn of(count: u32) -> Vec<Entry> {
    let one = |at: u32| {
        let id = format!("e{at}");
        let message = format!("m{}", at / 3);
        let made = match at % 3 {
            _ if at + 1 == count => in_state(reply(&id, at, "It "), State::Writing),
            _ if (at / 3).is_multiple_of(5) => person(&id, at, "And then?"),
            0 => entry(&id, Kind::Thinking, at, json!({"text": "Hm."})),
            1 => reply(&id, at, "I look."),
            _ => call(&id, at, "read", json!({"filePath": "/a.rs"})),
        };
        block(made, &message, &(at % 3).to_string())
    };
    (0..count).map(one).collect()
}

#[test]
fn a_take_without_a_change_goes_over_nothing() {
    let mut reader = Reader::of(long());
    assert_eq!(reader.messages.cost, (1, 1_000));
    for _ in 0..100 {
        assert!(!reader.takes());
    }
    assert_eq!(reader.messages.cost, (1, 1_000));
}

#[test]
fn one_more_word_in_a_chat_of_3000_entries_makes_one_message() {
    let mut reader = Reader::of(long());
    for (count, more) in ["is ", "all ", "there."].into_iter().enumerate() {
        let onto = reader.held.entry("e2999").unwrap().rev;
        reader.hears(Vec::new(), vec![Growth::new("e2999", 0, onto, more)]);
        assert!(reader.looks());
        assert_eq!(reader.messages.cost, (1, 1_001 + count));
    }
    let last = &reader.messages.all()[999];
    assert_eq!(last.parts[2], text("It is all there."));
}

#[test]
fn a_word_visits_as_many_entries_in_a_long_chat_as_in_a_short_one() {
    let visits = [15, 969, 3_000].map(|count| {
        let mut reader = Reader::of(of(count));
        let id = format!("e{}", count - 1);
        let onto = reader.held.entry(&id).unwrap().rev;
        reader.hears(Vec::new(), vec![Growth::new(id, 0, onto, "is ")]);
        let before = visited();
        assert!(reader.takes());
        visited() - before
    });
    assert_eq!(visits, [3; 3], "the entries of its message");
}

/// After Chat Views began anew, every entry has a higher number.
#[test]
fn a_higher_number_alone_makes_no_message() {
    let mut reader = Reader::of(long());
    let version = reader.messages.version();
    assert!(!reader.told(long()));
    assert_eq!(reader.messages.cost.1, 1_000);
    assert_eq!(reader.messages.version(), version);
}
