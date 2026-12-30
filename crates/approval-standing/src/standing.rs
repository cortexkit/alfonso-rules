//! What a computer says about the phone's key, and what a page makes of it.

use serde::Deserialize;

/// How the phone's key stands at one computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Standing {
    /// Approvals with it count.
    Counts,
    /// The person still has to say yes to this phone on the computer. The question comes there only with the next approval that this phone
    /// signs.
    Waits,
    /// The computer doesn't take it, for example because the person has said no there.
    NotListed,
    /// Nobody can say it now: the computer couldn't, has said something that this version doesn't know, or wasn't asked.
    #[default]
    NotKnown,
    /// This phone has registered no key there.
    NoKey,
}

/// What a page of changed settings or of "Verify it's you" has to say about this phone. There are no other notes, and for every other
/// [`Standing`] the page stays as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Note {
    /// The person still has to say yes to this phone on the computer.
    Waits,
    /// No answer from this phone counts there.
    NotListed,
}

impl Standing {
    /// What a page has to say about it, if anything.
    pub fn note(self) -> Option<Note> {
        match self {
            Self::Waits => Some(Note::Waits),
            Self::NotListed => Some(Note::NotListed),
            Self::Counts | Self::NotKnown | Self::NoKey => None,
        }
    }
}

/// What the sheet "Verify it's you" shows about this phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verify {
    /// What stands above the buttons, if anything.
    pub note: Option<Note>,
    /// Whether the phone may offer its yes. If not, the sheet has only "Close", and a check of the person that is under way is closed.
    pub may_say_yes: bool,
}

/// What the sheet "Verify it's you" makes of the standing. Unlike a changed setting, the computer doesn't keep this yes until its owner has
/// allowed the phone: it drops it. So there's nothing to say yes to in either case.
pub fn verify(standing: Standing) -> Verify {
    let note = standing.note();
    Verify {
        note,
        may_say_yes: note.is_none(),
    }
}

/// The reply to [`STANDING`](crate::STANDING).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    /// What it says.
    pub standing: Standing,
    /// The key that it's about, in 64 hex digits. `None` without a registered key, and if the reply can't be read.
    pub fingerprint: Option<String>,
}

/// A member that isn't here could change the meaning of the others, so a reply with one isn't read.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    approving: String,
    fingerprint: Option<String>,
}

/// Reads the body of a reply. Whatever this version doesn't know in it means [`Standing::NotKnown`].
pub fn read(reply: &[u8]) -> Reply {
    let Ok(raw) = serde_json::from_slice::<Raw>(reply) else {
        return Reply::default();
    };
    let is_there = raw.fingerprint.is_some();
    if !raw.fingerprint.as_deref().is_none_or(is_fingerprint) {
        return Reply::default();
    }
    let standing = match (raw.approving.as_str(), is_there) {
        ("counts", true) => Standing::Counts,
        ("waits", true) => Standing::Waits,
        ("not_listed", true) => Standing::NotListed,
        ("no_key", false) => Standing::NoKey,
        _ => Standing::NotKnown,
    };
    Reply {
        standing,
        fingerprint: raw.fingerprint,
    }
}

fn is_fingerprint(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
