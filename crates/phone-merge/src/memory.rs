//! What has to be remembered between two merges, and over the end of the app.

use std::collections::BTreeMap;

use crate::ids::{ComputerKey, FonsoId, QuestionId, RoomId};
use crate::known::{Carried, Question};

/// What a merge has to remember for the next one.
///
/// Give each merge the memory that the last one returned. After a start, make it from what is on the disk with
/// [`Memory::from_saved`]; the very first time, take [`Memory::default`].
#[derive(Clone, Debug, PartialEq)]
pub struct Memory<C: Carried> {
    /// For each Fonso, the computers that are known to have had it or to be resting it, with their epochs. A computer
    /// that isn't sure of itself right after its start is believed only on the ground of this.
    ///
    /// All computers are in here and not just the last one. Otherwise it would depend on the order of the answers
    /// whether an unsure computer is believed.
    pub(crate) claims: BTreeMap<FonsoId, Claims>,
    /// For each Fonso, the highest number of a move whose computer has delivered its questions since. An older list of
    /// a silent computer has nothing to add for that Fonso.
    pub(crate) questions_read: BTreeMap<FonsoId, i64>,
    /// Which computer serves a room.
    pub(crate) rooms: BTreeMap<RoomId, ComputerKey>,
    /// The questions of the last list, each with the computer it came from. They are never written to the disk, so
    /// [`Memory::saved`] leaves them out.
    pub(crate) shown: BTreeMap<QuestionId, (ComputerKey, Question<C::Question>)>,
}

impl<C: Carried> Default for Memory<C> {
    fn default() -> Self {
        Self {
            claims: BTreeMap::new(),
            questions_read: BTreeMap::new(),
            rooms: BTreeMap::new(),
            shown: BTreeMap::new(),
        }
    }
}

pub(crate) type Claims = BTreeMap<ComputerKey, Claim>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Claim {
    Held(i64),
    Resting(i64),
}

impl Claim {
    pub(crate) fn epoch(self) -> i64 {
        match self {
            Self::Held(epoch) | Self::Resting(epoch) => epoch,
        }
    }

    pub(crate) fn held_epoch(self) -> Option<i64> {
        match self {
            Self::Held(epoch) => Some(epoch),
            Self::Resting(_) => None,
        }
    }
}

/// The part of a [`Memory`] that belongs on the disk, as plain values in a fixed order.
///
/// Compare it with the last one that was written: when they are equal, there is nothing to write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedMemory {
    /// Which computers are known to have had a Fonso.
    pub holders: Vec<SavedHolder>,
    /// Which computers last reported a rest. Use an empty list when loading a save from before rests were recorded.
    pub rests: Vec<SavedRest>,
    /// How far the questions of a Fonso have been read.
    pub questions_read: Vec<SavedQuestionsRead>,
    /// Which computer serves a room.
    pub rooms: Vec<SavedRoom>,
}

/// One computer that is known to have had a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedHolder {
    /// The Fonso's id.
    pub fonso: String,
    /// The computer's key.
    pub computer: String,
    /// The number of the move that brought it there.
    pub epoch: i64,
}

/// A rest that mustn't be mistaken for an active holder while the computer has no fresh answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedRest {
    /// The Fonso's id.
    pub fonso: String,
    /// The computer's key.
    pub computer: String,
    /// The Fonso's epoch when the computer reported the rest, including zero for a Fonso that never moved.
    pub epoch: i64,
}

/// A Fonso whose questions were read from its computer after a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedQuestionsRead {
    /// The Fonso's id.
    pub fonso: String,
    /// The number of that move.
    pub epoch: i64,
}

/// A room and the computer that serves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedRoom {
    /// The room's id.
    pub room: String,
    /// The computer's key.
    pub computer: String,
}

impl<C: Carried> Memory<C> {
    /// The part that belongs on the disk.
    pub fn saved(&self) -> SavedMemory {
        let mut holders = Vec::new();
        let mut rests = Vec::new();
        for (fonso, computers) in &self.claims {
            for (computer, claim) in computers {
                match *claim {
                    Claim::Held(epoch) => holders.push(SavedHolder {
                        fonso: fonso.to_string(),
                        computer: computer.to_string(),
                        epoch,
                    }),
                    Claim::Resting(epoch) => rests.push(SavedRest {
                        fonso: fonso.to_string(),
                        computer: computer.to_string(),
                        epoch,
                    }),
                }
            }
        }
        SavedMemory {
            holders,
            rests,
            questions_read: self
                .questions_read
                .iter()
                .map(|(fonso, epoch)| SavedQuestionsRead {
                    fonso: fonso.to_string(),
                    epoch: *epoch,
                })
                .collect(),
            rooms: self
                .rooms
                .iter()
                .map(|(room, computer)| SavedRoom {
                    room: room.to_string(),
                    computer: computer.to_string(),
                })
                .collect(),
        }
    }

    /// The memory from what was on the disk.
    pub fn from_saved(saved: SavedMemory) -> Self {
        let mut memory = Self::default();
        for holder in saved.holders {
            memory
                .claims
                .entry(holder.fonso.into())
                .or_default()
                .insert(holder.computer.into(), Claim::Held(holder.epoch));
        }
        for rest in saved.rests {
            memory
                .claims
                .entry(rest.fonso.into())
                .or_default()
                .insert(rest.computer.into(), Claim::Resting(rest.epoch));
        }
        memory.questions_read = saved
            .questions_read
            .into_iter()
            .map(|read| (read.fonso.into(), read.epoch))
            .collect();
        memory.rooms = saved
            .rooms
            .into_iter()
            .map(|room| (room.room.into(), room.computer.into()))
            .collect();
        memory
    }
}

/// The entries of one Fonso that still count when only the computers in `paired` are left.
///
/// What an unpaired computer told goes with it. So do the entries of other computers for an **older** move: the Fonso is
/// known to have left them, and one that wakes up unsure of itself would otherwise get it back for a moment.
pub(crate) fn without_unpaired(
    claims: Option<&Claims>,
    is_paired: impl Fn(&ComputerKey) -> bool,
) -> Claims {
    let Some(claims) = claims else {
        return BTreeMap::new();
    };
    let gone = claims
        .iter()
        .filter(|(computer, _)| !is_paired(computer))
        .map(|(_, claim)| claim.epoch())
        .max();
    claims
        .iter()
        .filter(|(computer, claim)| {
            is_paired(computer) && gone.is_none_or(|gone| claim.epoch() >= gone)
        })
        .map(|(computer, claim)| (computer.clone(), *claim))
        .collect()
}
