//! What the person has chosen on a card whose yes is a signature: which requests, and how long.
//!
//! What can be chosen is `phone-signed`'s word. This only remembers the person's, and moves it when it isn't possible any
//! more.

use std::collections::BTreeSet;
use std::sync::Arc;

use phone_signed::{Choice, Facts, SignedCard};

use crate::events::Millis;
use crate::signed::{StaysOff, Switch};

/// The card with the person's choices on it.
#[derive(Debug)]
pub(crate) struct Own {
    /// The last reading, with only those requests on that the person wants.
    pub card: SignedCard,
    pub facts: Option<Arc<Facts>>,
    /// The requests whose own time is over.
    over: BTreeSet<String>,
    /// The same for a card without switches.
    is_over: bool,
    /// The chosen length.
    length: Option<String>,
    /// The length that the button for the yes names, if there's such a button, and since when.
    said: Option<String>,
    since: Millis,
}

impl Own {
    /// A card that was read for the first time, or that has changed. All that can be on is on.
    pub fn new(card: &SignedCard, now: Millis) -> Self {
        let mut own = Self {
            facts: card.facts().cloned().map(Arc::new),
            card: card.clone(),
            over: BTreeSet::new(),
            is_over: false,
            length: None,
            said: None,
            since: now,
        };
        own.settle();
        own
    }

    /// The same card once more: the choices stay.
    pub fn carried(mut self, card: &SignedCard) -> Self {
        self.card = card.switched(self.card.on());
        if self.facts.as_deref() != card.facts() {
            self.facts = card.facts().cloned().map(Arc::new);
        }
        self.settle();
        self
    }

    /// The narrowest length takes the place of one that isn't offered any more.
    fn settle(&mut self) {
        if self.choice().is_none() {
            self.length = self.card.choices().next().map(|choice| choice.id.clone());
        }
    }

    /// The chosen length.
    pub fn choice(&self) -> Option<&Choice> {
        (self.card.choices()).find(|choice| Some(&choice.id) == self.length.as_ref())
    }

    /// Returns whether anything has changed.
    pub fn choose(&mut self, length: &str) -> bool {
        if self.length.as_deref() == Some(length)
            || !self.card.choices().any(|one| one.id == length)
        {
            return false;
        }
        self.length = Some(length.to_owned());
        true
    }

    /// Returns whether anything has changed.
    pub fn switch(&mut self, id: &str, on: bool) -> bool {
        let can = self.usable().any(|one| one == id) && !self.over.contains(id);
        let is_on = self.card.on().iter().any(|one| one == id);
        if !can || is_on == on {
            return false;
        }
        let mut all = self.card.on().to_vec();
        if on {
            all.push(id.to_owned());
        } else {
            all.retain(|one| one != id);
        }
        self.card = self.card.switched(&all);
        self.settle();
        true
    }

    /// The requests that the card itself lets be switched on.
    fn usable(&self) -> impl Iterator<Item = &str> {
        let requests = match self.facts.as_deref() {
            Some(Facts::SecretUse(asked)) => asked.requests.as_slice(),
            _ => &[],
        };
        let can = |one: &&phone_signed::Request| one.only_no.is_none() && one.says.is_some();
        requests
            .iter()
            .filter(can)
            .filter_map(|one| one.id.as_deref())
    }

    /// When the requests end that a yes would be about now, each with its id if it has a switch, by the clock of the
    /// vault's computer.
    pub fn ends(&self) -> Vec<(Option<String>, i64)> {
        if !self.card.only_no().is_empty() || self.is_over {
            return Vec::new();
        }
        match self.facts.as_deref() {
            Some(Facts::SecretUse(asked)) => (asked.requests.iter())
                .filter(|one| {
                    one.id
                        .as_ref()
                        .is_some_and(|id| self.card.on().contains(id))
                })
                .filter_map(|one| Some((one.id.clone(), one.says.as_ref()?.ends_at_ms)))
                .collect(),
            Some(Facts::Install(install)) => {
                let end = install.requests.iter().map(|one| one.ends_at_ms).min();
                end.map(|end| (None, end)).into_iter().collect()
            }
            Some(Facts::VaultAccess(access)) => vec![(None, access.ends_at_ms)],
            _ => Vec::new(),
        }
    }

    /// The time of this request is over, and it stays off. Without an id it's the whole card.
    pub fn ended(&mut self, id: Option<&str>) {
        match id {
            Some(id) => {
                self.switch(id, false);
                self.over.insert(id.to_owned());
            }
            None => self.is_over = true,
        }
    }

    /// Nothing is left that a yes could be about.
    pub fn is_over(&self) -> bool {
        let mut usable = self.usable().peekable();
        self.is_over || (usable.peek().is_some() && usable.all(|id| self.over.contains(id)))
    }

    pub fn switches(&self) -> Vec<Switch> {
        let Some(Facts::SecretUse(asked)) = self.facts.as_deref() else {
            return Vec::new();
        };
        let is_closed = !self.card.only_no().is_empty();
        let can_choose = !is_closed && !self.is_over && asked.requests.len() > 1;
        (asked.requests.iter())
            .map(|one| {
                let id = one.id.as_ref();
                let is_over = id.is_some_and(|id| self.over.contains(id));
                Switch {
                    id: one.id.clone(),
                    is_on: !is_closed && id.is_some_and(|id| self.card.on().contains(id)),
                    can_change: can_choose
                        && !is_over
                        && id.is_some_and(|id| self.usable().any(|one| one == id)),
                    stays_off: (one.only_no.map(StaysOff::CannotBeAllowed))
                        .or(is_over.then_some(StaysOff::Over)),
                    left_out: None,
                }
            })
            .collect()
    }

    /// Notes what the button for the yes says from now on. When its words are others, it's a new button for the finger.
    pub fn says(&mut self, length: Option<String>, now: Millis) {
        if self.said != length {
            self.said = length;
            self.since = now;
        }
    }

    pub fn since(&self) -> Millis {
        self.since
    }
}
