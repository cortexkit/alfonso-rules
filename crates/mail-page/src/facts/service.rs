//! Turns the separate answers of the services into facts.
//!
//! Whatever isn't understood makes the whole answer count for nothing, or it becomes the word for "nobody knows". It never becomes something
//! good.

use std::collections::HashMap;

use super::{
    AccessLimit, Address, Assignments, Availability, Check, Computer, Direction, Fonso, Gap,
    LIMITS, Limit, Mailbox, MailboxId, Outcome, Owner, PermissionState, Prepared, Refusal,
    ReviewKey, Revision, Rule, SavedAssignment, SignIn, Source, Status, Target, Waiting,
    WaitingFor,
};
use crate::{Private, wire};

/// The permission that macOS asks for before one program may control another one.
const AUTOMATION: &str = "automation";

/// What the app calls computers and Fonsos.
pub trait Names {
    /// The computer with this id, also if the app doesn't know it.
    fn computer(&self, id: &str) -> Computer;
    /// The Fonso with this id, also if the app doesn't know it.
    fn fonso(&self, id: &str) -> Fonso;
}

impl Source {
    /// The same in the words of the services.
    pub fn provider(self) -> wire::Provider {
        match self {
            Self::Gmail => wire::Provider::Gmail,
            Self::AppleMail => wire::Provider::AppleMail,
        }
    }
}

impl From<wire::Provider> for Source {
    fn from(provider: wire::Provider) -> Self {
        match provider {
            wire::Provider::Gmail => Self::Gmail,
            wire::Provider::AppleMail => Self::AppleMail,
        }
    }
}

impl Revision {
    /// The question how the check of this assignment goes.
    pub fn source_request(&self) -> Option<wire::SourceStateRequest> {
        Some(wire::SourceStateRequest {
            assignment_id: self.assignment_id.clone(),
            revision: decimal(self)?,
        })
    }
}

pub(crate) fn decimal(key: &Revision) -> Option<wire::Decimal> {
    key.revision.clone().try_into().ok()
}

fn revision(id: String, version: &wire::Decimal) -> Revision {
    Revision {
        assignment_id: id,
        revision: version.as_str().into(),
    }
}

fn words_rule(rule: wire::Rule) -> Rule {
    match rule {
        wire::Rule::AllNew { .. } => Rule::default(),
        wire::Rule::Filter {
            from,
            subject_contains,
        } => Rule {
            from,
            subject: subject_contains,
        },
    }
}

fn wire_rule(rule: &Rule) -> wire::Rule {
    if rule.from.is_empty() && rule.subject.is_none() {
        wire::Rule::AllNew {
            all_new: wire::True,
        }
    } else {
        wire::Rule::Filter {
            from: rule.from.clone(),
            subject_contains: rule.subject.clone(),
        }
    }
}

/// Why a request was refused. `asked` is the computer that has refused it.
pub fn refusal(error: &wire::Error, asked: &Computer, names: &impl Names) -> Refusal {
    match error {
        wire::Error::Unreadable => Refusal::Other,
        wire::Error::Refused(error) => refused(
            &error.code,
            error.cause.as_ref(),
            error.detail.as_deref(),
            asked,
            names,
        ),
    }
}

fn refused(
    code: &wire::RefusalCode,
    cause: Option<&wire::RefusalCode>,
    detail: Option<&wire::Detail>,
    asked: &Computer,
    names: &impl Names,
) -> Refusal {
    use wire::RefusalCode as Code;
    let computer = || {
        detail
            .and_then(|detail| detail.computer_id.as_ref())
            .map(|id| names.computer(id))
    };
    match code {
        Code::AddressTaken => {
            detail
                .and_then(|detail| detail.agent_id.as_ref())
                .map_or(Refusal::Other, |id| Refusal::AddressTaken {
                    owner: names.fonso(id),
                })
        }
        Code::Changed => Refusal::Changed,
        Code::Expired => Refusal::Expired,
        Code::NotVerified
        | Code::OperatorDeclined
        | Code::ConfirmationDeclined
        | Code::PresenceUnavailable => {
            // The registry can refuse before it shows a question, including
            // when the words for the question don’t meet the daemon’s rules.
            let cause = cause
                .or_else(|| detail.and_then(|d| d.cause.as_ref()))
                .unwrap_or(code);
            let reason = detail.and_then(|d| d.reason.as_ref());
            match (cause, reason) {
                (_, Some(wire::Reason::CallerCancelled)) => Refusal::Other,
                (Code::OperatorDeclined | Code::ConfirmationDeclined, _)
                | (Code::PresenceUnavailable, Some(wire::Reason::Timeout)) => Refusal::NotVerified,
                _ => Refusal::Other,
            }
        }
        Code::TooMany => Refusal::TooMany(detail.and_then(|d| d.max).unwrap_or(LIMITS.assignments)),
        Code::NotAnAddress => Refusal::NotAnAddress,
        Code::SubjectTooLong => {
            Refusal::SubjectTooLong(detail.and_then(|d| d.max).unwrap_or(LIMITS.subject))
        }
        Code::Unreachable => computer().map_or_else(
            || Refusal::CantReachOthers(asked.clone()),
            Refusal::Unreachable,
        ),
        Code::TooOld => computer().map_or(Refusal::Other, Refusal::TooOld),
        // The contract has no code of its own for a computer that can't reach the others. It only promises that the same request can work later.
        _ if detail.is_some_and(|detail| detail.retryable) => {
            Refusal::CantReachOthers(asked.clone())
        }
        _ => Refusal::Other,
    }
}

/// What became of a commit, from the answer to it or to the question for its result. Only a proof makes it done or not done.
pub fn outcome(
    value: Result<wire::Outcome, wire::Error>,
    asked: &Computer,
    names: &impl Names,
) -> Outcome {
    match value {
        Ok(wire::Outcome::Done {
            change:
                wire::Completed::Assignment {
                    assignment_id,
                    state: wire::AssignmentState::Active | wire::AssignmentState::Pending,
                    ..
                }
                | wire::Completed::Unassign {
                    assignment_id,
                    state: wire::AssignmentState::Removed,
                    ..
                },
        }) if !assignment_id.is_empty() => Outcome::Done,
        Ok(wire::Outcome::NotDone {
            code,
            cause,
            detail,
        }) => Outcome::NotDone(
            code.as_ref()
                .map(|code| refused(code, cause.as_ref(), detail.as_deref(), asked, names)),
        ),
        // "Try it again" doesn't say that nothing has happened yet.
        Err(wire::Error::Refused(error))
            if error.detail.as_ref().is_some_and(|detail| detail.retryable) =>
        {
            Outcome::Unknown
        }
        Err(wire::Error::Refused(error)) => {
            // A service being restarted can report a refusal after forwarding
            // a commit. Only an explicit rejection of the change proves it did not run.
            match error.code {
                wire::RefusalCode::AddressTaken
                | wire::RefusalCode::Changed
                | wire::RefusalCode::Expired
                | wire::RefusalCode::NotVerified
                | wire::RefusalCode::OperatorDeclined
                | wire::RefusalCode::ConfirmationDeclined
                | wire::RefusalCode::PresenceUnavailable
                | wire::RefusalCode::SummaryInvalid
                | wire::RefusalCode::TooMany
                | wire::RefusalCode::NotAnAddress
                | wire::RefusalCode::SubjectTooLong
                | wire::RefusalCode::TooOld
                | wire::RefusalCode::CallerForbidden
                | wire::RefusalCode::UnknownOperation => Outcome::NotDone(Some(refused(
                    &error.code,
                    error.cause.as_ref(),
                    error.detail.as_deref(),
                    asked,
                    names,
                ))),
                _ => Outcome::Unknown,
            }
        }
        _ => Outcome::Unknown,
    }
}

/// Everything that one Fonso has. `None` if the answer isn't current, or if anything in it can't be read: a list that lacks a row would look
/// as if that address had been taken away.
pub fn assignments(
    agent: &str,
    value: wire::Assignments,
    names: &impl Names,
) -> Option<Assignments> {
    if value.sync_state != wire::SyncState::Current || value.agent_id.as_deref() != Some(agent) {
        return None;
    }
    let limit = value.limit?;
    let mut waiting = limit.waiting;
    let mut rows = Vec::new();
    for row in value.assignments {
        if row.agent_id != agent
            || row.assignment_id.is_empty()
            || row.address.is_empty()
            || row.computer_id.is_empty()
            || row.module_id != row.source.module()
            || !row.rule.valid()
            || rows
                .iter()
                .any(|held: &SavedAssignment| held.key.assignment_id == row.assignment_id)
        {
            return None;
        }
        let pending = match row.state {
            wire::AssignmentState::Active => false,
            wire::AssignmentState::Pending => true,
            _ => return None,
        };
        if pending {
            waiting.extend(row.waiting);
        }
        rows.push(SavedAssignment {
            key: revision(row.assignment_id, &row.revision),
            mailbox: Mailbox {
                address: row.address,
                source: row.source.into(),
                computer: names.computer(&row.computer_id),
            },
            rule: words_rule(row.rule),
            pending,
        });
    }
    let mut waiting: Vec<_> = waiting
        .into_iter()
        .map(|row| Waiting {
            computer: names.computer(&row.computer_id),
            for_what: match row.reason {
                wire::WaitingReason::TooOld => WaitingFor::Update,
                wire::WaitingReason::Unreachable => WaitingFor::Unreachable,
                wire::WaitingReason::Restarting | wire::WaitingReason::NotConfirmed => {
                    WaitingFor::Confirmation
                }
                // A reason that nobody knows mustn't sound as if it ended by itself.
                wire::WaitingReason::Other(_) => WaitingFor::Unreachable,
            },
        })
        .collect();
    waiting.sort_by(|a, b| (&a.computer.id, a.for_what).cmp(&(&b.computer.id, b.for_what)));
    waiting.dedup_by(|a, b| a.computer.id == b.computer.id);
    Some(Assignments {
        rows,
        limit: Limit {
            active: limit.restricted,
            revision: limit.restriction_revision.as_str().into(),
            waiting,
        },
    })
}

/// Who has which address, by the address in small letters. `None` if the answer isn't current or can't be read whole.
pub fn owners(fleet: wire::Assignments, names: &impl Names) -> Option<HashMap<String, Owner>> {
    if fleet.sync_state != wire::SyncState::Current || fleet.agent_id.is_some() {
        return None;
    }
    let mut owners = HashMap::new();
    for row in fleet.assignments {
        let normalized = row.address.to_ascii_lowercase();
        if row.normalized_address.as_deref() != Some(normalized.as_str())
            || row.assignment_id.is_empty()
            || row.agent_id.is_empty()
            || !matches!(
                row.state,
                wire::AssignmentState::Active | wire::AssignmentState::Pending
            )
        {
            return None;
        }
        let owner = Owner {
            fonso: names.fonso(&row.agent_id),
            assignment: revision(row.assignment_id, &row.revision),
        };
        if owners.insert(normalized, owner).is_some() {
            return None;
        }
    }
    Some(owners)
}

/// The addresses of one source on one computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceRows {
    /// The addresses. Who has them isn't known here, see [`owners`].
    pub rows: Vec<Address>,
    /// The source has more, which can't be shown.
    pub is_incomplete: bool,
    /// The source as a whole gives no address to a Fonso yet.
    pub not_yet: bool,
}

/// The addresses of one source on one computer. A row that can't be told from another one, or names no address, is left out on its own. The
/// others stay usable, and the list says that it lacks some.
pub fn addresses(value: wire::Addresses, computer: &Computer) -> SourceRows {
    let mut seen = HashMap::<Private, usize>::new();
    for row in &value.addresses {
        *seen.entry(row.address_id.clone()).or_default() += 1;
    }
    let listed = value.addresses.len();
    let rows: Vec<Address> = value
        .addresses
        .into_iter()
        .filter(|row| {
            !row.address_id.is_empty()
                && !row.address.is_empty()
                && seen.get(&row.address_id) == Some(&1)
        })
        .map(|row| {
            let availability = match (row.can_assign, row.reason) {
                (true, None) => Availability::Available,
                (false, Some(wire::Reason::UseGmail)) => Availability::UseGmail,
                (false, Some(wire::Reason::Twice))
                    if row
                        .count
                        .is_some_and(|n| n >= 2 && n == row.account_names.len()) =>
                {
                    Availability::Twice {
                        accounts: row.account_names,
                    }
                }
                (false, Some(wire::Reason::MailClosed)) => Availability::MailClosed,
                (false, Some(wire::Reason::NotReadable)) => Availability::NotReadable,
                (false, Some(wire::Reason::Unreachable)) => Availability::Unreachable,
                (false, Some(wire::Reason::TooOld)) => Availability::TooOld,
                (false, Some(wire::Reason::NotYet)) => Availability::NotYet,
                _ => Availability::Unknown,
            };
            Address {
                id: MailboxId {
                    computer: computer.id.clone(),
                    part: value.source.module(),
                    id: row.address_id,
                },
                mailbox: Mailbox {
                    address: row.address,
                    source: value.source.into(),
                    computer: computer.clone(),
                },
                account_name: (!row.account_name.trim().is_empty()).then_some(row.account_name),
                owner: None,
                availability,
            }
        })
        .collect();
    SourceRows {
        is_incomplete: value.left_out || rows.len() != listed,
        not_yet: value.not_yet,
        rows,
    }
}

/// What the computer that looks says about one assignment. `None` if the answer is about another one or about another state of it. A computer
/// that isn't named with a sign-in means the one that looks.
pub fn check(
    key: &Revision,
    value: wire::SourceState,
    mailbox: &Mailbox,
    names: &impl Names,
) -> Option<Check> {
    let provider = mailbox.source;
    if key.assignment_id != value.assignment_id || key.revision != value.revision.as_str() {
        return None;
    }
    if value.gap.as_ref().is_some_and(|gap| {
        gap.assignment_id != key.assignment_id
            || gap.revision.as_str() != key.revision
            || gap.gap_id.is_empty()
    }) {
        return None;
    }
    let gap = value.gap.map(|gap| Gap {
        id: gap.gap_id,
        span: gap.from_ms.zip(gap.to_ms),
    });
    let s = value.state;
    let status = match s.code {
        wire::StateCode::Ok => Status::Ok,
        wire::StateCode::Pending => Status::Pending,
        wire::StateCode::Starting => Status::Starting,
        wire::StateCode::MailClosed if provider == Source::AppleMail => Status::MailClosed,
        wire::StateCode::SignInNeeded if provider == Source::Gmail => {
            Status::SignInNeeded(match s.credential_id.filter(|id| !id.is_empty()) {
                Some(credential) => SignIn::Again {
                    on: s
                        .home_computer_id
                        .as_deref()
                        .filter(|id| !id.is_empty())
                        .map_or_else(|| mailbox.computer.clone(), |id| names.computer(id)),
                    credential,
                },
                None => SignIn::Removed,
            })
        }
        wire::StateCode::SignInNeeded if s.credential_id.is_none() => {
            Status::SignInNeeded(SignIn::Removed)
        }
        wire::StateCode::LimitReached if provider == Source::Gmail => Status::LimitReached {
            resumes: s.retry_at_ms,
        },
        wire::StateCode::Unreachable => Status::Unreachable,
        wire::StateCode::MayHaveMissed if gap.is_some() => Status::Ok,
        wire::StateCode::FonsoElsewhere => s.computer_id.as_deref().map_or(Status::Unknown, |id| {
            Status::FonsoElsewhere(names.computer(id))
        }),
        wire::StateCode::PermissionMissing if provider == Source::AppleMail => {
            let state = match (s.permission.as_deref(), s.permission_state.as_deref()) {
                (Some(AUTOMATION), Some("not_requested")) => Some(PermissionState::NotRequested),
                (Some(AUTOMATION), Some("denied")) => Some(PermissionState::Denied),
                _ => None,
            };
            Status::PermissionMissing(state)
        }
        wire::StateCode::TooOld => Status::TooOld,
        wire::StateCode::ClockWrong => Status::ClockWrong,
        _ => Status::Unknown,
    };
    let mut problems = vec![status];
    problems.extend(gap.map(Status::Missed));
    Some(Check {
        key: key.clone(),
        last_checked: value.last_checked_ms,
        checks_less_often: s.checks_less_often,
        problems,
    })
}

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// Assign an address with this rule, move it, or save the rule.
    Rule(Rule),
    /// Take the address away.
    Unassign,
}

/// The request for a review. `None` if there's nothing to change, or if it's an address that nobody could assign. Whether the address is on the
/// right computer is for whoever asks, see [`Addresses::why_not`].
pub fn request(agent: &str, target: &Target, wish: &Wish) -> Option<wire::Prepare> {
    let change = match (target, wish) {
        (Target::New(address), Wish::Rule(rule)) => {
            if address.availability != Availability::Available {
                return None;
            }
            let source = address.mailbox.source.provider();
            let (address_id, computer_id, module_id, rule) = (
                address.id.id.clone(),
                address.mailbox.computer.id.clone(),
                source.module().to_owned(),
                wire_rule(rule),
            );
            match &address.owner {
                None => wire::Change::Assign {
                    address_id,
                    computer_id,
                    module_id,
                    source,
                    rule,
                },
                Some(owner) if owner.fonso.id != agent => wire::Change::Move {
                    address_id,
                    computer_id,
                    module_id,
                    source,
                    assignment_id: owner.assignment.assignment_id.clone(),
                    expected_revision: decimal(&owner.assignment)?,
                    expected_owner: owner.fonso.id.clone(),
                    rule,
                },
                Some(_) => return None,
            }
        }
        (Target::Existing(row), Wish::Rule(rule)) if row.rule != *rule => wire::Change::Edit {
            assignment_id: row.key.assignment_id.clone(),
            expected_revision: decimal(&row.key)?,
            rule: wire_rule(rule),
        },
        (Target::Existing(row), Wish::Unassign) => wire::Change::Unassign {
            assignment_id: row.key.assignment_id.clone(),
            expected_revision: decimal(&row.key)?,
        },
        _ => return None,
    };
    Some(wire::Prepare {
        agent_id: agent.to_owned(),
        change,
    })
}

/// A review, if it's exactly about what was asked. Otherwise something has changed, or the answer can't be trusted.
pub fn review(
    asked: &wire::Prepare,
    target: &Target,
    answer: wire::Prepared,
    names: &impl Names,
) -> Result<Prepared, Refusal> {
    let wire::Prepared {
        review_id,
        digest,
        expires_at_ms,
        agent_id,
        change,
        change_kind,
        address,
        previous,
        limits_now,
        waiting,
        needs_presence,
        rule_change,
        effective_ms,
    } = answer;
    if review_id.is_empty()
        || digest.is_empty()
        || agent_id != asked.agent_id
        || change_kind != asked.change.kind()
        || change != asked.change
        || address
            .as_ref()
            .is_some_and(|address| *address != target.mailbox().address)
    {
        return Err(Refusal::Changed);
    }
    let is_owner = |agent: &str, assignment: &Revision| {
        previous.as_ref().is_some_and(|owner| {
            owner.agent_id == agent
                && owner.assignment_id == assignment.assignment_id
                && owner.revision.as_str() == assignment.revision
        })
    };
    let owner_matches = match target {
        Target::New(row) => {
            address.is_some()
                && match &row.owner {
                    Some(owner) => is_owner(&owner.fonso.id, &owner.assignment),
                    None => previous.is_none(),
                }
        }
        Target::Existing(row) => previous.is_none() || is_owner(&agent_id, &row.key),
    };
    let direction = match rule_change {
        wire::Direction::None => Direction::Neither,
        wire::Direction::Narrower => Direction::Narrower,
        wire::Direction::Wider | wire::Direction::Other(_) => Direction::Wider,
    };
    // Whether the person is checked is the service's decision. But an answer that skips the check for a new address, for a wider rule or for
    // access that ends can't be right, so it isn't used.
    if !owner_matches
        || (!needs_presence
            && (!limits_now.is_empty()
                || direction == Direction::Wider
                || matches!(target, Target::New(_))))
    {
        return Err(Refusal::Changed);
    }
    let mut sources: Vec<Source> = Vec::new();
    let mut computers = Vec::new();
    for tool in &limits_now {
        if tool.computer_id.is_empty() || tool.module_id != tool.source.module() {
            return Err(Refusal::Other);
        }
        sources.push(tool.source.into());
        computers.push(tool.computer_id.clone());
    }
    computers.extend(waiting.into_iter().map(|row| row.computer_id));
    computers.sort();
    computers.dedup();
    sources.sort();
    sources.dedup();
    Ok(Prepared {
        key: ReviewKey {
            id: review_id,
            digest,
        },
        expires_ms: expires_at_ms,
        affected_computers: computers.iter().map(|id| names.computer(id)).collect(),
        limit: (!sources.is_empty()).then_some(AccessLimit {
            to: sources,
            from_ms: effective_ms,
        }),
        direction,
        verifies: needs_presence,
    })
}
