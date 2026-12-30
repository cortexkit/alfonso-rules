//! Every span of time and every size in this crate.
//!
//! - **A rule for the person** decides how the page feels, or keeps a finger from doing what nobody meant.
//! - **A guard** only ends the wait for something that never answers. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
const DAY: Millis = 24 * 60 * MINUTE;

/// **Rule.** Nothing can be tapped for so long after it has appeared. Otherwise a review that changes under a finger installs
/// something that nobody has read.
pub(crate) const NEW: Millis = 700;

/// **Rule.** A request waits so long for the computer until it goes, never longer: an installation that begins later than the
/// person thinks is a surprise. The answer can take minutes after that, because the computer asks who is there.
pub(crate) const SENDING: Millis = 30 * SECOND;

/// **Guard.** The computer ends a review after this time. A clock that is wrong can say something else, and then this counts,
/// from the moment when the review arrived.
pub(crate) const LONGEST_REVIEW: Millis = 10 * MINUTE;

/// **Guard.** An answer to a review comes within this time. The computer asks its modules, and each of them may be slow.
pub(crate) const REVIEWING: Millis = 2 * MINUTE;

/// **Guard.** An answer to every other question comes within this time.
pub(crate) const ASKING: Millis = 30 * SECOND;

/// **Rule.** The first pause before a computer is asked again what became of a request. It doubles up to [`LONGEST_PAUSE`].
pub(crate) const FIRST_PAUSE: Millis = 5 * SECOND;

/// **Rule.** See [`FIRST_PAUSE`].
pub(crate) const LONGEST_PAUSE: Millis = MINUTE;

/// **Rule.** A computer keeps what became of a request for thirty days. After that, "never heard of it" would say nothing. So a
/// request is given up a day earlier.
pub(crate) const REMEMBERED: Millis = 29 * DAY;

/// No answer that says what the ticks allow is longer, and no call.
pub(crate) const LONGEST_ANSWER: usize = 1 << 20;

/// All signed permissions of the requests that aren't over take no more room together. Forty-five Fonsos with nine plugins are about
/// 270 KB. **Whoever keeps them needs so much room,** because the page promises before the person is asked who they are that it's there.
pub const SIGNED_ROOM: usize = 704 * 1_024;

// So one call with all of it, and with 64 KB for everything else, is never too long.
const _: () = assert!(SIGNED_ROOM + 64 * 1_024 <= LONGEST_ANSWER);

/// The computer gives a source out in pieces of this size.
pub(crate) const PIECE: u64 = 16_384;

/// No source that belongs to a review is longer.
pub(crate) const LONGEST_SOURCE: u64 = 1 << 20;

/// All publishers' notes of one review take at most so many bytes as JSON. With more, none of them is shown.
pub(crate) const MOST_NOTES: usize = 32_768;

/// The notes of one package are about at most so many versions.
pub(crate) const MOST_VERSIONS: usize = 20;

/// The notes of one version have at most so many points.
pub(crate) const MOST_CHANGES: usize = 10;

/// One point has at most so many characters, however many bytes each of them takes.
pub(crate) const LONGEST_CHANGE: usize = 200;
