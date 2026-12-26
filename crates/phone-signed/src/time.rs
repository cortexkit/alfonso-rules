//! Whether something can still be signed.

use crate::permission::Record;

/// Guards refuse what comes from further in the future than this.
const AHEAD_MS: i64 = 5 * 60 * 1_000;

/// A moment, in Unix milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// The time.
    pub ms: i64,
    /// Whose it is.
    pub by: Clock,
}

/// Whose time it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    /// The computer's: the time that came with the card, and what has passed since on a clock that nobody can set.
    Computer,
    /// This phone's own, because the computer didn't say its time. It can be wrong by hours, and only a part of that can be
    /// noticed here.
    Phone,
}

/// Whether a yes can still be signed, and by whose clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    /// How it stands.
    pub state: TimeState,
    /// Whose time says so. A phone whose clock is fast says "over" too early.
    pub by: Clock,
}

/// How it stands with the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeState {
    /// It can be signed.
    Open,
    /// It was made more than five minutes in the future. So this clock is wrong.
    CheckClock,
    /// The permission itself has ended.
    PermissionOver,
    /// No computer would take the permission in any more.
    DeliveryOver,
    /// The card or the vault's request has ended.
    RequestOver,
}

impl TimeState {
    /// The first one that says more than "open".
    pub(crate) fn or(self, next: impl FnOnce() -> Self) -> Self {
        if self == Self::Open { next() } else { self }
    }

    /// For something that was made at `made`.
    pub(crate) fn of_making(made: Option<i64>, now: i64) -> Self {
        match made {
            Some(made) if made > now.saturating_add(AHEAD_MS) => Self::CheckClock,
            _ => Self::Open,
        }
    }

    /// For something that ends at `end`. At that moment it's over.
    pub(crate) fn of_request(end: Option<i64>, now: i64) -> Self {
        match end {
            Some(end) if now >= end => Self::RequestOver,
            _ => Self::Open,
        }
    }

    pub(crate) fn of_record(record: &Record, now: i64) -> Self {
        Self::of_making(Some(record.issued_at_ms), now).or(|| {
            if record.ends_at_ms.is_some_and(|end| now >= end) {
                Self::PermissionOver
            } else if now > record.deliver_until_ms {
                // The deadline itself is still in time.
                Self::DeliveryOver
            } else {
                Self::Open
            }
        })
    }
}
