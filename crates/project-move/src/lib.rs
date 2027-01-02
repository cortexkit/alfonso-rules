//! Moving a project into another workspace, from the project's page: the row “Workspace”, the list behind it, the sheet with what the move does, and
//! what became of a press.
//!
//! A project belongs to a workspace, and a workspace has rules and memories that count for all of its projects. Fonsos, the person's long-lived AI
//! partners, work in a project, and one can report to another. So a move changes more than a name in a list: the Fonsos come along, other rules
//! count for them, and whoever reports to somebody who stays behind reports to the person from then on. **The sheet says all of that before, and a
//! press moves the project only if the computer still has exactly that.**
//!
//! The service on the computer is `entorhinal`. It works out what a move would do ([`PREVIEW`]) and gives that a digest. The move ([`ASSIGN`])
//! carries the digest, and the service refuses it when something is different by then. It also asks the person for a check, “Verify it's you”.
//!
//! The crate sends nothing, draws nothing, keeps nothing for later and has no clock. There's one [`Move`] for each page that is open.
//!
//! | Question | Function |
//! |---|---|
//! | What is drawn? | [`Move::view`] |
//! | What does a tap do? | [`Move::changes`], [`Move::chooses`], [`Move::presses`], [`Move::closes`] |
//! | What has the computer said? | [`Move::set_offers`], [`Move::set_places`], [`Move::previewed`], [`Move::ended`] |
//! | What goes out? | The [`Order`]s that these return |
//! | Which question of “Verify it's you” belongs to the press? | [`View::waits_for`] |
//!
//! ```
//! use project_move::*;
//! use sentences::{Language, text};
//!
//! let studio = Computer::Other { id: "birch".into(), name: "studio".into() };
//! let mut page = Move::new("pj-harbour", "Harbour walk", studio, Language::English);
//! page.set_offers(Offers { preview: true, assign: true });
//! assert_eq!(page.opens(), [Order::ReadPlaces]);
//! page.set_places(Came::Said(br#"{"result": {"generation": 7, "incarnation": "0123456789abcdef",
//!     "workspaces": [{"workspaceId": "wk-garden", "name": "Garden"}, {"workspaceId": "wk-home", "name": "Home"}],
//!     "projects": [{"projectId": "pj-harbour", "name": "Harbour walk", "workspaceId": "wk-home"}]}}"#));
//! assert_eq!(text(&page.view().row.name.unwrap()), "Home");
//!
//! // A tap on “Change” opens the list, and one on a workspace asks what the move would do.
//! page.changes();
//! let orders = page.chooses("wk-garden");
//! let [Order::Preview { id, .. }] = &orders[..] else { panic!() };
//! let orders = page.previewed(id, Came::Said(br#"{"result": {"project": {"id": "pj-harbour", "name": "Harbour walk"},
//!     "from": {"id": "wk-home", "name": "Home"}, "to": {"id": "wk-garden", "name": "Garden"},
//!     "fonsos": [{"id": "agent_1", "name": "Juniper"}], "fonsos_total": 1,
//!     "crossing_links": [{"fonso": "Juniper", "supervisor": "Cedar", "workspace": "Home"}], "crossing_links_total": 1,
//!     "blocked_by": [], "plan_digest": "72dde5ac"}}"#));
//! assert!(orders.is_empty());
//! let sheet = page.view().sheet.unwrap();
//! assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
//! assert_eq!(text(&sheet.says[2]), "Juniper reports to Cedar in Home. That ends with the move, and Juniper then reports to you.");
//!
//! // The press carries the number of the sheet that stood there, and a new key.
//! let orders = page.presses(sheet.number, "a-new-key");
//! let [Order::Send { id, params, .. }] = &orders[..] else { panic!() };
//! assert_eq!(params["planDigest"], "72dde5ac");
//! assert_eq!(page.view().waits_for, Some("ask_move_project_and_end_links"));
//! assert!(page.presses(sheet.number, "another-key").is_empty());
//!
//! // No answer came. Nothing is sent again: the list says what became of it.
//! assert!(page.ended(0, id, Came::Nothing).is_empty());
//! assert_eq!(page.wakes_at(), Some(2_000));
//! assert_eq!(page.time(2_000), [Order::ReadPlaces]);
//! page.set_places(Came::Said(br#"{"result": {"generation": 8, "incarnation": "0123456789abcdef",
//!     "workspaces": [{"workspaceId": "wk-garden", "name": "Garden"}, {"workspaceId": "wk-home", "name": "Home"}],
//!     "projects": [{"projectId": "pj-harbour", "name": "Harbour walk", "workspaceId": "wk-garden"}]}}"#));
//! let view = page.view();
//! assert_eq!(text(&view.row.name.unwrap()), "Garden");
//! assert!(view.sheet.is_none());
//! ```
//!
//! # The rules in short
//!
//! - **“Change” stands there only** if the computer offers both operations, the last list could be read whole, and there's another workspace.
//! - **A press sends exactly what the sheet showed,** by the digest of the preview from which its sentences were made. Every sheet has a number, and
//!   a press on another one than the one that stands there does nothing.
//! - **What isn't understood blocks.** A reason that this crate doesn't know is in the way like any other, and a preview that can't be read has no
//!   button that moves anything.
//! - **One press has one key and is sent once. Nothing is ever sent again by itself:** the service keeps nothing after a no, so a repeat would ask
//!   the person once more although nobody has pressed.
//! - **After a lost answer only the list is read,** after 2, 5, 10 and 20 seconds. If it doesn't show the move, the sheet says that nobody knows yet,
//!   and only a press sends the same once more: the same key with the same content, which the service never carries out twice.
//! - **“Nothing was moved” is never said after a lost answer,** because the first sending can have moved it.
//! - **The row shows the newest word of the computer** and never what was wished. An older list that comes later is dropped by its number.
//! - **The last tap in the list counts,** in whichever order the previews come.
//!
//! # What an app does itself
//!
//! 1. It makes a [`Move`] with the page, gives it the [`Offers`], calls [`Move::opens`], and [`Move::leaves`] when the page closes.
//! 2. It does each [`Order`] once, and brings its end back once, also when nothing has come. Without an answer it says honestly whether the request
//!    can have arrived: [`Came::NotSent`] or [`Came::Nothing`]. Its own timeouts are [`Came::Nothing`] and never a refusal. A move takes up to five
//!    minutes, because the computer waits for the person.
//! 3. It calls [`Move::time`] at [`Move::wakes_at`], with a clock that only goes forward.
//! 4. It draws [`View`] anew after each call. It keeps the [`Sheet::number`] from the moment at which the finger comes down, and makes a new key
//!    for every press. The sheet itself decides if the key is used.
//! 5. It answers the question of [`SERVICE`] whose code is [`View::waits_for`] at once, with its check of the person, and shows all others as usual.
//! 6. It hands every list of projects that it reads to [`Move::set_places`], also one that it has read for something else.
//! 7. It doesn't take back the [`Offers`] only because a connection is lost for a moment: that closes the list and the question.
//!
//! No [`Debug`] of a [`Move`] or a [`Came`] shows a name. A [`View`] has them in its finished sentences, so it stays out of every log.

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

mod given;
mod read;
mod state;
mod view;
mod words;
mod table {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use given::{
    ASSIGN, Came, Computer, Offers, Order, PLACES, PREVIEW, PreviewId, SERVICE, SendId, SheetId,
};
pub use state::Move;
pub use view::{Button, List, Row, Sheet, Space, View};

/// The codes of the questions in “Verify it's you” that a move can lead to: the first one when no Fonso of the project reports to one outside of
/// it, and the second one when that ends with the move. [`Sheet::question`] and [`View::waits_for`] always name exactly one of them.
pub const QUESTIONS: [&str; 2] = [view::question::MOVE, view::question::MOVE_AND_END_LINKS];
