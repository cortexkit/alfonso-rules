//! Which folders of a computer Fonsos may work in, and approving one: the page "Projects and workspaces" of one computer.
//!
//! In an approved folder Fonsos read and change files. So two mistakes would be bad: a folder looks approved that isn't, or
//! another one is approved than the one on the screen. Two rules follow from that, and everything else here serves them:
//!
//! 1. **[`State::Approved`] comes from the computer's own list and from nowhere else.** Neither the tap nor the computer's answer to
//!    it leads there. After each approval the list is read, and it alone says how the folder stands.
//! 2. **An approval names the folder of the sheet and the number of its registration there,** exactly as the list had them that was
//!    asked for after the tap on the row. The computer refuses another number before it asks anybody. A folder that was replaced,
//!    moved or registered anew is another folder: with another [`RowKey`], and with a sheet of its own.
//!
//! The crate has no connection, clock, thread or file, and no sentences either. There's one [`Folders`] for the whole life of the
//! app, because an approval can outlive its page: the computer asks the person for a check first, and that can take five minutes.
//!
//! ```
//! use phone_folders::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let session = Session { number: 1, lists: true, approves_projects: true, approves_workspaces: true };
//! let mut folders = Folders::new();
//! let _ = folders.handle(Event::Computers(vec![Computer { key: studio.clone(), session: Some(session) }]));
//! let list = |state: &str| format!(r#"{{"workspaces": [], "projects": [{{"projectId": "pj-garden", "name": "Garden",
//!     "roots": ["/work/garden"], "rootRecords": [{{"root": "/work/garden", "identity": "bound",
//!     "registrationEpoch": "00000000000000000000000000000001", "approval": {{"state": "{state}"}}}}]}}]}}"#);
//!
//! // The page opens, and the list is read.
//! let ask = |orders: Vec<Order>| match orders[..] { [Order::Ask { id, .. }] => id, _ => panic!("one question") };
//! let id = ask(folders.handle(Event::Open(studio)));
//! let _ = folders.handle(Event::Heard(id, Came::Answer(list("unapproved").as_bytes())));
//! let row = folders.page().unwrap().projects[0].clone();
//! assert_eq!(row.state, State::ToApprove);
//!
//! // A tap on "Approve…" opens the sheet and reads the list once more. Only then it can be approved.
//! let id = ask(folders.handle(Event::Press(row.key)));
//! assert_eq!(folders.page().unwrap().sheet.unwrap().state, SheetState::Reading);
//! let _ = folders.handle(Event::Heard(id, Came::Answer(list("unapproved").as_bytes())));
//! let sheet = folders.page().unwrap().sheet.unwrap();
//! assert_eq!(sheet.state, SheetState::Ready);
//! let orders = folders.handle(Event::Approve(sheet.id));
//! let [Order::Approve(call)] = &orders[..] else { panic!("it goes out") };
//! assert_eq!(call.params, r#"{"root":"/work/garden","expected_registration_epoch":"00000000000000000000000000000001"}"#);
//!
//! // The computer says that it's done. The page waits for the list all the same.
//! let answer = br#"{"canonicalRoot": "/work/garden", "registrationEpoch": "00000000000000000000000000000001"}"#;
//! let id = ask(folders.handle(Event::Ended(call.id, End::Answer(answer))));
//! assert_eq!(folders.page().unwrap().projects[0].state, State::Reading);
//! let _ = folders.handle(Event::Heard(id, Came::Answer(list("approved").as_bytes())));
//! assert_eq!(folders.page().unwrap().projects[0].state, State::Approved);
//! ```
//!
//! # The rules in short
//!
//! - **What can't be told apart isn't offered.** That's a folder that stands twice in the list, one whose path looks like another
//!   one's or holds something that nobody can see, and one that the computer itself doesn't know for certain. Its row stays, with
//!   [`State::CannotVerify`].
//! - **An approval leaves once.** Only a computer that is too old to be told the path of a workspace's folder gets it a second time,
//!   without the path: it has refused the first before it asked for the person. When nobody knows whether it has arrived, the list
//!   decides. If that still says "not approved", the row can be tapped again: the same approval twice does no harm.
//! - **A list counts for an approval only if it was asked for after its end.** An older one may not know of it.
//! - **"Gone" is only believed of a list that was read as a whole.**
//! - **The list lives as long as the page.** A page that opens shows no folder before its computer has answered.
//! - **What became of an approval is shown once,** on the page of its computer, also if that was closed meanwhile. Closing the page
//!   or the next tap on a row takes it away.
//!
//! # What the caller has to do
//!
//! 1. Send [`Event::Computers`] at the start and whenever a computer, its session or its offers change. A computer that isn't paired
//!    any more takes everything with it.
//! 2. Do every [`Order`], and bring back exactly one [`Event::Heard`] or [`Event::Ended`] for each. An approval is a change:
//!    it leaves once, and its end comes back with the computer's answer, unread.
//! 3. Show [`Folders::page`] after each event, when it differs from the last one.
//! 4. Send [`Event::Look`] when the app comes to the front with the page, and for "Try again".
//! 5. Keep pages, rows and calls out of every log: they hold names and paths. The `Debug` of [`Call`], [`RowKey`], [`Came`] and [`End`]
//!    leaves them out.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `list` reads the answer of a computer and says which folder is which, and `machine`
//! has the way from the tap to the end.

mod events;
mod limits;
mod list;
mod machine;
mod page;

pub use events::{AskId, Call, CallId, Came, Computer, End, Event, Order, Session};
pub use machine::Folders;
pub use page::{
    Kind, NotNow, Page, Row, RowKey, Sheet, SheetId, SheetState, State, Tapped, TappedState,
    Trouble, Why,
};

/// How a path and a name are shown.
pub use phone_approval::{Part, PathStep};
/// What a computer is.
pub use phone_merge::ComputerKey;
/// A service's explanation, separate from the outcome in [`Why`].
pub use service_answers::Why as Causes;
