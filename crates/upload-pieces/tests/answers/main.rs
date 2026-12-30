//! Reads the recorded answers of the computers, and answers that are broken in one place.
//!
//! One test program for all of them, so that a change in the library links once.

use serde_json::Value;

mod attachments;
mod uploads;

/// A recorded sample, byte for byte.
macro_rules! sample {
    ($name:literal) => {
        include_str!(concat!("../../fixtures/", $name))
    };
}
pub(crate) use sample;

/// A recorded sample as JSON.
fn json(sample: &str) -> Value {
    serde_json::from_str(sample).unwrap()
}

/// `value` as the bytes of an answer.
fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}
