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
    /// Somebody has to allow this device on that computer first, and it asks that on its own screen now. Then the same yes counts.
    AllowThere,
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
    /// Send **the same** `updates.accept` once more, every ten seconds, until the computer takes it or says something else. It doesn't ask its person a
    /// second time for that. After ten minutes the signature is too old: [`Refusal::TooLate`]. In a run, [`RunState::AllowThere`](crate::RunState) says
    /// for how long.
    SendAgain,
    /// Ask the person again, with the same plan.
    AskAgain,
    /// Read the computer anew and go on. If the update there has the plan that was confirmed, it's the one of this run, and
    /// [`where_it_stands`](crate::where_it_stands) says so.
    ReadAnew,
    /// Nothing can be done from here. Say why, and don't ask again.
    Stop,
}

/// The code of [`Refusal::AllowThere`].
pub(crate) const ALLOW_THERE: &str = "approver_waiting";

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
        ALLOW_THERE => Refusal::AllowThere,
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
            Self::AllowThere => Then::SendAgain,
            Self::DoesntCount | Self::NotValid => Then::Stop,
        }
    }
}
