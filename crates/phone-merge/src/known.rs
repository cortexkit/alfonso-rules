//! What goes in: the last answers of each paired computer, with only the fields that the rules need.

use std::collections::BTreeMap;
use std::fmt::Debug;

use crate::ids::{ApprovalId, BoxId, ComputerKey, FonsoId, QuestionId, RoomId};

/// A moment or a span in milliseconds. This crate has no clock; it only compares and passes on what it's given.
pub type Millis = i64;

/// The two times of a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock of this phone that only runs forward, also while the phone sleeps. Spans are measured with it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds, as a person or a computer means it. It can jump, also backwards.
    pub real: Millis,
}

/// The caller's own values, one type for each kind of row.
///
/// A row carries such a value along without this crate looking at it, for example the whole row as it was read. They
/// are copied into the result, so a caller with large rows takes an `Arc` of them. `()` stands for "nothing at all".
pub trait Carried: Clone + Debug + PartialEq {
    /// Beside a name: picture, labels, project.
    type Name: Clone + Debug + PartialEq;
    /// Beside what a computer says a Fonso is doing: its board, its work.
    type Run: Clone + Debug + PartialEq;
    /// Beside a statement about a place: how far a move is, which archive.
    type Place: Clone + Debug + PartialEq;
    /// Beside a question: its words and choices.
    type Question: Clone + Debug + PartialEq;
    /// Beside an approval: what it would allow.
    type Approval: Clone + Debug + PartialEq;
    /// Beside a room: title, members, last words.
    type Room: Clone + Debug + PartialEq;
}

impl Carried for () {
    type Name = ();
    type Run = ();
    type Place = ();
    type Question = ();
    type Approval = ();
    type Room = ();
}

/// What each paired computer said last.
///
/// Unpairing a computer means taking it out of here. Everything it said goes with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Known<C: Carried> {
    /// The paired computers in the order of pairing, each key once. The order settles ties.
    pub computers: Vec<Computer<C>>,
}

/// One paired computer and its last answers.
///
/// Each part is `None` until the computer has answered it. That is a different thing from an empty answer: "not read
/// yet" never leads to "not running", "nothing waits" or "no room".
#[derive(Clone, Debug, PartialEq)]
pub struct Computer<C: Carried> {
    /// What the computer is known by.
    pub key: ComputerKey,
    /// What the place service calls it, as its pairing or its first hello has said. **When another one has the same, it names neither:** who
    /// has taken a computer over could have it take the id of any other.
    pub box_id: Option<BoxId>,
    /// The Fonsos it knows, with their names.
    pub directory: Option<Directory<C::Name>>,
    /// What it says about the Fonsos that run on it.
    pub running: Option<Vec<RunRow<C::Run>>>,
    /// Where it says each Fonso is.
    pub places: Option<Vec<Place<C::Place>>>,
    /// The questions that wait for the person.
    pub questions: Option<Read<Question<C::Question>>>,
    /// The approvals that wait for the person.
    pub approvals: Option<Vec<Approval<C::Approval>>>,
    /// The rooms it lists.
    pub rooms: Option<Vec<Room<C::Room>>>,
    /// `None` while the computer answers. When the caller has decided that it doesn't, the moment of its last answer.
    /// Everything it said stays; this moment is shown beside it.
    pub silent_since: Option<Millis>,
}

impl<C: Carried> Computer<C> {
    /// A computer that is paired and hasn't said anything yet.
    pub fn new(key: ComputerKey) -> Self {
        Self {
            key,
            box_id: None,
            directory: None,
            running: None,
            places: None,
            questions: None,
            approvals: None,
            rooms: None,
            silent_since: None,
        }
    }
}

/// The Fonsos a computer knows by name.
///
/// Every computer has a copy of every name, so being listed here says nothing about where a Fonso is.
#[derive(Clone, Debug, PartialEq)]
pub struct Directory<T> {
    /// How much of the common log of names this computer has read. The highest one has the newest names.
    pub log_position: i64,
    /// The Fonsos in the computer's own order.
    pub rows: Vec<NameRow<T>>,
}

/// One Fonso in a computer's directory.
#[derive(Clone, Debug, PartialEq)]
pub struct NameRow<T> {
    /// The Fonso.
    pub fonso: FonsoId,
    /// The caller's value.
    pub carry: T,
}

/// What a computer says a Fonso is doing there.
///
/// A computer often goes on saying "running" for a while after the Fonso has moved away, so this counts only once it's
/// clear that the Fonso is on this computer.
///
/// A computer sometimes can't read a part of a row for the moment. That isn't news about the part, so the caller goes on
/// giving its last value here.
#[derive(Clone, Debug, PartialEq)]
pub struct RunRow<T> {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Whether it runs on this computer.
    pub running: bool,
    /// What its board says, or `None` if there is no board or it was never read.
    pub board: Option<BoardState>,
    /// How many questions the computer counts for it. `None` means that it couldn't count, not that there are none.
    pub pending_ask_count: Option<u32>,
    /// When it last did something.
    pub latest_activity: Option<Millis>,
    /// The caller's value.
    pub carry: T,
}

/// What a Fonso's board says about it, as far as the order in the dock needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardState {
    /// It can't go on.
    Blocked,
    /// It works.
    Working,
    /// Anything else, also a word that this version doesn't know.
    Other,
}

/// What a computer says about the place of one Fonso.
#[derive(Clone, Debug, PartialEq)]
pub struct Place<T> {
    /// The Fonso.
    pub fonso: FonsoId,
    /// What the computer says.
    pub status: PlaceStatus,
    /// Whether the computer has a record behind this at all.
    pub known: bool,
    /// Whether the computer itself warns that the record may be old, as in the first moments after its start.
    pub stale: bool,
    /// The number of the Fonso's move that the computer speaks about. Each move raises it. 0 means that there was none.
    pub epoch: i64,
    /// For [`PlaceStatus::HeldElsewhere`], the computer that has the Fonso, if the answer names it.
    pub holder_box: Option<BoxId>,
    /// The name that computer gave itself. Only for showing; two computers can have the same.
    pub holder_name: Option<String>,
    /// Why the Fonso rests on the answering computer, copied as sent. Any nonempty string means resting, including a
    /// reason this version doesn't know. `None` and the empty string mean no rest was reported.
    pub rests: Option<String>,
    /// The caller's value.
    pub carry: T,
}

impl<T> Place<T> {
    pub(crate) fn is_resting(&self) -> bool {
        self.rests.as_ref().is_some_and(|reason| !reason.is_empty())
    }

    /// Whether this speaks about a real move. A record is only written by a move, and the first one has the number 1.
    pub(crate) fn speaks_of_a_move(&self) -> bool {
        self.known && self.epoch >= 1
    }
}

/// The word a computer uses for a Fonso's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceStatus {
    /// `held_here`: this computer has it.
    HeldHere,
    /// `held_elsewhere`: another computer has it.
    HeldElsewhere,
    /// `archived`: it rests in an archive, and no computer has it.
    Archived,
    /// `unclaimed`: it has never moved, and may be on any computer.
    Unclaimed,
    /// A word that this version doesn't know.
    Other,
}

/// A list of questions, together with what the computer had said about places before it was read.
///
/// A Fonso's open questions move with it. Whether a list can already hold them depends on whether it was read after the
/// computer had taken the Fonso over.
#[derive(Clone, Debug, PartialEq)]
pub struct Read<T> {
    /// The rows in the computer's order.
    pub rows: Vec<T>,
    /// The Fonsos that the computer said it had when the reading began.
    pub(crate) held: BTreeMap<FonsoId, Held>,
}

/// A computer's word that it has a Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The number of the move that brought it there.
    pub epoch: i64,
    /// Whether the computer was sure, see [`Place::stale`].
    pub is_sure: bool,
}

impl<T> Read<T> {
    /// A list, and the last answer about places **of the same computer** that was there **when the reading began**.
    /// `None` when there was none yet.
    ///
    /// Don't pass an answer that came while the list was on its way: the list may be older than that.
    pub fn new<P>(rows: Vec<T>, places_before: Option<&[Place<P>]>) -> Self {
        let held = places_before
            .unwrap_or_default()
            .iter()
            .filter(|place| {
                place.status == PlaceStatus::HeldHere
                    && place.speaks_of_a_move()
                    && !place.is_resting()
            })
            .map(|place| {
                let held = Held {
                    epoch: place.epoch,
                    is_sure: !place.stale,
                };
                (place.fonso.clone(), held)
            })
            .collect();
        Self { rows, held }
    }

    /// Whether the list was read after the computer took the Fonso over with the move `epoch`.
    pub(crate) fn is_after_move(&self, fonso: &FonsoId, epoch: i64) -> bool {
        (self.held.get(fonso)).is_some_and(|held| held.epoch >= epoch)
    }
}

/// A question that waits for the person.
#[derive(Clone, Debug, PartialEq)]
pub struct Question<T> {
    /// Its id, the same on every computer that lists it. For a row without a readable id the caller makes one up that
    /// no other row has, for example from the computer and the row's place in the list.
    pub id: QuestionId,
    /// Raised with each change of the question. 0 if the computer doesn't say.
    pub revision: i64,
    /// The one who asks, if it's named. This may be a worker of a Fonso.
    pub asker: Option<FonsoId>,
    /// The Fonso that a worker belongs to, if the question names it.
    pub head: Option<FonsoId>,
    /// Whether the Fonso stands still until this is answered. `false` for a row that can't be read.
    pub stops: bool,
    /// `false` for a row that this version of the app can't read. It still waits, so it still counts.
    pub readable: bool,
    /// Whether it counts as waiting. `false` for one that the person has kept for later: it stays in the list and adds
    /// nothing to a badge or to the order in the dock.
    pub counts: bool,
    /// When it was asked. The list is in this order.
    pub asked_at: Option<Millis>,
    /// The caller's value.
    pub carry: T,
}

/// An approval that waits for the person: a card that allows something on the computer that shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Approval<T> {
    /// Its id on this computer. For a row without a readable id, see [`Question::id`].
    pub id: ApprovalId,
    /// How often the same card has been shown. An answer names it, so that an old answer doesn't count for a card that
    /// came back.
    pub round: Option<i64>,
    /// The Fonso it's for, if the card names one.
    pub fonso: Option<FonsoId>,
    /// Whether the Fonso stands still until this is answered. `false` for a row that can't be read.
    pub stops: bool,
    /// `false` for a row that this version of the app can't read. It still waits, so it still counts.
    pub readable: bool,
    /// Whether it counts as waiting. `false` for one whose time is over, as in [`Question::counts`].
    pub counts: bool,
    /// The caller's value.
    pub carry: T,
}

/// A room as one computer lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Room<T> {
    /// Its id, the same on every computer that lists it.
    pub id: RoomId,
    /// The number of the newest event the computer has. 0 if it doesn't say.
    pub head_seq: u64,
    /// When something last happened in it.
    pub last_activity: Option<Millis>,
    /// The caller's value.
    pub carry: T,
}
