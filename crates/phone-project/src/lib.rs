//! The page of one project on one computer: its folders, who works there, its kind and its memory pack, and changing the last two.
//!
//! The kind and the memory pack decide what a project remembers. So a change has two dangers: the person doesn't know what it does
//! to the memories that are there, and it undoes what somebody has just changed on another device. **Before each yes the page says
//! what the change means, and a yes only goes out while the project is as the person saw it.**
//!
//! Every night the computer goes through the memories and tidies them up: the nightly upkeep. It only looks after those in categories
//! that the project's memory pack has. The others stay stored, and that is what a change of the pack can cost.
//!
//! The service on the computer is `entorhinal`. It calls a kind a domain, and a memory pack a memory profile.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, numbers and names. There's
//! one [`Project`] for each page that is open, and it ends with the page.
//!
//! ```
//! use phone_project::*;
//!
//! let mut project = Project::new("pj-atlas", "studio");
//! project.set_offers(Offers { set_kind: true, preview: true, set_pack: true, clear_pack: true });
//!
//! // What the computer answers in this example.
//! let answer = |ask: &Ask| -> &[u8] {
//!     match ask.operation {
//!         "enumerate" => br#"{"projects": [{"projectId": "pj-atlas", "name": "Atlas", "roots": ["/work/atlas"]}]}"#,
//!         "project.kinds" => br#"{"kinds": [{"domain": "@example/maps", "title": "Maps"}]}"#,
//!         "catalog.installed" => br#"{"packages": []}"#,
//!         "project.get_domain" => br#"{"project_id": "pj-atlas", "domain": null}"#,
//!         "project.get_pack" => br#"{"project_id": "pj-atlas", "state": "unset"}"#,
//!         // Another kind has no pack of its own.
//!         _ => br#"{"project_id": "pj-atlas", "current_pack": null, "target_pack": null, "affected": 214,
//!             "default": {"state": "unresolved"}}"#,
//!     }
//! };
//! let mut asks = project.read().asks;
//! while let Some(ask) = asks.pop() {
//!     asks.extend(project.heard(ask.id, Came::Answer(answer(&ask))).asks);
//! }
//! let kinds = project.page().kinds.unwrap();
//!
//! // A tap on "Maps" asks the computer what it would mean.
//! let asks = project.choose(&kinds[0].subject.wish()).asks;
//! let _ = project.heard(asks[0].id, Came::Answer(answer(&asks[0])));
//! let Some(Step::Ask(question)) = project.page().step else { panic!("a question") };
//! assert_eq!(question.meaning, Meaning::StopsSaving { memories: 214 });
//!
//! // After the yes the project is read once more, and then the change goes out.
//! let asks = project.confirm(question.id).asks;
//! assert_eq!(project.heard(asks[0].id, Came::Answer(answer(&asks[0]))).call, None);
//! let call = project.heard(asks[1].id, Came::Answer(answer(&asks[1]))).call.unwrap();
//! assert_eq!(call.change, Change::Kind(Some("@example/maps".into())));
//!
//! let saved = br#"{"project_id": "pj-atlas", "domain": "@example/maps", "noop": false}"#;
//! let _ = project.ended(call.id, End::Answer(saved));
//! assert_eq!(project.page().back, Some(Subject::Kind(None)));
//! ```
//!
//! # The rules in short
//!
//! - **The page shows what the computer says,** and never what was wished. What can't be read says so by itself, and the rest stays.
//! - **What a change means belongs to one choice and to one state of the project.** Another choice, or a project that was changed
//!   meanwhile, ends it, and there's nothing left to say yes to.
//! - **"Can't be read" is never a zero,** and it's never "nothing will change".
//! - **After the yes the kind and the pack are read once more.** The change goes out only if both are as they were on the screen,
//!   and otherwise nothing does: "The project changed on the computer." The computer compares again before it writes, and its
//!   `operator_approval_stale` means the same here.
//! - **One yes is one change, sent once.** After a lost answer only the project itself says what became of it. As it was before
//!   isn't "not saved", because the computer may still be asking who is there.
//! - **Going back is a change like any other,** with a question of its own. It's offered while the project is as the last change
//!   from this page has left it.
//! - **Nothing is found by a title.** Anybody can publish a package with any title.
//!
//! # What stays open
//!
//! The computer keeps in mind how the project is from the moment at which the request arrives. **What somebody changes between the
//! answer to our last reading and that arrival is overwritten,** and nobody notices. It's the time of one way through the network,
//! and only a request that says what the person saw could close it.
//!
//! A computer with an older `entorhinal` doesn't compare the kind at all. There the same holds for a change of the kind for as long as
//! the computer asks who is there, which can be some minutes. The tests in `tests/behaviour/gaps.rs` show both.
//!
//! # What the caller has to do
//!
//! 1. Make a [`Project`] when the page opens, and give what the app knows already and whenever it changes:
//!    [`set_members`](Project::set_members), [`set_offers`](Project::set_offers), [`set_computer`](Project::set_computer).
//! 2. Call [`Project::read`] when the page opens, when the app comes to the front with it, for a new session, and every now and
//!    then while it's shown. The computer doesn't tell by itself when a project changes.
//! 3. Do each [`Todo`]. Bring every [`Ask`] back exactly once with [`Project::heard`], also when nothing has come.
//! 4. Make a [`Call`] at once, with a `request_key` that is on the storage before, and behind no other change. No try to send it begins
//!    after 5 seconds, also while the computer is being updated, because the comparison before it is true for a moment only. Only a
//!    try that surely hasn't arrived is repeated. Bring its end back with [`Project::ended`]. The answer takes up to 300 seconds, because the computer asks who is there, and then the phone
//!    shows that question over this page.
//! 5. Show [`Project::page`] anew after each of these calls.
//! 6. Drop the [`Project`] when the page closes, when the computer isn't paired any more, or when the account is another one, and
//!    everything that still comes for it. Each page counts its numbers from the beginning, so an answer for one must never reach
//!    another. A change that is out ends by itself, and the next page reads what became of it. After an end of the app nothing is
//!    sent again.
//! 7. Keep pages and questions out of every log, because their `Debug` shows folders and names. [`Unexpected`] is made for the
//!    record, and so is the code in [`Ending::Refused`].
//!
//! # The way through the crate
//!
//! `json` and `answers` read what the computer says, and `held` keeps it in the order in which it was asked for. `project` has the
//! way of a change, `view` makes the page and the lists to choose from, `rows` has what the screen gets, and `limits` says how much
//! is taken from outside.

mod answers;
mod held;
mod json;
mod limits;
mod project;
mod rows;
mod view;

pub use json::Unexpected;
pub use project::{Ask, AskId, Call, CallId, Came, Change, End, Offers, Project, Todo};
pub use rows::*;

/// The id of a Fonso, as the crate below has it.
pub use phone_merge::FonsoId;
