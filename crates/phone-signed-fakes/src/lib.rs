//! What the tests of an app need to try a signed approval without a computer: [`computer`] prepares records for the phone and takes the
//! signed ones, and [`sample`] reads the cards that the owners have recorded.
//!
//! Only for tests. It panics wherever something isn't as a test expects it.

pub mod computer;

use std::path::PathBuf;

use serde_json::Value;

/// Where a recorded file lies. The path begins below `phone-signed/fixtures/`.
pub fn file(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../phone-signed/fixtures")
        .join(path)
}

/// What stands in a recorded file.
///
/// # Panics
///
/// When there's no such file, or it isn't JSON.
pub fn sample(path: &str) -> Value {
    let file = file(path);
    let text = std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    serde_json::from_slice(&text).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}
