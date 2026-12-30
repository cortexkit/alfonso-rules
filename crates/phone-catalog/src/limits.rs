//! Every span of time, and how much of anything is taken from outside. A source that sends more is broken, and the phone has
//! little memory.

use phone_merge::Millis;

const SECOND: Millis = 1_000;

/// The packages in one page of the public list. The registry gives no more, and the same number is asked for each time, so
/// that a request tells nothing about whoever makes it.
pub(crate) const PAGE: usize = 50;
/// The pages of one walk through the public list.
pub(crate) const PAGES: u32 = 40;
/// One page of the public list in bytes.
pub(crate) const PAGE_BYTES: usize = 1024 * 1024;
/// A cursor in bytes.
pub(crate) const CURSOR: usize = 2_048;

/// What a computer says about its packages, in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The packages in one such answer.
pub(crate) const ROWS: usize = 5_000;
/// What was written to the disk, in bytes.
pub(crate) const KEPT: usize = 16 * 1024 * 1024;

/// A name or an id in bytes. It's only compared and sent back, so one that is longer is none.
pub(crate) const ID: usize = 1_024;
/// The title of a package in bytes. The registry has the same number.
pub(crate) const TITLE: usize = 64;
/// What a package says about itself, in characters.
pub(crate) const SUMMARY: usize = 2_000;
/// The entries of a list inside a row: services, Fonsos, projects.
pub(crate) const ENTRIES: usize = 5_000;
/// The registries that couldn't be asked for updates.
pub(crate) const FAILED_CHECKS: usize = 100;
/// The text of a search in characters.
pub(crate) const SEARCH: usize = 200;
/// The words of a search.
pub(crate) const WORDS: usize = 16;

/// A call gets so long for its answer.
pub(crate) const CALL: Millis = 30 * SECOND;
/// The end of a call is always reported. This only keeps something from being waited for without end if a report is lost.
pub(crate) const REPORT: Millis = 10 * SECOND;
/// The pauses after the first and the second failure in a row.
pub(crate) const PAUSES: [Millis; 2] = [5 * SECOND, 30 * SECOND];

/// The registry itself keeps an answer for so long. Asked earlier, it says the same.
pub(crate) const PUBLIC_IS_FRESH: Millis = 60 * SECOND;
/// A computer is read again after this time while there's no watch that would tell of a change.
pub(crate) const WITHOUT_A_WATCH: Millis = 30 * SECOND;
/// Between the beginnings of two readings of one computer. A computer that installs something tells of many small changes.
pub(crate) const BETWEEN_READINGS: Millis = 2 * SECOND;
/// For so long after the news of a change, what was read before it still counts as current. Otherwise each notice would take
/// lines and buttons away for the moment until the new reading is there.
pub(crate) const CHANGE_MAY_WAIT: Millis = 10 * SECOND;
/// A computer without a session is waited for so long, as for every tap. Then it counts as one that doesn't answer.
pub(crate) const SESSION: Millis = 30 * SECOND;
