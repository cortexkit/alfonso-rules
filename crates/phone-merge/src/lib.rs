//! One list of Fonsos from several computers.
//!
//! A person has two or three computers, and each one tells the phone what it knows. This crate makes one list out of
//! that. It answers four questions, and nothing else:
//!
//! 1. Where is each Fonso?
//! 2. What waits for the person, and which computer gets the answer?
//! 3. In which order do the Fonsos stand in the dock?
//! 4. What has changed since the last time?
//!
//! It has no connection, no clock, no file and no thread: everything goes in as plain values and comes out as plain
//! values. The caller reads from the computers, decides that one is silent, writes the memory to disk, and draws.
//!
//! The way through the crate:
//!
//! - [`Known`] holds what each paired computer said last. The caller keeps it up to date.
//! - [`merge`] turns it into [`Merged`], the whole list, together with the [`Memory`] for the next call.
//! - [`changes`] compares two lists and names the few rows that differ.
//! - [`Dock`] decides when the Fonsos in the dock are put in a new order, and in which.
//!
//! Every row carries a value of the caller along, which this crate never looks at. [`Carried`] names the types of these
//! values.

mod changes;
mod dock;
mod ids;
mod known;
mod member;
mod memory;
mod merge;
mod place;
mod rooms;
mod waiting;
mod work;

#[doc(hidden)]
pub use changes::changes_counting_work;
pub use changes::{Change, Keyed, changes};
pub use dock::{Dock, DockEvent, DockView, Need, arrange};
pub use ids::{
    ApprovalId, ApprovalKey, BoxId, ComputerKey, FonsoId, NoticeId, NoticeKey, QuestionId, RoomId,
};
pub use known::{
    Approval, BoardState, Carried, Computer, Directory, Known, Millis, NameRow, Now, Place,
    PlaceStatus, Question, Read, Room, RunRow,
};
pub use member::{AccountMembers, MemberComputer};
pub use memory::{Memory, SavedHolder, SavedMemory, SavedQuestionsRead, SavedRest, SavedRoom};
#[doc(hidden)]
pub use merge::merge_counting_work;
pub use merge::{Bell, FonsoRow, Merged, SilentComputer, merge};
pub use place::Location;
pub use rooms::RoomRow;
pub use waiting::{ApprovalRow, Badge, QuestionRow};
