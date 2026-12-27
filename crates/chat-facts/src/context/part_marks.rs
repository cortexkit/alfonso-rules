use super::{MessageState, PartRef, State};

/// What Magic Context did to a stored tool call's result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallMark<'a> {
    pub dropped: bool,
    /// The stamp's stage, if the result is stamped to be dropped.
    pub stamp: Option<&'a str>,
    /// The current cost, including a placeholder if the result was dropped.
    pub tokens: Option<TokenCount>,
    /// The host stored the call but never sent it to the model, so the model
    /// never saw it or a result for it.
    pub not_sent: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenCount {
    pub tokens: u64,
    pub estimated: bool,
}

/// What a reasoning passage took before it was dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DroppedReasoning {
    Tokens(u64),
    Bytes(u64),
    Unknown,
}

fn names(part: &PartRef, key: Option<&str>) -> bool {
    matches!((part, key), (PartRef::PartKey(part), Some(key)) if part == key)
}

/// What a chat calls a tool call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CallName<'a> {
    /// The key of its part, which is its place in the stored message.
    pub part: Option<&'a str>,
    /// The id that the model gave the call.
    pub id: Option<&'a str>,
}

/// Which of `all` is a call and the part that Magic Context names. `pair` gives
/// for each what Magic Context calls the part and what the chat calls the call.
///
/// Magic Context calls a call what its runner does: by its place in the message
/// on Model Runner and OpenCode 2, and by its id on Claude Code, Pi and
/// Antigravity. The chat knows both. A place counts before an id, so that an id
/// that looks like a place never takes another call's.
pub fn find_call<'a, T>(
    all: impl Iterator<Item = T> + Clone,
    pair: impl Fn(&T) -> (&'a PartRef, CallName<'a>),
) -> Option<T> {
    let by = |name: fn(CallName<'a>) -> Option<&'a str>| {
        all.clone().find(|one| {
            let (part, call) = pair(one);
            names(part, name(call))
        })
    };
    by(|call| call.part).or_else(|| by(|call| call.id))
}

impl MessageState {
    /// An unnamed call has no mark unless the entire message was dropped.
    /// The item count, not the stamp or drop record's size, is the cost now.
    pub fn call_mark(&self, call: CallName<'_>) -> Option<CallMark<'_>> {
        let items = self.items.iter().flatten();
        let item = find_call(items, |item| (&item.part_ref, call));
        let stamp = find_call(self.stamped_parts.iter(), |stamp| (&stamp.part_ref, call));
        let stamp = stamp.map(|stamp| stamp.stage.as_str());
        let drops = self.dropped_parts.iter();
        let dropped = self.state == State::Dropped
            || find_call(drops, |dropped| (&dropped.part_ref, call)).is_some();
        if item.is_none() && stamp.is_none() && !dropped {
            return None;
        }
        Some(CallMark {
            dropped,
            stamp,
            tokens: item.and_then(|item| {
                Some(TokenCount {
                    tokens: item.tokens?,
                    estimated: item.source == "estimate",
                })
            }),
            not_sent: item.is_some_and(|item| item.not_sent),
        })
    }

    /// Reasoning only gets a mark when the passage or its message was dropped.
    pub fn dropped_reasoning(&self, key: Option<&str>) -> Option<DroppedReasoning> {
        if let Some(part) = self.dropped_parts.iter().find(|d| names(&d.part_ref, key)) {
            Some(match (part.size.tokens, part.size.bytes) {
                (Some(tokens), _) => DroppedReasoning::Tokens(tokens),
                (None, Some(bytes)) => DroppedReasoning::Bytes(bytes),
                (None, None) => DroppedReasoning::Unknown,
            })
        } else {
            (self.state == State::Dropped).then_some(DroppedReasoning::Unknown)
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/context/part_marks/tests.rs"]
mod tests;
