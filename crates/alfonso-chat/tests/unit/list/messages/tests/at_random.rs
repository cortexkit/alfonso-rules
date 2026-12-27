//! The recorded chats told notice by notice, while the reader leaves and comes
//! back, goes elsewhere in the chat, and steps are written again with fewer
//! blocks. After every look the messages equal those made anew.

use super::*;
use crate::list::making::tests::recorded::{Dice, recorded};
use std::collections::HashSet;

/// What one notice of the watch brings.
type Notice = (Vec<Entry>, Vec<Growth>);

/// What the watch tells of each chat, one notice after the other.
fn chats() -> Vec<(&'static str, Vec<Notice>)> {
    let whole = |json: &str| -> Vec<Notice> {
        // These are recorded without the notices they came in.
        let whole: Answer = serde_json::from_str(json).unwrap();
        let entries = whole.entries.into_iter();
        entries.map(|entry| (vec![entry], Vec::new())).collect()
    };
    let recorded = recorded().map(|(name, chat)| {
        let notices = chat.notices.into_iter();
        let notices = notices.map(|notice| (notice.entries, notice.growth));
        (name, notices.collect())
    });
    let kinds = whole(fixture!("chat-list-draft-6/every-kind.json"));
    let plain = whole(fixture!("chat-list-draft-6/plain-text.json"));
    let several = whole(fixture!("chat-list-draft-6/several-in-one.json"));
    recorded
        .chain([
            ("every-kind", kinds),
            ("plain-text", plain),
            ("several-in-one", several),
        ])
        .collect()
}

struct World {
    dice: Dice,
    reader: Reader,
    /// The chat as the computer has it.
    computer: Reader,
    /// The id that the model gave the call of each entry.
    calls: HashMap<String, String>,
    left: bool,
}

impl World {
    fn new(case: u64) -> Self {
        let mut world = Self {
            dice: Dice::new(case),
            reader: Reader::new(),
            computer: Reader::new(),
            calls: HashMap::new(),
            left: false,
        };
        world.reader.opens(None, Vec::new());
        world.computer.opens(None, Vec::new());
        world
    }

    fn tells(&mut self, entries: Vec<Entry>, mut growth: Vec<Growth>) {
        growth.retain_mut(|growth| {
            let onto = self.computer.held.entry(&growth.id);
            growth.onto = onto.map_or(0, |entry| entry.rev);
            onto.is_some()
        });
        self.computer.hears(entries.clone(), growth.clone());
        self.reader.hears(entries, growth);
    }

    /// Everything the computer has, from the top.
    fn has(&self) -> Vec<Entry> {
        let runs = self.computer.held.runs(View::Full);
        let entries = runs.iter().flat_map(|run| run.entries.iter().copied());
        entries.cloned().collect()
    }

    fn some_stretch(&mut self, has: &[Entry]) -> Stretch {
        let (a, b) = (self.dice.below(has.len()), self.dice.below(has.len()));
        let from = (!self.dice.once_in(3)).then(|| has[a.min(b)].place.clone());
        let before = (!self.dice.once_in(3)).then(|| has[a.max(b)].place.clone());
        Stretch::new(from, before)
    }

    /// The last step is written again. It has fewer blocks, and in the place
    /// of one there can be another kind of block.
    fn repeats(&mut self, has: &[Entry]) {
        let Some(last) = has.iter().rev().find(|entry| entry.part.is_some()) else {
            return;
        };
        let step: Vec<&Entry> = has
            .iter()
            .filter(|entry| entry.message == last.message && entry.part.is_some())
            .collect();
        let keeps = self.dice.below(step.len());
        let mut news: Vec<Entry> = step[keeps..].iter().map(|one| withdrawn(&one.id)).collect();
        if self.dice.once_in(2) {
            let mut other = step[keeps].clone();
            other.kind = Kind::Passage;
            other.state = State::Writing;
            other.content = serde_json::Map::from_iter([("text".into(), "Again ".into())]);
            news[0] = other;
        }
        if keeps > 0 && self.dice.once_in(2) {
            let mut shorter = step[0].clone();
            if shorter.kind == Kind::Passage {
                shorter.content.insert("text".into(), "Shorter".into());
            }
            news.push(shorter);
        }
        self.tells(news, Vec::new());
    }

    fn turns(&mut self) {
        let has = self.has();
        if has.is_empty() {
            return;
        }
        match self.dice.below(12) {
            0..=2 => {
                let gone = self.some_stretch(&has);
                self.reader.lets_go(&gone);
            }
            3 => {
                let read = self.some_stretch(&has);
                let there = has.into_iter().filter(|entry| read.covers(&entry.place));
                let there = there.collect();
                self.reader.reads(read, there);
            }
            4..=6 => {
                let at = self.dice.below(has.len());
                self.reader.around = (!self.dice.once_in(3)).then(|| has[at].id.clone());
            }
            7 => self.repeats(&has),
            8 | 9 => self.left = !self.left,
            _ => {}
        }
    }

    fn looks(&mut self) {
        let around = self.reader.around.as_ref();
        if around.is_some_and(|id| self.reader.held.entry(id).is_none()) {
            self.reader.around = None;
        }
        self.reader.looks();
        self.every_call_is_its_own();
    }

    /// An entry that is a call finds the call the model made there, for as
    /// long as the chat goes on, and nothing else.
    fn every_call_is_its_own(&mut self) {
        let messages = &self.reader.messages;
        let mut found = HashSet::new();
        for message in messages.all() {
            let (first, last) = messages.entries_of(&message.message_id).unwrap();
            for of in [first, last] {
                let held = self.reader.held.entry(of).unwrap();
                assert_eq!(telling::message(held), message.message_id);
            }
        }
        for entry in self.has() {
            let Some(call) = messages.call(&entry.id) else {
                continue;
            };
            assert_eq!((call.entry, entry.kind), (&*entry.id, Kind::Call));
            let Part::Tool {
                call_id: Some(id),
                call_key,
                ..
            } = call.part
            else {
                panic!("a call with an id");
            };
            let known = self.calls.entry(entry.id.clone());
            assert_eq!(known.or_insert_with(|| id.to_string()), &**id);
            assert!(
                call.message
                    .parts
                    .iter()
                    .any(|part| std::ptr::eq(part, call.part))
            );
            if let Some(key) = call_key {
                assert_eq!(messages.by_key(key), Some(call.entry));
            }
            found.insert(messages.neighbours(&entry.id).number);
        }
        assert_eq!(found, HashSet::from_iter(1..=messages.finds.calls.len()));
    }
}

#[test]
fn whatever_happens_the_messages_are_those_made_anew_and_no_call_is_another() {
    let (mut apart, mut fewer, mut calls) = (0, 0, 0);
    for (name, notices) in chats() {
        for case in 0..60 {
            let mut world = World::new(case);
            for (entries, growth) in &notices {
                world.tells(entries.clone(), growth.clone());
                for _ in 0..world.dice.below(4) {
                    world.turns();
                    if !world.left {
                        world.looks();
                    }
                }
                if !world.left {
                    world.looks();
                }
                let messages = &world.reader.messages;
                apart += usize::from(messages.below() == Edge::More);
                calls += messages.finds.calls.len();
            }
            world.left = false;
            let has = world.has();
            world.repeats(&has);
            fewer += usize::from(world.has().len() < has.len());
            world.looks();
            // Everything is read, and the reader stands at the end.
            let all = world.has();
            world.reader.reads(Stretch::default(), all.clone());
            world.reader.around = None;
            world.looks();
            let whole = Reader::of(all);
            same(name, world.reader.messages.all(), whole.messages.all());
        }
    }
    let often = apart > 50 && fewer > 200 && calls > 1_000;
    assert!(often, "{apart} {fewer} {calls}");
}
