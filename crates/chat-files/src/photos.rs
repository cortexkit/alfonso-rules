//! What a computer answers about a photo for an answer or a question back, with the operations `attachment.*`.
//!
//! The way is the one of a file for a chat. What differs is how much is there: single pieces and not a beginning. And nobody but
//! the computer knows whether an upload is still good, because another answer can have used up the same bytes.

use chat_outbox::{FileTrouble, Millis, NotRun, Outcome};
use upload_pieces::{
    AttachmentRefusal, AttachmentState, CommittedAttachment, read_attachment_status,
    read_committed_attachment, read_landed_piece,
};

use crate::load::{Load, What};
use crate::machine::{Halt, is_damaged};

/// Takes the answer to a call that names an upload. `None` when the photo simply goes on.
pub(crate) fn answered(
    what: What,
    load: &mut Load,
    outcome: &Outcome,
    now: Millis,
) -> Option<Halt> {
    match outcome {
        Outcome::Answered(body) => match read(what, load, body.as_bytes()) {
            Ok(halt) => halt,
            Err(()) => {
                is_lost(what, load, now);
                None
            }
        },
        Outcome::Refused { code, .. } => refused(what, load, code, now),
        Outcome::DidNotRun(NotRun::NoConnection | NotRun::NotReady | NotRun::Restoring) => {
            load.way.pause.pauses(now);
            None
        }
        Outcome::DidNotRun(NotRun::TooLarge) => Some(is_too_large(what, load)),
        Outcome::DidNotRun(NotRun::NotOffered) => Some(Halt::NotAboutIt),
        Outcome::Unknown | Outcome::LeftOut => {
            is_lost(what, load, now);
            None
        }
    }
}

/// `Err` when the answer can't be read.
fn read(what: What, load: &mut Load, body: &[u8]) -> Result<Option<Halt>, ()> {
    match what {
        What::Begin => {}
        What::Piece { offset, .. } => {
            let landed = read_landed_piece(body).map_err(drop)?;
            if landed != offset {
                return Err(());
            }
            load.way.has_landed(offset);
        }
        What::Status => {
            let status = read_attachment_status(body).map_err(drop)?;
            match status.state {
                AttachmentState::Committed => load.is_whole(),
                AttachmentState::Staging => {
                    let gets_further = load.way.has_pieces(status.landed);
                    return Ok((!gets_further).then_some(Halt::Anew));
                }
                AttachmentState::Expired | AttachmentState::Other(_) => {
                    return Ok(Some(Halt::Anew));
                }
            }
        }
        What::Finish | What::Place => match read_committed_attachment(body).map_err(drop)? {
            CommittedAttachment::Whole => load.is_whole(),
            CommittedAttachment::Missing(places) => load.lacks_pieces(&places),
        },
    }
    Ok(None)
}

/// Nobody knows whether the call has done something.
fn is_lost(what: What, load: &mut Load, now: Millis) {
    load.way.is_lost(what.begins_at(), now);
}

/// The connection doesn't take a piece of this size, and it can't be changed for this upload. The next one asks for smaller
/// pieces.
fn is_too_large(what: What, load: &Load) -> Halt {
    let is_the_least = load
        .kept
        .upload
        .as_ref()
        .is_none_or(|upload| upload.piece_bytes() <= upload_pieces::LEAST_ATTACHMENT_PIECE);
    match what {
        What::Piece { .. } if !is_the_least => Halt::Anew,
        _ => Halt::NotAboutIt,
    }
}

/// What a refusal means. `None` when the photo simply goes on.
pub(crate) fn refused(what: What, load: &mut Load, code: &str, now: Millis) -> Option<Halt> {
    Some(match AttachmentRefusal::from(code.to_owned()) {
        AttachmentRefusal::Unknown | AttachmentRefusal::Expired | AttachmentRefusal::Incomplete => {
            Halt::Anew
        }
        // The computer has forgotten every piece, and gives the same upload again.
        AttachmentRefusal::DigestMismatch => is_damaged(load),
        AttachmentRefusal::TooLarge => Halt::Stop(FileTrouble::TooLarge { limit: None }),
        AttachmentRefusal::NotAPhoto => Halt::Stop(FileTrouble::NotTaken),
        AttachmentRefusal::InvalidRequest if matches!(what, What::Piece { .. }) => {
            // It can be whole already, because another device has brought the same bytes. Asking says how it stands.
            if load.way.is_refused(None, false) {
                return None;
            }
            Halt::Anew
        }
        AttachmentRefusal::ProviderUnavailable => {
            load.way.pause.pauses(now);
            return None;
        }
        AttachmentRefusal::PayloadTooLarge => is_too_large(what, load),
        AttachmentRefusal::InvalidRequest
        | AttachmentRefusal::NotForThisQuestion
        | AttachmentRefusal::Other(_) => Halt::NotAboutIt,
    })
}
