//! The card of a program that wants into the vault itself: a plugin that introduces itself, or one more thing for a program
//! that the vault knows already.
//!
//! It has one statement, one signature and nothing to choose. **The statement signs no length.** What it gives lasts until
//! somebody revokes it, and that's a fact about the vault and not one of the card.

use cingulate_statements::{
    AccessChange as Change, AccessGrant as Grant, Body, Selector, Statement,
};

use crate::{
    card::{Choice, Expected, Facts, Frame, Offer, OnlyNo, Reach, Reading, What},
    hidden::visible,
    json::{Json, Members},
    statement::{PART, ends_at_ms, hides_something, unreadable, vault},
};

/// Whether an entry of the vault may be read, or only be seen in its list.
pub use cingulate_statements::Operation as VaultRight;

const BODY: &str = "vaultAccess";
const YES: &str = "allow";
/// Before the name of a plugin, and before that of a module.
const PLUGIN: &str = "enrolled:";
const MODULE: &str = "reserved:";

/// What a program would get. All of it is signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultAccess {
    /// The vault's id for the request.
    pub request_id: String,
    /// The vault: `fed-computer:` and 32 digits, which isn't a machine id. `None` if the vault doesn't know its own id. Then
    /// it's the one of the computer that has sent the card, and the page names no computer.
    pub vault: Option<String>,
    /// Who gets in.
    pub who: Who,
    /// What a yes does.
    pub change: VaultChange,
    /// The digest of the change that the vault would make, 64 hex digits. It isn't meant for people.
    pub change_digest: String,
    /// When the request was made, by the clock of the vault's computer.
    pub made_at_ms: i64,
    /// When it ends, by the same clock.
    pub ends_at_ms: i64,
}

/// Who gets into the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// A plugin with this name. Anybody can write one.
    Plugin(String),
    /// A part of the computer's own software.
    Module(String),
}

/// What a yes does at the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultChange {
    /// The vault takes the plugin in. Its name is in [`VaultAccess::who`].
    TakesIn {
        /// The name that it has asked for. It can differ from the one that it gets.
        asked_name: String,
        /// A label for people that the plugin has chosen itself.
        label: Option<String>,
        /// What it may use at once. It can be nothing. Never shortened.
        gets: Vec<VaultGrant>,
    },
    /// It may use one thing more.
    Gives(VaultGrant),
}

/// One thing that a program may do with the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultGrant {
    /// With what.
    pub entries: VaultEntries,
    /// What.
    pub right: VaultRight,
}

/// A part of the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultEntries {
    /// The one entry with this id.
    One(String),
    /// Every entry of this category, those of tomorrow included.
    Category(String),
}

pub(crate) fn read(mut frame: Frame<'_>) -> Reading {
    let encoded = (frame.members.raw(BODY).ok().flatten())
        .and_then(Members::of)
        .and_then(|body| body.json(PART).ok().flatten());
    let statement = (encoded.as_ref().and_then(Json::text))
        .ok_or(OnlyNo::Unreadable(BODY))
        .and_then(|encoded| Statement::decode_b64url(encoded).map_err(|why| unreadable(why, PART)));
    let read = statement.and_then(|statement| Ok((facts(&statement)?, statement)));
    let (facts, statement) = match read {
        Ok(read) => read,
        Err(why) => {
            frame.only_no.push(why);
            return frame.finish(None, Vec::new(), None);
        }
    };
    if hides_something(&statement) {
        frame.only_no.push(OnlyNo::HiddenCharacters);
    }
    frame.check_options(&[
        Expected::new(YES, "grant"),
        Expected::new("decline", "decline"),
    ]);
    let offer = Offer {
        option: YES.to_owned(),
        choice: Choice {
            id: YES.to_owned(),
            lasts: None,
            workers: None,
            reach: match &facts.vault {
                Some(vault) => Reach::OnlyVault {
                    vault: vault.clone(),
                },
                None => Reach::ThisComputer,
            },
            reaches_far: true,
            grant_id: None,
        },
        what: What::Access(statement),
    };
    frame.finish(Some(Facts::VaultAccess(facts)), vec![offer], None)
}

fn facts(statement: &Statement) -> Result<VaultAccess, OnlyNo> {
    let Body::VaultAccess(asked) = statement.body() else {
        return Err(OnlyNo::Contradiction(PART));
    };
    let who = if let Some(name) = asked.principal.strip_prefix(PLUGIN) {
        Who::Plugin(visible(name))
    } else if let Some(name) = asked.principal.strip_prefix(MODULE) {
        Who::Module(visible(name))
    } else {
        return Err(OnlyNo::UnknownWord("principal"));
    };
    let change = match &asked.change {
        // The library has checked that the final name is the one of the principal.
        Change::Enroll {
            proposed_name,
            final_name: _,
            display_name,
            grants,
        } => VaultChange::TakesIn {
            asked_name: visible(proposed_name),
            label: display_name.as_deref().map(visible),
            gets: grants.iter().map(grant).collect(),
        },
        Change::Grant(one) => VaultChange::Gives(grant(one)),
    };
    Ok(VaultAccess {
        request_id: asked.request_id.clone(),
        vault: vault(statement).map(visible),
        who,
        change,
        change_digest: asked.op_sha256.clone(),
        made_at_ms: i64::try_from(asked.issued_at_ms).map_err(|_| OnlyNo::Unreadable(PART))?,
        ends_at_ms: ends_at_ms(statement),
    })
}

fn grant(signed: &Grant) -> VaultGrant {
    VaultGrant {
        entries: match &signed.selector {
            Selector::Exact(id) => VaultEntries::One(visible(id)),
            Selector::Category(name) => VaultEntries::Category(visible(name)),
        },
        right: signed.operation,
    }
}
