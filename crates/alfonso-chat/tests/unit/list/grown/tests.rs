//! When a list counts as having only more words, member by member.

use occipital_chat_list::{Answer, Growth, Stretch, Taken, View};
use serde_json::{Value, json};

use super::*;
use crate::list::making::tests::{answer, call, in_state, person, reply};

struct List {
    held: Held,
    as_of: u64,
    saw: Saw,
}

impl List {
    fn of(entries: Vec<Entry>) -> Self {
        let mut opened = answer(1);
        opened.stretches = vec![Stretch::default()];
        opened.entries = entries;
        let mut held = Held::new();
        assert_eq!(held.opened(&opened), Taken::Done);
        let saw = Saw::of(&held, held.runs(View::Full).iter());
        Self {
            held,
            as_of: 1,
            saw,
        }
    }

    fn hears(&mut self, tells: impl FnOnce(&mut Answer)) {
        let mut notice = answer(self.as_of + 1);
        notice.after = Some(self.as_of);
        self.as_of += 1;
        tells(&mut notice);
        for entry in &mut notice.entries {
            entry.rev = self.as_of;
        }
        assert_eq!(self.held.noticed(&notice), Taken::Done);
    }

    fn grows(&mut self, id: &str) {
        let onto = self.held.entry(id).unwrap().rev;
        let growth = Growth::new(id, self.as_of + 1, onto, "more ");
        self.hears(|notice| notice.growth = vec![growth]);
    }

    fn grown(&mut self) -> Option<Vec<String>> {
        let grown = self.saw.grown(&self.held)?;
        Some(grown.into_iter().map(|entry| entry.id.clone()).collect())
    }
}

/// A text that is being written, with something in every member an entry has.
fn full(id: &str, at: u32) -> Entry {
    let mut entry = in_state(reply(id, at, "Some "), State::Writing);
    entry.simple = true;
    entry.turn = Some("t1".into());
    entry.message = Some("m1".into());
    entry.ordinal = Some(7);
    entry.part = Some("p1".into());
    entry
}

fn list() -> List {
    // The names sort otherwise than the places do.
    List::of(vec![person("p", 1, "Hello"), full("b", 2), full("a", 3)])
}

#[test]
fn texts_that_grew_are_named_once_and_in_the_order_of_the_list() {
    let mut list = list();
    assert_eq!(list.grown(), Some(vec![]));
    for id in ["a", "b", "a"] {
        list.grows(id);
    }
    assert_eq!(list.grown(), Some(vec!["b".into(), "a".into()]));
    assert_eq!(list.grown(), Some(vec![]), "they were taken in");
    list.grows("a");
    assert_eq!(list.grown(), Some(vec!["a".into()]));
    // Told whole, with other words and nothing else.
    let mut other = full("a", 3);
    other.content.insert("text".into(), "Another ".into());
    list.hears(|notice| notice.entries = vec![other]);
    assert_eq!(list.grown(), Some(vec!["a".into()]));
}

/// The members are those an entry has on the wire, so that one which is new
/// there is among them as soon as [`full`] fills it.
#[test]
fn a_text_that_differs_in_any_other_member_did_not_only_grow() {
    let Value::Object(members) = serde_json::to_value(full("a", 3)).unwrap() else {
        panic!("an entry is an object");
    };
    let mut tried = Vec::new();
    for (member, was) in &members {
        let other = match member.as_str() {
            // Another name is another entry, and the version rises always.
            "id" | "rev" => continue,
            "kind" => json!("thinking"),
            "state" => json!("stopped"),
            "content" => json!({"text": "Some more ", "final": false}),
            _ => match was {
                Value::String(was) => json!(format!("{was}0")),
                Value::Number(_) => json!(8),
                Value::Bool(was) => json!(!was),
                other => panic!("{member} is {other}"),
            },
        };
        let mut entry = members.clone();
        entry["content"]["text"] = json!("Some more ");
        assert_ne!(*was, other);
        entry.insert(member.clone(), other);
        let entry: Entry = serde_json::from_value(entry.into()).unwrap();
        let mut list = list();
        list.hears(|notice| notice.entries = vec![entry]);
        assert_eq!(list.grown(), None, "{member}");
        tried.push(member.as_str());
    }
    tried.sort_unstable();
    let all = "atMs content kind message ordinal part place simple state turn";
    assert_eq!(tried.join(" "), all);
}

#[test]
fn whatever_else_happens_is_more_than_words() {
    let gone = in_state(Entry::new("p", Kind::Other), State::Withdrawn);
    for other in [person("new", 4, "And?"), person("p", 1, "Hello!"), gone] {
        let mut list = list();
        list.grows("a");
        list.hears(|notice| notice.entries = vec![other]);
        assert_eq!(list.grown(), None);
    }
    // What a read brings can close a gap, even if it has no entry.
    let mut list = list();
    let mut read = answer(1);
    read.stretches = vec![Stretch::new(None, Some("0000000001.00000".into()))];
    let openings = list.held.openings();
    assert_eq!(list.held.read(&read, openings), Taken::Done);
    assert_eq!(list.grown(), None);
}

#[test]
fn these_never_only_grow() {
    let writes = |entry| in_state(entry, State::Writing);
    let mut part = writes(reply("part", 2, "The beginning "));
    part.content.insert("length".into(), json!(90_000));
    let entries = vec![writes(call("call", 1, "read", json!({}))), part];
    for id in ["call", "part"] {
        let mut list = List::of(entries.clone());
        list.grows(id);
        assert_eq!(list.grown(), None, "{id}");
    }
    // The watch was opened anew, and what it brought begins below this text.
    let mut list = list();
    let mut opened = answer(9);
    opened.stretches = vec![Stretch::new(Some("0000000003.00000".into()), None)];
    opened.entries = vec![full("a", 3)];
    opened.entries[0].rev = 9;
    assert_eq!(list.held.opened(&opened), Taken::Done);
    list.as_of = 9;
    let runs = list.held.runs(View::Full);
    assert!(runs[0].old && !runs[1].old);
    list.saw = Saw::of(&list.held, runs.iter());
    list.grows("a");
    assert_eq!(list.grown(), Some(vec!["a".into()]));
    list.grows("b");
    assert_eq!(list.grown(), None);
}
