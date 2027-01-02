//! What Fonsos can get, what of it is installed on which computer, and the switch that lets updates come by themselves.
//!
//! Plugins, skills, flows, personas, memory packs and abilities come as packages. What there is, a public registry says:
//! `catalog.cortexkit.io`, which anybody can read without an account. What is installed, each of the person's computers says
//! for itself. This crate joins the two into one list and into a page for each package. Three things matter most: the list
//! is there at once and doesn't jump, **a title never stands for a package,** and **what a computer hasn't said is "unknown"
//! and not "no".**
//!
//! It has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers, names
//! and what publishers have written. Installing is another crate's matter. This one only says what can be asked for.
//!
//! # How it's used
//!
//! There's one [`Catalog`] for the whole life of the app. At the start it gets the paired computers, and then what
//! [`Catalog::to_keep`] has made before. From then on the caller gives each [`Event`] to [`Catalog::handle`], does the
//! [`Order`]s in their order, and draws [`Catalog::list`] or [`Catalog::package`]. It waits for the next event at most until
//! [`Catalog::wake_at`] and then sends [`Event::Tick`].
//!
//! ```
//! use phone_catalog::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let mut catalog = Catalog::new();
//! let computer = Computer { key: studio.clone(), name: "studio".into(), machine: None, modules: [].into() };
//! catalog.handle(Event::Computers(vec![computer]), now);
//!
//! // The person opens the catalog, and the registry is asked.
//! let orders = catalog.handle(Event::Opens, now);
//! let [Order::Fetch { fetch, path, .. }] = &orders[..] else { panic!("one request") };
//! assert_eq!((HOST, &**path), ("catalog.cortexkit.io", "/v1/browse?limit=50"));
//! let body = br#"{"schema": "ck-catalog-browse/v1", "packages": [{"name": "@example/flow-board", "kind": "flow",
//!     "latest_version": "1.2.0", "title": "Tidy the board", "first_party": false}]}"#;
//! catalog.handle(Event::Fetched(*fetch, Fetched::Answer(200, Body(body.to_vec()))), now);
//! let list = catalog.list();
//! assert_eq!((&*list.rows[0].title.text, list.rows[0].title.scope.as_deref()), ("Tidy the board", Some("@example")));
//! // The computer hasn't said anything yet.
//! assert_eq!(list.rows[0].used, Used::NotKnown);
//!
//! let orders = catalog.handle(Event::SessionUp(studio.clone()), now);
//! let [Order::OpenWatch { .. }, Order::Read { ask, .. }] = &orders[..] else { panic!("a watch and a reading") };
//! let ask = *ask;
//! catalog.handle(Event::Offers(studio, Offers { review: true, switch: true }), now);
//! catalog.handle(Event::Heard(ask, Came::Answer(Body(br#"{"packages": []}"#.to_vec()))), now);
//! let page = catalog.package(&list.rows[0].id).expect("it's in the list");
//! assert_eq!(page.computers[0].state, State::NotInstalled);
//! assert!(matches!(page.button, Button::Install { .. }));
//! ```
//!
//! # The rules in short
//!
//! **The public list**
//!
//! - It's read page after page when the person opens the catalog, unless that was done in the last minute. Until the last
//!   page is there, the list from before stands. Only without one the pages are shown as they come.
//! - **The requests say nothing about the person:** always the same path, and at most the cursor that the registry has given.
//!   A search never leaves the phone.
//! - A row that can't be read is left out, and [`Public::is_partial`](crate::Public) says that something is missing. If the
//!   package was known before, its older row stays.
//! - When a walk through the pages breaks off, what it has found takes the place of the older rows, and the rest stays as it
//!   was. With a cursor that the registry doesn't know any more, the walk begins anew, once.
//!
//! **The computers**
//!
//! - A watch only says that something has changed. Then the computer is read, and only a reading that has begun after the
//!   news counts for it. Without a watch the computer is read every 30 seconds.
//! - What was read stays [current](Seen::Now) for ten seconds after the first news of a change that it doesn't know of. So
//!   nothing blinks while a new reading is on its way.
//! - **A package is a kind and an exact name.** Nothing is ever found by a title.
//! - "Not installed", "used by nobody" and "nothing newer" are only said when every row about the package could be read just
//!   now. The version that is chosen decides about updates and approvals. An older one can still be in use beside it.
//! - An update counts only if the computer says as well when it has looked for updates, and only if the version is a later one.
//!
//! **The switch**
//!
//! - It stands where the computers say, and never where only the finger has put it.
//! - A tap goes once, to the first computer that says what is on the screen and lets the phone change it. It carries the number
//!   of the last change that the person has seen, and the computer refuses it if there was a later one.
//! - After a lost answer all computers are read. A later change settles it. The same number at the computer that was asked
//!   means that nobody can confirm it.
//! - Computers that don't share the setting have no common position, so nothing is shown and nothing can be tapped.
//!
//! # What the caller has to do
//!
//! 1. Send [`Event::Opens`] when the catalog comes to the screen and [`Event::Closes`] when it leaves it, also with the app.
//! 2. Make each [`Order::Fetch`] as a plain HTTPS request to [`HOST`]: no cookies, no account, no redirects, nothing kept
//!    between two of them.
//! 3. Bring each fetch and each reading back once. A session that ends takes its readings and watches with it.
//! 4. Say after each new session what the computer [offers](Event::Offers). Until then there's no button.
//! 5. Give a new [`View`] when the person searches, filters, or stops moving in the list.
//! 6. Fetch the pictures by their SHA-256, and check them against it. This crate only names them.
//! 7. Keep [`Row`]s and pages out of every log. [`Unexpected`] is made for the record.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, `page` what the screens show. `public` reads a page of the registry and `walk` goes from
//! page to page. `installed` reads the answer of a computer, and `computers` decides when it's read. `list` joins both into rows,
//! `package` makes the page of one, and `offers` says what can be done about it. `switch` is the switch, `disk` has the format
//! for the next start, `catalog` holds everything, and `limits` has every number.

mod catalog;
mod computers;
mod disk;
mod events;
mod installed;
mod json;
mod limits;
mod link;
mod list;
mod names;
mod offers;
mod package;
mod page;
mod public;
mod switch;
mod turn;
mod walk;
mod words;
mod work;

pub use catalog::Catalog;
pub use computers::ComputerName;
pub use events::{
    AskId, Body, Call, CallId, Came, Computer, Event, FetchId, Fetched, Kept, Names, Now, Offers,
    Order, SwitchChange, SwitchEnd, WatchId,
};
pub use installed::{CheckTrouble, FailedCheck, Reason, Trouble, UpdateCheck, UpdateHow};
pub use json::Unexpected;
pub use link::{Named, linked};
pub use list::{Filter, View};
pub use names::{Kind, PackageId, Version as PackageVersion};
pub use page::*;
pub use public::Memory;
pub use switch::{LastChange, Switch, SwitchId, SwitchStatus};
pub use walk::{HOST, PublicTrouble};
#[doc(hidden)]
pub use work::Work;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};

/// The service that owns installed packages and prepares their reviews.
pub const SERVICE: &str = "entorhinal";
