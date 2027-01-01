//! The page on which a person adds a new computer: they scan or type the code that it shows, see what it will be connected with, and say yes
//! once.
//!
//! An iPhone, an Android phone and a computer share it. The crate says which page stands there, in which words, and what the app does next.
//! Everything that needs a connection, a clock, a check of the person or a key stays with the app. The exchange with the new computer is
//! another crate's, `cortexkit-add-computer`.
//!
//! ```
//! use add_computer_page::*;
//! use sentences::{Language, text};
//!
//! let on = On { device: Device::Phone, system: System::Apple, check: CheckBy::Icon, camera: false };
//! let mut adding = Adding::new(on);
//! adding.handle(0, Event::Paired(vec![Computer {
//!     key: "7b0d47d9".into(),
//!     name: "studio".into(),
//!     on_now: true,
//!     same_machine: false,
//!     takes_yes: true,
//!     asks_there: false,
//! }]));
//!
//! // “Continue” works from twelve digits on, and then the crate says what to do.
//! assert!(typed("4711 8302 5519").can_continue);
//! let orders = adding.handle(10, Event::Typed("4711 8302 5519".into()));
//! let [Do::LookUp { number, find }] = &orders[..] else { panic!() };
//! assert_eq!(find.digits(), "4711");
//!
//! let found = Found::Taken { request: "01R0TM1Z40N4AJ14CY7P2E4WWX".into(), ends_in_ms: 590_000 };
//! let orders = adding.handle(400, Event::Found(*number, found));
//! let [Do::Exchange { number, .. }] = &orders[..] else { panic!() };
//! let met = Exchanged::Met { name: "Test Mac".into(), member: Member::New, network: Some(Network::Same) };
//! let orders = adding.handle(900, Event::Exchanged(*number, met));
//! let [Do::Prepare { number, .. }] = &orders[..] else { panic!() };
//! adding.handle(1_200, Event::Prepared(*number, Prepared::Ready));
//!
//! let page = adding.page();
//! let words = words::page(Language::English, &page, &words::Clock { now: 0, zone: &chrono::Utc });
//! assert_eq!(text(&words.title), "Add “Test Mac” to your computers?");
//!
//! let orders = adding.handle(9_000, Event::Pressed(page.main.unwrap().key));
//! let [Do::Check { decision, .. }] = &orders[..] else { panic!() };
//! assert_eq!(decision.computers, ["7b0d47d9"]);
//! ```
//!
//! # The rules in short
//!
//! - **A yes counts only for what stood there when it was pressed.** Each button belongs to its page, and a decision has exactly the name, the
//!   computers and the network of that page. If one of them changes before the check has passed, the question stands there again. After
//!   that there's this one decision or none.
//! - **The other network is the default.** A missing, unclear or late answer never makes it the same one.
//! - **Nothing is said that isn't known.** “Added” needs the service's word. As long as an approval may have arrived, no page says that the
//!   computer wasn't added.
//! - **After “Remove” only three things end it:** the service's word, the person themselves while they look at the page, or the end of the
//!   day. A closed page, a missing network, a restart or a check that couldn't be shown never do.
//! - **Nothing is taken in on a guess.** When the time is over until which the others don't let it in, the service is asked once more, because
//!   another device may have taken it back.
//! - **A receipt has a minute.** Without one nothing is approved, and after a restart nothing any more.
//! - **No code comes out again.** It goes into one order for the exchange. It's in no page, no error and no `Debug`, and its memory is wiped.
//! - **The code of a computer that has Alfonso already isn't wrong here.** The page ends, and the app's own pairing goes on with it. See
//!   [`Do::PairInstead`].
//! - **Nothing jumps.** From the question to “Done” the rows and the two buttons keep their places. See [`Page`].
//!
//! # What may be logged
//!
//! Everything here has a `Debug` without names, places and codes. Keys and requests are shown, so an app makes no key out of a name.
//! [`Kept::to_text`] and the finished sentences have names in them.
//!
//! # The card on the other devices
//!
//! [`Added`] is what the person's other devices show about a new computer, with its button “That wasn't me: remove it”.
//!
//! # After it was taken in
//!
//! Any device can still take it back until it has joined the account. [`afterwards()`] says what follows from each reading of the list.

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

mod added;
mod adding;
mod afterwards;
mod again;
mod code;
mod given;
mod kept;
mod orders;
mod page;
pub mod tries;
pub mod words;

pub use added::{Added, News};
pub use adding::Adding;
pub use afterwards::{Afterwards, afterwards};
pub use approval_words::CheckBy;
pub use code::{Code, Find, PairingCode, Secret, Typed, typed};
pub use given::{
    Approved, Asked, Checked, Computer, Device, Event, Exchanged, Found, Link, Member, Network,
    NotTaken, On, Place, Prepared, Receipt, Refusal, Sent, Standing, Steady, System, TakenBack,
    TheirName, TooOld,
};
pub use kept::{Kept, Phase};
pub use orders::{Decision, Do};
pub use page::{
    Button, ButtonKey, Failure, Field, Ground, Look, Named, Page, Press, Row, RowKey, Says, Text,
    Title,
};
pub use zeroize::Zeroizing;
