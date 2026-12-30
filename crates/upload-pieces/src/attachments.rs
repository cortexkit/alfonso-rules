//! `attachment.*`: how a photo comes to a computer that goes with an answer to a question or with a question back.
//!
//! `attachment.begin` says what comes, `attachment.append` brings a piece, `attachment.status` says which pieces are there, and
//! `attachment.commit` makes a photo of them that an answer can name. They aren't the uploads of a chat, see
//! [`UPLOAD_BEGIN`](crate::UPLOAD_BEGIN): an attachment belongs to the computer and not to one chat, its pieces all have the size
//! that `attachment.begin` has named, and nobody can throw one away before its day is over.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::json;

use service_answers::answer::{Fields, Unexpected, body, filled, object, plain};
use service_answers::open_words;

/// Says what comes. As long as an attachment with the same bytes isn't whole, and its pieces aren't larger than asked for, the
/// answer names that one again. So a lost answer costs nothing.
pub const ATTACHMENT_BEGIN: &str = "attachment.begin";
/// Brings a piece. The same place twice does no harm, and **the bytes that came first stay.**
pub const ATTACHMENT_APPEND: &str = "attachment.append";
/// Brings a piece of a recording to another service, which turns it into text. What a call to it carries is said in the same place as
/// for the other two that bring pieces.
pub const MEDIA_APPEND: &str = "media.upload_append";
/// Asks which pieces are there.
pub const ATTACHMENT_STATUS: &str = "attachment.status";
/// Says that all of it is there. Asked twice, it says the same.
pub const ATTACHMENT_COMMIT: &str = "attachment.commit";

/// The member of [`ATTACHMENT_APPEND`] that has the bytes as base64, for a computer that can't take them as they are.
pub const ATTACHMENT_BYTES: &str = "bytes_b64";

/// The size of a piece when nobody asks for larger ones, and the least that can be asked for.
pub const LEAST_ATTACHMENT_PIECE: u64 = 47_613;

/// What [`ATTACHMENT_BEGIN`] has to be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewAttachment<'a> {
    /// The type of the photo.
    pub mime: &'a str,
    /// Its bytes.
    pub size: u64,
    /// The SHA-256 of its bytes: 64 hex digits.
    pub sha256: &'a str,
    /// Pieces of at most so many bytes, but never less than [`LEAST_ATTACHMENT_PIECE`]. `None` for a computer that doesn't know
    /// larger ones.
    pub largest_piece: Option<u64>,
}

impl NewAttachment<'_> {
    /// The parameters of [`ATTACHMENT_BEGIN`].
    pub fn params(&self) -> String {
        let mut params = json!({
            "mime": self.mime,
            "size": self.size,
            "sha256": self.sha256,
        });
        if let (Some(most), Some(params)) = (self.largest_piece, params.as_object_mut()) {
            params.insert(
                "max_chunk_bytes".into(),
                most.max(LEAST_ATTACHMENT_PIECE).into(),
            );
        }
        params.to_string()
    }
}

/// The parameters of [`ATTACHMENT_APPEND`], without its bytes. They go behind the JSON, or into its member
/// [`ATTACHMENT_BYTES`].
pub fn attachment_piece(attachment: &str, offset: u64) -> String {
    json!({ "attachment_id": attachment, "offset": offset }).to_string()
}

/// The parameters of [`ATTACHMENT_STATUS`] and [`ATTACHMENT_COMMIT`].
pub fn named_attachment(attachment: &str) -> String {
    json!({ "attachment_id": attachment }).to_string()
}

/// The answer of [`ATTACHMENT_BEGIN`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BegunAttachment {
    /// What every other operation and the answer to the question name it by.
    pub id: String,
    /// **Each piece has exactly so many bytes,** and only the last one is shorter. One that goes on can have smaller pieces than
    /// were asked for.
    pub piece_bytes: u64,
    /// When it ends by itself, by the computer's clock in Unix milliseconds.
    pub expires_at: Option<i64>,
    /// It was there already, and pieces of it can be there, too.
    pub goes_on: bool,
}

/// Reads the answer of [`ATTACHMENT_BEGIN`].
pub fn read_begun_attachment(bytes: &[u8]) -> Result<BegunAttachment, Unexpected> {
    let raw = body(bytes)?;
    let fields = Fields::of(raw);
    let id = fields.one("attachment_id").map(plain::<String>);
    let id = id.and_then(Result::ok).and_then(filled);
    let piece = fields.one("chunk_bytes").map(plain::<u64>);
    let piece = piece.and_then(Result::ok).filter(|bytes| *bytes > 0);
    let resumed = fields.one("resumed").map(plain::<bool>);
    Ok(BegunAttachment {
        id: id.ok_or_else(|| Unexpected::new("there is no attachment_id"))?,
        piece_bytes: piece.ok_or_else(|| Unexpected::new("there is no chunk_bytes"))?,
        expires_at: fields.one("expires_at").and_then(|at| plain(at).ok()),
        goes_on: resumed.and_then(Result::ok).unwrap_or(false),
    })
}

/// Reads the answer of [`ATTACHMENT_APPEND`]: the place of the piece that is there now.
pub fn read_landed_piece(bytes: &[u8]) -> Result<u64, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        landed_offset: u64,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(wire.landed_offset)
}

open_words! {
    /// How it stands with an attachment.
    AttachmentState {
        /// It isn't whole, or nobody has said yet that it is.
        Staging => "staging",
        /// An answer can name it.
        Committed => "committed",
        /// Its day is over.
        Expired => "expired",
    }
}

/// The answer of [`ATTACHMENT_STATUS`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentStatus {
    /// How it stands.
    pub state: AttachmentState,
    /// Where the pieces begin that are there.
    pub landed: BTreeSet<u64>,
}

/// Reads the answer of [`ATTACHMENT_STATUS`].
pub fn read_attachment_status(bytes: &[u8]) -> Result<AttachmentStatus, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        state: AttachmentState,
        #[serde(default)]
        landed_offsets: BTreeSet<u64>,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(AttachmentStatus {
        state: wire.state,
        landed: wire.landed_offsets,
    })
}

/// The answer of [`ATTACHMENT_COMMIT`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommittedAttachment {
    /// An answer can name it now.
    Whole,
    /// The pieces that begin at these places are missing. It's an ordinary answer and no refusal.
    Missing(BTreeSet<u64>),
}

/// Reads the answer of [`ATTACHMENT_COMMIT`].
pub fn read_committed_attachment(bytes: &[u8]) -> Result<CommittedAttachment, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        committed: bool,
        #[serde(default)]
        missing_offsets: BTreeSet<u64>,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    if wire.committed {
        return Ok(CommittedAttachment::Whole);
    }
    if wire.missing_offsets.is_empty() {
        return Err(Unexpected::new("it isn't whole, and nothing is missing"));
    }
    Ok(CommittedAttachment::Missing(wire.missing_offsets))
}

open_words! {
    /// The code with which a computer refuses one of these operations, or an answer because of its photos.
    AttachmentRefusal {
        /// There's no such attachment. An answer has used it up, or it was thrown away long after its day.
        Unknown => "attachment_unknown",
        /// Its day is over.
        Expired => "attachment_expired",
        /// It isn't whole. Only an answer hears this as a refusal.
        Incomplete => "attachment_incomplete",
        /// It has other bytes than what was said at the beginning. The computer has forgotten all pieces.
        DigestMismatch => "attachment_digest_mismatch",
        /// The photo is larger than what the computer takes.
        TooLarge => "attachment_too_large",
        /// The answer names something that is no photo.
        NotAPhoto => "attachment_not_image",
        /// This kind of question takes no photos.
        NotForThisQuestion => "attachments_not_supported_for_ask",
        /// The call doesn't fit the attachment. A piece hears it, too, when the attachment is whole already.
        InvalidRequest => "invalid_request",
        /// The service doesn't answer at the moment. It's worth trying again.
        ProviderUnavailable => "provider_unavailable",
        /// The piece is larger than what the connection takes.
        PayloadTooLarge => "fed_payload_too_large",
    }
}
