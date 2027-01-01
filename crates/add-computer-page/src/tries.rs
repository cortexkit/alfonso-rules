//! How many codes that didn't match are too many. A wrong code tells a stranger nothing, and a cheating service could only guess, so this
//! device begins only so many exchanges.

use sentences::Millis;

const HOUR: Millis = 60 * 60 * 1_000;
const DAY: Millis = 24 * HOUR;

/// When the next exchange may begin, or `None` if it may at once: ten within an hour and thirty within a day are the most.
///
/// `begun` has the beginning of each exchange that didn't lead to a new computer, in any order. The app stores it: a moment is added before
/// the first message of an exchange is sent, and taken out again when the code was right. It's taken out, too, when the code was that of this
/// computer itself ([`Refusal::ThisComputer`](crate::Refusal::ThisComputer)): that is a mix-up of two screens and no guess. Those older
/// than a day can be left out. All times are of the clock that shows the time of day. A moment that lies in the future, because
/// somebody has set that clock back, counts as now.
pub fn wait_until(begun: &[Millis], now: Millis) -> Option<Millis> {
    let mut begun: Vec<Millis> = begun.iter().map(|at| *at.min(&now)).collect();
    begun.sort_unstable_by(|a, b| b.cmp(a));
    // Once the tenth from the end is an hour old, only nine are left within an hour.
    let free = |most: usize, within: Millis| {
        let at = begun.get(most - 1)?.saturating_add(within);
        (at > now).then_some(at)
    };
    free(10, HOUR).max(free(30, DAY))
}
