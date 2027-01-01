//! Installing packages from the phone: the review, the yes, and what became of it.
//!
//! A person taps a package in the catalog. A computer looks what comes with it and what all of that may do, and makes a review. The
//! phone shows it whole, and with one yes it's installed on all computers of the person.
//!
//! [`Install`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what the computers
//! said and the time, and says what to do next and what the sheet shows. Its caller owns the rest.
//!
//! **Six rules stand above everything else here:**
//!
//! 1. **Nothing is installed that wasn't on the page, whole and in exactly this form, when the person said yes.** A yes names the
//!    number and the digest that were on the screen, and the version of the page and of what was chosen.
//! 2. **What this version can't show, it can't install.** Everything strange in a review is kept with its place, the rest is shown, and
//!    there's no yes.
//! 3. **One yes is one request.** It's written down before it leaves. After a lost answer the computer is asked what became of it, and
//!    only when it has never heard of it can the person send the same one again, with a new yes.
//! 4. **"Installed" is only said when a computer has said it.**
//! 5. **An answer belongs to one review and one visit.** What was asked for before the sheet was closed, or about an earlier review,
//!    never gets to another one.
//! 6. **Nothing leaves without the signature that its ticks need.** "Which Fonsos may use Mail?" can allow something for good on all
//!    computers. What that is comes from the bytes that are signed, its last row was on the screen before a yes counts, and Android asks the
//!    person once for all of it.
//!
//! # How it's used
//!
//! There is one [`Install`] for the whole life of the app. It begins with the records that the store has kept. The caller gives it each
//! [`Event`] with the time, does the [`Action`]s in their order, and shows [`Install::page`] when it differs from the last one. It waits
//! for the next event at most until [`Install::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while,
//! everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_install::{Action, Asked, ComputerName, Event, Install, Now, PackageKind, State, What};
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000, lasting: 1_800_000_000_000 };
//! let (mut install, _) = Install::start(Vec::new(), now);
//! let studio = ComputerName { id: "studio's id".into(), name: "studio".into() };
//! install.handle(Event::Computers(vec![studio]), now);
//! install.handle(Event::Connected("studio's id".into(), true), now);
//!
//! let actions = install.handle(Event::Open(Asked {
//!     computer: "studio's id".into(),
//!     what: What::Add,
//!     kind: PackageKind::Skill,
//!     name: "@example/hello-skill".into(),
//!     version: "1.0.0".into(),
//!     content: None,
//!     title: Some("Hello".into()),
//! }), now);
//! // The sheet is there at once, and nothing is installed by opening it.
//! let [Action::Ask { call, .. }] = &actions[..] else {
//!     panic!("it asks for a review");
//! };
//! assert_eq!(call.operation, "catalog.review_prepare");
//! assert_eq!(install.page().unwrap().state, State::Checking);
//! ```
//!
//! # The states, and what leads out of each
//!
//! | State | Leads to | By |
//! |---|---|---|
//! | `Checking` | `Reviewing` | the review comes |
//! | | `Failed` | a refusal, no answer, something that isn't a review |
//! | `Reviewing` | `Saving` | [`Event::Yes`], and only when [`Page::can_say_yes`] |
//! | | `Signing` | the same, when what is ticked needs a signature |
//! | | `Checking` | [`Event::CheckAgain`]; another review has taken its place |
//! | | `Failed` | a program or a comparison doesn't fit to it |
//! | `Signing` | `Saving` | the signature is there |
//! | | `Reviewing` | the person cancels, this phone can't, or what they were signing has changed |
//! | | `Checking` | the review runs out meanwhile, and the signature isn't used |
//! | `Failed` | `Checking` | [`Event::CheckAgain`]; by itself if there was no answer and the computer is there again |
//! | `Saving` | `Saved` | the computer says that it's done |
//! | | `Refused` | the computer says no |
//! | | `Reviewing` | it surely never left; the review has changed, and the new one is there; or the computer has other permissions behind the ticks |
//! | | `NoReply` | nobody knows |
//! | `NoReply` | `Saved`, `Refused`, `NeverArrived` | the computer is asked, by itself or by [`Event::CheckAgain`] |
//! | `NeverArrived` | `Checking`, and then `Reviewing` with what was chosen | [`Event::CheckAgain`] reads the same review again |
//! | `Refused`, `NotSent` | `Checking` | [`Event::CheckAgain`] |
//!
//! `NeverArrived` holds for the moment when the computer was asked. So it's asked again with each new session and each opening of the
//! sheet, because a request can still have been on its way then.
//!
//! [`Event::Close`] leads out of each. A request that is under way goes on, and [`Install::under_way`] tells the page of its package
//! about it, also after a new start of the app. A sheet that is opened for the same package meanwhile shows that request.
//!
//! # Where an installation can leave
//!
//! Only in [`Action::Apply`], and only two events lead there: [`Event::Kept`] for the record that an [`Event::Yes`] has made, or the
//! [`Event::Signed`] behind it, and an [`Event::Yes`] to a review that was brought back after [`State::NeverArrived`]. In both cases the page was
//! [`State::Reviewing`] for at least 700 ms in the version that the yes names, with nothing in [`Page::no_yes`], and the review hasn't run
//! out.
//!
//! # What ticks allow for good
//!
//! 300 ms after the last tick the computer is asked, and [`Page::ticks_allow`] says how that stands. Only the answer for exactly the ticks
//! on the page counts, and until it's there no yes does. The yes then leads to [`Action::Sign`]. With the signature the record is written,
//! **with the signed permissions sealed beside it**, so the same request has the same bytes for ever, also after a new start of the app.
//! When it goes once more, nobody is asked for a finger again. If the seal is broken by then, the computer is still asked what became of
//! the request, but it never goes again: another try begins with a new review.
//!
//! If the storage can't write that record, the person has given their finger for nothing. The page says that it wasn't stored, as for each
//! other request, the signature is forgotten, and a new yes asks anew.
//!
//! # What the caller has to do
//!
//! - **Give each [`Action::Ask`], each [`Action::Sign`] and each [`Action::Apply`] exactly one end.** Only a
//!   signature for which [`Action::EndSign`] has come needs none.
//! - **Say with [`Event::Signing`]** what this phone signs with at each computer, and its own names.
//! - **Say with [`Event::RowsWereRead`]** when the last one of the [`Page::rows`] was on the screen, however few there are and also when all
//!   were in sight at once.
//! - **Send [`Action::Apply`] once and never again by itself,** and allow the computer five minutes for its answer: it asks who is there
//!   first, and this phone shows that question while the request is out.
//! - **Say with [`Event::Connected`]** when a session begins and ends. After a lost answer the computers are asked then, and what an older
//!   version of a computer didn't understand is tried again.
//! - **Give the lists of installed packages** with [`Event::Installed`], with the moment when each was asked for.
//! - **Write no page and no text into a log.** The numbers of calls and the places of [`Review::flaws`] are fine there.
//! - The screen has rules of its own: windows of other apps over the page, and buttons that have just moved. The machine can't see
//!   either.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `reading` is the strict reader. `review`, `flow`, `plugin`, `used` and `choices` have
//! what stands in a review, and `fits` looks whether its parts fit together. `differences` compares two of them. `texts` has the program
//! of a flow and the comparison of files. `ticks` has what the ticks allow for good, and the check for it. `refusal` and `outcome` know what the computers' words mean, and `calls` writes what goes to
//! them. `request` is a yes on its way, `sheet` the open page, and `machine` joins them. `limits` has every span and every size.

mod calls;
pub mod catalog;
mod changelog;
mod choices;
mod differences;
mod digests;
mod events;
mod fits;
mod flow;
mod growth;
mod limits;
mod machine;
mod outcome;
mod page;
mod plugin;
mod reading;
mod refusal;
mod request;
mod review;
mod sheet;
mod texts;
mod ticks;
mod turn;
mod used;

pub use changelog::{Changelog, ChangelogEntry};
pub use choices::{Choice, ChoiceKind, Choices};
pub use differences::{Aspect, Difference};
pub use events::{
    Action, Age, ApplyId, AskId, Asked, Call, ComputerName, Ended, Event, Here, Installed,
    InstalledPackage, Millis, Now, RecordText, Reply, SignId, SignedBytes, TextId, What, Yes,
};
pub use flow::{AccessChange, Changed, Flow, FlowUpdate, Row, Source};
pub use growth::{AccessOperation, More, Recipient, TemplateSays};
pub use limits::SIGNED_ROOM;
pub use machine::{Install, UnderWay};
pub use page::{
    AccessBox, Changes, ChoicesVersion, Choosing, Computer, End, Failure, FlowUpdateWhy, Line,
    NoYes, NotSent, Page, Permissions, Saved, State, TextOf, TextPage, TextState, Version,
};
/// What the ticks allow, and all that a signature needs. An approval card has the same.
pub use phone_approval::{
    ForGood, NoCheck, NotHere, Pale, Rows, RowsId, SignEnd, SignedLine, Signer, SigningHere,
    TicksAllow, phone_signed,
};
/// The pieces of a text on the page: words, and the codes of characters that nobody can see.
pub use phone_approval::{Paragraph, Part};
pub use plugin::{
    Action as PluginAction, Mark, Need, Plugin, PluginRow, PluginUpdate, Risk, Scope, ScopeRow,
    Service, Tools,
};
pub use reading::{Flaw, Wrong};
pub use refusal::Refusal;
pub use review::{
    Archive, Content, Files, From, NOT_ON_THE_PAGE, NeededBy, NotChecked, Package, PackageKind,
    Proposal, Prose, Review, Section, SignIn, Status, Subject, Update,
};
pub use texts::{Comparison, FileChange, FileState, Text, TextContent};
pub use used::{UsedBy, User};
