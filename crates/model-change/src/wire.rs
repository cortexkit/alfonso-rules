//! Only the members that affect a choice or its words are read.

use cause_words::{Cause, Causes};
use sentences::Millis;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A selection as the runner sends and takes it. Display names do not belong here.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Selection {
    /// Routing provider id.
    pub provider: String,
    /// Model id.
    pub model: String,
    /// Effort id, when set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Speed tier, when set.
    #[serde(alias = "serviceTier", skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
}

impl Selection {
    fn named(&self) -> bool {
        !self.provider.trim().is_empty() && !self.model.trim().is_empty()
    }
}

/// The moment from which a selection counts.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelFrom {
    /// From the next request to the model, not the request already on its way.
    NextStep,
    /// After everything in this turn, including work with tools, is finished.
    NextRun,
}

impl ModelFrom {
    /// The value to send to the runner.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NextStep => "next_step",
            Self::NextRun => "next_run",
        }
    }
}

/// One cost, with only the values this reader knows.
#[derive(Clone, Debug, PartialEq)]
pub enum Cost {
    /// The new model cannot read past thoughts. The work itself stays.
    ReasoningLost,
    /// The new model cannot read the thoughts for the open step either.
    TurnReasoningLost,
    /// The conversation would be read once more.
    CacheLost {
        /// The upper bound before rounding for display. A runner doesn't know it
        /// for a chat that it hasn't sent to a model yet.
        tokens_at_most: Option<u64>,
    },
    /// The chat would be shortened first.
    TooLong {
        /// Tokens in the last request.
        tokens: u64,
        /// Tokens the new model can read at once.
        limit_tokens: u64,
    },
    /// Some attachments cannot be read by the new model.
    AttachmentsUnreadable {
        /// Number of pictures the model cannot read.
        pictures: u64,
        /// Number of files the model cannot read.
        documents: u64,
    },
    /// The model uses another effort instead of the picked one.
    EffortReplaced {
        /// The effort that was picked.
        from: String,
        /// The effort the model uses instead.
        to: String,
    },
    /// The model can't work at this moment. An empty list means no reason could be read.
    Unavailable(Vec<Cause>),
    /// A code or value this reader cannot turn into a line.
    Unknown,
}

/// A reply to `session.model_change_costs`.
#[derive(Clone, Debug, PartialEq)]
pub struct Costs {
    /// Opaque approval basis, as supplied by the runner, if usable.
    pub basis: Option<String>,
    /// The run the runner read for, when present.
    pub run_id: Option<String>,
    /// The selection the runner compared the pick with. An answer that does not ask may omit it.
    pub current: Option<Selection>,
    /// The selection as it would be used, including any substituted effort. An answer that does not ask may omit it.
    pub model: Option<Selection>,
    /// Whether the runner says to ask the person before sending.
    pub ask: bool,
    /// Costs for applying from the next model request.
    pub next_step: Vec<Cost>,
    /// Costs for applying from the next turn.
    pub next_run: Vec<Cost>,
}

impl Costs {
    /// Read the reply JSON. An unusable optional field or cost does not hide a
    /// readable decision and the other costs.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        let ask = value.get("ask")?.as_bool()?;
        let current = value.get("current").and_then(selection);
        let model = value.get("model").and_then(selection);
        if ask && (current.is_none() || model.is_none()) {
            return None;
        }
        Some(Self {
            basis: member(&value, "basis")
                .as_str()
                .filter(|basis| !basis.is_empty() && basis.chars().take(201).count() <= 200)
                .map(str::to_owned),
            run_id: nonempty(member(&value, "run_id")),
            current,
            model,
            ask,
            next_step: costs(member(&value, "next_step")),
            next_run: costs(member(&value, "next_run")),
        })
    }
}

/// The change accepted by the runner but not yet reflected in its running model.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ModelChange {
    /// The selection still running.
    pub running: Selection,
    /// The moment from which the accepted choice is meant to count.
    pub from: ModelFrom,
    /// When the choice was accepted, in Unix milliseconds.
    #[serde(alias = "sinceMs")]
    pub since_ms: Millis,
    /// Why the first attempt didn't happen, if there has been one.
    pub failed: Option<Failed>,
}

impl ModelChange {
    /// Read the value of the runner's `model_change` or the chat's `modelChange`.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let parsed: Self = serde_json::from_slice(bytes).ok()?;
        parsed.running.named().then_some(parsed)
    }
}

/// An attempt that did not change the running selection.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Failed {
    /// When the attempt failed, in Unix milliseconds.
    #[serde(alias = "atMs")]
    pub at_ms: Millis,
    /// The runner's causes in order. Only the first gives the reason shown here.
    #[serde(default, deserialize_with = "read_causes")]
    pub causes: Vec<Cause>,
}

fn selection(value: &Value) -> Option<Selection> {
    let parsed: Selection = serde_json::from_value(value.clone()).ok()?;
    parsed.named().then_some(parsed)
}

fn nonempty(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
}

fn member<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).unwrap_or(&Value::Null)
}

/// In the order in which they are shown, whichever runner lists them: what is
/// lost for good comes first.
fn costs(value: &Value) -> Vec<Cost> {
    let mut costs: Vec<Cost> = value
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| cost(one).unwrap_or(Cost::Unknown))
        .collect();
    costs.sort_by_key(|cost| match cost {
        Cost::Unavailable(_) => 0,
        Cost::ReasoningLost => 1,
        Cost::TurnReasoningLost => 2,
        Cost::CacheLost { .. } => 3,
        Cost::TooLong { .. } => 4,
        Cost::AttachmentsUnreadable { .. } => 5,
        Cost::EffortReplaced { .. } => 6,
        Cost::Unknown => 7,
    });
    costs
}

fn cost(value: &Value) -> Option<Cost> {
    let values = member(value, "values");
    Some(match value.get("code")?.as_str()? {
        "reasoning_lost" => Cost::ReasoningLost,
        "turn_reasoning_lost" => Cost::TurnReasoningLost,
        "cache_lost" => Cost::CacheLost {
            tokens_at_most: member(values, "tokens_at_most")
                .as_u64()
                .filter(|tokens| *tokens != 0),
        },
        "too_long" => {
            let tokens = values.get("tokens")?.as_u64()?;
            let limit_tokens = values.get("limit_tokens")?.as_u64()?;
            (limit_tokens != 0 && tokens > limit_tokens).then_some(Cost::TooLong {
                tokens,
                limit_tokens,
            })?
        }
        "attachments_unreadable" => {
            let pictures = values.get("pictures")?.as_u64()?;
            let documents = values.get("documents")?.as_u64()?;
            (pictures != 0 || documents != 0).then_some(Cost::AttachmentsUnreadable {
                pictures,
                documents,
            })?
        }
        "effort_replaced" => Cost::EffortReplaced {
            from: nonempty(member(values, "from"))?,
            to: nonempty(member(values, "to"))?,
        },
        "unavailable" => Cost::Unavailable(causes(member(values, "causes"))),
        _ => return None,
    })
}

fn read_causes<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec<Cause>, D::Error> {
    Value::deserialize(input).map(|value| causes(&value))
}

fn causes(value: &Value) -> Vec<Cause> {
    Causes::from_object(&json!({"causes": value})).map_or_else(Vec::new, |causes| causes.to_vec())
}
