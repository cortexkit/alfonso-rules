//! What every upload in pieces has in common, whichever service takes it.
//!
//! A file goes to a computer piece by piece, over a network that breaks, in an app that the system can end at any moment. The services
//! name their operations and refusals differently, and what a finished upload is good for differs, too. Three things are the same
//! everywhere, and they are here:
//!
//! | | |
//! |---|---|
//! | [`Speed`] | how large the next piece for a computer is. It follows the network |
//! | [`Way`] | how much of one upload is there, whether it still gets further, and how often it has begun anew |
//! | [`Pause`] | when something that has led to nothing is tried again |
//!
//! Nothing in here is kept over an end of the app: the computer knows how much it has, and it's asked. Whoever has the upload keeps
//! its id.
//!
//! The crate has no connection, clock, thread or file, and it never sees the bytes. A [`Piece`] is named by its place, and whoever
//! sends it reads it from the storage only then.
//!
//! The crate also writes the calls and reads the answers for `upload.*` in chats and `attachment.*` for photos for answers to questions.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod attachments;
mod uploads;

pub use attachments::{
    ATTACHMENT_APPEND, ATTACHMENT_BEGIN, ATTACHMENT_BYTES, ATTACHMENT_COMMIT, ATTACHMENT_STATUS,
    AttachmentRefusal, AttachmentState, AttachmentStatus, BegunAttachment, CommittedAttachment,
    LEAST_ATTACHMENT_PIECE, MEDIA_APPEND, NewAttachment, attachment_piece, named_attachment,
    read_attachment_status, read_begun_attachment, read_committed_attachment, read_landed_piece,
};
pub use uploads::{
    AttachmentLimits, BegunUpload, FinishedUpload, FolderRefusal, NewUpload, RefusedUpload,
    UPLOAD_ABORT, UPLOAD_BEGIN, UPLOAD_CHUNK, UPLOAD_FINISH, UPLOAD_PLACE, UPLOAD_STATUS,
    UploadDestination, UploadRefusal, named_upload, read_aborted_upload, read_attachment_limits,
    read_begun_upload, read_committed, read_finished_upload, read_placed_upload,
    read_refused_upload, upload_piece,
};

use std::collections::BTreeSet;

use chat_outbox::{Millis, NotRun, Outcome};

const SECOND: Millis = 1_000;
const KIB: u64 = 1024;

/// The first piece for a computer has so many bytes. The size follows the network from there.
pub const FIRST_PIECE: u64 = 128 * KIB;

/// No piece is made smaller than this. Below it, the time for the way there and back is all that is left to save.
pub const LEAST_PIECE: u64 = 16 * KIB;

/// After a piece that was quicker than this, the next one is twice as large.
const QUICK: Millis = SECOND;

/// After a piece that was slower than this, the next one is half as large. One that is too large would keep everything else
/// for this computer waiting, and might not get there before the library gives it up.
const SLOW: Millis = 4 * SECOND;

/// The next try comes so long after a call that didn't run or whose answer was lost, unless a new session comes before.
pub const NEXT_TRY: Millis = 5 * SECOND;

/// After so many of these in a row the pause becomes [`LATER_TRY`].
const QUICK_TRIES: u32 = 12;

/// See [`QUICK_TRIES`].
const LATER_TRY: Millis = 30 * SECOND;

/// When so many pieces in a row were lost and the computer has got no further, something is wrong with the upload, and the
/// file begins anew.
const NO_FURTHER: u32 = 2;

/// So often a file begins anew because it arrived with other bytes. After that something on the way always breaks it, or it
/// has changed in the app's folder.
pub const DAMAGED: u32 = 2;

/// An answer that nobody brings counts as lost after this. The client library ends every call long before.
pub const ANSWER: Millis = 5 * 60 * SECOND;

/// A piece of a file. Whoever sends it reads it from the storage only then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The file's name in the app's folder.
    pub stored_as: String,
    /// Where the piece begins.
    pub offset: u64,
    /// Its bytes, all of them. If there are fewer in the file, the call doesn't leave.
    pub length: u64,
    /// How they go.
    pub form: PieceForm,
}

/// How the bytes of a piece go along with its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceForm {
    /// As they are, behind the parameters.
    Raw,
    /// As base64, in this member of the parameters. It's not among the parameters yet.
    Base64(&'static str),
}

/// How large the next piece for a computer is.
#[derive(Clone, Copy, Debug)]
pub struct Speed {
    piece: u64,
    largest: u64,
}

impl Speed {
    /// For a computer that nothing is known of yet. No piece is ever larger than `largest`.
    pub fn new(largest: u64) -> Self {
        Self {
            piece: FIRST_PIECE.min(largest),
            largest,
        }
    }

    /// The next piece may have so many bytes.
    pub fn piece(&self) -> u64 {
        self.piece
    }

    /// There is a new session. It may be another network. A slow one is remembered, because its first piece could be too large
    /// to ever get there.
    pub fn new_session(&mut self) {
        self.piece = self.piece.min(FIRST_PIECE);
    }

    /// How fast a piece of this length has ended decides how large the next one is.
    ///
    /// `whole` is the size that all pieces of this upload have, if the service wants them alike. It can be smaller than the
    /// next piece of another file may be. Then the time is reckoned for one of that size.
    pub fn learn(&mut self, (length, whole): (u64, Option<u64>), took: Millis, outcome: &Outcome) {
        let is_quick = match whole {
            None => took < QUICK && length >= self.piece,
            Some(whole) => {
                let quick = QUICK.unsigned_abs() * length;
                length == whole && took.unsigned_abs() * self.piece < quick
            }
        };
        let next = match outcome {
            // The small rest of a file is always quick, so it says nothing.
            Outcome::Answered(_) if is_quick => self.piece * 2,
            Outcome::Answered(_) if took > SLOW => length / 2,
            Outcome::Refused { code, .. } if *code == UploadRefusal::PayloadTooLarge.as_str() => {
                length / 2
            }
            Outcome::DidNotRun(NotRun::TooLarge) => length / 2,
            // It may have been too much for the time that the library gives a call.
            Outcome::Unknown => self.piece / 2,
            _ => self.piece,
        };
        self.piece = next.clamp(LEAST_PIECE, self.largest);
    }
}

/// When something that has led to nothing is tried again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pause {
    /// So many tries in a row have led to nothing, since the last session.
    vain: u32,
    again_at: Option<Millis>,
}

impl Pause {
    /// The last try led to nothing, so there's a pause before the next one.
    pub fn pauses(&mut self, now: Millis) {
        self.vain = self.vain.saturating_add(1);
        self.again_at = Some(now.saturating_add(pause(self.vain)));
    }

    /// There is a new session, or the last try went well.
    pub fn goes_well(&mut self) {
        *self = Self::default();
    }

    /// The end of the pause, if it isn't over yet.
    pub fn until(&self, now: Millis) -> Option<Millis> {
        self.again_at.filter(|at| *at > now)
    }
}

/// The pause after so many tries in a row that led to nothing.
pub fn pause(tries: u32) -> Millis {
    if tries <= QUICK_TRIES {
        NEXT_TRY
    } else {
        LATER_TRY
    }
}

/// What the computer has of a file that isn't whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum There {
    /// So many bytes, from the beginning on.
    UpTo(u64),
    /// The pieces that begin at these places.
    Pieces(BTreeSet<u64>),
}

/// What an upload needs next whose computer has the beginning of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextPiece {
    /// The computer has to be asked how much it has.
    Ask,
    /// This piece.
    Send {
        /// It begins here.
        offset: u64,
        /// It has so many bytes.
        length: u64,
    },
    /// Everything is there.
    AllThere,
}

/// How far one upload is. Nothing of it is kept, because the computer knows it better.
#[derive(Clone, Debug, Default)]
pub struct Way {
    /// `None` when the computer has to be asked.
    pub there: Option<There>,
    /// When it goes on.
    pub pause: Pause,
    /// The answer to a piece that began here was lost.
    lost_at: Option<u64>,
    /// So many pieces in a row have brought the upload no further.
    no_further: u32,
    /// So often it has begun anew since something of it was finished.
    anew: u32,
}

impl Way {
    /// What comes next, if the computer keeps the beginning of a file of this size. A piece has at most `largest` bytes.
    pub fn next(&self, size: u64, largest: u64) -> NextPiece {
        let Some(There::UpTo(offset)) = self.there else {
            return NextPiece::Ask;
        };
        let left = size.saturating_sub(offset);
        if left == 0 {
            return NextPiece::AllThere;
        }
        let length = largest.max(1).min(left);
        NextPiece::Send { offset, length }
    }

    /// The computer has an upload for it. `there` is what it has of it already, or `None` if it has to be asked.
    pub fn has_begun(&mut self, there: Option<There>) {
        self.there = there;
        self.lost_at = None;
        self.no_further = 0;
        self.pause.goes_well();
    }

    /// The upload is good for what it was meant for, so what went wrong before doesn't count any more.
    pub fn has_finished(&mut self) {
        self.anew = 0;
    }

    /// The computer says how much it has, after the piece that began at `from` if there was one. `false` if this has brought
    /// the upload no further for the second time.
    pub fn is_at(&mut self, committed: u64, from: Option<u64>) -> bool {
        self.pause.goes_well();
        self.there = Some(There::UpTo(committed));
        if let Some(from) = from.or_else(|| self.lost_at.take()) {
            self.no_further = if committed > from {
                0
            } else {
                self.no_further + 1
            };
        }
        self.no_further < NO_FURTHER
    }

    /// The computer has the piece that begins here.
    pub fn has_landed(&mut self, offset: u64) {
        self.pause.goes_well();
        self.no_further = 0;
        if let Some(There::Pieces(landed)) = &mut self.there {
            landed.insert(offset);
        }
    }

    /// The computer says which pieces it has. `false` as for [`is_at`](Self::is_at).
    pub fn has_pieces(&mut self, landed: BTreeSet<u64>) -> bool {
        self.pause.goes_well();
        if let Some(lost) = self.lost_at.take() {
            self.no_further = if landed.contains(&lost) {
                0
            } else {
                self.no_further + 1
            };
        }
        self.there = Some(There::Pieces(landed));
        self.no_further < NO_FURTHER
    }

    /// Nobody knows whether the last call has done something. `piece` is where its piece began, if it had one, and then the
    /// computer is asked how much it has.
    pub fn is_lost(&mut self, piece: Option<u64>, now: Millis) {
        self.pause.pauses(now);
        if let Some(offset) = piece {
            self.there = None;
            self.lost_at = Some(offset);
        }
    }

    /// A piece was refused, and `there` is what the computer has according to the refusal. `false` as for
    /// [`is_at`](Self::is_at).
    pub fn is_refused(&mut self, there: Option<There>, is_further: bool) -> bool {
        self.there = there;
        if !is_further {
            self.no_further += 1;
        }
        self.no_further < NO_FURTHER
    }

    /// The upload is worth nothing any more. Gives back how often this has happened since something was finished.
    pub fn begins_anew(&mut self, now: Millis) -> u32 {
        self.there = None;
        self.lost_at = None;
        self.no_further = 0;
        self.anew = self.anew.saturating_add(1);
        // The first time is an everyday thing, for example after a night offline. A computer that loses every upload must
        // not get the same bytes again and again without a pause.
        self.pause.again_at = (self.anew > 1).then(|| now.saturating_add(pause(self.anew)));
        self.anew
    }

    /// The upload is somebody else's now, or another one is needed. That's no failure.
    pub fn is_let_go(&mut self) {
        self.there = None;
        self.lost_at = None;
        self.no_further = 0;
    }
}
