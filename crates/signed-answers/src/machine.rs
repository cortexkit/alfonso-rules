//! Joins vault approvals, card notifications and signed records to the caller's events.

use std::collections::{BTreeMap, BTreeSet};

use crate::card::Cards;
use crate::limits::FINDING;
use crate::records::Publishing;
use crate::turn::Turn;
use crate::vault::{Asks, Early};
use crate::{
    Action, Card, CardLine, ChangeId, ComputerId, Event, FIRST_CHANGE, Key, Millis, Now, Outcome,
    Phase, Receipt, VaultEnd, VaultLine, VaultState, VaultYes, YesKey,
};

#[derive(Debug, Default)]
struct Computer {
    is_here: bool,
    asks: Asks,
    publishing: Publishing,
    cards: Cards,
}

/// A state machine for signed approvals and signed permission records. See the [crate] contract.
#[derive(Debug)]
pub struct SignedAnswers {
    turn: Turn,
    computers: BTreeMap<ComputerId, Computer>,
    kept: BTreeSet<YesKey>,
    /// Card lines that were already present when this instance started.
    granted: BTreeSet<Card>,
    early: Option<Vec<Early>>,
    gone_early: Vec<ComputerId>,
    records_found: bool,
}

impl Early {
    fn gives_up(&self, turn: &mut Turn) {
        let receipt = if self.again {
            Receipt::MaybeSent
        } else {
            Receipt::NotSent
        };
        turn.act(Action::Receipt(self.command, receipt));
    }
}

impl SignedAnswers {
    /// Starts with the default range of send numbers and no active session.
    pub fn start(now: Now) -> Self {
        Self::starting_at(now, FIRST_CHANGE)
    }

    /// Starts with a send range set aside by the caller, at or above [`FIRST_CHANGE`].
    /// The caller must not reuse numbers in that range while any send could still be reported.
    pub fn starting_at(now: Now, first: u64) -> Self {
        Self {
            turn: Turn::new(now, first.max(FIRST_CHANGE)),
            computers: BTreeMap::new(),
            kept: BTreeSet::new(),
            granted: BTreeSet::new(),
            early: Some(Vec::new()),
            gone_early: Vec::new(),
            records_found: false,
        }
    }

    /// Applies an event at the time it is handled, not the time it happened.
    /// A steady time earlier than the last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.handle_in_order(event, now)
            .into_iter()
            .map(|(_, action)| action)
            .collect()
    }

    /// Like [`Self::handle`], but marks the phase of each action so a caller with other work can
    /// keep the direct effects and scheduled work in their respective places in a single turn.
    pub fn handle_in_order(&mut self, event: Event, now: Now) -> Vec<(Phase, Action)> {
        self.turn.phase = Phase::Input;
        let event = match event {
            Event::Ended(number, outcome) if !self.owns(number) => {
                return vec![(Phase::Input, Action::NotMine(number, outcome))];
            }
            event => event,
        };
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.tell_the_cards();
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// The next time at which to send `Tick`, unless another event comes first.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// Computers to which there are still records to publish.
    pub fn publishes_to(&self) -> impl Iterator<Item = ComputerId> {
        self.computers
            .iter()
            .filter(|(_, computer)| computer.publishing.is_busy())
            .map(|(id, _)| *id)
    }

    fn owns(&self, number: ChangeId) -> bool {
        self.computers.values().any(|computer| {
            computer.asks.owns(number)
                || computer.publishing.owns(number)
                || computer.cards.owns(number)
        })
    }

    fn take(&mut self, event: Event) {
        let turn = &mut self.turn;
        match event {
            Event::SessionUp(id) => {
                let computer = self.computers.entry(id).or_default();
                computer.is_here = true;
                computer.asks.session_down();
                computer.asks.session_up();
                computer.publishing.session_up();
                computer.cards.session_up();
            }
            Event::SessionDown(id) => {
                let computer = self.computers.entry(id).or_default();
                computer.is_here = false;
                computer.asks.session_down();
            }
            Event::Unpaired(id) => {
                if let Some(mut computer) = self.computers.remove(&id) {
                    computer.asks.unpaired(turn);
                    computer.publishing.unpaired(turn);
                    computer.cards.unpaired(turn);
                }
                self.cards_gone(id);
            }
            Event::CardsGone(id) => self.cards_gone(id),
            Event::Ended(number, outcome) => self.ended(number, &outcome),
            Event::Yes {
                key,
                may_have_begun,
                yes,
            } => match &mut self.early {
                Some(early) => early.push(Early {
                    command: key,
                    again: may_have_begun,
                    yes,
                    until: turn.after(FINDING),
                }),
                None => self.yes(key, may_have_begun, yes),
            },
            Event::YesFound(lines) => self.yes_found(lines),
            Event::CardFound(line) => {
                if self.granted.insert(line.card.clone()) {
                    self.kept.extend(line.key);
                    self.computers
                        .entry(line.card.computer)
                        .or_default()
                        .cards
                        .add(line, true, turn);
                }
            }
            Event::Stored(Key::Yes(key)) => {
                for computer in self.computers.values_mut() {
                    computer.asks.stored(key, turn);
                }
                self.kept.insert(key);
            }
            Event::NotStored(Key::Yes(key), trouble) => {
                for computer in self.computers.values_mut() {
                    computer.asks.not_stored(key, trouble, turn);
                }
            }
            Event::Deleted(Key::Vault(card)) => {
                for computer in self.computers.values_mut() {
                    computer.asks.deleted(&card, turn);
                }
            }
            Event::NotDeleted(Key::Vault(card)) => {
                for computer in self.computers.values_mut() {
                    computer.asks.not_deleted(&card, turn);
                }
            }
            Event::Registered(id) => self.computers.entry(id).or_default().asks.registered(),
            Event::Locked => {
                for computer in self.computers.values_mut() {
                    computer.asks.locked(turn);
                }
                for early in self.early.iter_mut().flat_map(std::mem::take) {
                    early.gives_up(turn);
                }
            }
            Event::Records(records) => self
                .computers
                .entry(records.computer)
                .or_default()
                .publishing
                .begin(records, turn),
            Event::RecordsFound(lines) => {
                if !std::mem::replace(&mut self.records_found, true) {
                    for line in lines {
                        self.computers
                            .entry(line.computer)
                            .or_default()
                            .publishing
                            .found(line, turn);
                    }
                }
            }
            Event::Stored(Key::Records(id, key)) => self
                .computers
                .entry(id)
                .or_default()
                .publishing
                .stored(&key, turn),
            Event::NotStored(Key::Records(id, key), trouble) => self
                .computers
                .entry(id)
                .or_default()
                .publishing
                .not_stored(&key, trouble, turn),
            Event::Stored(_)
            | Event::NotStored(..)
            | Event::Deleted(_)
            | Event::NotDeleted(_)
            | Event::Poll
            | Event::Tick => {}
        }
    }

    fn ended(&mut self, change: ChangeId, outcome: &Outcome) {
        for computer in self.computers.values_mut() {
            if computer.asks.ended(change, outcome, &mut self.turn)
                || computer.publishing.ended(change, outcome, &mut self.turn)
                || computer.cards.ended(change, outcome, &mut self.turn)
            {
                break;
            }
        }
    }

    fn cards_gone(&mut self, id: ComputerId) {
        let turn = &mut self.turn;
        for computer in self.computers.values_mut() {
            computer.asks.cards_are_gone(id, turn);
        }
        if let Some(early) = &mut self.early {
            self.gone_early.push(id);
            early.retain(|early| {
                let is_its = early.yes.vault == id || early.yes.card.computer == id;
                if is_its {
                    early.gives_up(turn);
                }
                !is_its
            });
        }
    }

    fn yes(&mut self, key: YesKey, may_have_begun: bool, yes: VaultYes) {
        let turn = &mut self.turn;
        if self
            .computers
            .values()
            .any(|computer| computer.asks.stores(key))
        {
            return;
        }
        let receipt = if self.kept.contains(&key) {
            Receipt::Kept
        } else if may_have_begun
            || self.granted.contains(&yes.card)
            || self
                .computers
                .values()
                .any(|computer| computer.asks.is_about(&yes))
            || yes.is_too_old(turn.now)
        {
            Receipt::NotSent
        } else {
            self.computers
                .entry(yes.vault)
                .or_default()
                .asks
                .begin(key, yes, turn);
            return;
        };
        turn.act(Action::Receipt(key, receipt));
    }

    fn yes_found(&mut self, lines: Vec<VaultLine>) {
        let Some(early) = self.early.take() else {
            return;
        };
        for line in lines {
            let granted = self.granted.contains(&line.card);
            let vault = self.computers.entry(line.vault).or_default();
            self.kept
                .extend(vault.asks.found(line, granted, &mut self.turn));
        }
        // A stored line can name a computer the caller has already unpaired during startup.
        for id in std::mem::take(&mut self.gone_early) {
            if let Some(vault) = self.computers.get_mut(&id) {
                vault.asks.unpaired(&mut self.turn);
            }
            for computer in self.computers.values_mut() {
                computer.asks.cards_are_gone(id, &mut self.turn);
            }
        }
        for Early {
            command,
            again,
            yes,
            ..
        } in early
        {
            self.yes(command, again, yes);
        }
    }

    fn tell_the_cards(&mut self) {
        let turn = &mut self.turn;
        for granted in std::mem::take(&mut turn.granted) {
            let card = granted.card;
            if granted.card_is_gone {
                turn.act(Action::Delete(Key::Vault(card.clone())));
                let end = VaultEnd::Allowed {
                    left_out: granted.left_out,
                    heard: false,
                };
                turn.act(Action::Vault(card, VaultState::Over(end)));
                continue;
            }
            let line = CardLine {
                card: card.clone(),
                key: granted.command,
                answer: granted.answer,
                until: granted.until,
                since: turn.now.real,
                left_out: granted.left_out,
            };
            self.computers
                .entry(card.computer)
                .or_default()
                .cards
                .add(line, false, turn);
            turn.act(Action::Delete(Key::Vault(card)));
        }
    }

    fn settle(&mut self) {
        let turn = &mut self.turn;
        turn.phase = Phase::BeforeComputers;
        if let Some(early) = &mut self.early {
            early.retain(|early| {
                let late = turn.is_overdue(early.until);
                if late {
                    early.gives_up(turn);
                }
                !late
            });
        }
        for (&id, computer) in &mut self.computers {
            turn.phase = Phase::Computer(id);
            computer.asks.go_on(computer.is_here, turn);
            computer.publishing.go_on(computer.is_here, turn);
            computer.cards.go_on(computer.is_here, turn);
        }
    }
}
