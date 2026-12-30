//! One file: what is known of its upload, and what has to happen next.

use std::collections::BTreeSet;

use chat_outbox::{Address, ComputerId, Millis, Part, Wanted};
use serde::{Deserialize, Serialize};
use upload_pieces::{
    BegunAttachment, BegunUpload, FinishedUpload, LEAST_ATTACHMENT_PIECE, NextPiece, There, Way,
};

use crate::events::{Change, File, Record, WriteId};
use crate::limits::LARGEST_PIECE;

/// The first byte of a record. One with another first byte is from another version of the app. Then nothing is known of the
/// upload, and the file begins anew.
const VERSION: u8 = 1;

/// Where an upload belongs. It's worth nothing anywhere else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum To {
    /// To one chat, with the operations `upload.*`.
    Chat(Address),
    /// To the questions of a computer, with the operations `attachment.*`. Any of them can take it.
    Questions(ComputerId),
}

/// What an owner waits for.
#[derive(Clone, Debug)]
pub(crate) enum Order {
    Chat(Wanted),
    /// The photos have to come to the questions of this computer.
    Questions(ComputerId),
}

impl Order {
    pub fn to(&self) -> To {
        match self {
            Self::Chat(wanted) => To::Chat(wanted.to.clone()),
            Self::Questions(computer) => To::Questions(computer.clone()),
        }
    }

    pub fn computer(&self) -> &ComputerId {
        match self {
            Self::Chat(wanted) => &wanted.to.computer,
            Self::Questions(computer) => computer,
        }
    }
}

/// A file on its way.
#[derive(Debug)]
pub(crate) struct Load {
    pub file: File,
    pub kept: Known,

    // From here on nothing is kept.
    /// How much of it is there, and when it goes on.
    pub way: Way,
    /// The upload was finished before anybody asked for it this time. An answer to another question may have used it up since,
    /// so the computer is asked once more.
    pub is_unsure: bool,
    /// The storage has something older.
    pub is_changed: bool,
    /// The line gets another file.
    pub is_replaced: bool,
    pub writing: Option<Writing>,
    /// Until then the photo may be made smaller.
    pub smaller_until: Option<Millis>,
}

/// A write that has this file in it and isn't confirmed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Writing {
    pub number: WriteId,
    pub is_replaced: bool,
}

/// What is kept of the upload of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Known {
    pub upload: Option<Upload>,
    /// So often it has arrived with other bytes.
    pub damaged: u32,
    /// For this chat the photo is as small as it gets.
    pub is_small_for: Option<Address>,
}

/// An upload on a computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Upload {
    pub to: To,
    pub id: String,
    /// For a chat, no piece may be larger. For a question, each piece but the last one is exactly so large.
    pub chunk_bytes: Option<u64>,
    pub media_only: Option<bool>,
    pub max_image_bytes: Option<u64>,
    pub max_image_side: Option<u64>,
    pub checks_folder: bool,
    pub end: Option<End>,
}

/// What a finished upload has become.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum End {
    /// A message can name it by this id.
    Attachment(String),
    /// It lies in the project.
    Path(String),
}

/// What has to happen next with a file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// It's there.
    Done(Part),
    /// Something that isn't a call: the storage, a smaller photo, or the time.
    Wait,
    /// The photo has to be made smaller first.
    MakeSmaller {
        max_bytes: Option<u64>,
        max_side: Option<u64>,
    },
    Call(What),
}

/// A call about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Begin,
    Piece { offset: u64, length: u64 },
    Status,
    Finish,
    Place,
}

impl What {
    /// Where the piece begins, if it's one.
    pub fn begins_at(self) -> Option<u64> {
        match self {
            Self::Piece { offset, .. } => Some(offset),
            _ => None,
        }
    }
}

impl Upload {
    pub fn new(to: Address, begun: BegunUpload) -> Self {
        Self {
            to: To::Chat(to),
            id: begun.id,
            chunk_bytes: begun.chunk_bytes,
            media_only: begun.media_only,
            max_image_bytes: begun.max_image_bytes,
            max_image_side: begun.max_image_dimension,
            checks_folder: begun.placement_checks_folder,
            end: None,
        }
    }

    /// A photo for an answer or a question back.
    pub fn for_questions(computer: ComputerId, begun: BegunAttachment) -> Self {
        Self {
            to: To::Questions(computer),
            id: begun.id,
            chunk_bytes: Some(begun.piece_bytes),
            media_only: None,
            max_image_bytes: None,
            max_image_side: None,
            checks_folder: false,
            end: None,
        }
    }

    /// The size of each piece for a question.
    pub fn piece_bytes(&self) -> u64 {
        self.chunk_bytes.unwrap_or(LEAST_ATTACHMENT_PIECE).max(1)
    }

    /// Whether the file has to go into the project, whatever `upload.begin` has said about the model.
    fn has_to_be_placed(&self, wanted: &Wanted) -> bool {
        // Some computers take no message that has files and no words. One that doesn't know yet whether it does says so only
        // when it gets the message, with `files_need_text`. Then `into_project` is set.
        let needs_words = !wanted.has_words && self.media_only == Some(false) && !wanted.same_bytes;
        wanted.into_project || needs_words
    }
}

impl Load {
    pub fn new(file: File, record: Option<Record>) -> Self {
        let kept = record.and_then(|record| {
            let json = record.bytes().strip_prefix(&[VERSION])?;
            serde_json::from_slice(json).ok()
        });
        Self {
            file,
            kept: kept.unwrap_or_default(),
            way: Way::default(),
            is_unsure: false,
            is_changed: false,
            is_replaced: false,
            writing: None,
            smaller_until: None,
        }
    }

    pub fn is_in_the_project(&self) -> bool {
        let end = self.kept.upload.as_ref().and_then(|it| it.end.as_ref());
        matches!(end, Some(End::Path(_)))
    }

    /// It goes on as soon as the storage has answered.
    pub fn is_being_stored(&self) -> bool {
        self.is_changed || self.writing.is_some()
    }

    /// What has to be stored of it.
    pub fn change(&self) -> Change {
        let mut bytes = vec![VERSION];
        #[expect(
            clippy::expect_used,
            reason = "writing into memory can't fail, and all keys of a record are text"
        )]
        serde_json::to_writer(&mut bytes, &self.kept).expect("a record has only text as keys");
        let record = Record(bytes);
        if self.is_replaced {
            let file = self.file.clone();
            Change::Replaced { file, record }
        } else {
            let file = self.file.id.clone();
            Change::Upload { file, record }
        }
    }

    /// What has to happen next, without looking at the clock and the computer.
    ///
    /// `piece` is how large a piece may be.
    pub fn next(&self, order: &Order, piece: u64) -> Next {
        // Each call builds on what was known before it, so that is on the storage first. Otherwise an end of the app would
        // leave an upload that nobody knows, or the digest of a file that isn't there any more.
        if self.is_being_stored() || self.smaller_until.is_some() {
            return Next::Wait;
        }
        let Some(upload) = &self.kept.upload else {
            return Next::Call(What::Begin);
        };
        let wanted = match order {
            Order::Chat(wanted) => wanted,
            Order::Questions(_) => return self.next_for_a_question(upload),
        };
        match &upload.end {
            Some(End::Path(path)) => return Next::Done(Part::Path(path.clone())),
            Some(End::Attachment(_)) if upload.has_to_be_placed(wanted) => {
                return Next::Call(What::Place);
            }
            Some(End::Attachment(id)) => return self.done(id),
            None => {}
        }
        if let Some((max_bytes, max_side)) = self.is_too_large_for_the_model(upload, wanted) {
            return Next::MakeSmaller {
                max_bytes,
                max_side,
            };
        }
        let most = upload.chunk_bytes.unwrap_or(LARGEST_PIECE);
        Next::Call(match self.way.next(self.file.size, piece.min(most)) {
            NextPiece::Ask => What::Status,
            NextPiece::Send { offset, length } => What::Piece { offset, length },
            NextPiece::AllThere => What::Finish,
        })
    }

    fn done(&self, id: &str) -> Next {
        Next::Done(Part::Attachment {
            id: id.to_owned(),
            name: self.file.name.clone(),
            mime: self.file.mime.clone(),
        })
    }

    fn next_for_a_question(&self, upload: &Upload) -> Next {
        if let Some(End::Attachment(id)) = upload.end.as_ref().filter(|_| !self.is_unsure) {
            return self.done(id);
        }
        let Some(There::Pieces(landed)) = &self.way.there else {
            return Next::Call(What::Status);
        };
        match self.places(upload).find(|place| !landed.contains(place)) {
            Some(offset) => {
                let length = upload.piece_bytes().min(self.file.size - offset);
                Next::Call(What::Piece { offset, length })
            }
            None => Next::Call(What::Finish),
        }
    }

    /// Where each piece of a photo for a question begins.
    fn places(&self, upload: &Upload) -> impl Iterator<Item = u64> + use<> {
        let piece = upload.piece_bytes();
        (0..self.file.size.div_ceil(piece)).map(move |number| number * piece)
    }

    /// The limits that this photo is over, if it can still be made smaller for this chat.
    fn is_too_large_for_the_model(
        &self,
        upload: &Upload,
        wanted: &Wanted,
    ) -> Option<(Option<u64>, Option<u64>)> {
        let limits = (upload.max_image_bytes, upload.max_image_side);
        let is_over = |size: Option<u64>, limit: Option<u64>| matches!((size, limit), (Some(size), Some(limit)) if size > limit);
        let is_too_large = self.file.mime.starts_with("image/")
            && (is_over(Some(self.file.size), limits.0) || is_over(self.file.long_side, limits.1));
        let may_change = !wanted.same_bytes
            && !upload.has_to_be_placed(wanted)
            && !matches!(&upload.to, To::Chat(chat) if self.kept.is_small_for.as_ref() == Some(chat));
        (is_too_large && may_change).then_some(limits)
    }

    /// The computer has an upload for it. `there` is what it has of it already, or `None` if it has to be asked.
    pub fn has_begun(&mut self, upload: Upload, there: Option<There>) {
        self.kept.upload = Some(upload);
        self.way.has_begun(there);
        self.is_unsure = false;
        self.is_changed = true;
    }

    pub fn has_finished(&mut self, finished: FinishedUpload) {
        if let Some(upload) = &mut self.kept.upload {
            upload.end = Some(match finished {
                FinishedUpload::Attachment { id, .. } => End::Attachment(id),
                FinishedUpload::Placed { path } => End::Path(path),
            });
            self.kept.damaged = 0;
            self.way.has_finished();
            self.is_changed = true;
        }
        self.way.pause.goes_well();
    }

    /// The computer says which pieces it lacks, when everything seemed to be there.
    pub fn lacks_pieces(&mut self, missing: &BTreeSet<u64>) {
        self.way.pause.goes_well();
        let Some(upload) = &self.kept.upload else {
            return;
        };
        let there = self.places(upload).filter(|place| !missing.contains(place));
        self.way.there = Some(There::Pieces(there.collect()));
    }

    /// The computer has this photo for a question whole.
    pub fn is_whole(&mut self) {
        self.is_unsure = false;
        self.way.pause.goes_well();
        if let Some(upload) = &mut self.kept.upload
            && upload.end.is_none()
        {
            upload.end = Some(End::Attachment(upload.id.clone()));
            self.kept.damaged = 0;
            self.way.has_finished();
            self.is_changed = true;
        }
    }

    /// The upload with this id belongs to another file from now on. `begins_anew` without a failure.
    pub fn hands_over(&mut self, id: &str) {
        if self.kept.upload.as_ref().is_some_and(|its| its.id == id) {
            self.kept.upload = None;
            self.way.is_let_go();
            self.is_changed = true;
        }
    }

    /// Its upload is worth nothing any more. What the next one is called, only the computer can say.
    pub fn begins_anew(&mut self, now: Millis) -> Option<Upload> {
        self.way.begins_anew(now);
        self.is_unsure = false;
        self.smaller_until = None;
        let old = self.kept.upload.take();
        self.is_changed |= old.is_some();
        old
    }

    /// So many of its bytes are on the computer.
    pub fn is_there(&self) -> u64 {
        let Some(upload) = &self.kept.upload else {
            return 0;
        };
        if upload.end.is_some() {
            return self.file.size;
        }
        match &self.way.there {
            None => 0,
            Some(There::UpTo(committed)) => (*committed).min(self.file.size),
            Some(There::Pieces(landed)) => {
                let bytes = |offset: &u64| {
                    let left = self.file.size.saturating_sub(*offset);
                    upload.piece_bytes().min(left)
                };
                landed.iter().map(bytes).sum()
            }
        }
    }
}
