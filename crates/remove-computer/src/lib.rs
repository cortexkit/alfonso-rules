//! How a phone removes a lost, sold or given away computer from the person's account.
//!
//! The account's push service creates and decides such a removal in one step: a challenge, then a signature of the phone's approval
//! key. The caller owns the two requests, the signature with its check of the person, and the page. This crate says what comes next and
//! what may be said about it.
//!
//! ```
//! use remove_computer::{Do, Removal};
//!
//! let laptop = "7b0d47d93427f8311160781c7c733fd89f88970aef490d8aa0ee19a4cb8a1b14";
//! let mut removal = Removal::new(laptop, 0).unwrap();
//! let Some(Do::Ask { body, .. }) = removal.next_step() else { panic!() };
//! assert_eq!(body, format!(r#"{{"target_device_id":"{laptop}"}}"#));
//! assert!(!removal.press(0), "nobody can agree before the service has said what it would take");
//! ```
//!
//! The rules:
//!
//! - **Nothing is offered before the service says that it knows this way** ([`offered`]).
//! - **A phone without an approval key can do it, too** ([`Removal::without_key`]). Somebody whose computer was stolen in the first week has
//!   never approved anything.
//! - **The person agrees to what stands there.** The challenge names what the removal takes along. When a later one names something else,
//!   the question stands there anew and nothing is signed.
//! - **One signature, one removal.** After a lost answer the same bytes go again. The service answers them for a day with what it did.
//! - **What isn't known stays unknown.** Once an answer was lost, no later refusal says that the computer wasn't removed.
//! - **Nobody promises more than the service does.** Its "account" means that nothing of the computer is left; everything else says that
//!   something may be.
//! - **An entry is an entry.** One that other devices can't connect to may be Alfonso on a computer or an older CortexKit, and the account
//!   can't tell. So none is called an app, and each one is asked about with every warning.
//! - **A list of keys never claims to be whole** ([`KeyList`]). Without one the page still says to change them.

mod keys;
mod page;
mod removal;
mod wire;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use keys::{CHECK, Copies, KeyList, KeyNames, KeyPage, KeyRow, KeysLeft, NAMES, copies_again};
pub use page::{Button, Card, Offer, Page, Press, Say, Why, offer};
pub use removal::{Decision, Do, Keyed, Lock, Managed, Operation, Preview, Removal, Signed};
pub use wire::{Came, Entry, Listed, Refusal, Reply, Roster, offered};

/// Where [`Do::Ask`] goes, as a POST with the phone's own token, at the push service.
pub const ASK_PATH: &str = "/v1/device/removals/other/challenge";
/// Where [`Do::Send`] goes, in the same way.
pub const SEND_PATH: &str = "/v1/device/removals/other";
/// The headers of a reply that [`Reply`] takes, and that of [`offered`].
pub const HEADERS: [&str; 4] = [
    "CK-Account-Features",
    "CK-Removal-Scope",
    "CK-Removal-Entries",
    "CK-Last-Approver",
];
