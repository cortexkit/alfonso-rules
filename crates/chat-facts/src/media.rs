//! What a chat's page says about a video in it.

use serde::{Deserialize, Serialize};

/// A video's display size after rotation, codec and known duration, if any.
/// The thumbnail read answers them, and a chat's page gives the same facts
/// on a video's file part; both are read with this one decoder.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct VideoFacts {
    // Not every video header records its duration.
    #[serde(default, rename = "durationMs")]
    pub duration_ms: Option<u64>,
    pub width: u32,
    pub height: u32,
    pub codec: String,
}
