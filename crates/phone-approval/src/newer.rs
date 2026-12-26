//! The cards that stand for others: a change of settings gives way to a newer one while its page is open.
//!
//! With each further change the old card is withdrawn, and right behind it comes a new one that names all cards which it
//! stands for. The page goes over to that one, see [`OpenCard::leads_to`](crate::open::OpenCard::leads_to). Here is only what is
//! known of such cards, and which of them is the newest.

use std::collections::{BTreeMap, BTreeSet};

use service_answers::ApprovalState;

use crate::card::Newer;
use crate::events::Came;

/// What has come from the open card's computer since the page was opened.
#[derive(Debug, Default)]
pub(crate) struct NewerCards {
    known: BTreeMap<String, (Newer, Came)>,
    /// The cards that this page was about before. It never goes back to one, whatever the computer says.
    left: BTreeSet<String>,
}

impl NewerCards {
    /// Takes note of a card. Lists and notices overtake each other, so what is known already can be the newer word.
    pub fn hears(&mut self, card: Newer, came: Came) {
        let order = |card: &Newer, came: &Came| {
            let has_ended = card.state != ApprovalState::Pending;
            (card.round, has_ended, came.age.asked)
        };
        let is_older = (self.known.get(&card.id))
            .is_some_and(|(known, its)| order(&card, &came) < order(known, its));
        if !is_older {
            self.known.insert(card.id.clone(), (card, came));
        }
    }

    /// The newest card that stands for this one, unless that was withdrawn itself.
    ///
    /// A card names at most sixteen others. If one of those between has been here, the chain is followed through it.
    pub fn newest(&self, id: &str) -> Option<(&str, &Came)> {
        if self.known.is_empty() {
            return None;
        }
        let mut chain = BTreeSet::from([id]);
        loop {
            let before = chain.len();
            for (card, _) in self.known.values() {
                if card.replaces.iter().any(|old| chain.contains(old.as_str())) {
                    chain.insert(&card.id);
                }
            }
            if chain.len() == before {
                break;
            }
        }
        let is_one = |(card, _): &&(Newer, Came)| card.id != id && chain.contains(card.id.as_str());
        let all: Vec<&(Newer, Came)> = self.known.values().filter(is_one).collect();
        let has_a_newer = |card: &Newer| {
            let mut others = all.iter().filter(|(other, _)| other.id != card.id);
            others.any(|(other, _)| other.replaces.contains(&card.id))
        };
        (all.iter())
            .filter(|(card, _)| !has_a_newer(card) && !self.left.contains(&card.id))
            .max_by_key(|(card, came)| (card.created, came.age.asked))
            .filter(|(card, _)| card.state != ApprovalState::Withdrawn)
            .map(|(card, came)| (card.id.as_str(), came))
    }

    /// Whether a card with this id has said which others it stands for. Then nobody has to guess it from what the two have in common.
    pub fn has(&self, id: &str) -> bool {
        self.known.contains_key(id)
    }

    /// The page goes over from one card to another.
    pub fn go_over(&mut self, from: String, to: &str) {
        self.left.insert(from);
        self.known.remove(to);
    }
}
