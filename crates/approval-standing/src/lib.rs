//! Whether approvals from this phone count on a computer, so that a page can say it **before** the person answers.
//!
//! A phone approves some things with a key in its hardware. A computer first asks its owner once, on the computer itself, whether this phone may
//! approve there. Until they have said yes, an approval from the phone looks as if it had failed.
//!
//! **This concerns two kinds of requests and no other:** changed settings, and "Verify it's you". Every other request, also one that is
//! signed with the same key, never shows any of it.
//!
//! | [`Standing`] | Changed settings | "Verify it's you" |
//! |---|---|---|
//! | [`Waits`](Standing::Waits) | a note, and the buttons stay: the computer keeps the signed answer, asks its owner, and then the same answer counts | a note and only "Close": the phone's yes would be dropped |
//! | [`NotListed`](Standing::NotListed) | a note and only "Close" | a note and only "Close" |
//! | every other | the page as ever | the page as ever |
//!
//! The page of changed settings is in `phone-approval`, which takes the [`Standing`] as an event. For "Verify it's you" there is [`verify`].
//! The sentences for all of it are in `approval-words`.
//!
//! # How it's used
//!
//! Keep one [`PhoneKey`] for each paired computer. It has no connection, clock or storage. Give it every [`Event`], do the [`Action`]s that
//! come back, and look at [`PhoneKey::view`] after each one.
//!
//! - **It asks only when something needs it,** see [`Front`], and only when the session's catalog offers [`STANDING`]. It asks again when
//!   such a page comes back to the front, after a new session and after "Ask again". There's no other moment, and nothing here waits for a time.
//! - **What was last known stays while it asks again,** so that a page doesn't flicker. It's gone with the session, the key, the pairing and
//!   the account, all of which are in [`Session`].
//! - **An answer counts for nothing** if it's from an old session, for another key than the phone's present one, or older than a newer question.
//! - **"Ask again" registers the same key once more, once for each tap,** and never by itself. Whatever becomes of it, the standing is read
//!   again, and nothing is repeated.
//!
//! ```
//! use approval_standing::{Action, Event, Front, PhoneKey, Session, Standing, verify};
//!
//! let key = "256b1be32745d1d1c9d49121cc87bc451c4f2dfa756d89b4c910afaeb6258ae0";
//! let mut phone = PhoneKey::default();
//! phone.handle(Event::Session(Some(Session {
//!     id: 1,
//!     pairing: "pairing:1".to_owned(),
//!     account: "account".to_owned(),
//!     key: Some(key.to_owned()),
//!     offers_standing: true,
//!     offers_register: true,
//! })));
//! let page = Front::Verify { request: "request".to_owned() };
//! let actions = phone.handle(Event::Front(Some(page)));
//! let [Action::Read { number, .. }] = actions[..] else { panic!() };
//! let reply = format!(r#"{{"approving":"waits","fingerprint":"{key}"}}"#);
//! phone.handle(Event::Answered { number, reply: Some(reply.into_bytes()) });
//! assert_eq!(phone.view().standing, Standing::Waits);
//! assert!(!verify(phone.view().standing).may_say_yes);
//! ```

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

mod machine;
mod standing;

pub use machine::{
    Action, AskAgain, AskEnd, AskFailed, Event, Front, Number, PhoneKey, Session, View,
};
pub use standing::{Note, Reply, Standing, Verify, read, verify};

/// Reads how the phone's key stands. Its parameters are `{}`.
pub const STANDING: &str = "callosum.approval_key_standing";

/// Registers the phone's key, also one that is registered already.
pub const REGISTER: &str = "callosum.consent_key_register";
