use crate::{Causes, Problem, Restore, TaskKey};

/// What has become of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// There is work under way.
    Running,
    /// The run stopped before it could finish.
    Stopped,
    /// Some parts could not be put back.
    Partial,
    /// The run finished.
    Done,
    /// The changes on this computer were put back as before.
    Undone,
    /// The time to finish the run has passed.
    Expired,
    /// A state this reader doesn't know.
    Other,
}

/// What the run is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Finding what is already on this computer.
    Here,
    /// Preparing the saved bytes.
    Prepare,
    /// Checking before a part is put back.
    Check,
    /// Putting back data or applying settings.
    Place,
    /// Starting a part again.
    Start,
    /// Reversing a change.
    Undo,
    /// A phase this reader doesn't know.
    Other,
}

/// How far a part has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    /// This part hasn't started yet.
    Waiting,
    /// This part is held while the restore runs.
    Held,
    /// The part's data is being prepared.
    Preparing,
    /// The part's data is ready to be put back.
    Prepared,
    /// The part is being put back.
    Placing,
    /// The part is back.
    Back,
    /// The part was left out.
    LeftOut,
    /// The part is as it was before the restore.
    AsBefore,
    /// A part state this reader doesn't know.
    Other,
}

/// The independent run and checklist facts on an open computer page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The current run or the last run still needing attention, never a run from history.
    pub run: Option<Run>,
    /// The checklist's own run, not necessarily the id of `run`.
    pub todo_run: Option<String>,
    /// Tasks in the computer's order. Completed tasks may stay until this page is closed.
    pub todo: Vec<Task>,
}

/// A run, its parts and the facts that explain what has changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// Identifies this run across snapshots, if supplied.
    pub id: Option<String>,
    /// When the backup was made, in Unix milliseconds. This is not the start of the restore.
    pub backup_made_at_ms: Option<i64>,
    /// The run's state, not the current step.
    pub state: Option<State>,
    /// What is happening now, when the run names a step.
    pub phase: Option<Phase>,
    /// What the current step is about, if named.
    pub step_part: Option<String>,
    /// Whether this is an undo of the whole run rather than a single part.
    pub undoing: Option<bool>,
    /// Combined progress during preparation, when at least one part reports both byte counts.
    pub bytes: Option<Bytes>,
    /// Whether a process is running the restore. A running state can have no live process.
    pub alive: Option<bool>,
    /// Whether anything on the destination has changed.
    pub changed: Option<bool>,
    /// Whether the lost computer is already out of the account.
    pub lost_removed: Option<bool>,
    /// The name of the lost computer.
    pub lost_name: Option<String>,
    /// Whether the lost computer and the destination are the same.
    pub lost_this_computer: Option<bool>,
    /// The parts in plan order.
    pub parts: Vec<Part>,
    /// Causes for the run, as sent by the service.
    pub causes: Option<Causes>,
}

/// The two byte counts for one progress bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bytes {
    /// Prepared bytes so far.
    pub done: i64,
    /// Bytes to prepare in all.
    pub total: i64,
}

impl Bytes {
    pub(crate) fn sum(parts: &[Part]) -> Option<Self> {
        parts
            .iter()
            .filter_map(|part| part.bytes)
            .reduce(|sum, part| Self {
                done: sum.done.saturating_add(part.done),
                total: sum.total.saturating_add(part.total),
            })
    }
}

/// One row of the restore's parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part's service id.
    pub id: Option<String>,
    /// The part's state, when the computer names one.
    pub state: Option<PartState>,
    /// The reported progress when both byte counts are known, regardless of the run's phase.
    pub bytes: Option<Bytes>,
    /// Causes for this part, as sent by the service.
    pub causes: Option<Causes>,
}

/// A to-do row and the cause that explains it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// Stable row identity for a read-only list, even when the change operation is unavailable.
    /// Only `key` authorizes a press.
    pub id: Option<String>,
    /// Give this back to set the tick. Without a current, unambiguous key the task is read-only.
    pub key: Option<TaskKey>,
    /// Whether the row should look ticked. It may show a tick that is still on its way.
    pub done: Option<bool>,
    /// The displayed tick is waiting for its answer or for a fresh reading afterwards.
    pub pending: bool,
    /// The row's cause, independent of whether it can be ticked.
    pub cause: Option<Causes>,
}

/// Why a tick didn't settle as requested. A refusal may also carry a cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Nothing was sent.
    NotSent,
    /// The computer declined the tick.
    Refused,
    /// The tick might have arrived, but the reply didn't.
    MayHaveRun,
}

impl Restore {
    /// Returns only facts about this computer's run and checklist.
    pub fn card(&self) -> Option<Card> {
        let run = self.run.clone();
        let todo_run = self.todo.as_ref().and_then(|todo| todo.run.clone());
        let todo: Vec<_> = self
            .todo
            .iter()
            .flat_map(|todo| {
                todo.rows.iter().map(|row| {
                    let key = todo.key(row);
                    let intent = key.as_ref().and_then(|key| self.intent(key));
                    let done = intent.map(|tick| tick.done).or(row.done);
                    Task {
                        id: row.id.clone(),
                        key: key.filter(|_| self.can_use_checklist()),
                        done,
                        pending: intent.is_some(),
                        cause: row.cause.clone(),
                    }
                })
            })
            .collect();
        (run.is_some() || !todo.is_empty()).then_some(Card {
            run,
            todo_run,
            todo,
        })
    }

    /// The outcome of pressing a task's box, with any cause supplied on a refusal.
    pub fn notice(&self) -> (Option<Notice>, Option<Causes>) {
        match &self.problem {
            None => (None, None),
            Some(Problem::NotSent) => (Some(Notice::NotSent), None),
            Some(Problem::MayHaveRun(_)) => (Some(Notice::MayHaveRun), None),
            Some(Problem::Refused(causes)) => (Some(Notice::Refused), causes.clone()),
        }
    }
}
