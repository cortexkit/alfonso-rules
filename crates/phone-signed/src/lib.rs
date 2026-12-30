//! Approvals that are answered with a signature.
//!
//! For an ordinary approval the computer believes the phone's word. For these it doesn't: the phone signs exactly what is
//! allowed, and whoever guards the thing, for example the vault, checks the signature. This crate reads such a card, says as
//! facts what it asks for, makes the bytes to sign, and makes the answer from the signature.
//!
//! It has no state, clock, connection, thread or file. It never signs: the key lies in Android's secure hardware, and each
//! signature takes a check of the person. **So a card takes one signature, however much it asks for.**
//!
//! **The person signs what they have read.** Three rules follow from it:
//!
//! 1. The facts and the bytes come from the same reading of the same card. [`SignedCard`] holds both, and nothing can change
//!    it afterwards.
//! 2. Data that has only one form, such as an id, a version or a time, is compared with the bytes wherever it stands on the card a
//!    second time. A difference leaves only the no. **Words for people are never compared:** another version of the computer makes
//!    other words for the same bytes. The page has none of them, and only takes names from there, each by the id beside it.
//! 3. What isn't known, can't be seen, contradicts itself or is too much leaves only the no, and [`SignedCard::only_no`]
//!    says why. The no is always there, and carries no signature. Where the person allows several requests one by one, that
//!    holds for each by itself: the bad one stays on the page with its reason, and the others can be allowed.
//!
//! # What is signed, and where the facts come from
//!
//! | Card | Choices | What is signed | Where the facts come from |
//! |---|---|---|---|
//! | `grant` with one permission | `approve` | the digest of the permission's record, which holds the digest of its rows | the record and the rows |
//! | `grant` with a choice of how long | an hour, until revoked, the same with workers | the same, for the one that's chosen | the same, for all of them |
//! | | an hour from the signature | the digest of a record that is made at the yes | the rows of the lasting one that it's made from |
//! | | once, for a day | an envelope over the digest of the vault's request | the rows, which have to say the same as the request |
//! | `grant` with several permissions | `approve` | a list of the digests of all records | the records and the rows |
//! | `config_plan`, settings | `approve` | a statement with the plan's digest, revision and round | **the card itself,** see below |
//! | `flow_install` with permissions | the card's own yes | one permission by itself, or a list of the digests of all records | the records and the rows |
//! | `flow_install` with statements | the card's own yes | one envelope over the digests of all statements | the statements |
//! | `flow_install` with both | the card's own yes | a list of the digests of the envelope and of all records | both |
//! | `secret_use` | the lengths that all requests offer which are switched on | one envelope over the digests of these | the statements |
//! | `vault_access` | `allow` | an envelope of its own sort over the digest of the statement | the statement |
//!
//! An ordinary card, of the kind `consent`, isn't signed. But an option on it, or a tick in one of its sections, can have a
//! permission behind it that is, and a choice that has one is never answered without its signature:
//!
//! | Where it stands | What is signed | Where the words come from |
//! |---|---|---|
//! | on the option: [`choice_grants`] | its record | the record and the rows |
//! | in the answer of `consent.picked_grants` for the ticks: [`section_grants`] | their records | the same |
//!
//! [`sign_choice`] takes those of the option and of the ticks together: one permission by itself, or a list of the digests of all.
//!
//! For a single everyday permission a tap can be enough. Then [`sign_by_tap`] makes the bytes for the phone's second key, which asks nobody and
//! which the first one has introduced with an [`Introduction`].
//!
//! The review of an installation can have such sections, too. There's no card then: [`Promise`] reads what a section says that its
//! ticks can allow, [`review_grants`] the answer of `catalog.review_picked_grants`, [`sign_confirmations`] makes the same bytes, and
//! what goes back with the yes are the [`ToPublish::containers`].
//!
//! In the list of the permissions there's no card at all. A computer prepares what the person has pressed on:
//!
//! | Press | What is signed | Where the words come from |
//! |---|---|---|
//! | "Confirm…" on permissions that wait: [`confirmations`] | a new record for each, or a list of the digests of all | the new records and their rows |
//! | "Allow again…" on a refusal of several computers: [`lift`] | the record of the lift, always by itself | the refusals that it names, by their digests |
//!
//! [`RecordsToSign::publish`] then makes the call that brings the records with their signature to a computer.
//!
//! # Which way a yes goes
//!
//! The kind of a statement and its `"mode"` decide that and which of the phone's two fingerprints the envelope names, in one
//! function of the module `statement`. The caller hands in both, see [`SignsAs`], and can't mix them up.
//!
//! | Statement | Fingerprint | Goes to | The card's own yes has |
//! |---|---|---|---|
//! | `ck-secret-use-statement/v1` to `v3`, `ck-secret-local-use-statement/v1` | pairing | the vault, then the card | the envelope |
//! | `ck-secret-use-statement/v4`, `ck-secret-local-use-statement/v2` | approval key | the card | the envelope and the signature |
//! | `ck-secret-flow-statement/v1` to `v3`, `ck-secret-flow-credential-statement/v1`, `ck-secret-flow-connect-statement/v1` | pairing | the vault, then the card | the envelope |
//! | `ck-secret-flow-credential-statement/v2`, `ck-secret-flow-connect-statement/v2` | approval key | the vault, then the card | nothing of it, only the list with its signature if there are permissions beside it |
//! | `ck-vault-access-statement/v1` | pairing | the vault, then the card | nothing of it |
//!
//! [`SignedCard::vault_first`] says it before anything is signed, and [`ToSign::for_the_vault`] gives both calls as finished
//! texts.
//!
//! # What only looks signed
//!
//! Four things look signed and aren't:
//!
//! - **The plan of a change of settings.** Only its digest is signed, and the phone can't work that out, because the digest
//!   covers things that never leave the computer. So every member of the plan is in the facts, or there's only the no.
//! - **Names.** Only ids are signed. A name is only believed alone if this phone knows it by itself, from [`Place`]. Otherwise
//!   [`Named::needs_id`] says that the page must show the id, and the sentences have it behind the name: "Cedar ‹agent_12› may …".
//!   That's also so when a name holds the beginning of another thing's id: somebody can call their computer
//!   "Unknown computer ‹deadbeef›".
//! - **Who asks.** The card says it, and Approvals has checked it. A permission by itself may only come from the service that
//!   guards the thing, so the crate compares the two and leaves only the no if they differ.
//! - **An automation's description, program and title.** What is signed names the automation by id, version and code, and
//!   nothing else on its card is signed. The page must not mix the two.
//!
//! # How it's used
//!
//! ```
//! use phone_signed::{
//!     ApprovalKey, CantSign, Clock, Now, OnlyNo, Place, Reading, SignsAs, ThisComputer, read,
//! };
//! use serde_json::{json, value::to_raw_value};
//!
//! let card = to_raw_value(&json!({
//!     "elicitationId": "el_1", "kind": "config_plan", "createdAtMs": 1_000, "expiresAtMs": 301_000,
//!     "configPlan": {
//!         "plan_digest": "sha256:ab", "base_revision": "42",
//!         "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
//!         "changes": [{
//!             "module_id": "lamp", "path": "/brightness", "old": 1, "new": 4,
//!             "old_source": "default", "new_source": "user", "apply": "live",
//!         }],
//!         "other_sections": {"not_shown": ["files"]},
//!     },
//!     "options": [
//!         {"id": "approve", "label": "Approve", "effect": "choose"},
//!         {"id": "decline", "label": "Decline", "effect": "decline"},
//!     ],
//! })).unwrap();
//! let place = Place { this_computer: ThisComputer::NotKnown, this_vault: None, own_names: Vec::new(), own_fonsos: Vec::new() };
//! let Reading::Here(card) = read(&card, &place) else { panic!("it's one of ours") };
//!
//! // The computer says itself that something is missing here. So there's nothing to say yes to, and still a no.
//! assert_eq!(card.only_no(), [OnlyNo::MoreThanShown]);
//! assert_eq!(card.choices().count(), 0);
//! assert_eq!(card.decline().unwrap()["choiceId"], "decline");
//!
//! let key = ApprovalKey::new(&"ab".repeat(32)).unwrap();
//! let now = Now { ms: 2_000, by: Clock::Computer };
//! let by = SignsAs { key: &key, pairing: None, session: None };
//! assert_eq!(card.prepare("approve", by, now).unwrap_err(), CantSign::NotOffered);
//! ```
//!
//! For a card that can be allowed, [`SignedCard::prepare`] gives a [`ToSign`] with the bytes to sign, and
//! [`ToSign::answer`] or [`ToSign::for_the_vault`] takes the signature.
//!
//! A Fonso can ask for several things on one card. [`SignedCard::switched`] gives the same card with only some of them on:
//! what can be chosen, until when, and what would be signed is then about these.
//!
//! # What the caller has to do
//!
//! - **Look whether the card still waits.** This crate reads a card that has ended like any other.
//! - **Offer no yes on a card that [signs a list](SignedCard::signs_a_list) if its computer doesn't
//!   [take one](SignedCard::takes_a_list).** There's no other form for it.
//! - **Make the bytes before the check of the person,** from the card on the screen, and throw everything away when the check is
//!   cancelled or the card changes in between.
//! - **Know which paired computer a vault belongs to.** A statement names it by an id that is made from its public key.
//! - **Add `clientFeatures` to an answer that goes only to the card** and nothing else. Approvals refuses any other member beside a signed permission,
//!   `userPresence` too.
//! - **Show everything in the facts before offering a yes,** and the reach of each choice. A choice marked
//!   [`Reach::OnlyVault`] doesn't count on the listed computers.
//! - **Declare [`SIGNED_CARD_FEATURES`] only once the page shows what they mean.** Show sign-in on each row or request that
//!   signs in. Distinguish [`Lasts::HourFromNow`] from [`Lasts::Hour`], which already has a fixed end.
//! - **Sign a choice of an ordinary card only for the very ticks that its rows were read for,** and only when all rows and
//!   computers were on the screen.
//! - **Store nothing of it and write nothing of it into a log.**
//!
//! # The way through the crate
//!
//! `json` reads without losing anything, and `hidden` finds what can't be seen. `card` has what all cards share, `entry`
//! reads one permission with the owner's libraries, and `statement` has what the vault's statements have in common. `grant`,
//! `settings`, `install`, `requests` and `access` each read one kind of card, and `choice` what stands behind the choices of an
//! ordinary one. `everyday` says for which of those a tap can be enough, and `second_key` introduces the key for that. `vault` has the request behind "once" and "for
//! a day" on the card of a permission, `delete` has the only signature that isn't about a permission or a card, `prepared` has what is
//! signed from the list of the permissions, `plugin` what is signed when a plugin is turned on, `time` says until when, and `sign`
//! makes bytes and answers. `checks` is the only place that knows how one signature covers several things.

// A panic here ends the whole app on an iPhone. A card that can't be read only leaves the no.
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

mod access;
mod card;
mod checks;
mod choice;
mod delete;
mod entry;
mod everyday;
mod grant;
mod hidden;
mod hour;
mod install;
mod json;
mod keys;
mod permission;
mod plugin;
mod prepared;
mod requests;
mod review;
mod second_key;
mod settings;
mod sign;
mod statement;
mod time;
mod transfer;
mod value;
mod vault;

pub use access::{VaultAccess, VaultChange, VaultEntries, VaultGrant, VaultRight, Who};
pub use card::{
    Choice, Facts, Lasts, Needs, NotHere, NothingOn, OnlyNo, OwnFonso, OwnName, Place, Reach,
    Reading, SignedCard, ThisComputer, VaultFirst, read,
};
pub use checks::{MAX_PICKED, MAX_THINGS};
pub use choice::{ChoiceGrant, PermissionLine, SectionGrant, choice_grants, section_grants};
pub use delete::{DeleteStatement, DeleteToSign, SyncedVersion};
pub use hidden::is_hidden;
pub use install::{Install, InstallPermission, InstallRequest, InstallWants, RunsOn};
pub use keys::{ApprovalKey, Pairing, PublicKey, Session};
pub use permission::{
    Ability, Automation, Computer, Decision, Destination, Effect, Holder, Named, Permission,
    Record, Resource, ResourceKind, Row, Rule, Subject, SubjectKind, VaultRequest,
};
pub use plugin::{PluginAccess, ToolRule, ToolTarget, plugin_access, tool_rule};
pub use prepared::{
    HistoryNames, Lift, PressedRecord, RecordsToSign, RefusedRow, ToPublish, confirmations,
    history_names, history_names_of_all, lift, sign_confirmations,
};
pub use requests::{Asker, Part, Request, SecretUse, Undoable, Use, Vault, Wants};
pub use review::{Promise, ReviewGrants, ReviewTicks, containers_size, review_grants};
pub use second_key::Introduction;
pub use settings::{
    Applies, Change, Entry, File, FileOperation, FileScope, FileState, Launch, ModuleEffect,
    ModuleStart, Policy, ProgramChange, ProgramFile, ReplacesUnreadable, RollbackProgram,
    SafetyLevel, SafetyLevelChange, Settings, Source, TakesEffect, Transition,
};
pub use sign::{
    CantSign, ForTheVault, NoAnswer, SignsAs, ToSign, choice_timing, sign_by_tap, sign_choice,
};
pub use statement::VaultCall;
pub use time::{Clock, Now, TimeState, Timing};
pub use transfer::{
    RecoveryTransfer, TransferEnd, TransferNames, TransferState, is_recovery_transfer,
};
pub use value::{Compared, Value};

/// Additional features this reader understands for signed cards. Add them to the app's `clientFeatures` only once
/// the page shows sign-in for each relevant row or request and shows when an hour starts and where it counts.
pub const SIGNED_CARD_FEATURES: &[&str] = &["secret-hour", "grant-hour", "secret-sign-in"];
