//! What the vault's statements have in common: which way a yes takes, which fingerprint signs, from when until when, and how
//! their parts become facts.
//!
//! A statement is what the vault asks for, in exact bytes. `cingulate-statements`, the library of its owner, reads it and
//! writes the envelope that allows it. Nothing here writes a statement anew.

use cingulate_statements::{
    Body, Destination as Written, Duration, SetError, SetProblem, Statement, StatementError,
    StatementSet,
};

use crate::{
    card::{Lasts, OnlyNo},
    hidden::{hides, visible},
    json::Json,
    permission::{Destination, Rule},
    time::TimeState,
};

/// The member that holds a statement, on each card that has one.
pub(crate) const PART: &str = "statement_b64url";

/// No vault keeps a request longer than this. Some end that of a Fonso after ten minutes.
const LONGEST_WAIT_MS: i64 = 24 * 60 * 60 * 1_000;

/// Which of the two fingerprints an envelope names. They sound alike, and a yes with the wrong one is refused without a
/// word that anybody understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Names {
    /// That of the pairing with the vault's computer.
    Pairing,
    /// That of the approval key.
    ApprovalKey,
}

/// Where a yes goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// Only to the card. The vault that has filed it fetches the envelope and its signature there.
    Card,
    /// To the vault, and to the card when the vault has granted it.
    VaultFirst {
        call: VaultCall,
        /// The card's own answer holds the envelope, too. Approvals refuses it on the other ones.
        envelope_on_the_card: bool,
    },
}

/// The vault's call that brings a yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultCall {
    /// `secret.approve`, for the use of saved keys, `sudo`, SSH and connections.
    SecretApprove,
    /// `access.approve`, for a program that wants into the vault itself.
    AccessApprove,
}

/// **The one place that decides how a statement is answered:** by its kind, and by whether it says `"mode": "fleet"`. `None`
/// for a kind that came after this crate.
pub(crate) fn rules(statement: &Statement) -> Option<(Names, Way)> {
    let names = if statement.is_fleet() {
        Names::ApprovalKey
    } else {
        Names::Pairing
    };
    let vault_first = |call, envelope_on_the_card| Way::VaultFirst {
        call,
        envelope_on_the_card,
    };
    let way = match statement.body() {
        Body::AgentSecret(_) | Body::LocalProgram(_) if statement.is_fleet() => Way::Card,
        Body::AgentSecret(_) | Body::LocalProgram(_) => vault_first(VaultCall::SecretApprove, true),
        // Also those with the mode "fleet" are granted by the vault itself, and nobody fetches anything from the card.
        Body::FlowSecret(_) | Body::FlowCredential(_) | Body::FlowConnection(_) => {
            vault_first(VaultCall::SecretApprove, !statement.is_fleet())
        }
        Body::VaultAccess(_) => vault_first(VaultCall::AccessApprove, false),
        _ => return None,
    };
    Some((names, way))
}

/// The vault that a statement comes from, as `fed-computer:` and 32 digits.
pub(crate) fn vault(statement: &Statement) -> Option<&str> {
    match statement.body() {
        Body::AgentSecret(asked) => Some(&asked.member_id),
        Body::LocalProgram(asked) => Some(&asked.member_id),
        Body::FlowSecret(asked) => Some(&asked.member_id),
        Body::FlowCredential(asked) => Some(&asked.member_id),
        Body::FlowConnection(asked) => Some(&asked.member_id),
        Body::VaultAccess(asked) => asked.computer.as_deref(),
        _ => None,
    }
}

/// Whether a card with this statement may come from the computer whose vault is `own`.
///
/// Either it's a request of that very vault. Or it's a forwarded one: somebody on that computer has asked for something in another
/// computer's vault, and that vault has written down for whom. Every other statement was made for a card on another computer.
pub(crate) fn may_come_from(statement: &Statement, own: Option<&str>) -> bool {
    let (vault, asked_from) = match statement.body() {
        Body::AgentSecret(asked) => (&asked.member_id, asked.asking_member_id.as_deref()),
        Body::LocalProgram(asked) => (&asked.member_id, asked.asking_member_id.as_deref()),
        Body::FlowSecret(asked) => (&asked.member_id, asked.asking_member_id.as_deref()),
        Body::FlowCredential(asked) => (&asked.member_id, None),
        Body::FlowConnection(asked) => (&asked.member_id, None),
        Body::VaultAccess(asked) => match &asked.computer {
            Some(vault) => (vault, None),
            // This vault doesn't know its own id. Then the yes goes to the one of the card's computer, and to no other.
            None => return true,
        },
        _ => return false,
    };
    match asked_from {
        None => own == Some(vault),
        Some(asked_from) => own == Some(asked_from) && asked_from != vault,
    }
}

/// Between which times a vault takes a yes to all of these statements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Window {
    /// The first moment. The vault takes this one, too.
    pub from_ms: i64,
    /// The end. At this moment it's over.
    pub until_ms: i64,
}

impl Window {
    /// `None` if there's no statement.
    ///
    /// Most statements only say when the request ends, and the vault takes no yes from before it was filed. `card_made_at` is when the card
    /// for it was made. That's a moment later, so it serves as the beginning. It isn't signed, so it only counts between the earliest
    /// possible beginning and the end.
    pub fn of(statements: &[Statement], card_made_at: Option<i64>) -> Option<Self> {
        let one = |statement: &Statement| {
            let until_ms = ends_at_ms(statement);
            let from_ms = match statement.body() {
                Body::VaultAccess(asked) => milliseconds(asked.issued_at_ms),
                _ => {
                    let earliest = until_ms - LONGEST_WAIT_MS;
                    card_made_at.map_or(earliest, |made| made.clamp(earliest, until_ms))
                }
            };
            Self { from_ms, until_ms }
        };
        (statements.iter().map(one)).reduce(|all, one| Self {
            from_ms: all.from_ms.max(one.from_ms),
            until_ms: all.until_ms.min(one.until_ms),
        })
    }

    /// The time that an envelope names when the person says yes at `now`.
    ///
    /// The phone holds the request, so it can't be earlier than when it was filed. A clock that says so all the same is a
    /// little behind, and then the first moment that the vault takes is nearer to the truth. How far behind it may be is
    /// for [`TimeState::of_window`].
    pub fn time_for(self, now: i64) -> i64 {
        now.max(self.from_ms)
    }

    /// How it stands at `now`.
    pub fn state(self, now: i64) -> TimeState {
        TimeState::of_making(Some(self.from_ms), now)
            .or(|| TimeState::of_request(Some(self.until_ms), self.time_for(now)))
    }
}

/// When a request ends.
pub(crate) fn ends_at_ms(statement: &Statement) -> i64 {
    milliseconds(statement.expires_at_ms())
}

/// The library takes no number above 2^53, so nothing is ever cut off here.
fn milliseconds(ms: u64) -> i64 {
    i64::try_from(ms).unwrap_or(i64::MAX)
}

/// Every length there is for a Fonso's request, in the order of the contract. The narrowest comes first.
const LENGTHS: [Duration; 4] = [
    Duration::Once,
    Duration::Hour,
    Duration::Session,
    Duration::Permanent,
];

/// The lengths that all of these statements offer, the narrowest first.
pub(crate) fn common_lengths(statements: &[Statement]) -> impl Iterator<Item = Duration> {
    LENGTHS.into_iter().filter(|length| {
        (statements.iter()).all(|statement| statement.durations().contains(length))
    })
}

/// What a length means when it's signed now. `None` for one that came after this crate.
pub(crate) fn lasts(duration: Duration) -> Option<Lasts> {
    Some(match duration {
        Duration::Once => Lasts::Once,
        Duration::Hour => Lasts::HourFromNow,
        Duration::Session => Lasts::Day,
        Duration::Permanent => Lasts::UntilRevoked,
        Duration::Version => Lasts::WhileInstalled,
        _ => return None,
    })
}

/// Where something may go, and with which HTTP methods an automation may use it.
pub(crate) fn destination(written: &Written) -> (Destination, Vec<String>) {
    match written {
        Written::ApiKey {
            rules,
            location,
            methods,
            flat: _,
        } => {
            let rules = (rules.iter())
                .map(|rule| Rule::new(&rule.host, rule.port, &rule.path_prefix))
                .collect();
            let location = visible(location);
            let methods = (methods.iter().flatten())
                .map(|name| visible(name))
                .collect();
            (Destination::Key { rules, location }, methods)
        }
        Written::Login { origins } => {
            let origins = origins.iter().map(|origin| visible(origin)).collect();
            (Destination::Login { origins }, Vec::new())
        }
    }
}

/// Whether the kind of a secret and where it may go fit together. The first two versions of a statement could name a login
/// and send it like a key.
pub(crate) fn fits(kind: &str, written: &Written) -> bool {
    match written {
        Written::ApiKey { .. } => kind == "agent_api_key",
        Written::Login { .. } => kind == "site_login",
    }
}

/// Whether a statement holds something that can't be seen.
pub(crate) fn hides_something(statement: &Statement) -> bool {
    // Whatever this reader can't take may hide something, too.
    Json::parse(statement.bytes()).is_none_or(|all| hides(&all))
}

/// Why a statement can't be read, for the page.
pub(crate) fn unreadable(error: StatementError, part: &'static str) -> OnlyNo {
    match error {
        StatementError::UnknownVersion => OnlyNo::NewerVersion,
        _ => OnlyNo::Unreadable(part),
    }
}

/// Reads statements that stand on one card, each with the id that the card gives it.
pub(crate) fn together<'a>(
    entries: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<StatementSet, OnlyNo> {
    StatementSet::decode(entries).map_err(|SetError { error, .. }| match error {
        SetProblem::Statement(error) => unreadable(error, PART),
        SetProblem::RequestId | SetProblem::Repeated => OnlyNo::Contradiction("request_id"),
        SetProblem::Vault => OnlyNo::Contradiction("member_id"),
        SetProblem::AskingComputer => OnlyNo::Contradiction("asking_member_id"),
        SetProblem::Asker => OnlyNo::Contradiction("asker"),
        SetProblem::Mode => OnlyNo::Contradiction("mode"),
        _ => OnlyNo::Contradiction(PART),
    })
}
