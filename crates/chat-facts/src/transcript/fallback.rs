//! The fallback round in force on a chat: for now another model answers in
//! place of the one the chat's plan names. Chat Views gives it as `fallback`
//! beside the session's `model`, and without one no round is in force. A round
//! that breaks the runner's rules, such as an idle round with no deadline or the
//! same model twice, reads as no round: the chat still reads, and nothing is
//! guessed.
//! Each saved reply's own note of who answered it is a separate matter
//! ([`super::ModelFallback`]).

use serde_json::Value;

/// How a round ends, as far as the runner says. A new refusal can extend a
/// round, so none of these promises when the plan's model answers again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoundEnd {
    /// The chat stays idle until `until_ms` (Unix-epoch milliseconds).
    Idle { until_ms: u64 },
    /// The next step tries the plan's model again.
    Probe,
    /// A way this app doesn't know, or none named: the round still shows.
    Unknown,
}

/// The round in force on a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackRound {
    /// The plan's model, the one the chat asks for, as a catalog id such as
    /// `anthropic/claude-opus-5`.
    pub requested: String,
    /// The model answering now, as a catalog id.
    pub answered: String,
    /// When the refusal that started the round was recorded (Unix-epoch
    /// milliseconds).
    pub since_ms: u64,
    pub end: RoundEnd,
    /// The provider's refusal category, when it gave one that isn't blank.
    /// It is never shown: that there is one says the refusal is on record.
    pub category: Option<String>,
    /// How many more replies the answering model gives at most, when the
    /// runner knows.
    pub remaining_replies: Option<u64>,
}

/// Reads a fallback round, or says why it can't be used, for a caller that logs
/// by itself.
pub fn read(value: &Value) -> Result<FallbackRound, &'static str> {
    let round = value.as_object().ok_or("not an object")?;
    let model = |name| {
        round
            .get(name)
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .map(str::to_owned)
    };
    let requested = model("requested").ok_or("no requested model")?;
    let answered = model("answered").ok_or("no answering model")?;
    if requested == answered {
        return Err("the same model twice");
    }
    let since_ms = round
        .get("sinceMs")
        .and_then(Value::as_u64)
        .ok_or("no time of the refusal")?;
    let end = match round.get("until").and_then(Value::as_str) {
        Some("idle") => RoundEnd::Idle {
            until_ms: round
                .get("untilMs")
                .and_then(Value::as_u64)
                .ok_or("an idle round with no deadline")?,
        },
        Some("probe") => RoundEnd::Probe,
        _ => RoundEnd::Unknown,
    };
    Ok(FallbackRound {
        requested,
        answered,
        since_ms,
        end,
        category: round
            .get("category")
            .and_then(Value::as_str)
            .filter(|category| !category.trim().is_empty())
            .map(str::to_owned),
        remaining_replies: round.get("remainingReplies").and_then(Value::as_u64),
    })
}
