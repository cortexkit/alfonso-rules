//! Rules about mail: who may write to whom. This part of a row has a fixed set of members, and a member that isn't one of
//! them makes the whole part unreadable: a rule that shows a sender must not hide a condition.
//!
//! The sheet that makes such a rule has to know afterwards whether exactly that rule is there. It reads rules with the same eyes as
//! this page: [`saved_mail_rules`] for the answer to the change, and [`listed_mail_rules`](crate::listed_mail_rules) for a whole list.

use std::sync::Arc;

use phone_merge::FonsoId;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    held::{Holder, SERVICES, read_row},
    json::{Member, Members},
    limits,
    rows::{Effect, MailTo},
};

/// The module for Apple Mail.
pub(crate) const APPLE_MAIL: &str = "cerebellum";

/// The most senders of one rule.
const SENDERS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct MailScope {
    pub account: Arc<str>,
    pub from: Arc<[Arc<str>]>,
    pub to: MailTo,
    pub connection: Option<Arc<str>>,
    /// The id of the computer that sends.
    pub computer: Arc<str>,
}

/// Whether the scope is one of the two that are about mail.
pub(crate) fn is_about_mail(scope: &str) -> bool {
    matches!(scope, "email_send" | "email_reply")
}

/// One address from which a computer can send, with everything by which it tells its accounts apart. Two are the same only when all
/// of it is the same, byte for byte.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MailAccount {
    /// A connection of Service Connections to Google.
    Gmail {
        /// The id of the connection.
        connection: Arc<str>,
        /// The id of the saved sign-in.
        credential: Arc<str>,
        /// The id of the account at Google.
        account: Arc<str>,
        /// The address.
        address: Arc<str>,
    },
    /// An account of Apple Mail. It can have several addresses.
    AppleMail {
        /// The id of the account in Mail.
        account: Arc<str>,
        /// The address.
        address: Arc<str>,
    },
}

impl MailAccount {
    /// The address.
    pub fn address(&self) -> &Arc<str> {
        match self {
            Self::Gmail { address, .. } | Self::AppleMail { address, .. } => address,
        }
    }
}

/// What a rule about mail says, whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailTerms {
    /// The id of the computer that sends, as the computers call each other.
    pub computer: Arc<str>,
    /// The account.
    pub account: MailAccount,
    /// The senders, as the rule lists them.
    pub from: Vec<Arc<str>>,
    /// The recipients.
    pub to: MailTo,
}

/// A rule about sending mail as a computer has it, for the sheet that has just made one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldMailRule {
    /// Its id.
    pub id: Arc<str>,
    /// The Fonso that it's about, or whose worker. `None` when somebody else holds it.
    pub fonso: Option<FonsoId>,
    /// Whether it allows.
    pub effect: Effect,
    /// What it says. `None` if any part of that can't be read.
    pub terms: Option<MailTerms>,
    /// The Fonso itself holds it, it has no end, it's of this computer alone, it counts, and no removal of it has begun. **Whatever of
    /// that can't be read makes this `false`.**
    pub is_plain: bool,
}

/// The members of the part that says who may write to whom.
fn members_of(module: &str) -> &'static [&'static str] {
    match module {
        SERVICES => &[
            "method",
            "computer",
            "connection_id",
            "account",
            "from",
            "recipients",
        ],
        _ => &["method", "computer", "account", "from", "recipients"],
    }
}

/// `None` if any part of it isn't as the contract has it. The caller looks whether there's a member too many.
fn terms(sent: &Members<'_>, module: &str) -> Option<MailTerms> {
    let from_account = sent.object("account")?;
    let address: Arc<str> = (from_account.text("address").filter(|one| is_address(one)))?.into();
    let computer = sent.text("computer").filter(|id| is_hex(id, 32))?;
    let account = match (module, sent.text("method")?.as_str()) {
        (SERVICES, "gmail")
            if from_account.are_exactly(&["address", "credential_id", "account_id"]) =>
        {
            MailAccount::Gmail {
                connection: id(sent, "connection_id")?,
                credential: id(&from_account, "credential_id")?,
                account: id(&from_account, "account_id")?,
                address,
            }
        }
        (APPLE_MAIL, "apple_mail") if from_account.are_exactly(&["address", "mail_account_id"]) => {
            MailAccount::AppleMail {
                account: id(&from_account, "mail_account_id")?,
                address,
            }
        }
        _ => return None,
    };
    let from = senders(sent)?;
    let to = recipients(&sent.object("recipients")?, &from)?;
    let is_reply = matches!(to, MailTo::RepliesTo(_));
    if !is_reply && !from.contains(account.address()) {
        return None;
    }
    Some(MailTerms {
        computer: computer.into(),
        account,
        from,
        to,
    })
}

/// The same for a row of a list, whose scope says whether it's about sending or only about replies. A rule about replies only ever allows.
fn listed_terms(row: &Members<'_>, module: &str, scope: &str, effect: Effect) -> Option<MailTerms> {
    let sent = row.object("email_scope")?;
    let terms = terms(&sent, module).filter(|_| sent.are_exactly(members_of(module)))?;
    let is_reply = matches!(terms.to, MailTo::RepliesTo(_));
    let is_right = is_reply == (scope == "email_reply") && !(is_reply && effect != Effect::Allowed);
    is_right.then_some(terms)
}

/// `None` if any part of it isn't as the contract has it.
pub(crate) fn mail_scope(
    row: &Members<'_>,
    module: &str,
    scope: &str,
    effect: Effect,
) -> Option<MailScope> {
    let terms = listed_terms(row, module, scope, effect)?;
    Some(MailScope {
        account: terms.account.address().clone(),
        from: terms.from.into(),
        to: terms.to,
        connection: match terms.account {
            MailAccount::Gmail { connection, .. } => {
                Some(connection).filter(|id| !id.trim().is_empty())
            }
            MailAccount::AppleMail { .. } => None,
        },
        computer: terms.computer,
    })
}

/// The rules that a computer has saved, out of its answer to the change that has asked for them: `{"rules": [...]}`. `None` when that
/// isn't exactly what the answer is, or when a single one of them can't be read.
pub fn saved_mail_rules(body: &[u8], module: &str) -> Option<Vec<HeldMailRule>> {
    let answer = Members::of_answer(body).ok()?;
    let rows = answer
        .list("rules")
        .filter(|_| answer.are_exactly(&["rules"]))?;
    let rows = rows.into_iter().map(|raw| match module {
        // Browser and Computer Use answers with rules of its own form, and only lists them as rows.
        APPLE_MAIL => saved_by_apple_mail(raw),
        _ => rule_of_a_row(raw, module),
    });
    let rules: Option<Vec<HeldMailRule>> = rows.collect();
    rules.filter(|all| all.iter().all(|rule| rule.terms.is_some()))
}

fn saved_by_apple_mail(raw: &RawValue) -> Option<HeldMailRule> {
    let row = Members::of(raw)?;
    let beside = ["rule_id", "agent_id", "created_at", "effect"];
    let names = [members_of(APPLE_MAIL), &beside].concat();
    let is_as_agreed = row.are_exactly(&names) && row.number("created_at").is_some();
    let terms = terms(&row, APPLE_MAIL).filter(|_| is_as_agreed)?;
    if matches!(terms.to, MailTo::RepliesTo(_)) {
        return None;
    }
    Some(HeldMailRule {
        id: row.id("rule_id")?,
        fonso: Some(FonsoId::from(&*row.id("agent_id")?)),
        effect: match row.text("effect")?.as_str() {
            "allow" => Effect::Allowed,
            "block" => Effect::Refused,
            _ => return None,
        },
        terms: Some(terms),
        is_plain: true,
    })
}

/// A rule about sending in a list. `None` for a row that isn't one or that can't be read at all.
pub(crate) fn rule_of_a_row(raw: &RawValue, module: &str) -> Option<HeldMailRule> {
    let row = Members::of(raw)?;
    if row.text("scope")? != "email_send" {
        return None;
    }
    let (held, _) = read_row(raw, module).ok()?;
    let is_absent = |name: &str| matches!(row.get(name), Member::Absent | Member::Null);
    // What the reader of the page has left out because it's broken must not look as if it weren't there.
    let is_without = [
        "expires_at_ms",
        "fleet",
        "revoke",
        "revoke_pending",
        "stopped_by",
        "waiting",
    ];
    let ends_with_holder = !is_absent("ends_with_holder") && !row.is_false("ends_with_holder");
    let fonso = match &held.text.holder {
        Holder::Fonso(id) | Holder::FonsoAndWorkers(id) | Holder::Worker(id) => {
            Some(FonsoId::from(&**id))
        }
        _ => None,
    };
    Some(HeldMailRule {
        is_plain: matches!(held.text.holder, Holder::Fonso(_))
            && is_without.iter().all(|name| is_absent(name))
            && !ends_with_holder,
        fonso,
        effect: held.text.effect,
        terms: listed_terms(&row, module, "email_send", held.text.effect),
        id: held.id,
    })
}

fn senders(sent: &Members<'_>) -> Option<Vec<Arc<str>>> {
    let list = sent.list("from")?;
    if list.is_empty() || list.len() > SENDERS {
        return None;
    }
    let mut from: Vec<Arc<str>> = Vec::with_capacity(list.len());
    for raw in list {
        let one: String = serde_json::from_str(raw.get()).ok()?;
        if !is_address(&one) || from.iter().any(|other| **other == *one) {
            return None;
        }
        from.push(one.into());
    }
    Some(from)
}

fn recipients(sent: &Members<'_>, from: &[Arc<str>]) -> Option<MailTo> {
    let kind = sent.text("kind")?;
    match kind.as_str() {
        "anyone" | "replies" if !sent.are_exactly(&["kind"]) => None,
        "anyone" => Some(MailTo::Anyone),
        "replies" => match from {
            [only] => Some(MailTo::RepliesTo(only.clone())),
            _ => None,
        },
        "exact" | "domain" if !sent.are_exactly(&["kind", "value"]) => None,
        "exact" => (sent.text("value").filter(|one| is_address(one)))
            .map(|one| MailTo::Address(one.into())),
        "domain" => (sent.text("value").filter(|one| is_domain(one)))
            .map(|one| MailTo::AnyoneAt(one.into())),
        _ => None,
    }
}

fn id(of: &Members<'_>, name: &str) -> Option<Arc<str>> {
    let is_id = |id: &String| (1..=256).contains(&id.len()) && !id.chars().any(char::is_control);
    of.text(name).filter(is_id).map(Into::into)
}

/// Whether a text can be the address in a rule about mail: one @ with something on both sides, and no blank or other character with which
/// it could be read as another one. **A rule with anything else in it can't be read,** so none should be made.
pub fn is_mail_address(text: &str) -> bool {
    is_address(text)
}

/// An address that can stand on a line without misleading anybody.
fn is_address(text: &str) -> bool {
    let is_plain = !text.chars().any(char::is_whitespace)
        && crate::words::message(text, limits::TEXT).is_some();
    let sides = text.split_once('@');
    (3..=254).contains(&text.len())
        && is_plain
        && sides.is_some_and(|(name, at)| !name.is_empty() && !at.is_empty() && !at.contains('@'))
}

fn is_domain(text: &str) -> bool {
    let is_label = |label: &str| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && (label.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    (1..=253).contains(&text.len()) && text.split('.').all(is_label)
}

pub(crate) fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && (text.bytes()).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
