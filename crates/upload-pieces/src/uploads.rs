//! `upload.*`: how a file comes to a computer, in pieces.
//!
//! `upload.begin` says what comes, `upload.chunk` brings a piece, `upload.status` says how much is there, and
//! `upload.finish` makes a file of it: one that a message can name, or one in the chat's project. `upload.place` puts a
//! finished one into the project after all, and `upload.abort` throws one away.
//!
//! Beside its parameters, `upload.chunk` has the bytes of the piece as they are. Whoever sends it puts them behind the JSON.

use serde::Deserialize;
use serde_json::json;
use serde_json::value::RawValue;

use service_answers::answer::{Fields, Unexpected, body, filled, object, plain};
use service_answers::open_words;

/// Says what comes. Each one makes a new upload, so it's nothing to be repeated.
pub const UPLOAD_BEGIN: &str = "upload.begin";
/// Brings a piece. The same piece twice does no harm, but other bytes at the same place are refused.
pub const UPLOAD_CHUNK: &str = "upload.chunk";
/// Asks how much is there.
pub const UPLOAD_STATUS: &str = "upload.status";
/// Makes a file of it. Asked twice, it says the same.
pub const UPLOAD_FINISH: &str = "upload.finish";
/// Puts a finished upload into the chat's project.
pub const UPLOAD_PLACE: &str = "upload.place";
/// Throws an upload away. One that nobody finishes or uses ends by itself after 24 hours.
pub const UPLOAD_ABORT: &str = "upload.abort";

/// What [`UPLOAD_BEGIN`] has to be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewUpload<'a> {
    /// The chat's session. The upload is worth nothing in any other.
    pub session: &'a str,
    /// The program that runs the chat.
    pub harness: &'a str,
    /// The file's name.
    pub name: &'a str,
    /// Its type.
    pub mime: &'a str,
    /// Its bytes.
    pub size: u64,
    /// The SHA-256 of its bytes: 64 hex digits.
    pub sha256: &'a str,
    /// It's for the model, if the model takes it. Otherwise it goes into the project in any case.
    pub is_for_the_model: bool,
}

impl NewUpload<'_> {
    /// The parameters of [`UPLOAD_BEGIN`].
    pub fn params(&self) -> String {
        let mut params = json!({
            "session": self.session,
            "harness": self.harness,
            "name": self.name,
            "mime": self.mime,
            "size": self.size,
            "sha256": self.sha256,
        });
        if self.is_for_the_model
            && let Some(params) = params.as_object_mut()
        {
            params.insert("prompt".into(), true.into());
        }
        params.to_string()
    }
}

/// The parameters of [`UPLOAD_CHUNK`], without its bytes.
pub fn upload_piece(upload: &str, offset: u64) -> String {
    json!({ "upload_id": upload, "offset": offset }).to_string()
}

/// The parameters of the operations that only name an upload: [`UPLOAD_STATUS`], [`UPLOAD_FINISH`], [`UPLOAD_PLACE`] and
/// [`UPLOAD_ABORT`].
pub fn named_upload(upload: &str) -> String {
    json!({ "upload_id": upload }).to_string()
}

open_words! {
    /// Where a file goes when its upload is finished.
    UploadDestination {
        /// To the model: a message names it.
        Prompt => "prompt",
        /// Into the project's folder.
        Folder => "folder",
    }
}

/// The answer of [`UPLOAD_BEGIN`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BegunUpload {
    /// What every other operation names it by.
    pub id: String,
    /// The largest piece that the computer takes, in bytes.
    pub chunk_bytes: Option<u64>,
    /// When it ends by itself, by the computer's clock in Unix milliseconds.
    pub expires_at: Option<i64>,
    /// Where it goes. `None` when nobody has asked for the model, and then it's the folder.
    pub destination: Option<UploadDestination>,
    /// Whether a message with files and without words is taken. `None` when the computer doesn't know.
    pub media_only: Option<bool>,
    /// The largest picture that the model takes, in bytes.
    pub max_image_bytes: Option<u64>,
    /// The longest side of a picture that the model takes.
    pub max_image_dimension: Option<u64>,
    /// Before it writes into the project's folder, the computer looks each time whether it's still the same one. So an
    /// upload that was refused there may be put there later.
    pub placement_checks_folder: bool,
}

/// Reads the answer of [`UPLOAD_BEGIN`].
///
/// Only the id is needed. Something else that can't be read counts as not said, because the upload is there, and another
/// `upload.begin` would only make one more.
pub fn read_begun_upload(bytes: &[u8]) -> Result<BegunUpload, Unexpected> {
    fn said<T: serde::de::DeserializeOwned>(fields: &Fields<'_>, name: &str) -> Option<T> {
        plain(fields.one(name)?).ok()
    }
    let raw = body(bytes)?;
    let id = one_text(raw, "upload_id")?;
    let fields = Fields::of(raw);
    Ok(BegunUpload {
        id,
        chunk_bytes: said(&fields, "chunk_bytes"),
        expires_at: said(&fields, "expires_at"),
        destination: said(&fields, "destination"),
        media_only: said(&fields, "media_only"),
        max_image_bytes: said(&fields, "max_image_bytes"),
        max_image_dimension: said(&fields, "max_image_dimension"),
        placement_checks_folder: said(&fields, "placement_checks_folder").unwrap_or(false),
    })
}

/// Reads the answer of [`UPLOAD_CHUNK`] or [`UPLOAD_STATUS`]: so many bytes are there, from the beginning on.
pub fn read_committed(bytes: &[u8]) -> Result<u64, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        committed: u64,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(wire.committed)
}

/// The answer of [`UPLOAD_FINISH`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FinishedUpload {
    /// A message can name it.
    Attachment {
        /// By this id.
        id: String,
        /// Until then, by the computer's clock in Unix milliseconds, unless a message has taken it before.
        expires_at: Option<i64>,
    },
    /// It lies in the project.
    Placed {
        /// Here.
        path: String,
    },
}

/// Reads the answer of [`UPLOAD_FINISH`].
pub fn read_finished_upload(bytes: &[u8]) -> Result<FinishedUpload, Unexpected> {
    let raw = body(bytes)?;
    let fields = Fields::of(raw);
    if fields.has("path") {
        let path = one_text(raw, "path")?;
        return Ok(FinishedUpload::Placed { path });
    }
    Ok(FinishedUpload::Attachment {
        id: one_text(raw, "attachment_id")?,
        expires_at: fields.one("expires_at").and_then(|at| plain(at).ok()),
    })
}

/// Reads the answer of [`UPLOAD_PLACE`]: where the file lies now.
pub fn read_placed_upload(bytes: &[u8]) -> Result<String, Unexpected> {
    one_text(body(bytes)?, "path")
}

/// Reads the answer of [`UPLOAD_ABORT`]: whether there was something to throw away.
pub fn read_aborted_upload(bytes: &[u8]) -> Result<bool, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        aborted: bool,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(wire.aborted)
}

/// What a chat takes in one message, as [`session.details`](read_attachment_limits) says it. What isn't there isn't known,
/// which never means that there is no limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachmentLimits {
    /// So many pictures.
    pub max_images: Option<u64>,
    /// So many other files.
    pub max_files: Option<u64>,
    /// The bytes of one picture.
    pub image_bytes: Option<u64>,
    /// The longest side of a picture in pixels.
    pub image_long_edge: Option<u64>,
    /// The bytes of all files together that aren't pictures.
    pub files_bytes: Option<u64>,
}

/// Reads `attachments` out of the answer of `session.details`, which has it when it was asked for with
/// `attachmentLimits: true`. `None` when the computer says nothing about it.
pub fn read_attachment_limits(bytes: &[u8]) -> Result<Option<AttachmentLimits>, Unexpected> {
    let raw = body(bytes)?;
    if !raw.get().starts_with('{') {
        return Err(Unexpected::new("not an object"));
    }
    let details = Fields::of(raw);
    let Some(limits) = details.one("attachments").map(Fields::of) else {
        return Ok(None);
    };
    let number = |name| plain(limits.one(name)?).ok();
    Ok(Some(AttachmentLimits {
        max_images: number("maxImages"),
        max_files: number("maxFiles"),
        image_bytes: number("imageBytes"),
        image_long_edge: number("imageLongEdgePx"),
        files_bytes: number("filesBytes"),
    }))
}

fn one_text(raw: &RawValue, name: &str) -> Result<String, Unexpected> {
    let text = Fields::of(raw).one(name).map(plain::<String>);
    let text = text.and_then(Result::ok).and_then(filled);
    text.ok_or_else(|| Unexpected::new(format!("there is no {name}")))
}

open_words! {
    /// The code with which a computer refuses one of these operations, as far as it's about the upload or its file. A
    /// refusal that is about the chat is an [`Other`](Self::Other).
    UploadRefusal {
        /// The piece begins behind what is there.
        OffsetGap => "offset_gap",
        /// The piece has other bytes than what is there already.
        ChunkMismatch => "chunk_mismatch",
        /// The whole has another size or digest than what was said at the beginning.
        ChecksumMismatch => "checksum_mismatch",
        /// There is no such upload, for example because the chat runs in another program by now.
        Unknown => "upload_unknown",
        /// Its 24 hours are over.
        Expired => "upload_expired",
        /// Another device has begun it, or this one before it was paired anew.
        NotYours => "upload_not_yours",
        /// The file isn't kept any more.
        Gone => "upload_gone",
        /// A message has taken it.
        Sent => "upload_sent",
        /// The file is larger than what the computer takes.
        TooLarge => "upload_too_large",
        /// The computer would have too little space left.
        DiskFloor => "disk_floor",
        /// The model can't take the file, and there's no project to put it in.
        MediaUnsupported => "media_unsupported",
        /// It can't be written into the project's folder. [`RefusedUpload::cause`] can say why.
        DestinationUnsafe => "destination_unsafe",
        /// Another service on the computer that is needed for it doesn't answer at the moment. It's worth trying again.
        ProviderUnavailable => "provider_unavailable",
        /// The piece is larger than what the connection takes.
        PayloadTooLarge => "fed_payload_too_large",
    }
}

open_words! {
    /// Why a computer doesn't write into a project's folder.
    FolderRefusal {
        /// The computer's owner has to allow it first.
        NotPermitted => "not_permitted",
        /// The project has another folder than when the upload began.
        FolderChanged => "project_folder_changed",
        /// The project's folder isn't there any more.
        FolderGone => "project_folder_missing",
    }
}

/// A refusal, with what its `detail` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedUpload {
    /// The code.
    pub code: UploadRefusal,
    /// So many bytes are there, from the beginning on.
    pub committed: Option<u64>,
    /// Why the folder was refused.
    pub cause: Option<FolderRefusal>,
    /// The largest file that is taken, in bytes.
    pub max_bytes: Option<u64>,
}

/// Reads the refusal of one of these operations. A detail that can't be read is as good as none.
pub fn read_refused_upload(code: &str, detail: Option<&str>) -> RefusedUpload {
    let detail = detail.and_then(|detail| serde_json::from_str::<&RawValue>(detail).ok());
    let fields = detail.map(Fields::of);
    let field = |name| fields.as_ref().and_then(|fields| fields.one(name));
    let number = |name| field(name).and_then(|raw| plain(raw).ok());
    RefusedUpload {
        code: code.to_owned().into(),
        committed: number("committed"),
        cause: field("cause").and_then(|raw| plain(raw).ok()),
        max_bytes: number("max_bytes"),
    }
}
