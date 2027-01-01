//! How long an app goes on looking at a computer after it has taken it in.

use crate::{Standing, Steady};

/// For this long after the yes any device can take the computer back, as long as it hasn't joined the account.
const A_DAY: Steady = 86_400_000;

/// What to do with a computer that this device has taken in, now that the account's list was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afterwards {
    /// It can still be taken back elsewhere, or nobody has said how it stands. Ask again with the next reading.
    KeepLooking,
    /// It has joined, or the time in which it can be taken back is over. It stays, and this needs no more looking: delete what was kept for it.
    LetGo,
    /// It was taken back, or it never came. Do what [`Do::TakeOut`](crate::Do::TakeOut) says, and delete what was kept for it.
    TakeOut,
}

/// Whether a computer that was taken in is still one of this device's own. Any device of the person can take it back until it has joined the
/// account, for up to a day, also after [`Do::TakeIn`](crate::Do::TakeIn). An app calls this each time that it has read the account's list, for
/// each computer that it still looks at: with the [`Standing`] of its request, and the time since it was taken in.
///
/// **No network and a refusal never mean that it's gone,** and they don't end the looking either, also after the day: this device may have been
/// offline while somebody took it back, and only the list can say so.
///
/// **If the day is over and the list has no row for it, look into the account's signed list of devices first.** The list of additions only goes back
/// seven days, so a device that was off for longer never reads there that it was taken back. A computer that has joined stands in the list of
/// devices, and its enrollment id is the request. Is it there, call this with [`Standing::Joined`]. Is it not, call it with [`Standing::Gone`].
/// Can't that list be read, ask again with the next reading.
///
/// # What the app keeps for it
///
/// Three facts, stored in the same step in which it carries out `TakeIn`, because [`Do::Forget`](crate::Do::Forget) deletes everything else
/// about it:
///
/// - the request, by which its row in the list is found,
/// - which of this device's computers it is, so that exactly that one is taken out,
/// - when it was taken in: a moment in milliseconds on the clock that shows the time of day, because the steady clock begins anew after a
///   restart. `taken_in_ms_ago` is the time since then, and `0` if somebody has set that clock back. `TakeIn` can come twice, and the first
///   time counts.
///
/// A computer that only got connected ([`Decision::only_connects`](crate::Decision::only_connects)) needs none of this: it was in the account
/// before, and the list has no row for its request.
pub fn afterwards(standing: Standing, taken_in_ms_ago: u64) -> Afterwards {
    match standing {
        Standing::Gone => Afterwards::TakeOut,
        Standing::Joined => Afterwards::LetGo,
        Standing::Waiting | Standing::NotListed if taken_in_ms_ago >= A_DAY => Afterwards::LetGo,
        Standing::Waiting | Standing::NotListed | Standing::Refused(_) | Standing::NoAnswer => {
            Afterwards::KeepLooking
        }
    }
}
