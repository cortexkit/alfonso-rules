//! The choice and its reads have the same lifetime. A result cannot open a choice again after a send.

use crate::{
    AskId, ButtonId, Cost, Costs, CostsAnswer, Does, Facts, ModelChange, ModelFrom, Selection, Turn,
};

#[derive(Debug)]
pub(crate) enum Stage {
    Reading {
        id: AskId,
        new_turn: bool,
    },
    Renew {
        from: Option<ModelFrom>,
        basis: Option<String>,
    },
    Ready(Box<Costs>),
    Lost,
    Ended(Vec<Cost>),
    AlreadyNextStep,
    Done,
}

/// A choice that can be sent only once. Route reading results back to the same
/// instance that asked for them, even if another pick has been made meanwhile.
#[derive(Debug)]
pub struct Choosing {
    pub(crate) facts: Facts,
    pub(crate) waiting: Option<ModelChange>,
    pub(crate) stage: Stage,
    pub(crate) open: bool,
    last_ask: AskId,
    seen_run: Option<String>,
    read_current: Selection,
    /// The computer has shown that it knows the members of a chosen moment. An
    /// older one refuses a request that has them.
    knows_moments: bool,
    press_expired: bool,
}

impl Choosing {
    /// Begin a new pick. Read if work is running; otherwise send for the next turn.
    pub fn pick(facts: Facts) -> (Self, Does) {
        let mut choice = Self::new(facts, None);
        let does = if choice.facts.turn == Turn::None {
            choice.send_next_run(false)
        } else {
            choice.read(false)
        };
        (choice, does)
    }

    /// Open the row's sheet. A change already set for the next step can be
    /// postponed or kept without reading; moving a change sooner needs fresh costs.
    pub fn waiting(change: ModelChange, facts: Facts) -> (Self, Option<Does>) {
        let can_only_postpone = change.failed.is_none() && change.from == ModelFrom::NextStep;
        let mut choice = Self::new(facts, Some(change));
        if choice.facts.turn == Turn::None {
            return (choice, None);
        }
        choice.open = true;
        if can_only_postpone {
            choice.stage = Stage::AlreadyNextStep;
            (choice, None)
        } else {
            let does = choice.read(false);
            (choice, Some(does))
        }
    }

    fn new(facts: Facts, waiting: Option<ModelChange>) -> Self {
        Self {
            seen_run: run_id(&facts.turn).map(str::to_owned),
            read_current: facts.current.selection.clone(),
            knows_moments: waiting.is_some(),
            press_expired: false,
            facts,
            waiting,
            stage: Stage::Done,
            open: false,
            last_ask: 0,
        }
    }

    /// The app's delay expired. Reveal the sheet only if the choice is still reading.
    pub fn slow(&mut self) {
        if matches!(self.stage, Stage::Reading { .. }) {
            self.open = true;
        }
    }

    /// Call before `costs` or `facts` when the original pick can no longer authorize a send.
    /// This lasts through rereads. An explicit button press is a new decision. The app must
    /// still check the age of that press when it dispatches the change.
    pub fn expire_press(&mut self) {
        self.press_expired = true;
    }

    fn automatic(&mut self, from: Option<ModelFrom>, basis: Option<String>) -> Option<Does> {
        if self.press_expired {
            self.open = true;
            self.stage = Stage::Renew { from, basis };
            None
        } else {
            Some(self.send(false, from, basis))
        }
    }

    /// Accept the newest outstanding answer. Neither an old answer nor a duplicate can act.
    pub fn costs(&mut self, id: AskId, answer: CostsAnswer<'_>) -> Option<Does> {
        if !matches!(self.stage, Stage::Reading { id: expected, .. } if id == expected) {
            return None;
        }
        let costs = match answer {
            CostsAnswer::Answer(bytes) => {
                self.knows_moments = true;
                Costs::read(bytes)
            }
            CostsAnswer::NotOffered if self.waiting.is_none() => {
                return self.automatic(None, None);
            }
            CostsAnswer::Lost | CostsAnswer::NotOffered => None,
        };
        let Some(costs) = costs else {
            self.open = true;
            self.stage = Stage::Lost;
            return None;
        };
        if !costs.ask && self.waiting.is_none() {
            let from = if costs.basis.is_some() {
                ModelFrom::NextStep
            } else {
                ModelFrom::NextRun
            };
            return self.automatic(Some(from), costs.basis);
        }
        self.open = true;
        self.stage = Stage::Ready(Box::new(costs));
        None
    }

    /// Update the app's facts. Only a change of turn or running selection can
    /// replace a read; a display name, limit or price may update the existing sheet.
    pub fn facts(&mut self, mut facts: Facts) -> Option<Does> {
        // A different pick starts a different choice, not a read for this one.
        if facts.picked.selection != self.facts.picked.selection {
            facts.picked = self.facts.picked.clone();
        }
        let run = run_id(&facts.turn);
        let new_turn = other_run(run, self.seen_run.as_deref());
        let was_running = self.facts.turn != Turn::None;
        let run_changed = run != run_id(&self.facts.turn);
        let selection_changed = facts.current.selection != self.facts.current.selection;
        if let Some(run) = run {
            self.seen_run = Some(run.to_owned());
        }
        self.facts = facts;

        if matches!(self.stage, Stage::Done) {
            return None;
        }
        if self.facts.turn == Turn::None {
            let lines = match &mut self.stage {
                Stage::Ready(costs) => std::mem::take(&mut costs.next_run),
                Stage::Ended(_) => return None,
                _ => Vec::new(),
            };
            self.seen_run = None;
            return self.ended(lines);
        }
        if new_turn && self.waiting.is_some() {
            return Some(self.close());
        }
        let run = run_id(&self.facts.turn);
        let reread = match &self.stage {
            Stage::Ready(costs) => {
                (new_turn && costs.run_id.is_none())
                    || (run_changed && other_run(run, costs.run_id.as_deref()))
                    || (selection_changed
                        && &self.facts.current.selection
                            != costs.current.as_ref().unwrap_or(&self.read_current))
            }
            Stage::Ended(_) => !was_running,
            Stage::Renew { .. } => run_changed || selection_changed,
            Stage::AlreadyNextStep => false,
            _ => new_turn || selection_changed,
        };
        if reread {
            let new_turn = new_turn
                || matches!(
                    self.stage,
                    Stage::Ended(_) | Stage::Reading { new_turn: true, .. }
                )
                || matches!(&self.stage, Stage::Ready(costs) if other_run(run, costs.run_id.as_deref()));
            return Some(self.read(new_turn));
        }
        None
    }

    /// Carry out an offered button. A button absent from the current sheet has no effect.
    pub fn press(&mut self, button: ButtonId) -> Option<Does> {
        if !self.buttons().contains(&button) {
            return None;
        }
        Some(match button {
            ButtonId::Now => {
                let Stage::Ready(costs) = &self.stage else {
                    return None;
                };
                let basis = costs.basis.clone()?;
                self.send(false, Some(ModelFrom::NextStep), Some(basis))
            }
            ButtonId::Change => match &self.stage {
                Stage::Renew { from, basis } => self.send(false, *from, basis.clone()),
                _ => self.send_next_run(false),
            },
            ButtonId::AfterTurn => self.send_next_run(false),
            ButtonId::Keep => self.send_next_run(true),
            ButtonId::TryAgain => self.read(false),
            ButtonId::Cancel | ButtonId::Close => self.close(),
        })
    }

    pub(crate) fn buttons(&self) -> Vec<ButtonId> {
        use ButtonId::{AfterTurn, Cancel, Change, Close, Keep, Now, TryAgain};
        if !self.open {
            return Vec::new();
        }
        let now = matches!(&self.stage, Stage::Ready(costs) if costs.basis.is_some()
            && !costs.next_step.iter().any(|cost| matches!(cost, Cost::Unavailable(_))));
        if self.waiting.is_some() {
            return match self.stage {
                Stage::AlreadyNextStep => vec![AfterTurn, Keep, Close],
                Stage::Lost => vec![TryAgain, Keep, Close],
                _ if now => vec![Now, Keep, Close],
                _ => vec![Keep, Close],
            };
        }
        match self.stage {
            Stage::Ended(_) | Stage::Renew { .. } => vec![Change, Cancel],
            Stage::Lost => vec![TryAgain, AfterTurn, Cancel],
            _ if now => vec![Now, AfterTurn, Cancel],
            _ => vec![AfterTurn, Cancel],
        }
    }

    fn read(&mut self, new_turn: bool) -> Does {
        let Some(next) = self.last_ask.checked_add(1) else {
            return self.close();
        };
        self.last_ask = next;
        self.read_current = self.facts.current.selection.clone();
        self.stage = Stage::Reading {
            id: self.last_ask,
            new_turn,
        };
        Does::Read(self.last_ask)
    }

    fn ended(&mut self, lines: Vec<Cost>) -> Option<Does> {
        if self.waiting.is_some() {
            Some(self.close())
        } else if self.open || self.press_expired {
            self.open = true;
            self.stage = Stage::Ended(lines);
            None
        } else {
            Some(self.send_next_run(false))
        }
    }

    fn close(&mut self) -> Does {
        self.open = false;
        self.stage = Stage::Done;
        Does::Close
    }

    /// Without the member it means the same: from the next turn on.
    fn send_next_run(&mut self, keep: bool) -> Does {
        let model_from = self.knows_moments.then_some(ModelFrom::NextRun);
        self.send(keep, model_from, None)
    }

    fn send(
        &mut self,
        keep: bool,
        model_from: Option<ModelFrom>,
        model_basis: Option<String>,
    ) -> Does {
        self.close();
        let model = if keep {
            &self.facts.current
        } else {
            &self.facts.picked
        };
        Does::Send {
            model: model.selection.clone(),
            model_from,
            model_basis,
        }
    }
}

fn run_id(turn: &Turn) -> Option<&str> {
    match turn {
        Turn::None => None,
        Turn::Running { run_id } | Turn::WaitingForLimit { run_id, .. } => run_id.as_deref(),
    }
}

fn other_run(one: Option<&str>, other: Option<&str>) -> bool {
    matches!((one, other), (Some(one), Some(other)) if one != other)
}
