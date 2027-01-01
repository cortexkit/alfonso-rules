//! The eight rules that look at more than one entry.
//!
//! 1. **An ask's card stands in full once,** where the newest thing about the
//!    ask happened: where the Fonso asked, or where the person's answer
//!    arrived. Every earlier card of it is one line.
//! 2. **A quote shows only where it says something.** The one answer that
//!    stands right under the message it quotes shows none.
//! 3. **That another model answered** is said once for a stored message, under
//!    the last thing it says to the person.
//! 4. **A call's card names the messages the call passed on,** as far as the
//!    list holds them.
//! 5. **That the person stopped the Fonso** is said once, under the last of the
//!    words it was stopped at.
//! 6. **A call about a command in the background is named after it,** by the
//!    description on the call that began the command, as far as the list holds
//!    that one.
//! 7. **A new model is named above the first block of its step,** when both
//!    steps show in this stretch and the preceding step names another model.
//! 8. **A call of which only the tool is known waits below one that doesn't
//!    show yet.** Some programs give all calls of a reply their input at once,
//!    at its end. The one above would come in over those that stand there and
//!    push everything up. The line at the chat's end says meanwhile what the
//!    Fonso does.
//!
//! Each rule has an index that is kept as entries come and go, so that none
//! has to walk the chat.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Bound::{Excluded, Included, Unbounded};
use std::sync::Arc;

use super::super::commands::Command;
use super::super::thing::{Ask, Does, Nameless, Ties};
use super::Spot;
use super::models;
use crate::rows::items::{AskCard, AskReplyCard, PassedOn};

#[derive(Default)]
pub(super) struct Index {
    /// The entries that name an ask, by its id.
    asks: HashMap<String, BTreeMap<Spot, Does>>,
    /// The entries that quote the person, and the same by the quoted message.
    quoting: BTreeMap<Spot, String>,
    quotes_of: HashMap<String, BTreeSet<Spot>>,
    /// The person's own words, each with its stored message's name.
    wrote: BTreeMap<Spot, String>,
    /// What a stored message that a stand-in wrote says to the person.
    stood_in: HashMap<String, BTreeSet<Spot>>,
    /// The entries that a call may have passed on, by their names.
    from_a_call: HashMap<Arc<str>, PassedOn>,
    /// The names each call's card gives, and the cards that give a name.
    calls: BTreeMap<Spot, Vec<String>>,
    named_by: HashMap<String, BTreeSet<Spot>>,
    /// What the Fonso was stopped at: the few entries of one message.
    stopped: BTreeSet<Spot>,
    /// What the command of each task is called, by the calls that began it.
    commands: HashMap<String, BTreeMap<Spot, String>>,
    /// The task each call is about, and the same by the task.
    about: BTreeMap<Spot, String>,
    calls_about: HashMap<String, BTreeSet<Spot>>,
    /// The calls that go on without their input, and whether each one hides.
    nameless: BTreeMap<Spot, bool>,
    pub models: models::Index,
}

/// What has to be looked at again after entries came or went.
#[derive(Default)]
pub(super) struct Stale {
    pub asks: BTreeSet<String>,
    pub quotes: BTreeSet<Spot>,
    pub steps: BTreeSet<String>,
    pub calls: BTreeSet<Spot>,
    /// The Fonso was stopped at other entries than before.
    pub stopped: bool,
    /// Calls about a command whose name may be another one.
    pub commands: BTreeSet<Spot>,
    pub models: BTreeSet<Spot>,
    /// Another call has got its input, or one has come without.
    pub nameless: bool,
}

impl Index {
    pub fn tie(&mut self, spot: &Spot, ties: &Ties, stale: &mut Stale) {
        if let Some(Ask { id, does }) = &ties.ask {
            let named = self.asks.entry(id.clone()).or_default();
            named.insert(spot.clone(), *does);
            stale.asks.insert(id.clone());
        }
        if let Some(quoted) = &ties.quotes {
            self.quoting.insert(spot.clone(), quoted.clone());
            let answers = self.quotes_of.entry(quoted.clone()).or_default();
            answers.insert(spot.clone());
            stale.quotes.extend(answers.iter().cloned());
        }
        if let Some(message) = &ties.wrote {
            self.wrote.insert(spot.clone(), message.clone());
            self.look_below(spot, stale);
        }
        if let Some((message, _)) = &ties.stood_in {
            let said = self.stood_in.entry(message.clone()).or_default();
            said.insert(spot.clone());
            stale.steps.insert(message.clone());
        }
        if let Some(names) = &ties.passed_on {
            for name in names {
                let cards = self.named_by.entry(name.clone()).or_default();
                cards.insert(spot.clone());
            }
            self.calls.insert(spot.clone(), names.clone());
            stale.calls.insert(spot.clone());
        }
        if let Some(words) = &ties.from_a_call {
            self.from_a_call.insert(spot.id.clone(), words.clone());
            self.look_at_calls(spot, stale);
        }
        if ties.stopped {
            self.stopped.insert(spot.clone());
            stale.stopped = true;
        }
        if let Some(Command { task, name }) = &ties.began {
            let began = self.commands.entry(task.clone()).or_default();
            began.insert(spot.clone(), name.clone());
            self.look_at_waits(task, stale);
        }
        if let Some(task) = &ties.about {
            self.about.insert(spot.clone(), task.clone());
            let calls = self.calls_about.entry(task.clone()).or_default();
            calls.insert(spot.clone());
            stale.commands.insert(spot.clone());
        }
        if let Some(Nameless { hides }) = ties.nameless {
            self.nameless.insert(spot.clone(), hides);
            stale.nameless = true;
        }
    }

    pub fn untie(&mut self, spot: &Spot, ties: &Ties, stale: &mut Stale) {
        if let Some(Ask { id, .. }) = &ties.ask {
            if let Some(named) = self.asks.get_mut(id) {
                named.remove(spot);
                if named.is_empty() {
                    self.asks.remove(id);
                }
            }
            stale.asks.insert(id.clone());
        }
        if let Some(quoted) = &ties.quotes {
            self.quoting.remove(spot);
            stale
                .quotes
                .extend(drop_from(&mut self.quotes_of, quoted, spot));
        }
        if ties.wrote.is_some() {
            self.wrote.remove(spot);
            self.look_below(spot, stale);
        }
        if let Some((message, _)) = &ties.stood_in {
            drop_from(&mut self.stood_in, message, spot);
            stale.steps.insert(message.clone());
        }
        if let Some(names) = &ties.passed_on {
            for name in names {
                drop_from(&mut self.named_by, name, spot);
            }
            self.calls.remove(spot);
        }
        if ties.from_a_call.is_some() {
            self.from_a_call.remove(&spot.id);
            self.look_at_calls(spot, stale);
        }
        if ties.stopped {
            self.stopped.remove(spot);
            stale.stopped = true;
        }
        if let Some(Command { task, .. }) = &ties.began {
            if let Some(began) = self.commands.get_mut(task) {
                began.remove(spot);
                if began.is_empty() {
                    self.commands.remove(task);
                }
            }
            self.look_at_waits(task, stale);
        }
        if let Some(task) = &ties.about {
            self.about.remove(spot);
            drop_from(&mut self.calls_about, task, spot);
        }
        if ties.nameless.is_some() {
            self.nameless.remove(spot);
            stale.nameless = true;
        }
    }

    /// The calls without their input, from the top, and whether each has to
    /// wait for one above it.
    pub fn nameless(&self) -> impl Iterator<Item = (&Spot, bool)> {
        let mut is_below = false;
        self.nameless.iter().map(move |(spot, hides)| {
            let waits = is_below;
            is_below |= hides;
            (spot, waits)
        })
    }

    /// The command of this task may be called something else now.
    fn look_at_waits(&self, task: &str, stale: &mut Stale) {
        let calls = self.calls_about.get(task).into_iter().flatten();
        stale.commands.extend(calls.cloned());
    }

    /// What the command is called that the call at this place is about. None
    /// while the list doesn't hold the call that began it.
    pub fn command_of(&self, spot: &Spot) -> Option<&str> {
        let began = self.commands.get(self.about.get(spot)?)?;
        began.values().next().map(String::as_str)
    }

    /// What the Fonso was stopped at, from the top.
    pub fn stopped(&self) -> impl Iterator<Item = &Spot> {
        self.stopped.iter()
    }

    /// The cards that name this entry say something else now.
    fn look_at_calls(&self, spot: &Spot, stale: &mut Stale) {
        let cards = self.named_by.get(&*spot.id).into_iter().flatten();
        stale.calls.extend(cards.cloned());
    }

    /// What the call at this place passed on, in the order it did. An entry
    /// that isn't held, or has no words, isn't among them.
    pub fn passed_on(&self, spot: &Spot) -> Vec<PassedOn> {
        let names = self.calls.get(spot).into_iter().flatten();
        let mut given = BTreeSet::new();
        let names = names.filter(|name| given.insert(name.as_str()));
        let held = names.filter_map(|name| self.from_a_call.get(name.as_str()));
        held.cloned().collect()
    }

    /// Words of the person's decide for the quotes between them and the next
    /// words of theirs.
    fn look_below(&self, spot: &Spot, stale: &mut Stale) {
        let below = (Excluded(spot.clone()), Unbounded);
        let next = self.wrote.range(below).next();
        let end = next.map_or(Unbounded, |(next, _)| Included(next.clone()));
        let quotes = self.quoting.range((Excluded(spot.clone()), end));
        stale.quotes.extend(quotes.map(|(spot, _)| spot.clone()));
    }

    /// Whether the quote at this place says nothing: it is the only one of
    /// its message, which are the last words of the person's above it.
    pub fn is_idle(&self, spot: &Spot) -> bool {
        let Some(quoted) = self.quoting.get(spot) else {
            return false;
        };
        let answers = self.quotes_of.get(quoted).map_or(0, BTreeSet::len);
        let above = self.wrote.range(..spot.clone()).next_back();
        answers == 1 && above.is_some_and(|(_, message)| message == quoted)
    }

    /// Everything a stored message says to the person, from the top.
    pub fn said(&self, message: &str) -> impl Iterator<Item = &Spot> {
        self.stood_in.get(message).into_iter().flatten()
    }

    /// Every entry that names this ask, from the top.
    pub fn about(&self, ask: &str) -> impl Iterator<Item = (&Spot, Does)> {
        let named = self.asks.get(ask).into_iter().flatten();
        named.map(|(spot, does)| (spot, *does))
    }
}

/// Takes a place out of an index and gives those that are left under `name`.
fn drop_from(
    index: &mut HashMap<String, BTreeSet<Spot>>,
    name: &str,
    spot: &Spot,
) -> BTreeSet<Spot> {
    let Some(spots) = index.get_mut(name) else {
        return BTreeSet::new();
    };
    spots.remove(spot);
    let left = spots.clone();
    if left.is_empty() {
        index.remove(name);
    }
    left
}

/// The cards of one ask, gone over from the top.
#[derive(Default)]
pub(super) struct Thread {
    /// The last card so far, as it would stand if no other came.
    above: Option<AskCard>,
}

impl Thread {
    /// The card at the next place, in full or, with another one `below` it,
    /// as one line.
    ///
    /// The ask itself knows more than the message that brought the answer,
    /// which only counts the answers to several questions. So what a card
    /// above says of them goes on to the one where the answer arrived.
    pub fn card(&mut self, card: &AskCard, does: Does, below: bool) -> AskCard {
        let mut card = card.clone();
        if does == Does::Answers
            && let Some(above) = &self.above
        {
            if !above.answers.is_empty() {
                card.answers.clone_from(&above.answers);
            }
            card.count = card.count.or_else(|| above.count.clone());
        }
        self.above = Some(card.clone());
        if below {
            card.stub = true;
            card.open = Some(false);
            card.answers.clear();
        }
        card
    }

    /// An entry added to the ask points to the card above it.
    pub fn added(&self, added: &AskReplyCard) -> AskReplyCard {
        let above = self.above.as_ref();
        AskReplyCard {
            earlier: above.and_then(|card| Some((card.question.clone(), card.opens.clone()?))),
            ..added.clone()
        }
    }
}
