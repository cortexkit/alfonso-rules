//! A Fonso's Mail page on a phone. A person gives a Fonso an email address, says whose mail counts, sees what is in the way, and takes the address
//! away again. From then on the Fonso hears of new mail to it and can read it, nothing else.
//!
//! There are three layers, and each can be used without the next one:
//!
//! - [`wire`] has the requests to the three services that share the work, and strict readers of their answers.
//! - [`facts`] says what the page knows: one address with one problem, the list to pick from, a rule as it's typed, and what a review says.
//! - [`Mail`] is the machine behind the pages of a phone. Events go in, orders come out. It has no connection, no clock and no storage.
//!
//! [`words`] turns a [`Page`] into finished sentences.
//!
//! ```
//! use mail_page::{facts::Fonso, *};
//! use sentences::{Language, text};
//!
//! let mira = Fonso { id: "agent_0123456789abcdef".into(), name: "Mira".into() };
//! let mut mail = Mail::new(mira, On { device: Device::AndroidPhone });
//! let part = |id: &str, operations: &[&str], features: &[&str]| Part {
//!     id: id.into(),
//!     operations: operations.iter().map(|one| (*one).into()).collect(),
//!     features: features.iter().map(|one| (*one).into()).collect(),
//! };
//! let studio = Computer {
//!     key: "01010101010101010101010101010101".into(),
//!     name: "studio".into(),
//!     answers: true,
//!     signs_in: true,
//!     parts: vec![
//!         part("entorhinal", &["mail.assignments_read", "mail.assignments_watch", "mail.prepare", "mail.commit", "mail.result"], &[]),
//!         part("plexus", &["mail.source_addresses", "mail.source_state"], &["gmail-addresses/v1"]),
//!         part("basal", &[], &["mail-delivery/v1"]),
//!         part("prefrontal", &[], &["mail-notices/v1"]),
//!     ],
//! };
//! let now = Now { steady: 0, wall: 1_798_586_540_000 };
//! mail.handle(now, Event::Home(Some(studio.key.clone())));
//! let orders = mail.handle(now, Event::Computers(vec![studio]));
//! assert!(mail.row().is_shown);
//!
//! // The list is read for the number in the row, before anybody has opened Mail.
//! let [Do::Ask { number, operation, .. }] = &orders[..] else { panic!() };
//! assert_eq!(operation.name, "mail.assignments_read");
//! let nothing = br#"{"result":{"agent_id":"agent_0123456789abcdef","sync_state":"current","log_position":"1","assignments":[],
//!     "limit":{"restricted":false,"restriction_revision":"0","active":[],"waiting":[]}}}"#;
//! mail.handle(now, Event::Answer { number: *number, answer: Ok(nothing.to_vec()) });
//! assert_eq!(mail.row().addresses, Some(0));
//! assert_eq!(text(&words::row(Language::English, mail.row()).value.unwrap()), "No addresses assigned");
//! ```
//!
//! # The rules in short
//!
//! - **One press commits once at most.** An answer that got lost is asked for, for two minutes, and nothing is ever sent a second time. After that
//!   the page says that it doesn't know.
//! - **Nothing is committed that didn't stand on the page when it was pressed.** Each press lets a computer review exactly what stands there. If
//!   the review says more, the page says it, too, and a second press is needed. Where a box stands, its end must have been in sight.
//! - **No button works from what was kept,** and none from what a computer has said that doesn't answer any more.
//! - **Only an address on the Fonso's own computer can be taken.** Every other one stands there with its reason.
//! - **What isn't understood is never good.** An unknown code, a missing member or an answer that can't be read enables nothing.
//! - **The worst problem is the one that stands there,** and a warning about missed mail stays until exactly that one was acknowledged.
//! - **A press belongs to its page.** Each button carries the page's number, and a page that says something else has another one.
//!
//! # What may be logged
//!
//! Everything here has a `Debug` without addresses, names and typed words, apart from a finished [`Sentence`](sentences::Sentence). Ids are shown.
//! [`Do::Keep`] has the addresses that the Fonso has, never the list to pick from and never another mailbox.
//!
//! # What an app does itself
//!
//! - It hands in the computers with the ids by which the services name them, and only calls one that answers once its catalog was read.
//! - It sends each [`Do::Ask`] once, whatever becomes of it, and says honestly whether it can have arrived.
//! - It answers the service's question `operator.confirm`, which comes on the same connection while a commit with `checks` is on its way.
//! - It reads `callosum.approval_key_standing` on the computer that [`Mail::asks`] names.
//! - It hands in [`Event::EndedFrom`] when the field for senders loses the cursor. A button can be pressed before or after that.
//! - It seals what [`Do::Keep`] gives, and draws every address from left to right in every language.

#![forbid(unsafe_code)]
// A panic in this crate would end the whole app on a phone.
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

mod again;
pub mod facts;
mod given;
mod kept;
mod mail;
mod orders;
pub mod page;
mod private;
pub mod wire;
pub mod words;

pub use given::{Computer, Device, Event, Lost, Now, On, Part, Standing, Steady, Watched};
pub use mail::Mail;
pub use orders::Do;
pub use page::{Page, Row};
pub use private::Private;
