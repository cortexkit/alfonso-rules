//! Try an approval page in an app's tests with a pretend [`phone`], invented [`signed_cards`],
//! or [`ordinary_choices`] backed by permissions. Use [`sample`] to read a recorded service answer.
//!
//! Only for tests. Helpers panic when something isn't as the test expects.

pub mod ordinary_choices;
pub mod phone;
pub mod signed_cards;

use std::path::PathBuf;

use serde_json::Value;

/// Where a recorded file lies. The path begins below `phone-approval/fixtures/`.
pub fn file(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../phone-approval/fixtures")
        .join(path)
}

/// Reads a recorded file as JSON.
///
/// # Panics
///
/// If the file can't be read or doesn't contain valid JSON.
pub fn sample(path: &str) -> Value {
    let file = file(path);
    let text = std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    serde_json::from_slice(&text).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}
