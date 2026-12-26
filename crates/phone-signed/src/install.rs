//! The card of an automation that asks for something the person has to sign.
//!
//! It asks in two ways, and one card can have both. A **permission** is the vault's own unsigned record, and each takes a
//! signature. A **request** is a statement of the vault, for example for a connection, and one envelope takes all of them
//! together. The automation needs everything it asks for, so there's nothing to switch off.
//!
//! **Only these are signed.** They name the automation by its id, installation, version and code. The title, the
//! description, the program and all else on the card isn't signed by anybody, and this crate says nothing about it.

use cingulate_grant::PayloadKind;
use cingulate_statements::{Body, Duration, FlowIdentity, Statement, StatementSet};

use crate::{
    card::{
        Choice, Expected, Facts, Frame, Lasts, NotHere, Offer, OnlyNo, Place, Reach, Reading, What,
    },
    entry::{Entry, Served, facts},
    hidden::visible,
    json::{Json, Members},
    permission::{Automation, Decision, Destination, Holder, Permission},
    statement::{PART, destination, ends_at_ms, fits, hides_something, together, vault},
};

/// The vault. Nobody else makes permissions for an installation.
const VAULT: &str = "claustrum";
/// Of permissions and requests together.
const MAX_PARTS: usize = 16;

/// An automation and what it may use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    /// The version that everything here is for.
    pub automation: Automation,
    /// Whether it runs on the computer that has sent the card.
    pub runs_on: RunsOn,
    /// Each one takes a signature. Never shortened.
    pub permissions: Vec<InstallPermission>,
    /// All of them together take one signature, which goes to the vault first. Never shortened.
    pub requests: Vec<InstallRequest>,
    /// The vault that the requests are from: `fed-computer:` and 32 digits, which isn't a machine id. `None` without
    /// requests.
    pub vault: Option<String>,
}

/// Where an automation runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunsOn {
    /// On the computer that has sent its card.
    ThisComputer,
    /// On another one. Such a card can't be allowed.
    OtherComputer,
    /// The caller didn't know the computer's machine id, so the page has to name [`Automation::computer`].
    NotKnown,
    /// On the computer with this id, `fed-computer:` and 32 digits. The vault's requests name it so, and only the caller
    /// can tell which one of its paired computers that is.
    Member(String),
}

/// One permission of an automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallPermission {
    /// The vault's id for the request. It isn't signed.
    pub request_id: String,
    /// The permission. It has one row and one record.
    pub permission: Permission,
}

/// Something that an automation wants from the vault. All of it is signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallRequest {
    /// The vault's id for it.
    pub id: String,
    /// What it wants.
    pub wants: InstallWants,
    /// Everywhere it may be sent to.
    pub goes_to: Destination,
    /// The HTTP methods that it may be used with. Empty for a login.
    pub methods: Vec<String>,
    /// How long. There's only one length for an automation.
    pub lasts: Lasts,
    /// When the request ends, by the clock of the vault's computer.
    pub ends_at_ms: i64,
}

/// What an automation wants to use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallWants {
    /// A saved secret.
    Secret {
        /// The name that the person gave it.
        name: String,
        /// Which saved version of it.
        secret_version: String,
    },
    /// A key of an account that the vault keeps, for example for a model.
    SavedKey {
        /// Its name.
        name: String,
        /// The vault's id of it.
        id: String,
        /// Which saved version of it.
        key_version: String,
    },
    /// A connection to a service.
    Connection {
        /// Its name.
        name: String,
        /// The service.
        provider: String,
        /// The vault's id of it.
        reference: String,
    },
}

/// What is signed for an installation.
struct Parts {
    permissions: Vec<Entry>,
    requests: Option<StatementSet>,
}

pub(crate) fn read(mut frame: Frame<'_>, place: &Place) -> Reading {
    let install = frame
        .members
        .raw("flowInstall")
        .ok()
        .flatten()
        .and_then(Members::of);
    let Some(install) = install else {
        frame.only_no.push(OnlyNo::Unreadable("flowInstall"));
        return frame.finish(None, Vec::new(), None);
    };
    let secrets = match install.json("secrets") {
        Ok(None) => return Reading::NotHere(NotHere::PlainInstall),
        Ok(Some(secrets)) => secrets,
        Err(_) => {
            frame.only_no.push(OnlyNo::Unreadable("secrets"));
            return frame.finish(None, Vec::new(), None);
        }
    };
    let entries = secrets.list().unwrap_or_default();
    match parts(&install, entries, place) {
        Ok((facts, parts)) => {
            let requests = parts.requests.as_ref().map(StatementSet::statements);
            if parts.permissions.iter().any(|entry| entry.hides)
                || requests.unwrap_or_default().iter().any(hides_something)
            {
                frame.only_no.push(OnlyNo::HiddenCharacters);
            }
            if facts.runs_on == RunsOn::OtherComputer {
                frame.only_no.push(OnlyNo::OtherComputer);
            }
            let yes = match frame.ids("grant")[..] {
                [id] => id.to_owned(),
                _ => String::new(),
            };
            let no = frame.ids("decline").first().map(|id| (*id).to_owned());
            frame.check_options(&[
                Expected::new(yes.as_str(), "grant"),
                Expected::new(no.unwrap_or_default(), "decline"),
            ]);
            let offer = offer(yes, &facts, parts);
            frame.finish(Some(Facts::Install(facts)), vec![offer], None)
        }
        Err(why) => {
            frame.only_no.push(why);
            frame.finish(None, Vec::new(), None)
        }
    }
}

fn offer(yes: String, facts: &Install, parts: Parts) -> Offer {
    let (lasts, reach) = match (&facts.vault, parts.permissions.is_empty()) {
        (None, _) => (None, Reach::ListedComputers),
        (Some(vault), true) => (
            Some(Lasts::WhileInstalled),
            Reach::OnlyVault {
                vault: vault.clone(),
            },
        ),
        (Some(_), false) => (None, Reach::EachPart),
    };
    Offer {
        option: yes.clone(),
        choice: Choice {
            id: yes,
            lasts,
            workers: None,
            reach,
            reaches_far: false,
            grant_id: None,
        },
        what: match parts.requests {
            None => What::Each(parts.permissions),
            Some(set) => What::Statements {
                set,
                // The library takes no other length for an automation.
                duration: Duration::Version,
                permissions: parts.permissions,
            },
        },
    }
}

fn parts(
    install: &Members<'_>,
    entries: &[Json],
    place: &Place,
) -> Result<(Install, Parts), OnlyNo> {
    if !(1..=MAX_PARTS).contains(&entries.len()) {
        return Err(OnlyNo::Unreadable("secrets"));
    }
    let (of_requests, of_permissions): (Vec<&Json>, Vec<&Json>) =
        (entries.iter()).partition(|entry| entry.member(PART).is_some());
    let requests = requests(&of_requests)?;
    let (ids, read) = permissions(&of_permissions)?;
    if let Some(set) = &requests {
        let statements = set.statements();
        let twice = statements
            .iter()
            .any(|one| ids.iter().any(|id| id == one.request_id()));
        // A vault makes permissions only on a new computer, and there each of its statements says "fleet", too.
        let two_ways = !ids.is_empty() && statements.iter().any(|one| !one.is_fleet());
        if twice || two_ways {
            return Err(OnlyNo::Contradiction("secrets"));
        }
    }

    let all = facts(&read, place)?;
    let of_rows = match all.as_slice() {
        [] => None,
        all => Some(one_automation(all).ok_or(OnlyNo::Contradiction("holder"))?),
    };
    let of_statements = match &requests {
        None => None,
        Some(set) => Some(of_the_first(set)?),
    };
    let same = |one: &Automation, other: &Automation| {
        let ids = |of: &Automation| {
            (
                of.flow_id.clone(),
                of.install_id.clone(),
                of.version,
                of.code_hash.clone(),
            )
        };
        ids(one) == ids(other)
    };
    let automation = match (of_rows, of_statements) {
        (Some(one), Some((other, _))) if !same(&one, &other) => {
            return Err(OnlyNo::Contradiction("flow_identity"));
        }
        (Some(one), _) => one,
        (None, Some((one, _))) => one,
        (None, None) => return Err(OnlyNo::Unreadable("secrets")),
    };
    if !is_the_cards(install, &automation) {
        return Err(OnlyNo::Contradiction("flow_identity"));
    }
    let runs_on = match (&automation.computer, place.this_machine(), &requests) {
        (Some(computer), Some(id), _) if *id == *computer.machine_id => RunsOn::ThisComputer,
        (Some(_), Some(_), _) => RunsOn::OtherComputer,
        (Some(_), None, _) | (None, _, None) => RunsOn::NotKnown,
        (None, _, Some(set)) => RunsOn::Member(of_the_first(set)?.1),
    };
    let statements = requests
        .as_ref()
        .map(StatementSet::statements)
        .unwrap_or_default();
    let facts = Install {
        automation,
        runs_on,
        permissions: (ids.into_iter().zip(all))
            .map(|(request_id, permission)| InstallPermission {
                request_id,
                permission,
            })
            .collect(),
        requests: statements.iter().map(request).collect::<Result<_, _>>()?,
        vault: (statements.first()).and_then(|first| vault(first).map(visible)),
    };
    let parts = Parts {
        permissions: read.into_iter().map(|(entry, _)| entry).collect(),
        requests,
    };
    Ok((facts, parts))
}

/// The statements among the parts. One that can't be read takes all with it, because an automation gets everything or
/// nothing.
fn requests(entries: &[&Json]) -> Result<Option<StatementSet>, OnlyNo> {
    if entries.is_empty() {
        return Ok(None);
    }
    let texts: Option<Vec<(&str, &str)>> = (entries.iter())
        // An entry that is both would be shown as one of them.
        .filter(|entry| entry.member("grant").is_none())
        .map(|entry| {
            Some((
                entry.member("request_id")?.text()?,
                entry.member(PART)?.text()?,
            ))
        })
        .collect();
    let texts = (texts.filter(|texts| texts.len() == entries.len()))
        .ok_or(OnlyNo::Unreadable("secrets"))?;
    together(texts).map(Some)
}

/// What [`identity`] says of the first statement of a set, which stands for all of them.
fn of_the_first(set: &StatementSet) -> Result<(Automation, String), OnlyNo> {
    let first = set.statements().first();
    identity(first.ok_or(OnlyNo::Unreadable("statements"))?)
}

/// The automation that a statement names, and the id of the computer that it runs on. All statements of a set name the same.
fn identity(statement: &Statement) -> Result<(Automation, String), OnlyNo> {
    let (flow, runs_on): (&FlowIdentity, &str) = match statement.body() {
        Body::FlowSecret(asked) => (
            &asked.flow,
            asked
                .asking_member_id
                .as_deref()
                .unwrap_or(&asked.member_id),
        ),
        Body::FlowCredential(asked) => (&asked.flow, &asked.member_id),
        Body::FlowConnection(asked) => (&asked.flow, &asked.member_id),
        // A Fonso's request, or one of a program. Neither belongs to an automation.
        _ => return Err(OnlyNo::Contradiction(PART)),
    };
    let automation = Automation {
        flow_id: visible(&flow.flow_id),
        install_id: visible(&flow.install_id),
        version: i64::try_from(flow.version).map_err(|_| OnlyNo::Unreadable(PART))?,
        code_hash: visible(&flow.code_hash),
        computer: None,
    };
    Ok((automation, visible(runs_on)))
}

fn request(statement: &Statement) -> Result<InstallRequest, OnlyNo> {
    let (wants, written) = match statement.body() {
        Body::FlowSecret(asked) => {
            if !fits(&asked.secret.kind, &asked.destination) {
                return Err(OnlyNo::Contradiction("secret"));
            }
            let wants = InstallWants::Secret {
                name: visible(&asked.secret.name),
                secret_version: visible(&asked.secret.incarnation),
            };
            (wants, &asked.destination)
        }
        Body::FlowCredential(asked) => {
            let wants = InstallWants::SavedKey {
                name: visible(&asked.credential.name),
                id: visible(&asked.credential.id),
                key_version: visible(&asked.credential.incarnation),
            };
            (wants, &asked.destination)
        }
        Body::FlowConnection(asked) => {
            let wants = InstallWants::Connection {
                name: visible(&asked.connection.name),
                provider: visible(&asked.connection.provider),
                reference: visible(&asked.connection.connect_ref),
            };
            (wants, &asked.destination)
        }
        _ => return Err(OnlyNo::Contradiction(PART)),
    };
    let (goes_to, methods) = destination(written);
    Ok(InstallRequest {
        id: statement.request_id().to_owned(),
        wants,
        goes_to,
        methods,
        lasts: Lasts::WhileInstalled,
        ends_at_ms: ends_at_ms(statement),
    })
}

/// The vault's ids of the permissions, and the permissions in the same order, each with the names on the card.
type Permissions = (Vec<String>, Vec<(Entry, Served)>);

/// The permissions among the parts.
fn permissions(entries: &[&Json]) -> Result<Permissions, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("secrets");
    let mut request_ids: Vec<String> = Vec::new();
    let mut read: Vec<(Entry, Served)> = Vec::new();
    for entry in entries {
        let entry = entry
            .closed(&["request_id", "grant"], &[])
            .ok_or(unreadable)?;
        let id = entry
            .member("request_id")
            .and_then(Json::text)
            .filter(|id| is_ulid(id));
        let id = id.ok_or(unreadable)?;
        let grant = (entry.member("grant"))
            .and_then(|grant| grant.closed(&["record_b64url", "payload_b64url"], &["rows"]))
            .ok_or(unreadable)?;
        let permission = Entry::read(grant)?;
        let names = Served::of_rows(grant.member("rows"));
        let payload = &permission.payload;
        if payload.issuer() != VAULT
            || payload.kind() != PayloadKind::V2
            || payload.decision() != Decision::Use
            || payload.rows().len() != 1
        {
            return Err(OnlyNo::Contradiction("grant"));
        }
        let twice = request_ids.iter().any(|there| there == id)
            || (read.iter()).any(|(there, _)| there.facts.grant_id == permission.facts.grant_id);
        let other_fleet =
            (read.first()).is_some_and(|(there, _)| there.facts.fleet != permission.facts.fleet);
        if twice || other_fleet {
            return Err(OnlyNo::Contradiction("secrets"));
        }
        request_ids.push(id.to_owned());
        read.push((permission, names));
    }
    Ok((request_ids, read))
}

/// The automation that every row names.
fn one_automation(permissions: &[Permission]) -> Option<Automation> {
    let mut found: Option<&Automation> = None;
    for row in permissions.iter().flat_map(|permission| &permission.rows) {
        let Holder::Automation(this) = &row.holder else {
            return None;
        };
        if *found.get_or_insert(this) != this {
            return None;
        }
    }
    found.cloned()
}

/// Whether the card is about the same automation as the permissions. It names it in one member, and older parts of the
/// system read some of the same facts from three others.
fn is_the_cards(install: &Members<'_>, signed: &Automation) -> bool {
    let version = Json::Number(signed.version.to_string());
    let text = |text: &str| Json::Text(text.to_owned());
    let identity = Json::Object(vec![
        ("flow_id".to_owned(), text(&signed.flow_id)),
        ("install_id".to_owned(), text(&signed.install_id)),
        ("version".to_owned(), version.clone()),
        ("code_hash".to_owned(), text(&signed.code_hash)),
    ]);
    let is = |name: &str, expected: &Json, needed: bool| match install.json(name) {
        Ok(Some(there)) => there.same(expected),
        Ok(None) => !needed,
        Err(_) => false,
    };
    is("flow_identity", &identity, true)
        && is("flow_id", &text(&signed.flow_id), false)
        && is("version", &version, false)
        && is("code_hash", &text(&signed.code_hash), false)
}

/// The form of the vault's request ids: 26 signs of an alphabet without I, L, O and U. The first one is at most 7, because
/// there are only 128 bits.
fn is_ulid(text: &str) -> bool {
    text.len() == 26
        && (text.bytes().next()).is_some_and(|first| first <= b'7')
        && (text.bytes()).all(|sign| {
            sign.is_ascii_digit()
                || (sign.is_ascii_uppercase() && !matches!(sign, b'I' | b'L' | b'O' | b'U'))
        })
}
