//! What a chat's activity and its last run say together: whether it is in a
//! turn, and what of it may be stopped.

use super::{Activity, LastRun, Sender};

/// Whether the session is in a turn: busy, or its last run is still going.
pub fn in_turn(activity: Option<&Activity>, run: Option<&LastRun>) -> bool {
    activity == Some(&Activity::Busy) || run.is_some_and(|run| run.state == "active")
}

/// Whether a call that is shown running can still be running: the session is
/// in a turn and its run isn't paused.
pub fn calls_run(activity: Option<&Activity>, run: Option<&LastRun>) -> bool {
    in_turn(activity, run) && !run.is_some_and(|run| run.state == "paused")
}

/// Whether the session is in a turn that goes on or is paused.
pub fn busy(activity: Option<&Activity>, run: Option<&LastRun>) -> bool {
    run.is_some_and(LastRun::is_open) || activity == Some(&Activity::Busy)
}

/// The run that Stop would end, where `sender` lets this app stop it: one that
/// goes on, and of the paused ones those that hold a tool's result, wait for
/// their runner to restart, wait for something that only the person can bring,
/// a sign-in or room under a spending limit, wait for a spending check or for earlier spending to be added up, or
/// wait for one of the model's accounts. Without Stop, such a chat would stand until then: another model
/// that the person picks meanwhile counts only from the next turn.
pub fn stoppable<'a>(sender: &Sender, run: Option<&'a LastRun>) -> Option<&'a str> {
    let run = run?;
    let paused = run.state == "paused"
        && (run.at_spend_check()
            || run.at_unsettled_spending()
            || matches!(
                run.reason.as_deref(),
                Some(
                    "tool_held"
                        | "restart"
                        | "auth_required"
                        | "spend_limit"
                        | "account_limit"
                        | "concurrency_full"
                )
            ));
    (sender.interrupt && (run.state == "active" || paused)).then_some(run.run_id.as_str())
}

impl LastRun {
    /// It goes on, or it is paused and can go on.
    pub fn is_open(&self) -> bool {
        matches!(self.state.as_str(), "active" | "paused")
    }
}
