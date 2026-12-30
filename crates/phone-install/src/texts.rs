//! The two texts that belong to a review and are only fetched when somebody wants to read them: the program of a flow, which comes in
//! pieces, and the comparison of the files of an update.
//!
//! **Both are held against the review.** What doesn't fit to it was changed by somebody, and then nothing of the review can be trusted
//! any more.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::value::RawValue;

use crate::digests::{content_of, digest_of};
use crate::events::TextId;
use crate::flow::{Changed, Source};
use crate::limits::PIECE;
use crate::page::TextOf;
use crate::reading::{Notes, Reader, Wrong, each_once, prose};
use crate::review::{Prose, Review};
use crate::used::UsedBy;

/// A text for a page of its own. It's handed out once, because it can be long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// Its number.
    pub id: TextId,
    /// What it is.
    pub of: TextOf,
    /// The text.
    pub content: TextContent,
}

/// What stands on the page of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextContent {
    /// The whole program, checked against the review.
    Source {
        /// Its language.
        language: String,
        /// Its lines. The last one is the last one of the file.
        text: Prose,
    },
    /// The files that are different.
    Files(Comparison),
}

/// The files of one package before and after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// The files that are different.
    pub files: Vec<FileChange>,
    /// **These aren't all files,** and the page has to say so.
    pub files_are_cut: bool,
    /// Who uses the package.
    pub used_by: Option<UsedBy>,
}

/// One file that an update would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    /// Its path within the package.
    pub path: String,
    /// What would happen to it.
    pub change: Changed,
    /// How it is now.
    pub before: Option<FileState>,
    /// How it would be.
    pub after: Option<FileState>,
    /// The lines that are different. `None` if the computer doesn't show them, for example because it's no text or too long.
    pub lines: Option<Prose>,
}

/// One version of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileState {
    /// How long it is.
    pub bytes: u64,
    /// Its SHA-256.
    pub digest: String,
}

/// It isn't what the review says, or it can't be read.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Misfit;

/// The body of an answer, out of its `{"result": ...}`.
pub(crate) fn body(bytes: &[u8]) -> Option<&RawValue> {
    let whole: &RawValue = serde_json::from_slice(bytes).ok()?;
    let mut object = phone_approval::raw::Object::read(whole)?;
    match object.has("result") {
        true => object.take_with("result", Some),
        false => Some(whole),
    }
}

/// Reads one piece of a program and puts it behind the others.
pub(crate) fn read_piece(answer: &[u8], source: &Source, here: &[u8]) -> Result<Vec<u8>, Misfit> {
    let notes = Notes::default();
    let raw = body(answer).ok_or(Misfit)?;
    let known = [
        "bytes",
        "expires_at_ms",
        "language",
        "offset",
        "sha256",
        "total",
    ];
    let mut piece = Reader::of(raw, String::new(), &known, &notes).ok_or(Misfit)?;
    let offset = here.len() as u64;
    let left = source.bytes.checked_sub(offset).ok_or(Misfit)?;
    let is_its = piece.label("language").as_ref() == Some(&source.language)
        && piece.need("total") == Some(source.bytes)
        && piece.need("offset") == Some(offset)
        && piece.digest("sha256").as_ref() == Some(&source.digest)
        && piece.need::<i64>("expires_at_ms").is_some();
    let bytes: Option<String> = piece.need("bytes");
    if !is_its || !notes.into_flaws().is_empty() {
        return Err(Misfit);
    }
    let bytes = STANDARD.decode(bytes.ok_or(Misfit)?).map_err(|_| Misfit)?;
    // A shorter piece would let a program end in the middle, and a longer one overlap with the next.
    if bytes.len() as u64 != left.min(PIECE) {
        return Err(Misfit);
    }
    Ok(bytes)
}

/// The whole program, if it's exactly the one that the review names.
pub(crate) fn read_source(bytes: Vec<u8>, source: &Source) -> Result<TextContent, Misfit> {
    if digest_of(&bytes) != source.digest {
        return Err(Misfit);
    }
    // Only now, because a letter can stand across the border of two pieces.
    let text = String::from_utf8(bytes).map_err(|_| Misfit)?;
    Ok(TextContent::Source {
        language: source.language.clone(),
        text: prose(&text),
    })
}

/// Reads a comparison. The second value says that a path in it holds a character that nobody can see.
pub(crate) fn read_files(answer: &[u8], review: &Review) -> Result<(TextContent, bool), Misfit> {
    let notes = Notes::default();
    let raw = body(answer).ok_or(Misfit)?;
    let known = [
        "diff",
        "diff_sha256",
        "truncated",
        "used_by",
        "used_by_total",
    ];
    let mut answer = Reader::of(raw, String::new(), &known, &notes).ok_or(Misfit)?;
    let digest = answer.digest("diff_sha256");
    let is_whole = answer.raw("diff").and_then(content_of) == digest;
    let files = answer.list("diff", |raw, place| FileChange::read(raw, place, &notes));
    each_once(files.iter().map(|file| &file.path), "diff", &notes);
    let (used_by, says_cut) = UsedBy::read(&mut answer, &review.packages);
    if !is_whole && !says_cut {
        // The digest is over all files. Without a word that some are left out, these are others.
        answer.contradicts("diff_sha256");
    }
    let flaws = notes.into_flaws();
    if flaws.iter().any(|flaw| flaw.wrong != Wrong::Hidden) {
        return Err(Misfit);
    }
    let users_are_cut = used_by.as_ref().is_some_and(|used_by| used_by.is_cut);
    let comparison = Comparison {
        files,
        // If something was cut and it isn't the list of Fonsos, it's this one, whatever the digest says.
        files_are_cut: !is_whole || says_cut && !users_are_cut,
        used_by,
    };
    Ok((TextContent::Files(comparison), !flaws.is_empty()))
}

impl FileChange {
    fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let known = [
            "path",
            "change",
            "old_size",
            "new_size",
            "old_sha256",
            "new_sha256",
            "text_diff",
        ];
        let mut row = Reader::of(raw, place, &known, notes)?;
        let change = row.word("change", Changed::known, Changed::Other)?;
        let mut side = |size: &str, digest: &str, is_there: bool| {
            if !is_there {
                if !row.is_null(size) || !row.is_null(digest) {
                    row.contradicts(size);
                }
                return None;
            }
            Some(FileState {
                bytes: row.need(size)?,
                digest: row.digest(digest)?,
            })
        };
        let before = side("old_size", "old_sha256", change != Changed::Added);
        let after = side("new_size", "new_sha256", change != Changed::Removed);
        Some(Self {
            path: row.exact("path")?,
            change,
            before,
            after,
            lines: row.prose_or_null("text_diff"),
        })
    }
}
