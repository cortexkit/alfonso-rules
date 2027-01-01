//! What a change is about, and what its review says before anything is changed.

use super::{Address, Computer, Field, Mailbox, Owner, SavedAssignment, Source};

/// By what a review is committed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewKey {
    /// The review.
    pub id: String,
    /// What it contains.
    pub digest: String,
}

/// What an edit does to the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// More mail counts. That's also what an unknown word means.
    Wider,
    /// Less mail counts.
    Narrower,
    /// Nothing.
    Neither,
}

/// Wider access that ends with the change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessLimit {
    /// Whose tools get limited.
    pub to: Vec<Source>,
    /// From when on.
    pub from_ms: Option<i64>,
}

/// What a review says. Nothing is changed yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prepared {
    /// By what it's committed.
    pub key: ReviewKey,
    /// When it ends.
    pub expires_ms: i64,
    /// Which computers it touches.
    pub affected_computers: Vec<Computer>,
    /// The wider access that ends.
    pub limit: Option<AccessLimit>,
    /// What it does to the rule.
    pub direction: Direction,
    /// The service will check that it's the person.
    pub verifies: bool,
}

/// Why something wasn't done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another Fonso has the address.
    AddressTaken {
        /// Who.
        owner: super::Fonso,
    },
    /// Something is different from what the page showed.
    Changed,
    /// The review is over.
    Expired,
    /// The person wasn't verified.
    NotVerified,
    /// Too many addresses.
    TooMany(usize),
    /// A sender wasn't accepted.
    NotAnAddress,
    /// The subject is too long.
    SubjectTooLong(usize),
    /// This computer can't be reached.
    Unreachable(Computer),
    /// The computer that was asked can't reach the others, so it can't change anything now.
    CantReachOthers(Computer),
    /// This computer needs an update.
    TooOld(Computer),
    /// Anything else.
    Other,
}

/// What became of a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It's done.
    Done,
    /// It's certain that nothing was changed.
    NotDone(Option<Refusal>),
    /// Nobody knows.
    Unknown,
}

/// What a change is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// An address from the list to pick from.
    New(Address),
    /// One that the Fonso has.
    Existing(SavedAssignment),
}

impl Target {
    /// The address.
    pub fn mailbox(&self) -> &Mailbox {
        match self {
            Self::New(address) => &address.mailbox,
            Self::Existing(row) => &row.mailbox,
        }
    }

    /// The Fonso that has the address and loses it.
    pub fn owner(&self) -> Option<&Owner> {
        match self {
            Self::New(address) => address.owner.as_ref(),
            Self::Existing(_) => None,
        }
    }
}

/// What has become different while the page stood there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// The address that the person wanted to assign.
    AddressChanged,
    /// The assignment.
    AssignmentChanged,
    /// The assignment is over.
    Ended,
}

impl Refusal {
    /// The field that it's about.
    pub fn field(&self) -> Option<Field> {
        match self {
            Self::NotAnAddress => Some(Field::From),
            Self::SubjectTooLong(_) => Some(Field::Subject),
            _ => None,
        }
    }
}
