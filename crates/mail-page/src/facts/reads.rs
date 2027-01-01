//! One address with one problem, joined from what the shared part and the computer that looks have said.

use super::{Assignment, Gap, Limit, Mailbox, Revision, Rule, Status};

/// An address as the shared part has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedAssignment {
    /// Which one, and which state of it.
    pub key: Revision,
    /// The address.
    pub mailbox: Mailbox,
    /// Whose mail counts.
    pub rule: Rule,
    /// Some computer hasn't confirmed the limit yet.
    pub pending: bool,
}

/// What one Fonso has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assignments {
    /// The addresses.
    pub rows: Vec<SavedAssignment>,
    /// The limit of its wider tools.
    pub limit: Limit,
}

impl Assignments {
    /// The assignment with this id.
    pub fn get(&self, id: &str) -> Option<&SavedAssignment> {
        self.rows.iter().find(|row| row.key.assignment_id == id)
    }

    /// Rows that were there already keep their places when an answer gives them in another order.
    #[must_use]
    pub fn in_places_of(mut self, held: &Self) -> Self {
        let place = |row: &SavedAssignment| {
            held.rows
                .iter()
                .position(|one| one.key.assignment_id == row.key.assignment_id)
                .unwrap_or(usize::MAX)
        };
        // The order of equal keys stays, so new rows come last as they came.
        self.rows.sort_by_key(place);
        self
    }
}

/// What the computer that looks says about one address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// What it's about.
    pub key: Revision,
    /// When it looked the last time.
    pub last_checked: Option<i64>,
    /// It looks less often, because a lot of mail arrives.
    pub checks_less_often: bool,
    /// A gap can stand beside a problem that prevents a check right now.
    pub problems: Vec<Status>,
}

/// How much is known about the computer that looks into a mailbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looked<'a> {
    /// It doesn't answer.
    NotAnswering,
    /// It answers, but what it offers is too old for this.
    TooOld,
    /// It was asked, and the answer isn't there yet.
    Asked,
    /// It didn't say anything that can be read.
    Failed,
    /// What it said since the page was opened.
    Said(&'a Check),
}

impl SavedAssignment {
    /// The address with its worst problem. `is_current`: the shared part has said this now, and it isn't what was kept or what a computer
    /// has said that doesn't answer any more. Then nothing is claimed about a limit.
    pub fn join(&self, looked: Looked<'_>, is_current: bool) -> Assignment {
        let check = match looked {
            Looked::Said(check) if check.key == self.key => Some(check),
            _ => None,
        };
        let said = match looked {
            Looked::NotAnswering => is_current.then_some(Status::NotAnswering),
            Looked::TooOld => Some(Status::TooOld),
            Looked::Asked => None,
            Looked::Failed => Some(Status::Unknown),
            Looked::Said(_) => Some(check.map_or(Status::Unknown, |check| {
                check
                    .problems
                    .iter()
                    .min_by_key(|status| status.priority())
                    .cloned()
                    .unwrap_or(Status::Unknown)
            })),
        };
        let pending = (is_current && self.pending).then_some(Status::Pending);
        let state = [said, pending]
            .into_iter()
            .flatten()
            .min_by_key(Status::priority);
        Assignment {
            key: self.key.clone(),
            mailbox: self.mailbox.clone(),
            rule: self.rule.clone(),
            state,
            last_checked: check.and_then(|check| check.last_checked),
            checks_less_often: check.is_some_and(|check| check.checks_less_often),
        }
    }
}

impl Check {
    /// The warning about missed mail, also while something worse stands on the page.
    pub fn gap(&self) -> Option<&Gap> {
        self.problems.iter().find_map(|status| match status {
            Status::Missed(gap) => Some(gap),
            _ => None,
        })
    }
}

impl Status {
    /// What the page shows if there's more than one: an update that is missing, then the limit, then what the person can do something about,
    /// then what passes by itself, and at last mail that may have been missed.
    pub(crate) fn priority(&self) -> u8 {
        match self {
            Self::TooOld => 0,
            Self::Pending => 1,
            Self::SignInNeeded(_)
            | Self::MailClosed
            | Self::PermissionMissing(_)
            | Self::ClockWrong
            | Self::FonsoElsewhere(_) => 2,
            Self::LimitReached { .. } | Self::Unreachable | Self::NotAnswering | Self::Starting => {
                3
            }
            Self::Unknown => 4,
            Self::Missed(_) => 5,
            Self::Ok => 6,
        }
    }
}
