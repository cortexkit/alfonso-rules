//! When a card is over, on the clock that nobody can set.

use crate::events::{Age, Millis, Now};
use crate::page::End;

/// Two readings of the same moment differ by what the network needed. A smaller difference than this isn't shown, so that
/// an identical card touches nothing on the screen.
const SAME: Millis = 2_000;

/// A moment of the computer's clock on the steady clock.
///
/// The best is the time of the computer that came with the card, counted from when the card was asked for. So the way through
/// the network makes the rest look shorter and never longer. Without it there's only the time of day.
fn steady(moment: i64, served: Option<i64>, age: Age, now: Now) -> Millis {
    match served {
        Some(served) => (age.asked.min(now.steady)).saturating_add(moment.saturating_sub(served)),
        None => {
            let real = now.real.saturating_add(age.clock_ahead.unwrap_or(0));
            now.steady.saturating_add(moment.saturating_sub(real))
        }
    }
}

/// The end of a card that ends at `expires` by its computer's clock.
///
/// `disproved` is such an end that the device's time of day has reached and the computer hasn't. Then the device's clock is
/// wrong and can't say anything about it.
pub(crate) fn end(
    expires: Option<i64>,
    served: Option<i64>,
    disproved: Option<i64>,
    age: Age,
    now: Now,
) -> End {
    match expires {
        None => End::Never,
        Some(expires) if served.is_none() && disproved == Some(expires) => End::NotKnown,
        Some(expires) => End::At(steady(expires, served, age, now)),
    }
}

/// Until when the one who asks waits, or `None` if that's over.
pub(crate) fn waits_until(
    until: Option<i64>,
    served: Option<i64>,
    age: Age,
    now: Now,
) -> Option<Millis> {
    let until = steady(until?, served, age, now);
    (until > now.steady).then_some(until)
}

/// The moment that was shown, if the new one is the same.
pub(crate) fn settled(shown: Millis, new: Millis) -> Millis {
    if shown.abs_diff(new) <= SAME.unsigned_abs() {
        shown
    } else {
        new
    }
}
