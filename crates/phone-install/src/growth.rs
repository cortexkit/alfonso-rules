//! The new access a review says an automation would gain. Only the access comparison identifies permissions;
//! the other rows describe changes like a new schedule or script, not access the person must explicitly allow.

use cortexkit_causes::{Phrase, Text};
use phone_approval::hidden::{is_blank, is_faithful};
use phone_approval::unseen::line;
use serde::Deserialize;
use serde_json::{Value, value::RawValue};

use crate::reading::{Notes, Reader, Wrong};
use crate::review::Prose;

/// An operation named by Automations in the comparison of access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessOperation {
    /// The service's id.
    pub service: String,
    /// The exact name within the service. Show it even when the publisher supplies a description.
    pub name: String,
    /// The publisher's description, if sent.
    pub text: Option<Prose>,
}

/// Who a new permission applies to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recipient {
    /// The Fonso running the automation.
    Running,
    /// The Fonsos in its audience.
    Audience,
    /// The recipient named in the review.
    Named {
        /// Its name.
        name: String,
    },
}

/// One thing that a flow may do and couldn't before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum More {
    /// Use a new operation.
    OperationAdded(AccessOperation),
    /// Change data with an operation.
    OperationMutates(AccessOperation),
    /// Spend money on model calls (`model_cost_usd`, not a named service operation).
    ModelSpend {
        /// The publisher's description, if sent.
        text: Option<Prose>,
    },
    /// Spend money on model calls with an operation.
    OperationSpends(AccessOperation),
    /// Use an operation on behalf of another Fonso.
    DelegateAdded(AccessOperation),
    /// Act on additional boards.
    AdditionalBoards,
    /// Read additional boards.
    ReadAdditionalBoards,
    /// Check the status of additional Fonsos.
    AdditionalStatus,
    /// Act on more Fonsos per run, up to this number.
    MoreFonsosPerRun {
        /// The number.
        most: u64,
    },
    /// Reach a different Fonso.
    DifferentFonso,
    /// Reach Fonsos in a new workspace.
    NewWorkspace,
    /// Reach Fonsos across all workspaces.
    AllWorkspaces,
    /// Send summaries to an additional recipient.
    AdditionalSummaryRecipient,
    /// Post in an additional room.
    AdditionalRoom,
    /// End waits on a board.
    EndWaits,
    /// Wake a Fonso to deliver a summary.
    WakeForSummary,
    /// Include a summary with another message without waking the Fonso.
    SummaryWithMessage,
    /// Store a summary silently.
    SilentSummary,
    /// Send notices to the owner.
    OwnerNotices,
    /// Mark notices as needing attention.
    AttentionNotices,
    /// Wake this recipient during their quiet hours.
    BreakThrough(Recipient),
    /// Mention additional Fonsos in this room.
    RoomMentions {
        /// The room.
        room: String,
    },
    /// Read facts about Fonsos.
    ReadFacts,
    /// Read facts about this recipient.
    FactsAbout(Recipient),
    /// Read the private text of facts.
    ReadFactsText,
    /// Request a claim; Agent Coordination does not act on it.
    Claim {
        /// Who the claim is for.
        recipient: Recipient,
        /// What the claim is for.
        source_kind: String,
    },
    /// Access this additional folder.
    FolderAdded {
        /// The folder.
        folder: String,
    },
    /// Have more access to this folder.
    FolderWider {
        /// The folder.
        folder: String,
    },
    /// Write to this folder.
    FolderWrite {
        /// The folder.
        folder: String,
    },
    /// Contact this additional site.
    SiteAdded {
        /// The site.
        host: String,
    },
    /// Use another method on a site.
    SiteMethod {
        /// The site.
        host: String,
        /// The method.
        method: String,
    },
    /// Use an additional key.
    KeyAdded,
    /// Use a key for more types of requests.
    KeyWider,
    /// Send private content to this additional model provider.
    PrivateProvider {
        /// The provider.
        provider: String,
    },
    /// A model spending limit was removed.
    SpendingLimitRemoved,
    /// Spend more on model calls per run.
    MoreSpendingPerRun,
    /// Spend more on model calls.
    MoreSpending,
    /// Spend the allowed amount again sooner.
    ShorterSpendingWindow,
    /// Start when this source reports an event.
    EventTrigger {
        /// The source.
        source: String,
    },
    /// The template settings changed.
    TemplateSettingsChanged(TemplateSays),
    /// The flow template changed.
    TemplateChanged(TemplateSays),
}

/// What exactly a template allows more, as Automations says it. An older computer says neither.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TemplateSays {
    /// One phrase for each change, for a page in the person's language. They are all there, also when the text was cut.
    pub words: Vec<Phrase>,
    /// The same as an English text.
    pub text: Option<Prose>,
}

/// They come from JSON, which has no number that isn't equal to itself.
impl Eq for TemplateSays {}

impl Recipient {
    fn read(item: &str) -> Self {
        match item {
            "$self" => Self::Running,
            "$audience" => Self::Audience,
            _ => Self::Named { name: line(item) },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Claim {
    agent: String,
    source_kind: String,
}

impl More {
    pub(crate) fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let mut row = Reader::of(raw, place, &["kind", "item", "text", "words"], notes)?;
        let kind = growth_word(&mut row, "kind")?;
        let item = growth_word(&mut row, "item")?;
        if !is_faithful(&item, false) {
            row.wrong("item", Wrong::Hidden);
        }
        let mut more = match Self::read_item(&kind, &item, &row) {
            Ok(more) => more,
            Err(name) => {
                let word = (name == "kind").then(|| line(&kind));
                row.wrong(name, Wrong::NotKnown { word });
                return None;
            }
        };
        match &mut more {
            Self::OperationAdded(op)
            | Self::OperationMutates(op)
            | Self::OperationSpends(op)
            | Self::DelegateAdded(op) => op.text = row.maybe_prose("text"),
            Self::ModelSpend { text } => *text = row.maybe_prose("text"),
            Self::TemplateSettingsChanged(says) | Self::TemplateChanged(says) => {
                says.text = row.maybe_prose("text");
                says.words = row.maybe("words").map_or_else(Vec::new, phrases);
            }
            _ if row.has("text") => row.wrong("text", Wrong::NotKnown { word: None }),
            _ => {}
        }
        Some(more)
    }

    fn read_item(kind: &str, item: &str, row: &Reader<'_, '_>) -> Result<Self, &'static str> {
        let operation = || {
            let (service, name) = item.split_once('.').ok_or("item")?;
            if is_blank(service) || is_blank(name) || item.contains(' ') {
                return Err("item");
            }
            Ok(AccessOperation {
                service: line(service),
                name: line(name),
                text: None,
            })
        };
        Ok(match kind {
            "op_added" => Self::OperationAdded(operation()?),
            "op_mutate" => Self::OperationMutates(operation()?),
            "op_model_spend" if item == "model_cost_usd" => Self::ModelSpend { text: None },
            "op_model_spend" => Self::OperationSpends(operation()?),
            "delegate_added" => Self::DelegateAdded(operation()?),
            "target_added" => match item {
                "board" => Self::AdditionalBoards,
                "board_read" => Self::ReadAdditionalBoards,
                "status" => Self::AdditionalStatus,
                _ => return Err("item"),
            },
            "max_targets_higher" => Self::MoreFonsosPerRun {
                most: item.parse().map_err(|_| "item")?,
            },
            "audience_wider" => match item {
                "agent" => Self::DifferentFonso,
                "workspace" => Self::NewWorkspace,
                "global" => Self::AllWorkspaces,
                _ => return Err("item"),
            },
            "sink_added" => match item {
                "digest" => Self::AdditionalSummaryRecipient,
                "room" => Self::AdditionalRoom,
                "wait" => Self::EndWaits,
                _ => return Err("item"),
            },
            "digest_louder" => match item {
                "wake" => Self::WakeForSummary,
                "piggyback" => Self::SummaryWithMessage,
                "silent" => Self::SilentSummary,
                _ => return Err("item"),
            },
            "notice_sink_added" => fixed(item, "notice", Self::OwnerNotices)?,
            "notice_louder" => fixed(item, "attention", Self::AttentionNotices)?,
            "break_through" => Self::BreakThrough(Recipient::read(item)),
            "room_mentions_added" => Self::RoomMentions { room: line(item) },
            "facts_added" => fixed(item, "facts", Self::ReadFacts)?,
            "facts_target_added" => Self::FactsAbout(Recipient::read(item)),
            "facts_text" => fixed(item, "text", Self::ReadFactsText)?,
            "claims_added" => {
                let Claim { agent, source_kind } =
                    serde_json::from_str(item).map_err(|_| "item")?;
                if is_blank(&agent) || is_blank(&source_kind) {
                    return Err("item");
                }
                // Escapes can hide characters that are only visible to the reader after decoding the claim.
                if is_faithful(item, false)
                    && (!is_faithful(&agent, false) || !is_faithful(&source_kind, false))
                {
                    row.wrong("item", Wrong::Hidden);
                }
                Self::Claim {
                    recipient: Recipient::read(&agent),
                    source_kind: line(&source_kind),
                }
            }
            "root_added" => Self::FolderAdded { folder: line(item) },
            "root_wider" => Self::FolderWider { folder: line(item) },
            "root_write" => Self::FolderWrite { folder: line(item) },
            "web_host_added" => Self::SiteAdded { host: line(item) },
            "web_method_added" => {
                let (host, method) = item.split_once(' ').ok_or("item")?;
                if is_blank(host) || is_blank(method) || method.contains(' ') {
                    return Err("item");
                }
                Self::SiteMethod {
                    host: line(host),
                    method: line(method),
                }
            }
            // These items name serialized credential targets, not anything the person should see.
            "secret_added" => Self::KeyAdded,
            "secret_changed" => Self::KeyWider,
            "private_provider_added" => Self::PrivateProvider {
                provider: line(item),
            },
            "spend_cap_higher" => match item {
                "removed" => Self::SpendingLimitRemoved,
                "per_run" => Self::MoreSpendingPerRun,
                "usd" => Self::MoreSpending,
                "window" => Self::ShorterSpendingWindow,
                _ => return Err("item"),
            },
            "event_trigger_added" => Self::EventTrigger { source: line(item) },
            "template_changed" => match item {
                "params" => Self::TemplateSettingsChanged(TemplateSays::default()),
                "template" => Self::TemplateChanged(TemplateSays::default()),
                _ => return Err("item"),
            },
            _ => return Err("kind"),
        })
    }
}

/// All of them, or none: a list with a part missing would sound like less than what is allowed.
fn phrases(all: Vec<Value>) -> Vec<Phrase> {
    let phrase = |one: &Value| match Text::from_json(one) {
        Ok(Text::Phrase(phrase)) => Some(phrase),
        _ => None,
    };
    all.iter()
        .map(phrase)
        .collect::<Option<_>>()
        .unwrap_or_default()
}

fn growth_word(row: &mut Reader<'_, '_>, name: &str) -> Option<String> {
    let word = row
        .raw(name)
        .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
    if let Some(word) = word.filter(|word| !is_blank(word)) {
        return Some(word);
    }
    row.wrong(name, Wrong::NotKnown { word: None });
    None
}

fn fixed(item: &str, expected: &str, more: More) -> Result<More, &'static str> {
    (item == expected).then_some(more).ok_or("item")
}
