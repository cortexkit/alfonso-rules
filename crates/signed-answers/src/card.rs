//! Delivery to the card starts only after the vault grants permission.

use std::fmt;

use serde::Deserialize;

use crate::limits::{
    CARD_LIFE, FIRST_PAUSE, FIRST_REST, LONGEST_REST, LONGEST_VAULT_PAUSE, OWED_SEND, REPORT,
    growing,
};
use crate::reading::{body, object};
use crate::turn::Turn;
use crate::{
    Action, Answer, CINGULATE, Call, Card, ChangeId, Key, Line, Millis, NotGranted, Outcome,
    VaultEnd, VaultState, YesKey,
};

/// A durable notification to a card, after the vault has granted permission.
#[derive(Clone, PartialEq, Eq)]
pub struct CardLine {
    /// The card to tell.
    pub card: Card,
    /// The submission that led to the grant, if known.
    pub key: Option<YesKey>,
    /// The unchanged parameters of the card call.
    pub answer: String,
    /// The end of the request in Unix milliseconds.
    pub until: Millis,
    /// When the notification was first kept, in Unix milliseconds.
    pub since: Millis,
    /// Any requests the vault did not grant.
    pub left_out: Vec<NotGranted>,
}

impl fmt::Debug for CardLine {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.debug_struct("CardLine")
            .field("card", &self.card)
            .field("until", &self.until)
            .field("since", &self.since)
            .finish_non_exhaustive()
    }
}

/// Why a card notification is no longer owed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardEnd {
    /// The card heard it, or no longer needs it.
    Done,
    /// The card refused it with this code.
    Refused(String),
    /// The time for notifying the card has run out.
    TooOld,
    /// The card's computer has been unpaired.
    Unpaired,
}

#[derive(Debug, Default)]
pub(crate) struct Cards(Vec<Notice>);

#[derive(Debug)]
struct Notice {
    line: CardLine,
    until: Millis,
    out: Option<(ChangeId, Millis)>,
    not_before: Option<Millis>,
    vain: u32,
}

enum Heard {
    Done,
    Refused(String),
    NotYet(Millis),
    Lost,
}

impl Heard {
    fn of(outcome: &Outcome) -> Self {
        #[derive(Deserialize)]
        struct Said {
            ok: bool,
        }
        #[derive(Deserialize)]
        struct Detail {
            retry_after_ms: Option<u64>,
        }
        let code = match outcome {
            Outcome::DidNotRun { .. } | Outcome::Unknown | Outcome::LeftOut => return Self::Lost,
            Outcome::Ran(Answer::Body(bytes)) => {
                let raw = body(bytes);
                match raw.and_then(Answer::refusal_in_the_body) {
                    Some(code) => code,
                    None if raw.and_then(object::<Said>).is_some_and(|said| said.ok) => {
                        return Self::Done;
                    }
                    None => return Self::Lost,
                }
            }
            Outcome::Ran(Answer::Refused { code, .. }) => code.clone(),
        };
        match code.as_str() {
            "conflict" | "elicitation_expired" | "elicitation_not_found" | "not_found" => {
                Self::Done
            }
            "consent_unavailable" | "elicitation_store_error" | "cancelled" => Self::Lost,
            "provider_unavailable" if matches!(outcome, Outcome::Ran(Answer::Refused { .. })) => {
                Self::Lost
            }
            _ => {
                let wait = match outcome {
                    Outcome::Ran(Answer::Refused { detail, .. }) => detail
                        .as_deref()
                        .and_then(|bytes| serde_json::from_slice::<Detail>(bytes).ok())
                        .and_then(|detail| detail.retry_after_ms)
                        .map(|wait| Millis::try_from(wait).unwrap_or(Millis::MAX)),
                    _ => None,
                };
                wait.map_or(Self::Refused(code), Self::NotYet)
            }
        }
    }
}

impl Cards {
    pub fn owns(&self, change: ChangeId) -> bool {
        self.0
            .iter()
            .any(|notice| notice.out.is_some_and(|(id, _)| id == change))
    }

    pub fn add(&mut self, line: CardLine, restore: bool, turn: &mut Turn) {
        if self.0.iter().any(|notice| notice.line.card == line.card) {
            return;
        }
        let life = line
            .until
            .saturating_sub(line.since)
            .max(0)
            .saturating_add(CARD_LIFE);
        let age = turn.now.real.saturating_sub(line.since).max(0);
        if !restore {
            turn.act(Action::Store(
                Key::Card(line.card.clone()),
                Line::Card(line.clone()),
            ));
        }
        turn.act(Action::Vault(line.card.clone(), VaultState::Telling));
        self.0.push(Notice {
            line,
            until: turn.after(life.saturating_sub(age)),
            out: None,
            not_before: None,
            vain: 0,
        });
    }

    pub fn session_up(&mut self) {
        for notice in &mut self.0 {
            notice.not_before = None;
            notice.vain = 0;
        }
    }

    pub fn unpaired(&mut self, turn: &mut Turn) {
        for notice in self.0.drain(..) {
            notice.finish(CardEnd::Unpaired, turn);
        }
    }

    pub fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) -> bool {
        let Some(place) = self
            .0
            .iter()
            .position(|notice| notice.out.is_some_and(|(id, _)| id == change))
        else {
            return false;
        };
        let Some(notice) = self.0.get_mut(place) else {
            return false;
        };
        notice.out = None;
        let heard = Heard::of(outcome);
        if !matches!(heard, Heard::Lost) {
            turn.act(Action::CardHeard(notice.line.card.computer));
        }
        match heard {
            Heard::Done => self.0.remove(place).finish(CardEnd::Done, turn),
            Heard::Refused(code) => self.0.remove(place).finish(CardEnd::Refused(code), turn),
            Heard::NotYet(wait) => {
                notice.vain += 1;
                let wait = wait.max(growing(FIRST_REST, LONGEST_REST, notice.vain));
                notice.not_before = Some(turn.after(wait));
            }
            Heard::Lost => {
                notice.vain += 1;
                notice.not_before =
                    Some(turn.after(growing(FIRST_PAUSE, LONGEST_VAULT_PAUSE, notice.vain)));
            }
        }
        true
    }

    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        let late: Vec<_> = self
            .0
            .iter()
            .filter_map(|notice| {
                let (change, until) = notice.out?;
                turn.is_overdue(until).then_some(change)
            })
            .collect();
        for change in late {
            self.ended(change, &Outcome::Unknown, turn);
        }
        for notice in self
            .0
            .extract_if(.., |notice| {
                notice.out.is_none() && turn.has_come(notice.until)
            })
            .collect::<Vec<_>>()
        {
            notice.finish(CardEnd::TooOld, turn);
        }
        if is_here {
            for notice in &mut self.0 {
                if notice.out.is_none() && notice.not_before.is_none_or(|at| turn.has_come(at)) {
                    notice.send(turn);
                }
            }
        }
    }
}

impl Notice {
    fn send(&mut self, turn: &mut Turn) {
        let Some(change) = turn.change_number() else {
            return;
        };
        self.out = Some((change, turn.after(OWED_SEND + REPORT)));
        turn.act(Action::Send {
            change,
            computer: self.line.card.computer,
            call: Call {
                service: CINGULATE,
                operation: "consent.answer",
                params: self.line.answer.clone(),
            },
            time: OWED_SEND,
        });
    }

    fn finish(self, end: CardEnd, turn: &mut Turn) {
        let card = self.line.card.clone();
        let state = VaultState::Over(VaultEnd::Allowed {
            left_out: self.line.left_out.clone(),
            heard: end == CardEnd::Done,
        });
        turn.act(Action::CardFinished(self.line, end));
        turn.act(Action::Vault(card, state));
    }
}
