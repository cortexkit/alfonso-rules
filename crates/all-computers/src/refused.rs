//! What to do when a computer refuses a yes or a start.

use crate::offer::Why;

/// Why a computer has refused to take the yes, or to start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It has other updates now than the ones that were confirmed.
    PlanChanged,
    /// The confirmation is too old.
    TooLate,
    /// By its clock, the confirmation comes from the future. The two clocks differ by more than the service allows.
    ClocksDiffer,
    /// It has no confirmation from this device, or none any more.
    NotKept,
    /// An update is under way there already.
    UpdateRunning,
    /// What the person confirms on this device doesn't count there.
    DoesntCount,
    /// It couldn't accept what was signed.
    NotValid,
    /// There's nothing to update any more.
    NothingToUpdate,
    /// It can't be updated from here at the moment.
    Not(Why),
}

/// What the app does after a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// Read the computer anew, show what it has now, and ask the person again.
    ReadAndAskAgain,
    /// Ask the person again, with the same plan.
    AskAgain,
    /// Read the computer anew and go on. If the update there has the plan that was confirmed, it's the one of this run, and
    /// [`where_it_stands`](crate::where_it_stands) says so.
    ReadAnew,
    /// Nothing can be done from here. Say why, and don't ask again.
    Stop,
}

/// What the `code` means with which a computer refuses `updates.accept` or `updates.start`.
#[must_use]
pub fn refused(code: &str) -> Refusal {
    match code {
        "plan_stale" => Refusal::PlanChanged,
        "approval_expired" => Refusal::TooLate,
        "clocks_differ" => Refusal::ClocksDiffer,
        "not_accepted" => Refusal::NotKept,
        "update_running" => Refusal::UpdateRunning,
        "not_an_approver" => Refusal::DoesntCount,
        "bad_approval" => Refusal::NotValid,
        "nothing_to_update" => Refusal::NothingToUpdate,
        code => Refusal::Not(Why::of(Some(code), None)),
    }
}

impl Refusal {
    /// What the app does now. [`words::refused`](crate::words::refused) has the sentence.
    #[must_use]
    pub fn then(&self) -> Then {
        match self {
            Self::PlanChanged => Then::ReadAndAskAgain,
            Self::TooLate | Self::ClocksDiffer | Self::NotKept => Then::AskAgain,
            Self::UpdateRunning | Self::NothingToUpdate | Self::Not(_) => Then::ReadAnew,
            Self::DoesntCount | Self::NotValid => Then::Stop,
        }
    }
}
