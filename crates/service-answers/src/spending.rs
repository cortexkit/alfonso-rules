//! How a "Don't allow" on the card about a cost arrives in the answers of the runner.

use serde_json::Value;

/// The code of work that ended at a spending limit instead of waiting for it.
pub const SPEND_LIMIT_REACHED: &str = "spend_limit_reached";
/// The reason beside a spending limit when the person didn't allow the cost. The limit itself may have room.
pub const COST_DECLINED: &str = "declined";

/// Whether the person didn't allow the cost, by the code of an end and what else the runner says of it. The no belongs to this
/// one request, so nothing may repeat it by itself. The person can: a new request has a card of its own.
pub fn cost_was_declined<'a>(
    codes: impl IntoIterator<Item = Option<&'a str>>,
    detail: Option<&Value>,
) -> bool {
    let reason = detail.and_then(|detail| detail.pointer("/limit/reason")?.as_str());
    reason == Some(COST_DECLINED)
        && codes
            .into_iter()
            .flatten()
            .any(|it| it == SPEND_LIMIT_REACHED)
}
