//! What the Fonsos, programs and automations of a person may do without asking, and ending it.
//!
//! A person allows things on their computers, and much of it lasts until they take it back. This crate decides about the one
//! page that shows what is allowed. It takes the answers of all computers and gives finished rows, the question before a
//! revoke, and what became of it. Two mistakes would be bad: something that is still allowed isn't on the page, and
//! something looks ended that isn't. So **what isn't known is said, by computer and by module. It's never guessed, and never
//! an empty list.**
//!
//! A person forbids things, too, and such a refusal is a row like any other. Without it more is allowed. So its button is
//! another one, [`Offer::AllowAgain`], and the computer wants to know who asks before it takes the refusal away. The call and
//! everything after it are those of a revoke, and that is what the names in this crate say for both.
//!
//! On each computer a service called Approvals asks every module that watches over permissions, and answers for all of them.
//! Its calls are `permissions.list_all` and `permissions.revoke`. "The contract" in this crate is their description, the
//! document `permissions/v1` of the repository `cingulate`.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers,
//! names and [the words of the computers](TheirWords). There's one [`Permissions`] for the whole life of the app.
//!
//! ```
//! use phone_permissions::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut permissions = Permissions::new();
//! permissions.set_computers(vec![Computer {
//!     key: studio.clone(), name: "studio".into(), machine: None, modules: [].into(),
//! }]);
//! permissions.set_fonsos(vec![Fonso { id: "ada".into(), name: "Ada".into(), on: Some(studio.clone()) }]);
//!
//! // The page opens: every computer is read.
//! let ask = permissions.ask(&studio).unwrap();
//! let answer = br#"{"version": "v1", "modules": [{"module": "claustrum", "status": "ok", "grants": [{
//!     "id": "g1", "module": "claustrum", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"},
//!     "subject_label": "github-token", "scope": "api_key", "scope_label": "use it on api.github.com",
//!     "granted_at_ms": 1000}]}]}"#;
//! permissions.heard(ask.id, Came::Answer(answer), 5_000);
//! let page = permissions.page();
//! assert_eq!((page.holders[0].name.as_deref(), page.holders[0].count), (Some("Ada"), 1));
//! let row = &permissions.holder(&page.holders[0].key, 5_000).rows[0];
//! assert_eq!(row.offer, Offer::Revoke);
//!
//! // A tap on "Revoke" reads once more, and then there's a question.
//! let asks = permissions.press(&row.key);
//! permissions.heard(asks[0].id, Came::Answer(br#"{"version": "v1", "unchanged": true}"#), 6_000);
//! let Some(Asking::Ask(question)) = permissions.asking().cloned() else { panic!("a question") };
//! let calls = permissions.confirm(question.id, &question.choices[0]);
//! assert_eq!(calls[0].params, r#"{"module":"claustrum","id":"g1"}"#);
//!
//! let ended = permissions.ended(calls[0].id, End::Answer(br#"{"outcome": "revoked"}"#));
//! assert!(permissions.holder(&page.holders[0].key, 6_000).rows[0].revoked);
//! // The row goes when a list has it no more.
//! let ask = ended.ask.unwrap();
//! permissions.heard(ask.id, Came::Answer(br#"{"version": "v2", "modules": [{"module": "claustrum", "status": "ok", "grants": []}]}"#), 7_000);
//! assert!(permissions.page().nothing);
//! ```
//!
//! # The rules in short
//!
//! - **A row never leaves by itself.** Only a list without it takes it away, and only if that list can prove it: the module
//!   was read, by itself or from the memory of Approvals, and nothing of it is missing or unreadable. Until then the row
//!   stays with the moment at which it was seen last, and can't be revoked.
//! - **A computer that has just started doesn't know all of its permissions yet.** It says so, and then a module that its list doesn't
//!   name is only not there yet. Its rows stay, no page is called empty, and it's read again soon. The next list without that word
//!   proves that what it doesn't name is gone. An older computer can't say it, so there it's never proof.
//! - **What isn't understood keeps its row.** An unknown holder is never the person, and an unknown effect may allow
//!   something. What can't even be read as a row is counted at its module.
//! - **One permission is one row,** whichever computers have sent it: the same row of the same grant, while everything that
//!   a person reads of it is the same.
//! - **What a computer says about itself counts more** than what another one says about it.
//! - **A permission can be there and not count,** because a refusal covers all of it. Only the newest list of its computer can
//!   say so. It keeps its row and its button, and it counts again when the refusal goes: the question before that names it.
//! - **A permission can end with another one.** A computer says so by an id, and only a link that its own newest list proves counts. Then
//!   it stands [below that one](Row::parent), and the question before a revoke [names it](Question::also_ends). It still can be
//!   revoked by itself. The revoke of the other one is one call, and a list says when both are gone.
//! - **A refusal can only go when the person can read what it forbids.** A permission can always go.
//! - **A permission can be there and wait.** Then its computer doesn't take the tap with which it was allowed, and wants to know
//!   that it was the person. That is said at the computer, and it counts on the others all the same.
//! - **What counts on several computers and allows more is signed:** "Confirm…" on a permission that waits, and "Allow again…"
//!   on a refusal of several computers. The row alone decides which way the second one goes. **The person signs what they have
//!   just read, and only if it's what they have pressed on.** The computer prepares it, and none of its words about it are believed.
//! - **What was signed isn't in force yet.** The page says that the computers are being told, and all else stays as the lists say it.
//! - **What was signed is never made anew by itself.** The same bytes go again after a doubt, and something new needs a new press.
//! - **An installed module is never one of CortexKit's.** Its name is only what it says about itself, so its id stands beside
//!   it.
//! - **Only what was read a moment ago can be revoked,** and only what stands on the screen. A question whose words change
//!   is another one, and a yes to the old one does nothing.
//! - **A revoke goes to each computer by itself, once.** After a doubt a list decides, and nothing is sent again.
//! - **A removal that nobody can account for on the other computers can be asked for once more.** That is the only call that
//!   reaches others than the computer it goes to.
//! - **"Revoked" is said only on the word of the computer,** and for the whole row only when each of its computers has said it
//!   and no other one is known where it still counts.
//! - **A list decides over what was said before, if it was asked for later.** A row that is still there then is allowed.
//! - **The reason of a computer explains and never decides.** A refusal, a module that couldn't be read and the end of a revoke can have
//!   a [`Why`]. It stands beside exactly that until the next word about the same thing. The code alone says what follows.
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers and the Fonsos at the start and whenever they change: [`Permissions::set_computers`],
//!    [`Permissions::set_fonsos`]. Then [`Permissions::restore`] what is on the disk.
//! 2. [Ask](Permissions::ask) each computer when the page opens, when the app comes to the front with it, for a new session,
//!    after a yes on an approval while the page is there, and every 30 seconds while it's shown. While it's in front, also
//!    [wake](Permissions::wake) this at [`Permissions::next_wake`], for a computer that is still starting.
//! 3. Bring every [`Ask`] back exactly once with [`Permissions::heard_at`], also when nothing has come. A computer without a
//!    session is waited for like for every tap: 30 seconds. With a refusal goes its reason, if [`Why::of_detail`] finds one in the
//!    `detail`. The answers themselves are read here.
//! 4. Write [`Permissions::to_keep`] to the disk when [`Taken::list_changed`] says so.
//! 5. Make every [`Call`] once, and never again by itself. After a doubt find out what became of it, and bring the end back with
//!    [`Permissions::ended`]. The answer can take 300 seconds when the computer asks who is there, as it does for every
//!    refusal. Then make the [`Ended::ask`].
//! 6. Show [`Permissions::asking`] after each change while a question is open. After each of these calls take what is
//!    [to be prepared](Permissions::to_prepare), too, and bring it back exactly once with [`Permissions::prepared`].
//!    A yes to a [`Sheet`] goes to [`Permissions::sign`]. The phone's check stays open only as long as [`Permissions::signing`] names
//!    it, and its end goes to [`Permissions::signed`]. Write a [`Publish`] down with its bytes before the first one leaves, send it
//!    until the computer has said something, and tell [`Permissions::published`] of each step, also after a start of the app.
//! 7. Make the shown page anew after each of these calls, and at [`HolderPage::changes_at`].
//! 8. Say when the page closes: [`Permissions::close`].
//! 9. Another page that shows the same rules gets [`Permissions::service_rules`] after each of these calls. Its "Remove…" comes
//!    to [`Permissions::press_id`], and from there it goes on as after a tap here. No list needs to have been read before.
//! 10. Keep rows, questions and calls out of every log: they hold private words, and their `Debug` shows them. [`Unexpected`]
//!     is made for the record, and so is the code in [`NotRevoked::Refused`]. A [`Why`]
//!     shows only its size there, but its text can name somebody, too.
//!
//! # The way through the crate
//!
//! `json`, `held`, `mail` and `list` read an answer, and `list` puts a new one in the place of the old one. `join` makes
//! the rows of all computers, and `view` what the screen shows of them. `asking` and `revoke` go from the tap to the end, and
//! `tap` says how long the end of a revoke is remembered. `signed` has the way of what needs a signature up to the
//! prepared records, and `sheet` from there to the end. `ordered` is for another page that ends a permission of its own.
//! `starting` says how long a computer has been starting and when it's read again.
//! `disk` has the format for the next start, `permissions` holds everything, and `limits` says how much is taken from outside.

mod asking;
mod disk;
mod held;
mod join;
mod json;
mod limits;
mod links;
mod list;
mod mail;
mod ordered;
mod permissions;
mod revoke;
mod rows;
mod sheet;
mod signed;
mod starting;
mod tap;
mod view;
mod words;
mod work;

pub use asking::{Asking, Change, Choice, End, Ended, LinkedEnd, Question, QuestionId, Removable};
pub use join::names;
pub use json::Unexpected;
pub use list::{ListedMailRules, listed_mail_rules};
pub use mail::{HeldMailRule, MailAccount, MailTerms, is_mail_address, saved_mail_rules};
pub use ordered::{Became, CannotRevokeAll, revoke_all_params, revoke_became, revoke_params};
pub use permissions::{
    Ask, AskId, Call, CallId, Came, Computer, Fonso, Permissions, SeenWentBack, Taken,
};
pub use rows::*;
pub use sheet::{
    NotSigned, Publish, Published, Sheet, SheetPart, SheetState, SignEnd, SigningId, ToSign,
};
pub use signed::{LeftOut, MAX_CONFIRMED, Prepare, PrepareId, Prepared, WhyLeftOut};
pub use tap::{OnList, TapState};
pub use words::{folded, readable};
#[doc(hidden)]
pub use work::Work;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
/// What the sheet is made of, and the key that signs.
pub use phone_signed;
/// The reason that a computer gives beside a refusal, unread.
pub use service_answers::Why;

/// What the phone understands of a list. It goes with every reading, because what a computer sends depends on it.
pub const CLIENT_FEATURES: [&str; 7] = [
    "email-scope",
    "email-scope-replies",
    "last-read-permissions",
    "incomplete-permissions",
    "permissions-sign",
    "permissions-went-back",
    "permissions-catalog-state",
];
