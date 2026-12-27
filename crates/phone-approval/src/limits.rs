//! Every span of time in this crate.
//!
//! - **A rule for the person** decides how the page feels, or keeps a finger from doing what nobody meant.
//! - **A guard** only ends the wait for something that never answers. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;

/// **Rule.** Nothing can be tapped for so long after it has appeared. Otherwise a card that changes under a finger allows
/// something that nobody has read. Every page and sheet with a yes on it has this one.
pub const NEW: Millis = 700;

/// **Rule.** What the ticks of a section allow is asked for so long after the last one. Somebody who ticks three Fonsos in a row
/// asks once.
pub const TICKED: Millis = 300;

/// **Rule.** The most rows of what a yes signs that stand on the card itself. With more they stand on a sheet of their own. The yes waits
/// for the end of both, see [`Rows`](crate::Rows).
pub const ROWS_ON_THE_CARD: usize = 6;

/// **Rule.** The first tap of an option that takes two is forgotten after this time.
pub(crate) const ARMED: Millis = 10 * SECOND;

/// **Rule.** An answer waits so long for the computer, never longer: an approval that goes out later than the person thinks
/// is a surprise.
pub(crate) const SENDING: Millis = 30 * SECOND;

/// **Rule.** An answer behind a check of the person waits only so long. Otherwise a fingerprint from a while ago allows
/// something that the person doesn't have in front of them any more.
pub const VERIFIED: Millis = 10 * SECOND;

/// Whether the person's word from `at` still counts. One from the future comes from another clock, so nobody knows how old it is.
pub(crate) const fn is_recent(at: Millis, now: Millis) -> bool {
    at <= now && now < at.saturating_add(VERIFIED)
}

/// **Rule.** The signature of a yes has to be there so long after the tap. The time in what is signed is that of the tap, and
/// whoever checks an older one refuses it anyway.
pub const SIGNING: Millis = 180 * SECOND;

/// **Rule.** After the finger that introduces the device's second key, the computer has so long to take that key, and the app to be in
/// front again. Then the page says that it couldn't be set up. No answer leaves behind an older
/// finger, see [`VERIFIED`].
pub(crate) const INTRODUCED: Millis = VERIFIED;

/// **Guard.** The second key asks nobody, so the device signs with it in no time.
pub(crate) const BY_TAP: Millis = 10 * SECOND;

/// **Rule.** The computer's own clock says that the card is over, and yet the card still waits. That can only be a matter
/// of moments, so it's read again after this time.
pub(crate) const LOOK_AGAIN: Millis = 2 * SECOND;

/// **Rule.** When settings change again, their card is withdrawn, and right behind that comes the one that stands for it. The page
/// waits so long for it before it says that the request was withdrawn.
pub(crate) const FOR_THE_NEWER: Millis = SECOND;

/// **Guard.** Whoever sends has a limit of its own for the answer and one for the look afterwards. After this time the page
/// says that nobody knows. The options still don't come back, because the answer may yet go out.
pub(crate) const NO_END: Millis = 90 * SECOND;

/// **Guard.** A reading without an end counts as failed.
pub(crate) const READING: Millis = 60 * SECOND;
