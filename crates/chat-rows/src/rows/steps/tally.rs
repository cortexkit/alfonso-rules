//! What a stretch of work did, counted so that parts can be added one by
//! one, and worded for the stretch's line.
//!
//! Both ways to make a chat's rows count and word a stretch here: from the
//! top ([`super::super::fold::summed_with`]) and in steps
//! ([`super::View`]).

use std::collections::HashSet;

use crate::chat_levels::Kind;
use crate::context::TokenCount;
use crate::rows::fold::{LONG, NAMED, lasted};
use crate::rows::items::{Call, Entry, Item};
use crate::rows::tools;
use crate::summed::Words;
use crate::transcript::CallFacts;

/// What a stretch did, for its line. It names no call: a stretch can hold
/// hundreds, and a list of them would be made again with every new one
/// ([`super::View::calls_under`] gives them).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// "Read 3 files", "Ran 2 commands", then "and N more" past four.
    pub phrases: Vec<String>,
    /// How many of its calls failed.
    pub failed: usize,
    /// When its first call began and its last ended, in epoch milliseconds,
    /// for a stretch long enough to say from when to when.
    pub long: Option<(i64, i64)>,
    /// How long it took from its first call to its last, in words.
    pub took: String,
    /// What its results cost in the Fonso's context, in tokens.
    pub tokens: Option<TokenCount>,
}

/// What one item or entry of a chat adds to the stretch it is in, and which
/// of the settings' kinds it is. A call's words come from the shared chat
/// library and its record, so they are worked out once and kept.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::rows) struct Counted {
    /// None for what stands in the chat whatever the settings.
    pub kind: Option<Kind>,
    adds: Adds,
}

#[derive(Clone, Debug, PartialEq)]
enum Adds {
    Nothing,
    Thought,
    Arrived(usize),
    /// A message sent, or a call.
    Did(Box<Did>),
}

/// One more of a kind of thing, with the words the kind is said in.
#[derive(Clone, Debug, PartialEq)]
struct Did {
    key: String,
    verb: String,
    noun: Option<(String, String)>,
    once: bool,
    /// Worded by the shared chat library, which counts each thing named
    /// once and each call that names none as one more.
    library: bool,
    /// What it acted on, so that the same thing counts once.
    things: Vec<String>,
    /// How the call went, for the line's failures, time and cost.
    failed: bool,
    began: Option<i64>,
    ended: Option<i64>,
    tokens: Option<TokenCount>,
}

impl Did {
    fn of(key: &str, verb: &str, noun: Option<(&str, &str)>) -> Self {
        Self {
            key: key.to_string(),
            verb: verb.to_string(),
            noun: noun.map(|(one, many)| (one.to_string(), many.to_string())),
            once: false,
            library: false,
            things: Vec::new(),
            failed: false,
            began: None,
            ended: None,
            tokens: None,
        }
    }

    /// A call the shared chat library worded. Calls with the same verb and
    /// nouns are one kind whatever tool made them, as the library folds
    /// them; never one kind with a call worded by [`tools::sum`].
    fn worded(words: Words) -> Self {
        let noun = words.one.as_deref().zip(words.many.as_deref());
        let key = format!("\u{1f}library\u{1f}{}\u{1f}{noun:?}", words.verb);
        Self {
            library: true,
            things: words.same.iter().map(ToString::to_string).collect(),
            ..Self::of(&key, &words.verb, noun)
        }
    }

    fn call(call: &Call, words: Option<Words>) -> Self {
        let did = match (words, &call.sum) {
            (Some(words), _) => Self::worded(words),
            (None, Some(sum)) => {
                let noun = sum.noun.as_ref();
                Self {
                    once: sum.once,
                    things: sum.thing.iter().cloned().collect(),
                    ..Self::of(
                        &sum.key,
                        &sum.verb,
                        noun.map(|(one, many)| (one.as_str(), many.as_str())),
                    )
                }
            }
            // A call that says nothing about itself still counts as a call.
            (None, None) => Self::of("call", "Made", Some(("call", "calls"))),
        };
        Self {
            failed: call.failed,
            began: (call.at != 0).then_some(call.at),
            ended: (call.end != 0).then_some(call.end),
            // A result already dropped costs nothing now.
            tokens: call.tokens.filter(|_| !call.dropped),
            ..did
        }
    }
}

impl Counted {
    /// An entry of a block of work. A call whose view serves a `summary`
    /// that `facts` hold is sorted and worded by the shared chat library
    /// ([`tools::summarised`]).
    pub fn entry(entry: &Entry, facts: &dyn CallFacts) -> Self {
        let (kind, adds) = match entry {
            Entry::Reasoning(_) => (Kind::Thinking, Adds::Thought),
            Entry::Notice(_) => (Kind::Rides, Adds::Nothing),
            Entry::Call(call) => {
                let words = tools::summarised(call, facts);
                let kind = words
                    .as_ref()
                    .map_or(call.group, |words| tools::level_kind(words.kind));
                (kind, Adds::Did(Box::new(Did::call(call, words))))
            }
        };
        Self {
            kind: Some(kind),
            adds,
        }
    }

    /// An item that is no block of work.
    pub fn item(item: &Item) -> Self {
        let (kind, adds) = match item {
            Item::Commentary { .. } => (Some(Kind::Commentary), Adds::Nothing),
            Item::Message(_) => (
                Some(Kind::Sent),
                // A PM is a message to another Alfonso.
                Adds::Did(Box::new(Did::of("pm", "Sent", Some(("PM", "PMs"))))),
            ),
            Item::Arrivals(arrivals) => {
                (Some(Kind::Arrivals), Adds::Arrived(arrivals.rows.len()))
            }
            // Anything else stands in the chat whatever the settings: the
            // person's words, the Alfonso's words to them and what it sends
            // with them, an ask, a voice call that ended, a failure, and in a
            // run's transcript the system's instructions and a module's
            // prompt.
            Item::User(_)
            | Item::Said(_)
            | Item::Reply(_)
            | Item::Ask(_)
            | Item::AskReply(_)
            | Item::CallCard(_)
            | Item::Changes(_)
            | Item::Media { .. }
            | Item::Line(_)
            | Item::Prompt(_)
            | Item::Caption { .. }
            // Laid out as what they hold, so never counted themselves.
            | Item::Work { .. }
            | Item::HandOff { .. } => (None, Adds::Nothing),
        };
        Self { kind, adds }
    }
}

/// One kind of thing a stretch did.
#[derive(Clone, Debug)]
struct Done {
    key: String,
    verb: String,
    noun: Option<(String, String)>,
    once: bool,
    library: bool,
    things: HashSet<String>,
    times: usize,
    /// How many of them named no thing.
    unnamed: usize,
}

impl Done {
    /// The kind in words, with the `more` of it that another tally counted.
    fn phrase(&self, more: Option<&Done>) -> String {
        let named =
            self.things.len() + more.map_or(0, |more| more.things.difference(&self.things).count());
        let sum = |of: fn(&Done) -> usize| of(self) + more.map_or(0, of);
        let n = if self.library {
            named + sum(|done| done.unnamed)
        } else if named == 0 {
            sum(|done| done.times)
        } else {
            named
        };
        match &self.noun {
            None if n > 1 && !self.once => format!("{} {n} times", self.verb),
            None => self.verb.clone(),
            Some((one, many)) => {
                format!("{} {n} {}", self.verb, if n == 1 { one } else { many })
            }
        }
    }
}

/// What the parts of a stretch did together. Parts are only ever added, so
/// that the tally of a long stretch grows with each new part and is never
/// counted anew for it.
#[derive(Clone, Debug, Default)]
pub(in crate::rows) struct Tally {
    /// In the order each kind first happened.
    kinds: Vec<Done>,
    arrived: usize,
    thought: bool,
    failed: usize,
    first: Option<i64>,
    last: Option<i64>,
    tokens: Option<TokenCount>,
}

fn earlier(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    a.into_iter().chain(b).min()
}

fn later(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    a.into_iter().chain(b).max()
}

fn together(a: Option<TokenCount>, b: Option<TokenCount>) -> Option<TokenCount> {
    match (a, b) {
        (Some(a), Some(b)) => Some(TokenCount {
            tokens: a.tokens.saturating_add(b.tokens),
            estimated: a.estimated | b.estimated,
        }),
        (one, other) => one.or(other),
    }
}

impl Tally {
    pub fn add(&mut self, part: &Counted) {
        let did = match &part.adds {
            Adds::Nothing => return,
            Adds::Thought => {
                self.thought = true;
                return;
            }
            Adds::Arrived(rows) => {
                self.arrived += rows;
                return;
            }
            Adds::Did(did) => did,
        };
        let at = match self.kinds.iter().position(|done| done.key == did.key) {
            Some(at) => at,
            None => {
                self.kinds.push(Done {
                    key: did.key.clone(),
                    verb: did.verb.clone(),
                    noun: did.noun.clone(),
                    once: did.once,
                    library: did.library,
                    things: HashSet::new(),
                    times: 0,
                    unnamed: 0,
                });
                self.kinds.len() - 1
            }
        };
        let Some(done) = self.kinds.get_mut(at) else {
            return;
        };
        done.times += 1;
        let mut named = false;
        for thing in did.things.iter().filter(|thing| !thing.is_empty()) {
            named = true;
            if !done.things.contains(thing) {
                done.things.insert(thing.clone());
            }
        }
        done.unnamed += usize::from(!named);
        self.failed += usize::from(did.failed);
        self.first = earlier(self.first, did.began);
        self.last = later(self.last, did.ended);
        self.tokens = together(self.tokens, did.tokens);
    }

    fn kind(&self, key: &str) -> Option<&Done> {
        self.kinds.iter().find(|done| done.key == key)
    }

    /// What this tally and the parts after it, tallied in `more`, did
    /// together. Neither is copied: this one can hold the name of every
    /// file a long stretch read, and `more` is only what can still change.
    pub fn summary(&self, more: &Tally) -> Summary {
        let mut phrases: Vec<String> = self
            .kinds
            .iter()
            .map(|done| done.phrase(more.kind(&done.key)))
            .chain(
                more.kinds
                    .iter()
                    .filter(|done| self.kind(&done.key).is_none())
                    .map(|done| done.phrase(None)),
            )
            .collect();
        let arrived = self.arrived + more.arrived;
        if arrived > 0 {
            phrases.push(format!("{arrived} arrived"));
        }
        // A stretch that only thought still did something.
        if phrases.is_empty() && (self.thought || more.thought) {
            phrases.push("Thought".into());
        }
        if phrases.len() > NAMED {
            let more = phrases.len() - NAMED;
            phrases.truncate(NAMED);
            phrases.push(format!("and {more} more"));
        }
        let span = earlier(self.first, more.first)
            .zip(later(self.last, more.last))
            .filter(|(first, last)| last > first);
        Summary {
            phrases,
            failed: self.failed + more.failed,
            long: span.filter(|(first, last)| last - first > LONG),
            took: span.map_or_else(String::new, |(first, last)| lasted(last - first)),
            tokens: together(self.tokens, more.tokens),
        }
    }
}
