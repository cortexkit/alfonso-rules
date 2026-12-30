//! One request to install something, from the yes to its end. It outlives the sheet, and the app.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::events::{ApplyId, AskId, Asked, Millis, What};
use crate::limits::SIGNED_ROOM;
use crate::page::NotSent;
use crate::refusal::Refusal;
use crate::review::PackageKind;

/// What of a request is written down before it goes out. The same bytes go each time, so everything that they're made of is here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    /// The name of the request at the computer.
    pub key: String,
    pub asked: Asked,
    /// The number of the review.
    pub review: String,
    /// The computer's digest of it.
    pub digest: String,
    /// Our own digest of what was on the page.
    pub content: String,
    /// What was chosen.
    pub selections: BTreeMap<String, Vec<String>>,
    /// The permissions behind the ticks, without their signatures. Those are in [`Request::containers`], and lie in a sealed place.
    pub grants: Vec<SignedGrant>,
    /// Until when the computers take them, by the clock of the computer that has made them. `None` without any.
    pub deliver_until: Option<Millis>,
    /// The time of day of the yes.
    pub at: Millis,
}

/// One permission that was signed, by what it can be known again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SignedGrant {
    /// The key of the list whose ticks it's for.
    pub section: String,
    /// Its id.
    pub id: String,
    /// The digest of its record.
    pub digest: String,
}

/// The signed permissions of a request, in the order of [`Record::grants`].
///
/// They are written down and not only sent, because **a signature is never made twice for the same yes:** a second one has other bytes,
/// and the computer would take it for another request. And they are as good as the permissions themselves, so they lie sealed, apart from
/// the record. Without them the record still says what was asked for, and the computer can be asked what became of it.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Containers {
    /// They are here. None for a request that needs no signature.
    Here(Vec<String>),
    /// The app has started anew, and nobody has brought them back yet.
    NotYet,
    /// The seal is broken, or they are gone. The request can't go once more.
    Gone,
}

/// Without the containers, which hold the signature.
impl fmt::Debug for Containers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Here(all) => write!(f, "Here({})", all.len()),
            Self::NotYet => f.write_str("NotYet"),
            Self::Gone => f.write_str("Gone"),
        }
    }
}

/// So much room these requests have left for the signed permissions of another one.
pub(crate) fn room_beside(requests: &[Request]) -> usize {
    let taken: usize = requests.iter().map(|its| its.containers.size()).sum();
    SIGNED_ROOM.saturating_sub(taken)
}

impl Containers {
    /// What is to be kept sealed. `None` without a signature.
    pub fn to_text(&self) -> Option<String> {
        match self {
            // There's nothing in it that JSON can't hold.
            Self::Here(all) if !all.is_empty() => serde_json::to_string(all).ok(),
            _ => None,
        }
    }

    /// So many bytes they take in the sealed place.
    pub fn size(&self) -> usize {
        match self {
            Self::Here(all) => all.iter().map(|its| its.len() + 3).sum(),
            Self::NotYet | Self::Gone => 0,
        }
    }

    /// `kept` is what was found in the sealed place, for a record with so many permissions.
    pub fn from_text(kept: Option<&str>, count: usize) -> Self {
        let read: Option<Vec<String>> = kept.and_then(|kept| serde_json::from_str(kept).ok());
        read.filter(|all| all.len() == count)
            .map_or(Self::Gone, Self::Here)
    }
}

/// How a record stands in the store. A name must never change its meaning, because an older version of the app may have written it.
#[derive(Serialize, Deserialize)]
struct Stored {
    v: u32,
    computer: String,
    what: String,
    from: Option<String>,
    kind: String,
    name: String,
    version: String,
    /// The digest of a skill from GitHub.
    skill: Option<String>,
    title: Option<String>,
    review: String,
    digest: String,
    content: String,
    selections: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    grants: Vec<SignedGrant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deliver_until: Option<Millis>,
    at: Millis,
}

impl Record {
    pub fn to_text(&self) -> String {
        let (what, from) = match &self.asked.what {
            What::Add => ("add", None),
            What::Update { from } => ("update", from.clone()),
            What::ApproveHere => ("approve_here", None),
        };
        let stored = Stored {
            v: 1,
            computer: self.asked.computer.clone(),
            what: what.to_owned(),
            from,
            kind: self.asked.kind.word().to_owned(),
            name: self.asked.name.clone(),
            version: self.asked.version.clone(),
            skill: self.asked.content.clone(),
            title: self.asked.title.clone(),
            review: self.review.clone(),
            digest: self.digest.clone(),
            content: self.content.clone(),
            selections: self.selections.clone(),
            grants: self.grants.clone(),
            deliver_until: self.deliver_until,
            at: self.at,
        };
        // There's nothing in it that JSON can't hold.
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// `None` for one that this version can't read.
    pub fn from_text(key: &str, text: &str) -> Option<Self> {
        let stored: Stored = serde_json::from_str(text).ok()?;
        let what = match stored.what.as_str() {
            "add" => What::Add,
            "update" => What::Update { from: stored.from },
            "approve_here" => What::ApproveHere,
            _ => return None,
        };
        (stored.v == 1).then_some(Self {
            key: key.to_owned(),
            asked: Asked {
                computer: stored.computer,
                what,
                kind: PackageKind::from_word(&stored.kind),
                name: stored.name,
                version: stored.version,
                content: stored.skill,
                title: stored.title,
            },
            review: stored.review,
            digest: stored.digest,
            content: stored.content,
            selections: stored.selections,
            grants: stored.grants,
            deliver_until: stored.deliver_until,
            at: stored.at,
        })
    }
}

/// A request without a last word, or with one that the person hasn't seen.
#[derive(Debug)]
pub(crate) struct Request {
    pub record: Record,
    /// From this moment on the review is over. `None` after a start of the app, when nothing goes out by itself any more.
    pub last: Option<Millis>,
    pub containers: Containers,
    pub step: Step,
}

#[derive(Debug)]
pub(crate) enum Step {
    /// The record is being written. Nothing has gone out.
    Storing {
        /// Something has shown meanwhile that the review can't be trusted.
        is_spoiled: bool,
    },
    /// It's out.
    Out(ApplyId),
    /// Nobody knows what became of it.
    Doubt {
        /// The question that is out.
        asks: Option<AskId>,
        /// When the next one goes.
        next: Option<Millis>,
        /// How many have brought nothing.
        tries: u32,
    },
    /// The computer has never heard of it.
    NeverArrived,
    /// A computer has said that it's done.
    Saved {
        /// When. Only what a computer says later is about this installation.
        since: Millis,
    },
    Refused(Refusal),
    NotSent(NotSent),
}

impl Step {
    pub const DOUBT: Self = Self::Doubt {
        asks: None,
        next: None,
        tries: 0,
    };

    /// Whether nothing more becomes of it by itself.
    pub fn is_over(&self) -> bool {
        matches!(
            self,
            Self::NeverArrived | Self::Saved { .. } | Self::Refused(_) | Self::NotSent(_)
        )
    }
}
