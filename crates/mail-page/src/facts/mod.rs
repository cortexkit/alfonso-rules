//! What the page knows, without a sentence and without anything of a service's language.
//!
//! The shared part says who has which address, and each computer says how its own check goes. Here they're joined: [`Assignment`] is one
//! address with at most one problem, [`Address`] a row of the list to pick from.
//!
//! "Here" has two meanings, and they come apart on a phone. [`Computer::here`] is the device in the hand: only there an app can open Mail or
//! let macOS ask. `home` is the computer on which the Fonso works: only its addresses can be taken. On a phone no computer is ever `here`.

mod draft;
mod reads;
mod review;
mod service;

pub use draft::*;
pub use reads::*;
pub use review::*;
pub use service::*;

use serde::{Deserialize, Serialize};

use crate::Private;

/// Where a mailbox is read. The order is that of the list to pick from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Gmail, through Service Connections.
    Gmail,
    /// The program Mail on a Mac, through Browser and Computer Use.
    AppleMail,
}

/// A computer of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// The id by which the services name it.
    pub id: String,
    /// What the app calls it. Empty if the app doesn't know it.
    pub name: Private,
    /// What tells it apart from another one with the same name.
    pub mark: Option<String>,
    /// It's the device on which the page stands. Never on a phone.
    pub here: bool,
}

/// A Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: String,
    /// Its name. Empty if the app doesn't know it.
    pub name: Private,
}

/// One state of one assignment. Each edit makes a new one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Revision {
    /// The assignment.
    pub assignment_id: String,
    /// Its revision. It's only compared with others, and a newer one isn't a larger one.
    pub revision: String,
}

/// Who has an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    /// The Fonso.
    pub fonso: Fonso,
    /// By what it has it.
    pub assignment: Revision,
}

/// An address at the place where it's read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mailbox {
    /// The address.
    pub address: Private,
    /// The kind of source.
    pub source: Source,
    /// The computer that looks into it.
    pub computer: Computer,
}

/// An address that the Fonso has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    /// Which one, and which state of it.
    pub key: Revision,
    /// The address.
    pub mailbox: Mailbox,
    /// Whose mail counts.
    pub rule: Rule,
    /// When the computer looked the last time. `None` if it never has, or hasn't answered since the page was opened.
    pub last_checked: Option<i64>,
    /// It looks less often, because a lot of mail arrives.
    pub checks_less_often: bool,
    /// How it stands. `None` as long as nobody has said anything about it, which isn't the same as [`Status::Ok`].
    pub state: Option<Status>,
}

/// A time in which nobody looked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    /// By what it's acknowledged.
    pub id: String,
    /// From when until when, if that's known.
    pub span: Option<(i64, i64)>,
}

/// Why an account doesn't let Alfonso in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// The provider wants the person to sign in again.
    Again {
        /// The computer that has this sign-in.
        on: Computer,
        /// The sign-in.
        credential: Private,
    },
    /// The account is gone from CortexKit or, for Apple Mail, from Mail: it was removed there, switched off, or its address stands in two
    /// accounts.
    Removed,
}

/// How an address stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Its computer looks into it.
    Ok,
    /// Some computer hasn't confirmed the limit yet.
    Pending,
    /// Nobody has looked yet.
    Starting,
    /// Nobody can say, also for a code that this version doesn't know.
    Unknown,
    /// The program Mail is closed.
    MailClosed,
    /// The account needs the person.
    SignInNeeded(SignIn),
    /// The provider allows no more for today.
    LimitReached {
        /// When it's tried again.
        resumes: Option<i64>,
    },
    /// The source says that its computer can't be reached.
    Unreachable,
    /// The computer that looks doesn't answer this app.
    NotAnswering,
    /// Mail may have been missed.
    Missed(Gap),
    /// The Fonso works on another computer now.
    FonsoElsewhere(Computer),
    /// macOS doesn't let Alfonso read the mail.
    PermissionMissing(Option<PermissionState>),
    /// Something on the computer needs an update.
    TooOld,
    /// The computer's clock is wrong.
    ClockWrong,
}

/// How far macOS's question got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    /// Nobody was asked yet.
    NotRequested,
    /// Somebody has said no.
    Denied,
}

/// What a button beside a problem can do. Everything that happens at the computer itself is only possible on the device in the hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Sign in again.
    SignIn {
        /// The computer that has the sign-in.
        on: Computer,
        /// The sign-in.
        credential: Private,
    },
    /// Connect the account again.
    ConnectGmail {
        /// The computer that lacks it.
        on: Computer,
    },
    /// Look into Gmail.
    OpenGmail,
    /// Open the program Mail on this device.
    OpenMail,
    /// Let macOS ask on this device.
    AskMacOs,
    /// Open the settings of this device, where the person has said no.
    OpenMacSettings,
}

impl Assignment {
    /// What a button beside the problem can do.
    pub fn action(&self) -> Option<Action> {
        let on = &self.mailbox.computer;
        match (self.state.as_ref()?, self.mailbox.source) {
            (Status::SignInNeeded(SignIn::Again { on, credential }), _) => Some(Action::SignIn {
                on: on.clone(),
                credential: credential.clone(),
            }),
            (Status::SignInNeeded(SignIn::Removed), Source::Gmail) => {
                Some(Action::ConnectGmail { on: on.clone() })
            }
            (Status::Missed(_), Source::Gmail) => Some(Action::OpenGmail),
            (
                Status::MailClosed | Status::Missed(_) | Status::SignInNeeded(SignIn::Removed),
                Source::AppleMail,
            ) if on.here => Some(Action::OpenMail),
            (Status::PermissionMissing(state), _) if on.here => {
                Some(if *state == Some(PermissionState::Denied) {
                    Action::OpenMacSettings
                } else {
                    Action::AskMacOs
                })
            }
            _ => None,
        }
    }
}

/// What a computer waits for before it confirms the limit, in the order that gives the person the first useful thing to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitingFor {
    /// An update.
    Update,
    /// It can't be reached.
    Unreachable,
    /// Nothing that a person could do.
    Confirmation,
}

/// A computer that hasn't confirmed the limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// The computer.
    pub computer: Computer,
    /// Why not.
    pub for_what: WaitingFor,
}

/// The limit of the Fonso's wider mail tools.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Limit {
    /// It holds.
    pub active: bool,
    /// Its revision.
    pub revision: String,
    /// Who hasn't confirmed it, each computer once.
    pub waiting: Vec<Waiting>,
}

/// How much fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Addresses of one Fonso.
    pub assignments: usize,
    /// Senders of one rule.
    pub from: usize,
    /// Characters of a subject.
    pub subject: usize,
}

/// The limits of the version of the contract that this crate speaks.
pub const LIMITS: Limits = Limits {
    assignments: 32,
    from: 32,
    subject: 256,
};

/// What a source says about one of its addresses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Availability {
    /// It can be read.
    Available,
    /// It's an account of Gmail, and Gmail has it, too.
    UseGmail,
    /// Two accounts can't be told apart.
    Twice {
        /// What they're called.
        accounts: Vec<Private>,
    },
    /// The program Mail is closed.
    MailClosed,
    /// Its name or address can't be read.
    NotReadable,
    /// The source can't be reached.
    Unreachable,
    /// The source needs an update.
    TooOld,
    /// A later version of this source can give the address to a Fonso.
    NotYet,
    /// Anything else, also a reason that this version doesn't know.
    Unknown,
}

/// By what an address in the list to pick from is known again. Neither source promises that its ids differ from those of the other one, and
/// no computer does.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MailboxId {
    /// The computer.
    pub computer: String,
    /// The part that reads it.
    pub part: &'static str,
    /// The source's id.
    pub id: Private,
}

/// A row of the list to pick from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    /// By what it's known again.
    pub id: MailboxId,
    /// The address.
    pub mailbox: Mailbox,
    /// What the account is called.
    pub account_name: Option<Private>,
    /// Who has it, if that is known.
    pub owner: Option<Owner>,
    /// What its source says.
    pub availability: Availability,
}

/// Why an address can't be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNot {
    /// This Fonso has it already.
    Has,
    /// Gmail has the same one.
    UseGmail,
    /// The computer on which the Fonso works has the same account.
    UseHome(Computer),
    /// It's only on a computer on which the Fonso doesn't work.
    Elsewhere {
        /// Where the Fonso works.
        home: Computer,
    },
    /// Nobody has said where the Fonso works.
    HomeUnknown,
    /// Its source doesn't give it.
    Source(Availability),
}

impl Address {
    fn same_address(&self, other: &Self) -> bool {
        self.mailbox
            .address
            .eq_ignore_ascii_case(&other.mailbox.address)
    }

    /// Whether this Fonso can have it from its own computer, or has it.
    fn is_offered(&self, agent: &str, home: &Computer) -> bool {
        self.mailbox.computer.id == home.id
            && (self.availability == Availability::Available
                || self
                    .owner
                    .as_ref()
                    .is_some_and(|owner| owner.fonso.id == agent))
    }
}

/// The list to pick from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Addresses {
    /// The addresses.
    pub rows: Vec<Address>,
}

impl Addresses {
    /// Why this Fonso can't take an address, or `None` if it can. Only one on the computer on which the Fonso works can ever be taken.
    pub fn why_not(
        &self,
        address: &Address,
        agent: &str,
        home: Option<&Computer>,
    ) -> Option<WhyNot> {
        if address
            .owner
            .as_ref()
            .is_some_and(|owner| owner.fonso.id == agent)
        {
            return Some(WhyNot::Has);
        }
        if address.availability == Availability::UseGmail {
            return Some(WhyNot::UseGmail);
        }
        let Some(home) = home else {
            return Some(WhyNot::HomeUnknown);
        };
        if address.mailbox.computer.id != home.id {
            // An account of Gmail can be connected on several computers, and then it isn't only on the other one. The same address in two
            // programs Mail says nothing: nobody knows whether it's one account.
            let is_there_too = address.mailbox.source == Source::Gmail
                && self.rows.iter().any(|row| {
                    row.mailbox.source == Source::Gmail
                        && row.same_address(address)
                        && row.is_offered(agent, home)
                });
            return Some(if is_there_too {
                WhyNot::UseHome(home.clone())
            } else {
                WhyNot::Elsewhere { home: home.clone() }
            });
        }
        (address.availability != Availability::Available)
            .then(|| WhyNot::Source(address.availability.clone()))
    }

    /// What the account is called, for an address that stands in two accounts of one program Mail.
    pub fn same_address_account<'a>(&self, address: &'a Address) -> Option<&'a Private> {
        (address.mailbox.source == Source::AppleMail
            && self.rows.iter().any(|other| {
                other.id != address.id
                    && other.mailbox.source == address.mailbox.source
                    && other.mailbox.computer.id == address.mailbox.computer.id
                    && other.same_address(address)
                    && other.account_name != address.account_name
            }))
        .then_some(address.account_name.as_ref())
        .flatten()
    }

    /// Puts the rows into their order. Gmail comes before Apple Mail for the same address.
    pub fn sort(&mut self) {
        self.rows.sort_by_cached_key(|row| {
            (
                row.mailbox.address.to_ascii_lowercase(),
                row.mailbox.source,
                row.id.clone(),
            )
        });
    }

    /// The address with this id.
    pub fn get(&self, id: &MailboxId) -> Option<&Address> {
        self.rows.iter().find(|row| row.id == *id)
    }
}

/// Whether an address has what somebody is looking for in it.
pub fn is_match(address: &str, query: &str) -> bool {
    address
        .to_ascii_lowercase()
        .contains(&query.trim().to_ascii_lowercase())
}
