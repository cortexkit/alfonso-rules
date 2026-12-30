//! The page of one approval: a program or a Fonso on a computer wants to do something, and the person has to allow it.
//!
//! [`Approval`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what the
//! computer said and the time, and says what to do next and what the page shows. Its caller owns the rest.
//!
//! **This page can let a program read files, send mail or run a command with all rights of the person.** So five rules stand
//! above everything else here:
//!
//! 1. **Nothing but a tap of the person on this page allows anything.** No repeat, no start of the app and no answer of a
//!    computer does. A card that is missing, silent or over is never taken for a yes.
//! 2. **What is allowed is what was on the screen.** A tap names the version of the page that it was made on. The tap on a yes
//!    that is a signature names the length and the things, too.
//! 3. **An answer goes out once.** Only a sealed-input answer can repeat, with exactly the same bytes and only until its
//!    original deadline. After a doubt the card is read, and the page shows what counts.
//! 4. **What this version can't show, it can't allow.** Then only the card's own no is offered.
//! 5. **The computer is always named.** Without its name there's no yes, and a card that counts on every computer says so.
//!
//! # How it's used
//!
//! There is one [`Approval`] for the whole life of the app. The caller gives it each [`Event`] with the time, does the
//! [`Action`]s in their order, and shows [`Approval::page`] when it differs from the last one. It waits for the next event at
//! most until [`Approval::wake_at`], and then sends [`Event::Tick`]. When the device has stopped the app for a while, everything
//! that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_approval::{Action, Age, Approval, Came, Event, Names, Now, Opening, State, Tap};
//! use serde_json::{json, value::to_raw_value};
//!
//! let mut now = Now { steady: 0, real: 1_800_000_000_000 };
//! let card = json!({
//!     "elicitationId": "el_1", "kind": "consent", "state": "pending",
//!     "title": "Read the calendar", "prompt": "Lark wants to read the garden calendar.",
//!     "options": [
//!         {"id": "allow_once", "label": "Allow once", "effect": "grant"},
//!         {"id": "deny", "label": "Not now", "effect": "decline"},
//!     ],
//! });
//! let mut approval = Approval::new(now);
//! let actions = approval.handle(Event::Open(Opening {
//!     computer: "studio's id".to_owned(),
//!     id: "el_1".to_owned(),
//!     card: Some(Came {
//!         computer: "studio's id".to_owned(),
//!         card: to_raw_value(&card).unwrap().into(),
//!         age: Age { asked: 0, clock_ahead: None },
//!     }),
//!     names: Names { computer: "studio".to_owned(), ..Names::default() },
//!     own_device: None,
//! }), now);
//! // The page is there at once, and the card is read once more all the same.
//! assert!(matches!(actions[..], [Action::Read(..)]));
//!
//! now.steady += 1_000;
//! let page = approval.page().unwrap();
//! let option = "allow_once".to_owned();
//! let tap = Tap { version: page.version, choices: page.choices, option };
//! let actions = approval.handle(Event::Tap(tap), now);
//! assert!(matches!(actions[..], [Action::Answer { .. }]));
//! assert!(matches!(approval.page().unwrap().state, State::Sending { .. }));
//! ```
//!
//! # The states, and what leads out of each
//!
//! | State | On | Back, or an end |
//! |---|---|---|
//! | `Looking` | the card is there and waits: `Open` | no answer: `Away`; it has ended: `Settled`; there's none: `Gone` |
//! | `Away` | [`Event::LookAgain`]: `Looking` | the card comes by itself: `Open` or `Settled` |
//! | `Open` | a tap: `Sending`, or `Checking` if the person has to be checked first, or `Signing` if the yes is a signature or takes one; the first of two taps: `Open`, armed | it has ended: `Settled`; its time is over: `Over`; it left the list, or an answer to it made no sense: `Looking` |
//! | `Checking` | it's the person, and the card is the same: `Sending` | cancelled, not possible, or the card has changed: `Open`; everything that ends `Open` ends the check, too |
//! | `Signing` | the signature is right: `Sending`, or `AtTheVault` for a card that goes there first | cancelled, not possible, a wrong signature, three minutes, another key or session, or the card has changed: `Open`; everything that ends `Open` ends it, too, and a signature that still comes is thrown away |
//! | `AtTheVault`, under way | the vault has allowed it: `Settled`, or `NotHeard` if nobody could be told | it has allowed nothing: `Open`, or `Looking` after a refusal about the request, or `Settled` if the card has ended meanwhile; the request is over: `Over`; nobody knows: `MayBeAllowed` |
//! | `AtTheVault`, `MayBeAllowed` | the card says that it was allowed: `Settled` | nothing else, because every other end of the card would sound as if nothing was allowed |
//! | `Sending` | recorded, or something else was before: `Settled` | refused or surely not sent: `Open`, or `Looking` if the refusal came without the card; not there, or a Fonso decides: `Gone`; its time is over: `Over`; nobody knows, or no end after 90 seconds: `Unsure` |
//! | `Unsure` | the card is read: `Settled`, or `Open` if it still waits | it can't be read, or isn't kept any more: `NotKnown` |
//! | `NotKnown` | [`Event::LookAgain`]: `Unsure` | the card comes by itself, and has ended: `Settled` |
//! | `Over` | the card is read: `Settled` | it still waits, because its end was moved or the device's clock is wrong: `Open` |
//! | `Unreadable` | a readable card comes: `Open` or `Settled` | |
//! | `Gone` | the card comes, asked for later: `Open` or `Settled` | |
//! | `Settled` | nothing. Only what became of it can still come | a change of settings that is filed again, with a higher round: `Open` |
//!
//! | `GivesWay` | only for a change of settings that was withdrawn: the card that stands for it comes, and the page is about that one | a second without one: `Settled` |
//!
//! A higher round of a change of settings leads to `Open` from every other state, too, and a lower one than that on the page is
//! an old reading. [`Event::Vault`] leads to `AtTheVault` from every state, when a yes to this card is with a vault.
//!
//! A change of settings leads to the newer card that stands for it from every state but `Sending`, see "A newer card takes over".
//!
//! [`Event::Close`] and [`Event::Open`] lead out of each state. An answer that is on its way goes on, and a page that is
//! opened again for the same card meanwhile is `Sending`.
//!
//! # A newer card takes over
//!
//! With each further change of CortexKit's settings, their card is withdrawn, and right behind it comes a new one that names all cards
//! which it stands for (`replaces`). Whoever has the old one open must never approve a list that they haven't seen, and must not
//! be thrown out of the page either. So **the page goes over to the newer card by itself.** That's so only for changed settings. Every
//! other card that takes the place of one is offered, see [`Settled::replaced_by`].
//!
//! **What the caller has to know: the open card can be another one after each call of [`Approval::handle`].**
//! [`Approval::open_card`] and [`Page::id`] say which. What it keeps by the card's id has to follow, and nothing else: what comes for the old
//! card finds nothing, [`Action::EndSign`] has closed its prompt, and an answer to it that is out still has its one end.
//!
//! - **The wait.** After the withdrawal the page stands for a second in [`State::GivesWay`]. If nothing has come by then, the
//!   request was withdrawn. A newer card that comes later still leads over.
//! - **The naming is enough.** When a card names the open one, that was withdrawn, whether or not anybody has heard of it. So a list that
//!   only has the newest card leads there at once, from every state, also when somebody has opened an old alert.
//! - **An answer that is out comes first.** Its end is waited for. If it has counted, the page stays with it. When a card stands for
//!   the answered one all the same, the computer is asked once more, and its word counts.
//! - **The new list is a new page.** It has another [`Version`], so nothing can be tapped for 700 ms, and no tap on the old list
//!   counts. [`Line::Replaced`] says what has happened, but only to somebody who had the old list on the screen.
//! - **The newest one counts,** also when it was answered already. Then the page shows how. Only when that one was withdrawn, too, the page
//!   stays where it is.
//!
//! # Where a yes can leave
//!
//! Only in [`Action::Answer`] and [`Action::ToTheVault`], and only three events lead there:
//!
//! - an [`Event::Tap`] on an option that needs no check, or whose signature was given before and may not have arrived,
//! - [`Checked::Verified`] for the check that such a tap has asked for, as long as nothing has changed since, or
//! - the [`SignEnd::Signature`] that an [`Event::Allow`] or a tap has asked for, as long as nothing has changed since and every
//!   signature is one of the bytes that were made at the tap. Only this one leads to [`Action::ToTheVault`].
//!
//! In all cases the card waits, its time isn't over, no other answer to it is on its way, the page was `Open` for at least
//! 700 ms in the version that the tap names, the option is offered, everything to choose is chosen, and an option that allows
//! much more was tapped twice.
//!
//! # Cards with a text to read first
//!
//! A card can have a text that the computer keeps only while the card waits, such as the mail that would be sent. The page has it
//! in [`Page::text`]: it's opened as soon as the page can be tapped, and [`Action::ShowText`] hands it out once. **A yes is
//! offered from the moment its end was on the screen,** which only the screen can say, with [`Event::TextWasRead`]. The yes then
//! carries the challenge of that opening, once. The no needs nothing of this.
//!
//! The text is dropped when the app goes to the back, the connection ends, the card changes or ends, or a yes has carried the
//! challenge away and the card still waits. Then it's opened anew, and has to be read anew. Only while the device checks the
//! person it stays, because the yes needs its challenge right after.
//!
//! # Cards whose yes is a signature
//!
//! `phone-signed` reads every card first and says which these are. What such a card says comes from what is signed, and none of
//! its other words get to the page: no title, no prompt, no label of an option. Everything about it is in [`Page::signed`], and
//! [`Page::options`] has only the no. **The no depends on nothing:** not on the key, not on a session, not on a vault, as long
//! as no yes is under way.
//!
//! - [`Signed::things`] are the requests of a Fonso. All are on at first, and [`Event::Switch`] changes that.
//! - [`Signed::lengths`] are the lengths that all of them share, and [`Event::Length`] chooses one. The narrowest is chosen at
//!   first, and again when the chosen one goes.
//! - [`Signed::changes`] are the changes of settings in the computer's own words, which nobody signs. They count only when they fit the
//!   signed plan row by row.
//! - [`Signed::yes`] is the one button. Without it, [`Signed::no_yes`] says why.
//!
//! A tap on it makes the bytes, and then the device checks the person once and gives one signature, however much the card asks for.
//! Whether this device may sign
//! there, and with what, is the caller's to find out, see [`SignsFor`]. The page shows it before anybody presses.
//!
//! A card with several signed things says whether its computer takes one signature for all of them. If it doesn't, there's no yes,
//! and [`NoYes::ComputerTooOld`] says so before anybody presses. What the last reading said holds until the next one, also when
//! a reply to an answer brings the card along, because that one never says it.
//!
//! Some yeses go to the Credential Vault before the card may hear of them. The app's own chain brings them there, tries again and
//! judges each answer. The page only shows its state. While the vault is asked, nothing that the card says ends the
//! page, and what the vault has allowed is never shown as anything else.
//!
//! # Media spending cards
//!
//! A card of the Spending Tracker (`reserved:astrocyte`) that asks to spend on generated media is read strictly from its typed
//! `scope` only when the tracker marked it as media: `requesterLabel` is `reserved:astrocyte` and `scope` has a key reading as
//! `spendkind` (case and non-letters ignored) with a string value `"media"` ignoring case. Another spelling of the key or of
//! `"media"` still marks the card, and then fails strict reading, so a misspelled marker can never turn it into an approvable
//! ordinary card. **Only marked cards are strict.** An unmarked spending card is an ordinary request.
//!
//! A marked card fits only with `kind: "consent"`, `target.kind: "spend"`, `spend_kind: "media"`, currency `USD` and use `alfonso`,
//! closed sets of keys on `scope`, `media`, the deciding rule and each allowance (limits may add new keys, kept in
//! [`MediaLimit::extensions`], except folded spellings of known limit keys), whole non-negative amounts (`null` on an optional
//! member counts as present and unreadable), `max_cost_nanos` not below the estimate, a `reason` with exactly the fields that
//! explain it, every rule and limit about this kind of media and this request's own Fonso, project or workspace with matching
//! balances, no parts a media card never draws (including `transientPreview` and an option's `grant`), exactly two options (the
//! `allow_once` grant and the `deny` decline, with a label and without `group` or `detail`), and a deadline that is whole
//! milliseconds within `i64` or absent. Both the page and [`glance`] read this with one function, so they cannot disagree.
//!
//! **When it fits**, [`What::media`] is `Some`, and the page has none of the requester's words for what it is: `title`, `prompt`
//! and `facts` are empty, `Offer::label` is empty on both options, `Page::who` is the Fonso of `agent_id`, and
//! [`Action::Check`] has an empty `question` and `option`. **An app taking this version must have its own sentences for
//! [`Media`] before it does**, because title, prompt and labels are empty then. Those sentences have to tell:
//!
//! - **What is made, by which provider and which model:** `output` (and `kind`), `provider` and `model`, drawn as plain text.
//! - **The estimate and what is set aside:** `estimate_nanos` and [`Media::reservation_nanos`], exact to the nanodollar (never
//!   rounded away). When more than the estimate is set aside, say that it is only the amount held and that the provider may
//!   charge more than it: it is not a spending cap. When nothing above the estimate is set aside, the cost is fixed and needs
//!   no such warning.
//! - **Why it asks:** [`Media::reason`] and, for `rule_ask` and `allowance`, the deciding [`Media::rule`].
//! - **Which allowances and limits it would cross:** every one in [`Media::allowances`] then [`Media::limits`], with whom each
//!   belongs to, its amount and period and what was left ([`MediaRule::left_nanos`]). Name people, projects and workspaces by
//!   the app's own display names and never show a raw id (a `sign_in` id never at all, and an unknown name gets a neutral word
//!   such as "A Fonso", "A project", "A sign-in" or "Everyone").
//! - **Who asks and where:** the Fonso by `agent_id` (from the app's names) and any `project_id`, beside `Page::place` and `target`.
//! - **That the yes is once:** the `allow_once` grant allows this one media request only and `deny` declines it; the app names
//!   both choices in its own words (such as "Approve once" and "Decline"). The text of the system's check is the app's, too.
//!
//! **When a marked card doesn't fit**, `What::media` is `None`, its served words stay in `What`, `Page::only_decline` is
//! `Some(OnlyDecline::NotReadable)` and `Page::options` has only its own safe decline: `deny` as an ordinary decline with no
//! `grant` behind it, when no other option shares its id and no other ordinary decline option exists, with its served label.
//! Without such a decline `Page::options` is empty and `State::Open` has `without: Some(Without::Elsewhere)`: the app says the
//! request can't be answered here. In a list such a card has [`GlanceLine::Unreadable`].
//!
//! An unmarked spending card is an ordinary card on the page, and [`What::spending`] says for whom it is. In the list it gives [`GlanceLine::Spending`] when `spend_kind` is
//! `"limit"` or absent and its own question ([`GlanceLine::Question`]) for another `spend_kind` word.
//!
//! # Choices that count on several computers
//!
//! An ordinary card can have a choice such as "Always allow emails to anna@example.com". A signed permission stands behind it, or
//! behind the ticks of a section such as "Which Fonsos may use it?".
//!
//! - **On such an option stand the words of its permission:** [`Signs::choice`] in [`Offer::signs`], one sentence for each row, and
//!   small below them the computers by name. Its [`Offer::label`] is empty.
//! - **What the ticks allow is in [`Page::ticks_allow`].** The computer is asked for it 300 ms after the last tick, and until its
//!   answer is there no yes can be tapped.
//! - **A yes that signs something for ticks waits until the last row of it was on the screen,** see [`Signs::rows`]. Up to six rows stand on
//!   the page below the ticks, and more on a sheet that the button opens. [`Offer::waits_for_the_end`] says when that's all that is
//!   missing. The words on the option itself lie under the finger, so with up to six of them and no ticks nothing has to be read.
//! - A choice that can't be signed now has a [`Pale`] reason. It's never answered in another way, and all others can be tapped.
//!
//! A tap on it is an [`Event::Tap`] like every other. What follows is an [`Action::Sign`] in place of a check, and the signature goes out
//! with the answer. When nobody knows whether it has arrived, and the card still waits, the next tap on the same yes sends the same
//! signature again, without another prompt: the computer takes that as the same answer, and another signature as a contradiction.
//!
//! **For a single everyday permission a tap can be enough.** Then [`Offer::needs_check`] is false, and an [`Action::SignByTap`] has it signed
//! with the device's second key, which asks nobody. As long as nobody has introduced that key, [`Offer::then_a_tap_is_enough`] says that
//! this finger will be the last one: it signs the introduction, [`Action::Introduce`] brings that to the computer, and with
//! [`Introduced::Taken`] the second key signs the permission and the answer leaves. If that comes to nothing, nothing was allowed, and
//! [`SignedLine::TapNotSetUp`] says so. All the time the page is in [`State::Signing`].
//!
//! # Changed settings and this phone's key
//!
//! A computer asks its owner once whether this phone may approve there. Until then, and after a no, an answer from it looks as if it had
//! failed. So the page of changed settings, and no other, says it before anybody answers: [`Page::key_note`]. While the computer still has to
//! ask, the answer is kept there and the buttons stay. When this phone isn't accepted, nothing is offered, a prompt is closed, and
//! an answer that still waits to leave stays here. [`Approval::needs_standing`] says when the page needs to know it, and [`Event::Standing`] tells it.
//! A change of the note is a new version of the page, so a tap on the old one does nothing.
//!
//! # What the caller has to do
//!
//! - **Send [`client_features`] with every call about approvals,** also with the list and its watch. Use the same [`Draws`] as the controller.
//! - **Pass on every notice of `consent.watch_pending` that is about a card,** as [`Event::Came`], also about one that has been
//!   answered, has run out or was taken back. Only these say later what became of a thing that was allowed. A notice that
//!   only removes a card, or wants the list read anew, needs nothing here but the list.
//! - **Say the whole list with [`Event::Listed`]** after opening a page and whenever it has changed.
//! - **Give each reading and each answer exactly one end,** and each check one, unless [`Action::EndCheck`] has closed it.
//!   There's no time after which an answer without an end counts as not sent.
//! - **Never send an answer twice by itself.**
//! - **Send [`Event::LookAgain`]** when the computer is there again and when the app comes to the front.
//! - **Say with [`Event::InFront`] and [`Event::ConnectionEnded`]** when the app goes to the back and comes again, and when the
//!   connection to the open card's computer ends. The prompt for a check doesn't count as going to the back.
//! - **Give each [`Action::OpenText`] one end,** and never write down what comes of it.
//! - **Keep the sessions during a check.** The system prompt can take the app out of the front.
//! - **Answer [`Approval::signs_for`]** with [`Event::Signing`] whenever it changes, and whenever the answer does: another key,
//!   another session, another clock of the computer that checks the signature. What was said before doesn't count for a card
//!   that needs another computer, and it's forgotten when the card has ended.
//! - **Have the device make the second key** when [`Approval::could_take_a_tap`] says that it would be of use, and say with
//!   [`Signing::second`](SecondKey) how it stands.
//! - **Give each [`Action::Sign`] one end,** unless [`Action::EndSign`] has closed it. Keep the sessions meanwhile.
//! - **Give each [`Action::ToTheVault`] to the chain, and its reply back** with [`Event::Handed`]. Then pass on every state of the
//!   chain with [`Event::Vault`], also for a card that isn't open. The states that it has from before the app's start come
//!   before the first card is opened. Until then the page offers a no, because it knows of no doubt.
//! - **Ask [`Approval::may_leave`] and look at [`Action::Answer`]'s `until` right before the bytes go,** and end an answer behind a check with
//!   [`Answered::NotSent`] when the device was locked meanwhile.
//! - **Store nothing of it and write nothing of it into a log.** Cards, pages and calls hold private words, and their `Debug`
//!   shows them. Only signatures and the bytes to sign aren't in any `Debug`, because together they are a permission.
//!   [`Approval::unknown`] and [`Action::Note`] are made for the record.
//!
//! # What the screen has to do
//!
//! The machine can't see the screen. These rules are the app's, and a yes isn't safe without them:
//!
//! - **No yes before the end of what it allows was on the screen,** on every card, ordinary or signed. Somebody who can press "Allow"
//!   below the first lines of a command allows the rest of it unseen. It doesn't matter whether the buttons stand at the end of
//!   the page or keep still at its foot and wait. What belongs to it: the whole question, the target, and every fact, also one that
//!   is folded up at first. On a readable media card that is every sentence built from [`Media`] facts. What the requester only
//!   says about itself can stand behind the button.
//! - **The no is there from the beginning,** without scrolling and without waiting.
//! - **Say [`Event::Folded`] when the options that allow much more are folded away.** Folding them is a way of not wanting them.
//! - **When something else is asked under the same id, it has to be seen anew.** A new time or a new name of a Fonso isn't something else.
//! - **No tap through the window of another app,** and none on a button that has just moved to where the finger is. The 700 ms after each new
//!   [`Version`] are only for what this crate changes.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `raw`, `card`, `picks`, `programs` and `hidden` read a card, `media` reads marked
//! media spending cards for both page and list, `offer` decides what can be
//! tapped, `reply` knows what the computer's answers mean, and `calls` writes what goes to it. `open` has the rules of the
//! open card, `newer` knows which card stands for it by now, `show` makes the page of it, and `machine` joins them. `limits` has every span of time, and `time` tells when a
//! card is over.
//!
//! `lasting` has the choices on an ordinary card that take a signature: what stands behind the ticks, what a yes signs, and its way
//! from the tap to the answer.
//!
//! For a yes that is a signature, `signed` has what the page shows, `changes` the words for changed settings, `signing` what goes in and out, and `vault` the states of
//! the chain. `own` remembers what the person has chosen, and `yes` has the rules from the tap to the signature.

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

mod authors;
mod calls;
mod card;
mod changes;
mod events;
mod folders;
mod glance;
pub mod hidden;
mod lasting;
mod limits;
mod lookalikes;
mod machine;
mod media;
mod newer;
mod offer;
mod open;
mod own;
mod page;
mod path;
mod picks;
mod programs;
pub mod raw;
mod reply;
mod seal;
mod served;
mod show;
mod signed;
mod signing;
mod text;
mod time;
mod transfer;
mod turn;
pub use transfer::{TransferAttempt, TransferRestoreError};
pub mod unseen;
mod vault;
mod yes;

/// How this phone's key stands at a computer, and what the page of changed settings says about it.
pub use approval_standing::{Note as KeyNote, Standing};
pub use authors::{Author, ChangedBy, NoDoes};
pub use calls::{CLIENT_FEATURES, Draws, client_features};
pub use changes::{ChangeRow, ChangeWords, ChangedSettings, changed_settings};
pub use events::{
    Action, Age, AnswerId, Answered, AppProof, Call, Came, Check, CheckAbout, CheckId, Checked,
    Event, Listed, Millis, Names, Note, Now, Opening, ReadId, Reading, Tap, VaultName,
};
pub use folders::{ChosenFolder, FolderChoice};
pub use glance::{Glance, GlanceAsker, GlanceLine, SecretGlance, glance};
pub use lasting::{ForGood, Pale, Rows, RowsId, Signs, TicksAllow};
/// The review of an installation has the same rules, and mustn't differ in any of these.
pub use limits::{
    NEW as NEW_BUTTONS_WAIT, ROWS_ON_THE_CARD, SIGNING as SIGNATURE_WAITS_FOR,
    TICKED as TICKS_REST_FOR, VERIFIED as CHECK_COUNTS_FOR,
};
pub use machine::Approval;
pub use media::{Media, MediaKind, MediaLimit, MediaReason, MediaRule};
pub use page::{
    At, AtVault, By, CardText, Change, ChoicesVersion, Choosing, Command, CommandParts, Comparison,
    Difference, DryRun, End, Ending, Fact, Field, FieldState, Fonso, Gone, Kind, Labeled, Line,
    NoCheck, Offer, OnlyDecline, Outcome, Page, Place, Settled, Silence, Source, SpendingFor,
    State, Target, Tool, Version, What, Who, Without,
};
pub use path::{PathStep, is_plain_to_see, one_line, path_steps};
/// The facts of a signed card, the lengths and the keys are its types.
pub use phone_signed;
pub use picks::{Section, Thing, Ticked};
pub use programs::{Programs, ProgramsAre, Worktrees};
pub use seal::{Sealed, ToSeal};
pub use served::{GlanceReading, PageReading, Served};
pub use signed::{
    NoYes, NotHere, SaysItself, Signed, SignedLine, StaysOff, Switch, VaultPlace, Yes,
};
pub use signing::{
    Allow, Handed, Introduce, Introduced, SecondKey, Sign, SignByTap, SignEnd, SignId, SignWords,
    Signer, Signing, SigningHere, SignsFor, ToTheVault,
};
pub use text::{OpenedText, TextEnd, TextId, TextIs, ToRead};
/// How a row in a list of things to choose is ticked.
pub use tick_list::Mark;
pub use unseen::{Paragraph, Part, line, paragraphs};
pub use vault::{LeftOut, VaultNews, VaultStage};
