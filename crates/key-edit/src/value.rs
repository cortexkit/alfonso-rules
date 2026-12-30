//! Only the app holds the contents of the field.

use secret_rules::MIN_KEY_LEN;

use crate::Kind;

const KEY: usize = 8_192;
const PASSWORD: usize = 1_024;

/// What a form may know about the new value. No value or digest leaves [`look`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Looked {
    /// There is nothing to send.
    #[default]
    Empty,
    /// The field can be sent.
    Fine,
    /// The key can go in a URL or body but not directly in a header.
    NeverInAHeader,
    /// The key is shorter than the vault's minimum.
    TooShort,
    /// It contains a placeholder used in place of a real key.
    Placeholder,
    /// It cannot be sent as text.
    CantBeSent,
    /// The field is over the vault's size limit.
    TooLong,
}

/// Checks a field without copying it. The app seals an API key with surrounding ASCII whitespace
/// removed, but uses a password exactly as entered.
pub fn look(bytes: &[u8], kind: Kind) -> Looked {
    let bytes = match kind {
        Kind::ApiKey => bytes.trim_ascii(),
        Kind::Login => bytes,
    };
    let most = match kind {
        Kind::ApiKey => KEY,
        Kind::Login => PASSWORD,
    };
    if bytes.is_empty() {
        Looked::Empty
    } else if bytes.len() > most {
        Looked::TooLong
    } else if std::str::from_utf8(bytes).is_err() {
        Looked::CantBeSent
    } else if kind == Kind::ApiKey && secret_rules::key_contains_placeholder_prefix(bytes) {
        Looked::Placeholder
    } else if kind == Kind::ApiKey && bytes.len() < MIN_KEY_LEN {
        Looked::TooShort
    } else if kind == Kind::ApiKey && !bytes.iter().all(|b| (b' '..=b'~').contains(b)) {
        Looked::NeverInAHeader
    } else {
        Looked::Fine
    }
}
