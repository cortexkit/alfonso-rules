//! Restore facts and checklist rules for one open computer page. The caller owns transport and retry scheduling.

mod reading;
mod view;
mod wire;

pub use service_answers::Why as Causes;

pub use view::{Bytes, Card, Notice, Part, PartState, Phase, Run, State, Task};

/// Read a whole status with `{}`.
pub const READ: &str = "callosum.restore_read";
/// Watch whole statuses with `{}`.
pub const WATCH: &str = "callosum.restore_watch";
/// Set one task's tick with `{id, done}`.
pub const TODO_SET: &str = "callosum.restore_todo_set";

/// How the connected computer can keep the card up to date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// There is only a single reading on open or foreground.
    Read,
    /// The computer sends whole snapshots while watched.
    Watch,
}

/// Identifies a row within the checklist's own run, not within the displayed restore run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskKey {
    run: String,
    id: String,
}

impl TaskKey {
    /// The id to send to the service, after checking that the whole key is still on the current card.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// What the page needs from its computer.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask for one snapshot.
    Read {
        /// Return with the answer, even if the answer is missing.
        number: u64,
    },
    /// Open the one status watch.
    Watch {
        /// Return with each frame and with the end of the watch.
        number: u64,
    },
    /// Give up the current reading or watch.
    Stop,
    /// Submit the person's desired tick to the computer.
    ///
    /// Before dispatch, check that the current card still contains `key`; otherwise report
    /// [`End::Stale`] instead of sending. Only `{id, done}` goes on the wire, so this check
    /// cannot prevent the service from reusing an id after dispatch.
    Tick {
        /// Identifies this tap when it ends.
        number: u64,
        /// The row the person pressed, including its checklist identity.
        key: TaskKey,
        /// The tick to send.
        done: bool,
    },
}

/// What became of a submitted tick.
#[derive(Debug)]
pub enum End {
    /// The computer took the tick.
    Done,
    /// The tick never left.
    NotSent,
    /// There is no longer a matching row or run.
    Stale,
    /// The computer refused, with optional causes.
    Refused(Option<Causes>),
    /// The answer was lost and the tick may have arrived.
    MayHaveRun,
}

#[derive(Debug)]
enum Problem {
    NotSent,
    Refused(Option<Causes>),
    MayHaveRun(u64),
}

#[derive(Debug)]
struct Tick {
    number: u64,
    key: TaskKey,
    done: bool,
    flying: bool,
}

#[derive(Debug)]
struct Reading {
    number: u64,
    source: Source,
    through: Option<u64>,
}

/// The rules of one open computer page. The caller cancels its reading when it closes the page.
#[derive(Debug, Default)]
pub struct Restore {
    source: Option<Source>,
    reading: Option<Reading>,
    wake: Option<i64>,
    refresh: bool,
    can_tick: bool,
    run: Option<Run>,
    todo: Option<wire::Checklist>,
    checklist_current: bool,
    progress: Option<(String, Bytes)>,
    drop_retained: bool,
    ticks: Vec<Tick>,
    last_number: u64,
    problem: Option<Problem>,
}

impl Restore {
    /// Recheck a queued tick after storage and earlier changes have finished. The row id by itself
    /// does not identify a checklist, and a retired tick never becomes current again.
    pub fn may_dispatch(&self, number: u64) -> bool {
        self.can_use_checklist()
            && self.ticks.iter().any(|tick| {
                tick.number == number
                    && tick.flying
                    && self
                        .todo
                        .as_ref()
                        .is_some_and(|todo| todo.row(&tick.key).is_some())
            })
    }

    /// Orders a tick only for a current row of this card and only when the connection offers the change.
    pub fn tick(&mut self, key: TaskKey, done: bool) -> Option<Order> {
        if !self.can_use_checklist() {
            return None;
        }
        let row = self.todo.as_ref()?.row(&key)?;
        if self.intent(&key).map(|tick| tick.done).or(row.done) == Some(done) {
            return None;
        }
        let number = self.number()?;
        self.problem = None;
        self.ticks.push(Tick {
            number,
            key: key.clone(),
            done,
            flying: true,
        });
        Some(Order::Tick { number, key, done })
    }

    /// Reconcile with a reading made after the last reply, not with a watch frame already on its way.
    pub fn tapped(&mut self, number: u64, end: End) -> Vec<Order> {
        let Some(index) = self
            .ticks
            .iter()
            .position(|tick| tick.number == number && tick.flying)
        else {
            return Vec::new();
        };
        let Some(tick) = self.ticks.get(index) else {
            return Vec::new();
        };
        let still_here = self
            .todo
            .as_ref()
            .is_some_and(|todo| todo.row(&tick.key).is_some());
        let latest = self
            .intent(&tick.key)
            .is_some_and(|latest| latest.number == number);
        if matches!(end, End::Done | End::MayHaveRun) {
            if let Some(tick) = self.ticks.get_mut(index) {
                tick.flying = false;
            }
        } else {
            self.ticks.remove(index);
        }
        if still_here && latest {
            match end {
                End::Done => {}
                End::NotSent => self.problem = Some(Problem::NotSent),
                End::Stale => self.drop_retained = true,
                End::Refused(causes) => self.problem = Some(Problem::Refused(causes)),
                End::MayHaveRun => self.problem = Some(Problem::MayHaveRun(number)),
            }
        }
        if self.ticks.iter().any(|tick| tick.flying) {
            return Vec::new();
        }
        self.reread()
    }

    fn can_use_checklist(&self) -> bool {
        self.checklist_current && self.source.is_some() && self.can_tick
    }

    fn intent(&self, key: &TaskKey) -> Option<&Tick> {
        self.ticks.iter().rev().find(|tick| &tick.key == key)
    }

    fn number(&mut self) -> Option<u64> {
        self.last_number = self.last_number.checked_add(1)?;
        Some(self.last_number)
    }
}
