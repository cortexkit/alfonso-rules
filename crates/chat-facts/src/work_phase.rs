//! Prefrontal's lifecycle states for delegated work and its executions.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    Done,
    /// Delivered and waiting for its owner's review.
    Delivered,
    /// Queued or not started yet.
    Waiting,
    /// Waiting on its owner, the Fonso, to decide or answer.
    OnOwner,
    /// An open worker with no model run live, rather than a queued launch.
    WorkerWaiting,
    Paused,
    Failed,
    Stopped,
    Skipped,
    Other,
}

impl Phase {
    /// The broad state, even when older kinds of work report it differently.
    pub fn of(state: &str) -> Self {
        use Phase::*;
        match state {
            "running" | "detached_running" | "completing" => Running,
            "waiting" => WorkerWaiting,
            "answered" | "done" | "settled" | "completed" | "merged" => Done,
            "delivered" => Delivered,
            "pending" | "detached_pending" | "open" | "queued" | "starting" => Waiting,
            "parked" | "awaiting_owner" | "approval" | "clarify" | "mint_pending"
            | "awaiting_rulings" | "awaiting_approval" | "awaiting_decisions" | "ready" => OnOwner,
            "paused" => Paused,
            "failed" | "error" => Failed,
            "cancelled" | "interrupt" | "interrupted" | "discarded" | "rejected" | "superseded" => {
                Stopped
            }
            "skipped" => Skipped,
            _ => Other,
        }
    }

    /// A worker may still be using its session even when waiting or paused.
    pub fn session_open(self) -> bool {
        matches!(self, Self::Running | Self::WorkerWaiting | Self::Paused)
    }

    pub fn over(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed | Self::Stopped | Self::Skipped
        )
    }
}
