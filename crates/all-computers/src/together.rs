//! The window "Update all computers?": which computers it lists, and which of them can be ticked.

use crate::{
    offer::{Offer, offer},
    phone::ComputerName,
    rules::{CountsThere, Reach, Seen, in_order},
};

/// One computer in the window "Update all computers?". At first, all that can be ticked are ticked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    /// The computer's key.
    pub id: String,
    /// Its name as the app gave it.
    pub name: String,
    /// The plan that the person confirms with the tick. **`None` if it can't be ticked.**
    pub plan_digest: Option<String>,
    /// What stands beside it: how many updates it has, or why it can't be ticked. [`words::tick`](crate::words::tick) says it.
    pub offer: Offer,
    /// It can be ticked, and somebody has to allow this device on that computer as well. [`words::asks_first`](crate::words::asks_first) says it
    /// below.
    pub asks_first: bool,
}

/// The ids in the order in which the computers are updated: the others by name, then the main computer, then the one that the app runs on.
/// So what all computers get from the main one is away only once, and Alfonso restarts only when nothing else is left to start. An id that no
/// computer has isn't in it.
#[must_use]
pub fn order<'a>(seen: &[Seen<'a>], ids: &[&str]) -> Vec<&'a str> {
    let mut ordered = in_order(seen);
    // By name already, and the sort keeps that.
    ordered.sort_by_key(|seen| (seen.here, seen.main));
    let mut order: Vec<&str> = Vec::new();
    for seen in ordered {
        if ids.contains(&seen.id) && !order.contains(&seen.id) {
            order.push(seen.id);
        }
    }
    order
}

/// Every computer that isn't known to be up to date, in the order in which they're updated.
#[must_use]
pub fn ticks(seen: &[Seen<'_>]) -> Vec<Tick> {
    let ids: Vec<&str> = seen.iter().map(|seen| seen.id).collect();
    order(seen, &ids)
        .into_iter()
        .filter_map(|id| seen.iter().find(|seen| seen.id == id))
        .filter(|seen| !is_up_to_date(seen))
        .map(|seen| {
            let offer = offer(seen);
            let plan_digest = digest(&offer).map(str::to_owned);
            Tick {
                id: seen.id.to_owned(),
                name: seen.name.to_owned(),
                asks_first: plan_digest.is_some()
                    && !seen.here
                    && seen.counts_there == CountsThere::AsksFirst,
                plan_digest,
                offer,
            }
        })
        .collect()
}

/// Whether the button "Update all computers…" stands there: as soon as two can be ticked.
#[must_use]
pub fn offers_all(seen: &[Seen<'_>]) -> bool {
    let can_be_ticked = ticks(seen)
        .iter()
        .filter(|tick| tick.plan_digest.is_some())
        .count();
    can_be_ticked >= 2
}

/// The button below the computers that opens the window with the updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
    /// Several computers can be ticked.
    All,
    /// Only this one can.
    One(ComputerName),
}

/// Which button stands there, for an app in which a single computer has no button in its own row. `None` if nothing can be ticked.
#[must_use]
pub fn opens(seen: &[Seen<'_>]) -> Option<Opens> {
    if offers_all(seen) {
        return Some(Opens::All);
    }
    let only = ticks(seen)
        .into_iter()
        .find(|tick| tick.plan_digest.is_some())?;
    Some(Opens::One(ComputerName {
        id: only.id,
        name: only.name,
    }))
}

pub(crate) fn digest(offer: &Offer) -> Option<&str> {
    match offer {
        Offer::Updates { plan_digest, .. } => plan_digest.as_deref(),
        _ => None,
    }
}

/// Also if it's off, and if its line would say that updates from here are switched off there: without an update that says nothing here.
fn is_up_to_date(seen: &Seen<'_>) -> bool {
    let is_idle = matches!(seen.reach, Reach::Connected | Reach::Off { .. })
        && !matches!(offer(seen), Offer::Running(_));
    is_idle && seen.known().and_then(crate::offer::waiting) == Some(0)
}
