//! Editing the websites or replacing the value of one saved key on one paired vault.
//!
//! The app owns the connection, the clock and the input to the seal. Call [`look`] with the
//! field's contents, and give the page only its judgment. Actions are instructions for the app,
//! not work already performed. Render [`KeyEdit::page`] after delivering an event.

pub mod address;
mod draft;
mod page;
mod row;
mod state;
mod value;
mod wire;

use std::fmt;

use serde_json::Value;

pub use address::AddressTrouble;
pub use page::{Button, Coverage, Field, FieldTrouble, Kept, Labels, Page, Said};
pub use state::KeyEdit;
pub use value::{Looked, look};

/// A kind of saved key that a phone can edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An API key.
    ApiKey,
    /// A website login; only its password can be replaced here.
    Login,
}

/// Why the vault cannot accept a change from this phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoChanges {
    /// It does not offer `secret-edit/v1`.
    Unsupported,
    /// The vault is read-only or this route may not change keys.
    ReadOnly,
    /// Another vault holds the keys.
    Elsewhere,
    /// The vault that holds the keys is not set up here.
    MissingSetup,
}

/// Why a button is disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// The fields mean what is already saved.
    NothingChanged,
    /// A field needs attention.
    SomethingWrong,
    /// The other part is under way.
    TheOtherIsUnderWay,
    /// This part is already under way.
    UnderWay,
    /// The phone is disconnected.
    NoConnection,
    /// This vault cannot take edits from this phone.
    NoChangesHere(NoChanges),
    /// This computer has not received a replacement yet.
    WaitsForAnotherComputer,
    /// The computers have different values.
    DifferentVersions,
    /// This is not an editable key, or the app cannot identify the vault.
    NotEditable,
    /// The key is gone from the list.
    Gone,
    /// A fresh list is needed before another edit can start.
    Reading,
    /// This part is not open for saving.
    NotOpen,
    /// The edit page has ended.
    Ended,
}

/// Which part of the page a press acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Save a new list of websites.
    Websites,
    /// Replace the key or password, keeping the websites.
    Key,
}

/// The clock and entropy the app supplies for a new edit id.
#[derive(Clone, Copy, Debug)]
pub struct IdInput {
    /// Unix milliseconds, in the range of the 48-bit timestamp in a ULID (a 128-bit identifier).
    pub unix_ms: u64,
    /// Ten new random bytes, independent of the app's randomness for sealing.
    pub random: [u8; 10],
}

/// Correlates a list response with when the app started reading it, within one page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReadId(u64);

/// Correlates the outcome of one send, even when it uses a previous edit id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt(u64);

/// What a reading of the list returned for this key.
pub enum Reading<'a> {
    /// The unmodified row from `secrets`, or `None` if the list has no such key.
    Row(Option<&'a Value>),
    /// The app has no usable answer; it must not report the key as missing.
    Unavailable,
}

/// How a request the app was asked to send ended.
pub enum Answer<'a> {
    /// The JSON result body, including an `error` if refused, or the body of a transport error.
    Answered(&'a Value),
    /// It certainly never reached the vault.
    NotSent,
    /// There was no deposit to send, for example because sealing failed. The app must not use
    /// this for a request that could have reached the vault.
    NotPrepared,
    /// It could have reached the vault, but there is no usable answer.
    Lost,
}

/// Something the app observed. Reading and answer bodies are borrowed, never kept whole.
pub enum Event<'a> {
    /// The app's current connection and admission to this operation.
    Access {
        /// Whether the phone has a live route.
        connected: bool,
        /// `Ok` only when the vault offers the capability and takes changes from this phone.
        changes: Result<(), NoChanges>,
    },
    /// A list reading ended.
    Read {
        /// From [`KeyEdit::begin_read`] before sending the list request.
        id: ReadId,
        /// The row, or the absence of a readable list.
        reading: Reading<'a>,
        /// Whether that list advertises `rule_ports: true`. Used only for changed fields.
        rule_ports: bool,
    },
    /// A website field was changed. Field positions are zero-based, in page order.
    WebsiteChanged(usize, String),
    /// A website field lost focus.
    WebsiteLeft(usize),
    /// The person asked for another website field.
    AddWebsite,
    /// The person removed this field.
    RemoveWebsite(usize),
    /// Cancel the websites draft and restore the newest list.
    CancelWebsites,
    /// Open the replacement field.
    OpenReplace,
    /// Cancel the replacement, discarding the input and any sealed bytes.
    CloseReplace,
    /// The replacement field changed, even if its judgment is the same as before.
    KeyChanged(Looked),
    /// The person pressed Save websites or Replace key.
    Press(Part, IdInput),
    /// A send ended. Ignore outcomes from another attempt.
    Ended(Attempt, Answer<'a>),
    /// The app closed the whole edit page.
    Close,
    /// This pairing ended, including when the same computer is paired again.
    PairingEnded,
}

/// What the app puts into the deposit plaintext, after the [`DEPOSIT_PLAINTEXT_TAG`] field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// One field: the API key without surrounding ASCII whitespace.
    ApiKeyTrimAscii,
    /// Three fields in this order: empty user name, the new password exactly as typed, empty codes' address.
    Login {
        /// Seal this empty field first, to keep the saved user name.
        username: &'static str,
        /// Seal this empty field last, to keep the saved codes' address.
        codes_address: &'static str,
    },
}

/// Whether to seal again or reuse what is already sealed for this specific id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seal {
    /// Seal the current field with fresh randomness. Keep the two resulting fields under this id.
    Anew,
    /// Send the same encapsulation and ciphertext kept under this id. Never seal again for it.
    TheSameBytes,
}

/// The `info` input to Hybrid Public Key Encryption (HPKE), the same as for creating a saved key.
pub const DEPOSIT_INFO: &[u8] = b"cortexkit/claustrum/secret-deposit/v1";

/// The first field of the deposit plaintext. Frame it and each material field with an eight-byte
/// little-endian length. The app builds and clears this plaintext; it never comes back here.
pub const DEPOSIT_PLAINTEXT_TAG: &[u8] = b"ck-secret-deposit-plaintext/v1";

/// What the app does after an event. Neither send action contains the saved value or sealed bytes.
pub enum Action {
    /// Send this exact `manage.secret_edit` body.
    Websites {
        /// Correlates the end of this send.
        attempt: Attempt,
        /// The edit id on the wire, kept for an exact retry.
        id: String,
        /// The method on the wire.
        method: &'static str,
        /// The whole JSON body.
        body: Value,
    },
    /// Prepare a `secret.deposit` replacement. Add `replaces`, `enc_b64url` and
    /// `ciphertext_b64url` to `fields` before sending.
    Key {
        /// Correlates the end of this send.
        attempt: Attempt,
        /// The deposit id on the wire and the only id under which to keep the seal.
        id: String,
        /// The method on the wire.
        method: &'static str,
        /// The deposit fields, without the sealed material or `replaces`.
        fields: Value,
        /// The JSON object to put into `replaces`.
        replaces: Value,
        /// The exact bytes to bind to the seal.
        aad: Vec<u8>,
        /// Which fields go into the seal, in order.
        material: Material,
        /// Whether the app seals or uses what it already sealed for this id.
        seal: Seal,
    },
    /// Empty the app's replacement field and forget its material.
    ForgetKey,
    /// Discard the app's cached encapsulation and ciphertext for this page.
    ForgetSealed,
    /// Begin a fresh `secret.list` reading for this vault.
    ReadAgain,
}

impl fmt::Debug for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Websites { .. } => "Websites(..)",
            Self::Key { .. } => "Key(..)",
            Self::ForgetKey => "ForgetKey",
            Self::ForgetSealed => "ForgetSealed",
            Self::ReadAgain => "ReadAgain",
        })
    }
}
