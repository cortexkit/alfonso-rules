//! Whether a session is in a turn.

use serde::Deserialize;

/// Whether an Alfonso's session is in a turn, as Prefrontal last saw it in that
/// session's own events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Activity {
    Busy,
    Idle,
    /// No resident session, an ended or crashed session, a lost event
    /// stream, or no turn event seen since the session or Prefrontal started.
    Unknown,
    /// Any value this app does not recognize; shown as unknown.
    Other(String),
}

impl<'de> Deserialize<'de> for Activity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(d)?.as_str() {
            "busy" => Activity::Busy,
            "idle" => Activity::Idle,
            "unknown" => Activity::Unknown,
            other => Activity::Other(other.to_string()),
        })
    }
}
