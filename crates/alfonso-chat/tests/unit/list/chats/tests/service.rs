//! A stand-in for Chat Views that holds one chat and speaks of it in JSON. It
//! says as much of a chat as the tests about many chats need: entries that are
//! only ever added at the end.

use crate::list::follow::{Of, Target, What};
use crate::list::shared::View;
use serde_json::{Value, json};

/// Numbers by chance. The same seed always gives the same ones.
pub(super) struct Dice(u64);

impl Dice {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub(super) fn below(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides.max(1) as u64) as usize
    }

    pub(super) fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}

/// An entry as the service has it. Its number in the chat gives its name, its
/// place and its version.
struct Thing {
    id: String,
    place: String,
    simple: bool,
    rev: u64,
}

impl Thing {
    fn wire(&self) -> Value {
        json!({
            "id": self.id, "rev": self.rev, "kind": "passage", "place": self.place,
            "simple": self.simple, "message": self.id, "content": {"text": "a"},
        })
    }

    fn is_in(&self, view: View) -> bool {
        view == View::Full || self.simple
    }
}

pub(super) struct Service {
    /// The number of the last change.
    pub(super) n: u64,
    /// From the top.
    things: Vec<Thing>,
}

impl Service {
    /// A chat of so many passages, called `e1`, `e2` and so on. Every third one is
    /// in the Simple view.
    pub(super) fn with(entries: u64) -> Self {
        let mut service = Self {
            n: 0,
            things: Vec::new(),
        };
        for _ in 0..entries {
            service.adds();
        }
        service
    }

    /// One more passage at the end.
    pub(super) fn adds(&mut self) {
        self.n += 1;
        self.things.push(Thing {
            id: format!("e{}", self.n),
            place: format!("{:08}", self.n),
            simple: self.n.is_multiple_of(3),
            rev: self.n,
        });
    }

    /// The answer to a question.
    pub(super) fn says(&self, what: &What) -> Value {
        match what {
            What::Watch {
                view,
                entries,
                after,
            } => match after {
                Some((_, after)) => {
                    let mut answer = self.answer(*view);
                    answer["after"] = (*after).into();
                    let new = self.things.iter().filter(|thing| thing.rev > *after);
                    let new = new.map(Thing::wire);
                    answer["entries"] = new.chain([Self::chat()]).collect();
                    answer
                }
                None => self.part(*view, None, *entries as usize, 0),
            },
            What::Read { view, entries, of } => {
                let count = *entries as usize;
                match of {
                    Of::Before(place) => self.part(*view, Some(place), count, 0),
                    Of::From(place) => self.part(*view, Some(place), 0, count),
                    Of::Around(
                        Target::Entry(name) | Target::Message(name) | Target::Call(name),
                    ) => {
                        let thing = self.get(name).expect("a name of this chat");
                        self.part(*view, Some(&thing.place), count / 2, count.div_ceil(2))
                    }
                    Of::Entries(ids) => {
                        let mut answer = self.answer(*view);
                        let named = ids.iter().filter_map(|id| self.get(id));
                        answer["entries"] = named.map(Thing::wire).collect();
                        answer
                    }
                }
            }
        }
    }

    fn get(&self, id: &str) -> Option<&Thing> {
        self.things.iter().find(|thing| thing.id == id)
    }

    fn answer(&self, view: View) -> Value {
        json!({"log": "log", "asOf": self.n, "atMs": 0, "view": view, "entries": []})
    }

    fn chat() -> Value {
        json!({"id": "chat", "rev": 1, "kind": "chat", "place": "~~", "simple": true})
    }

    /// `up` entries before `place`, and `down` from there on. No place is the
    /// chat's end.
    fn part(&self, view: View, place: Option<&str>, up: usize, down: usize) -> Value {
        let end = place.unwrap_or("~~");
        let shown = || self.things.iter().filter(|thing| thing.is_in(view));
        let above: Vec<&Thing> = shown().filter(|thing| *thing.place < *end).collect();
        let mut below = shown().filter(|thing| *thing.place >= *end);
        let from = above.len().saturating_sub(up);
        let mut entries = above[from..].to_vec();
        entries.extend(below.by_ref().take(down));
        let mut stretch = json!({});
        if from > 0 {
            let first = entries.first().filter(|_| up > 0);
            stretch["from"] = first.map_or(end, |thing| &thing.place).into();
        }
        let mut told: Vec<Value> = entries.into_iter().map(Thing::wire).collect();
        match (place, below.next()) {
            (Some(place), _) if down == 0 => stretch["before"] = place.into(),
            (_, Some(next)) => stretch["before"] = next.place.as_str().into(),
            (_, None) => told.push(Self::chat()),
        }
        let mut answer = self.answer(view);
        answer["stretches"] = json!([stretch]);
        answer["entries"] = told.into();
        answer
    }
}

pub(super) fn bytes(answer: &Value) -> Vec<u8> {
    answer.to_string().into_bytes()
}
