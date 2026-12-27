//! The shared values of a chat: messages, calls, activity, limits and time.
//! Neither the shapes of rows nor the state of a screen belong here.

// The imported API keeps its names and existing docs; document new public items as they are added.
#![allow(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

/// A test vector from the repository's `fixtures` folder, by its path there.
#[cfg(test)]
macro_rules! fixture {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/", $path))
    };
}

/// [`fixture!`] as bytes.
#[cfg(any(test, feature = "test-support"))]
#[allow(unused_macros)]
macro_rules! fixture_bytes {
    ($path:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/", $path))
    };
}

pub use chat_words::Language;

// First, so every module after it can use `log_line!` unqualified.
#[macro_use]
pub mod log;
pub mod activity;
pub mod ask_calls;
pub mod call_record;
pub mod chat_levels;
pub mod clock;
pub mod context;
pub mod files;
pub mod media;
pub mod model_names;
pub mod module_names;
pub mod money;
pub mod notices;
pub mod opens;
pub mod paths;
pub mod phrases;
pub mod provider_names;
pub mod quick_chat;
pub mod refusal;
pub mod refusals;
pub mod reply_text;
pub mod resumed;
pub mod sign;
pub mod sizes;
pub mod spend_pause;
pub mod spoken;
pub mod summed;
pub mod tool_display;
pub mod tool_label;
pub mod transcript;
pub mod typed_number;
pub mod wake;
pub mod watches;
pub mod work_phase;

/// Recordings shared with the tests of crates that display these facts.
#[cfg(feature = "test-support")]
pub mod test_support {
    /// The folder containing the recorded replies.
    pub fn fixtures() -> &'static std::path::Path {
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures"))
    }
}

/// A management surface's success body, `{"result": <reply>}`. Published test
/// vectors are the bare replies inside it.
#[derive(serde::Deserialize)]
struct Success<T> {
    result: T,
}

/// The reply inside a success body.
pub fn decode<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, serde_json::Error> {
    serde_json::from_slice::<Success<T>>(body).map(|success| success.result)
}
