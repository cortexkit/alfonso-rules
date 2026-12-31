//! What the account's push service answers.

use serde::Deserialize;

/// Whether the service offers this phone to remove a computer: the value of a reply's `CK-Account-Features`.
///
/// Without it the service would answer as if the computer didn't exist.
pub fn offered(features: &str) -> bool {
    features
        .split(',')
        .any(|feature| feature.trim() == "removals-other")
}

/// One of the account's two lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roster {
    /// The devices that connect to each other.
    Devices,
    /// The keys that computers use at the account.
    Keys,
}

/// One place that a device has in the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// In which list.
    pub roster: Roster,
    /// Its id there.
    pub id: String,
}

/// A reply of the service, whatever its status is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reply<'a> {
    /// The HTTP status.
    pub status: u16,
    /// The body.
    pub body: &'a [u8],
    /// `CK-Removal-Scope`.
    pub scope: Option<&'a str>,
    /// `CK-Removal-Entries`.
    pub entries: Option<&'a str>,
    /// `CK-Last-Approver`.
    pub last_approver: Option<&'a str>,
}

/// What became of a request.
#[derive(Clone, Copy, Debug)]
pub enum Came<'a> {
    /// The service answered.
    Reply(Reply<'a>),
    /// The request never left the phone.
    NotSent,
    /// Nobody knows whether it arrived.
    Lost,
}

/// A row of the account's list of devices.
#[derive(Clone, Copy, Debug)]
pub struct Listed<'a> {
    /// The device's id.
    pub id: &'a str,
    /// The system it runs on.
    pub platform: &'a str,
    /// Whether other devices can connect to it (`fed-serve`). Those are computers that the phone lists already.
    pub serves: bool,
}

/// How far a removal goes, and what the person has to know before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Facts {
    // Only the raw transport gives us the registration generation for a renewed challenge.
    target: Option<Target>,
    /// The service knows that nothing of the device is left.
    pub whole: bool,
    pub entries: Vec<Entry>,
    /// Nobody could approve a new device afterwards.
    pub last_approver: bool,
}

/// A fresh challenge gets a new removal id, but it must still name the same account and key generation.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Target {
    account: String,
    target_roster: String,
    target_device_id: String,
    target_approval_generation: String,
    target_approval_fingerprint: String,
    ed25519_pubkey_hex: String,
    x25519_pubkey_hex: String,
    kind: String,
}

impl Facts {
    pub(crate) fn checked(whole: bool, entries: Vec<Entry>, last_approver: bool) -> Self {
        Self {
            target: None,
            whole,
            entries,
            last_approver,
        }
    }
}

fn whole(scope: &str) -> Option<bool> {
    match scope {
        "account" => Some(true),
        "entry" => Some(false),
        _ => None,
    }
}

/// Why the service did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The computer isn't in this list any more.
    Gone,
    /// What it would remove isn't what the person was shown.
    Changed,
    /// The challenge ended before the signature came.
    TooLate,
    /// The phone cannot remove a target of this kind.
    NotAllowed,
    /// Too many requests were made.
    TooMany,
    /// The phone has no approval key at the account.
    NoKey,
    /// The phone itself was removed.
    PhoneRemoved,
    /// A definite refusal without a more specific explanation.
    Other,
}

impl Refusal {
    /// The refusal in the words of a client library that has read the reply itself: its HTTP status and the service's code.
    pub fn of(status: u16, code: &str) -> Self {
        match (status, code) {
            (404, "target_not_found") => Self::Gone,
            (409, "removal_changed") => Self::Changed,
            (409, "challenge_expired") => Self::TooLate,
            (403, "target_not_allowed") => Self::NotAllowed,
            (429, _) => Self::TooMany,
            (403, "action_key_required") => Self::NoKey,
            (401, "approver_removed") => Self::PhoneRemoved,
            _ => Self::Other,
        }
    }
}

/// What the person's decision led to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Removed {
    pub whole: bool,
    /// Every other device knows it.
    pub finished: bool,
    pub entries: Vec<Entry>,
}

fn entries(header: &str) -> Option<Vec<Entry>> {
    header
        .split(',')
        .map(|entry| {
            let (roster, id) = entry.trim().split_once(':')?;
            let roster = match roster {
                "rendezvous" => Roster::Devices,
                "machine" => Roster::Keys,
                _ => return None,
            };
            (!id.is_empty()).then(|| Entry {
                roster,
                id: id.to_owned(),
            })
        })
        .collect()
}

pub(crate) fn asks_for(entries: &[Entry], device: &str) -> bool {
    entries
        .first()
        .is_some_and(|entry| entry.roster == Roster::Devices && entry.id == device)
}

/// The challenge for removing `device`, or nothing when it is about anything else. The one who signs checks the rest of it.
pub(crate) fn challenge(reply: &Reply<'_>, device: &str) -> Option<(String, String, Facts)> {
    #[derive(Deserialize)]
    struct Challenge<'a> {
        action: &'a str,
        removal_id: String,
        #[serde(flatten)]
        target: Target,
    }
    let body = std::str::from_utf8(reply.body).ok()?;
    let challenge: Challenge<'_> = serde_json::from_str(body).ok()?;
    let entries = entries(reply.entries?)?;
    let whole = whole(reply.scope?)?;
    let target = challenge.target;
    let is_ours = challenge.action == "authorize"
        && !challenge.removal_id.is_empty()
        && target.kind == "revoke"
        && target.target_roster == "rendezvous"
        && target.target_device_id == device
        && asks_for(&entries, device);
    is_ours.then(|| {
        let facts = Facts {
            target: Some(target),
            whole,
            entries,
            last_approver: reply.last_approver == Some("true"),
        };
        (body.to_owned(), challenge.removal_id, facts)
    })
}

/// A reply only confirms the exact removal requested, including every entry the phone will forget.
pub(crate) fn removed(body: &[u8], removal_id: &str, facts: &Facts) -> Option<Removed> {
    #[derive(Deserialize)]
    struct Row {
        roster: String,
        device_id: String,
    }
    #[derive(Deserialize)]
    struct View {
        state: String,
        removal_id: String,
        #[serde(flatten)]
        target: Target,
    }
    #[derive(Deserialize)]
    struct Stored {
        removal: View,
        scope: String,
        entries: Vec<Row>,
    }
    let stored: Stored = serde_json::from_slice(body).ok()?;
    if stored.removal.removal_id != removal_id
        || Some(&stored.removal.target) != facts.target.as_ref()
        || whole(&stored.scope)? != facts.whole
    {
        return None;
    }
    let entries: Vec<Entry> = stored
        .entries
        .into_iter()
        .map(|row| {
            let roster = match row.roster.as_str() {
                "rendezvous" => Roster::Devices,
                "machine" => Roster::Keys,
                _ => return None,
            };
            Some(Entry {
                roster,
                id: row.device_id,
            })
        })
        .collect::<Option<_>>()?;
    let finished = match stored.removal.state.as_str() {
        "removed" => true,
        "retiring" => false,
        _ => return None,
    };
    (entries == facts.entries).then_some(Removed {
        whole: facts.whole,
        finished,
        entries,
    })
}

/// Reads a reply that is neither a success nor a failure of the service itself.
pub(crate) fn refusal(status: u16, body: &[u8]) -> Refusal {
    #[derive(Deserialize)]
    struct Problem {
        error: String,
    }
    let code = serde_json::from_slice::<Problem>(body).map(|problem| problem.error);
    Refusal::of(status, code.as_deref().unwrap_or(""))
}
