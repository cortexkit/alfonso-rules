//! What the app stores after the person's yes, so that a restart loses nothing.

use std::fmt;

use sentences::Millis;
use serde::{Deserialize, Serialize};

use crate::{Decision, TheirName};

const VERSION: u32 = 1;
/// More computers can't stand in one decision.
pub(crate) const MOST: usize = 50;

/// What is stored under the new computer's request once the person has said yes. The app keeps [`Kept::to_text`] on this device only. There's no
/// code in it and nothing that opens anything, but names, so it doesn't go into a log.
#[derive(Clone, PartialEq, Eq)]
pub struct Kept(pub(crate) Option<Record>);

/// How far the adding has got that is stored here. An app can store the phase in a field of its own and check later that it still fits the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The person said yes, and there's no receipt yet. After a restart that's declined.
    Deciding,
    /// The receipt is there, and the service has to hear of the approval.
    Approving,
    /// It's added, or can connect.
    Added,
    /// The person takes it back.
    Removing,
}

/// How far it got.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    /// The person said yes, and the decision is on its way to the new computer. As long as its receipt is missing nothing is approved, and a
    /// restart in this step declines.
    Deciding,
    /// The new computer's receipt is there. The approval goes to the service until that has answered, also after a restart.
    Approving,
    /// The service has the approval. For a computer that only gets connected, it has the signed statements by which the other computers accept
    /// the new one.
    Added {
        works_at: Option<Millis>,
        handed_out: bool,
    },
    /// The person takes it back.
    Removing { works_at: Option<Millis> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Listed {
    pub key: String,
    #[serde(with = "text")]
    pub name: TheirName,
    pub on_now: bool,
    /// Missing in what an older version has stored.
    #[serde(default)]
    pub asks_there: bool,
}

/// The question as it stood when the person said yes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ask {
    pub request: String,
    #[serde(with = "text")]
    pub name: TheirName,
    pub only_connects: bool,
    pub far: bool,
    pub computers: Vec<Listed>,
    /// Paired computers that don't accept an approval from this device. The new computer isn't connected with them.
    pub apart: Vec<Listed>,
    pub replaces: Option<Listed>,
}

impl Ask {
    pub(crate) fn decision(&self) -> Decision {
        Decision {
            request: self.request.clone(),
            name: self.name.clone(),
            only_connects: self.only_connects,
            from_other_network: self.far,
            computers: self.computers.iter().map(|one| one.key.clone()).collect(),
            replaces: self.replaces.as_ref().map(|one| one.key.clone()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    v: u32,
    pub ask: Ask,
    pub step: Step,
}

mod text {
    use serde::{Deserialize as _, Deserializer, Serializer};

    use crate::TheirName;

    pub fn serialize<S: Serializer>(name: &TheirName, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(name.as_str())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<TheirName, D::Error> {
        String::deserialize(from).map(TheirName::from)
    }
}

impl Kept {
    pub(crate) fn new(ask: Ask, step: Step) -> Self {
        Self(Some(Record {
            v: VERSION,
            ask,
            step,
        }))
    }

    /// The text to store.
    pub fn to_text(&self) -> String {
        self.0
            .as_ref()
            .and_then(|record| serde_json::to_string(record).ok())
            .unwrap_or_default()
    }

    /// What was stored. It never fails: a text that this version can't read becomes an adding that took too long, and approves nothing.
    pub fn from_text(text: &str) -> Self {
        let record = serde_json::from_str::<Record>(text).ok();
        Self(record.filter(|record| {
            record.v == VERSION
                && !record.ask.request.is_empty()
                && record.ask.computers.len() <= MOST
        }))
    }

    /// How far it got. `None` if it can't be read.
    pub fn phase(&self) -> Option<Phase> {
        self.0.as_ref().map(|record| match record.step {
            Step::Deciding => Phase::Deciding,
            Step::Approving => Phase::Approving,
            Step::Added { .. } => Phase::Added,
            Step::Removing { .. } => Phase::Removing,
        })
    }

    /// The new computer's request, under which this is stored. `None` if it can't be read: then the app deletes it.
    pub fn request(&self) -> Option<&str> {
        self.0.as_ref().map(|record| record.ask.request.as_str())
    }
}

impl fmt::Debug for Kept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("Kept");
        if let Some(record) = &self.0 {
            out.field("request", &record.ask.request)
                .field("step", &record.step);
        }
        out.finish_non_exhaustive()
    }
}
