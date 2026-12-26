//! Delivery of signed approvals and permission records, with no connection, clock, thread,
//! file or randomness. The caller supplies the finished bytes, the two times, storage results
//! and the words from each computer. It executes actions in order.
//!
//! 1. The line is on storage before the first byte goes out.
//! 2. A retry sends the same bytes. No second envelope starts while the first may count.
//! 3. The card hears that permission was granted only after the vault says so. A refusal
//!    is final only if it also settles any earlier attempt whose answer was lost.
//! 4. A first vault send starts inside the envelope's two minutes, with a margin for clock
//!    differences and delivery. While its arrival is in doubt, the same bytes may go later:
//!    the vault recognizes repeats and refuses late first arrivals.
//! 5. Once the vault grants permission, the card is told as often as needed until its time
//!    runs out. If the app ends before deleting the card line, the same call may go again;
//!    a card that already heard the answer does not apply it again.
//! 6. Every wait has an end. The caller uses [`SignedAnswers::wake_at`] on its steady clock
//!    and sends [`Event::Tick`] after any work already queued for that time.
//!
//! Seal lines that contain private data or signatures. In particular, persist the card line
//! before deleting the vault line. If a restart finds both lines, the card line takes precedence.
//! Load card lines before reporting that the vault lines have been read.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod card;
mod events;
mod limits;
mod machine;
mod reading;
mod records;
mod turn;
mod types;
mod vault;

pub use card::{CardEnd, CardLine};
pub use events::{Action, Event, Key, Line, Phase, Receipt, YesKey};
pub use machine::SignedAnswers;
pub use records::{Records, RecordsLine, RecordsState};
pub use types::{Answer, Call, ChangeId, ComputerId, Millis, Now, Outcome, StorageTrouble};
pub use vault::{Card, NotGranted, Said, VaultCall, VaultEnd, VaultLine, VaultState, VaultYes};

/// The first number available for a signed send when the caller uses the lower half for its other sends.
pub const FIRST_CHANGE: u64 = 1 << 63;

const CINGULATE: &str = "cingulate";
const CLAUSTRUM: &str = "claustrum";
