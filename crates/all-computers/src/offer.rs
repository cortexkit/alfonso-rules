//! What one computer's line says on the page with the updates.

use std::cmp::Ordering;

use sentences::Millis;

use crate::{
    rules::{CountsThere, FromHere, Reach, Seen, number},
    snapshot::{ItsWord, Progress, Served, Snapshot},
    version::Version,
};

/// The first CortexKit that asks its person about a device when a yes of that device arrives.
const ASKS_SINCE: &str = "0.25.84";
/// Connected Devices hands the yes in and passes that answer on. Its id, and its first version that does.
const PASSED_ON_BY: &str = "callosum";
const PASSED_ON_SINCE: &str = "0.1.26";

/// What a computer's line says. What stands further up here goes before what stands below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// An update is under way there. Only a connected computer can say so.
    Running(Progress),
    /// It's off.
    Off {
        /// How many updates it had when it said so last. `None` if nobody knows.
        updates: Option<u32>,
    },
    /// Its CortexKit is too old to say anything.
    TooOld,
    /// It doesn't show its parts to this device, so its updates aren't known either.
    Refused,
    /// Its last check has found nothing new.
    UpToDate,
    /// The person has switched updates from this device off there.
    SwitchedOff,
    /// What the person confirms on this device doesn't count there yet.
    DoesntCount,
    /// It can't be updated from here at the moment.
    Not(Why),
    /// There are updates.
    Updates {
        /// How many, at least one.
        count: u32,
        /// The plan that an update from here carries out, and that the person says yes to. **Without one it can't be started from here:**
        /// either the computer doesn't say that it's possible, or this device doesn't know whether it may.
        plan_digest: Option<String>,
    },
    /// Nobody can say whether there are updates.
    Unknown,
}

/// Why a computer can't be updated from here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It asks the person itself, in front of its own screen.
    AsksThere,
    /// Its disk has no room for the backup before the update.
    NoRoom,
    /// Something has to be finished there first.
    Unfinished,
    /// It doesn't know yet whether there are updates.
    NotChecked,
    /// Its clock and this device's differ by so much that it would refuse what the person confirms. Nobody has to confirm anything to learn that.
    ClocksDiffer,
    /// It couldn't start an update for another device, or its CortexKit is too old for that. In front of it, somebody can.
    StartThere,
    /// Something that this version doesn't know. What the computer says about it stands below the crate's own sentence.
    Other(Option<Served>),
}

impl Why {
    pub(crate) fn of(code: Option<&str>, sentence: Option<&Served>) -> Self {
        match code {
            Some("asks_there") => Self::AsksThere,
            Some("no_room") => Self::NoRoom,
            Some("unfinished") => Self::Unfinished,
            Some("not_checked_yet") => Self::NotChecked,
            Some("not_detached" | "service_too_old") => Self::StartThere,
            _ => Self::Other(sentence.cloned()),
        }
    }
}

/// One computer's line. For the computer that the app runs on, neither [`Seen::updates_from_here`] and [`Seen::counts_there`] nor the
/// computer's word on updates from elsewhere count, because it updates itself.
#[must_use]
pub fn offer(seen: &Seen<'_>) -> Offer {
    match seen.reach {
        Reach::TooOld => return Offer::TooOld,
        Reach::Refused => return Offer::Refused,
        Reach::Off { .. } => {
            let updates = seen.known().and_then(waiting);
            return Offer::Off { updates };
        }
        Reach::Connected => {}
    }
    let Some(snapshot) = seen.live() else {
        return Offer::Unknown;
    };
    let code = match &snapshot.its_word {
        ItsWord::Not { code, .. } => code.as_deref(),
        _ => None,
    };
    if let Some(progress) = snapshot.goes_on() {
        return Offer::Running(progress);
    }
    if code == Some("update_running") {
        return Offer::Running(Progress::default());
    }
    let waiting = waiting(snapshot);
    if waiting == Some(0) {
        return Offer::UpToDate;
    }
    if !seen.here {
        if seen.updates_from_here == FromHere::SwitchedOff {
            return Offer::SwitchedOff;
        }
        let counts = match seen.counts_there {
            CountsThere::AsksFirst => asks_first(snapshot),
            counts => counts != CountsThere::No,
        };
        if !counts {
            return Offer::DoesntCount;
        }
        if let ItsWord::Not { sentence, .. } = &snapshot.its_word
            && code != Some(NOTHING)
        {
            return Offer::Not(Why::of(code, sentence.as_ref()));
        }
    }
    match waiting {
        None => Offer::Unknown,
        Some(count) => {
            let is_possible = seen.here
                || (seen.updates_from_here == FromHere::Offered
                    && matches!(seen.counts_there, CountsThere::Yes | CountsThere::AsksFirst)
                    && snapshot.its_word == ItsWord::Possible);
            if is_possible && !seen.here && differs(seen.clock_ahead_ms) {
                return Offer::Not(Why::ClocksDiffer);
            }
            let digest = snapshot
                .report
                .as_ref()
                .and_then(|report| report.digest.clone());
            Offer::Updates {
                count,
                plan_digest: digest.filter(|_| is_possible),
            }
        }
    }
}

/// Whether the computer would refuse a confirmation because of the two clocks. It does so from five minutes on. The difference also has the time in
/// it that the answer was on its way, and a clock can go on drifting until the press, so a minute is left for that.
fn differs(clock_ahead_ms: Option<Millis>) -> bool {
    clock_ahead_ms.is_some_and(|ahead| ahead.unsigned_abs() > 4 * 60 * 1000)
}

/// The word with which a computer says that it's up to date.
const NOTHING: &str = "nothing_to_update";

/// How many updates a computer has. `None` if nobody can say: a report without a row says that there's nothing only if the list of releases
/// could be read for it.
pub(crate) fn waiting(snapshot: &Snapshot) -> Option<u32> {
    let report = snapshot.report.as_ref();
    let says_nothing = matches!(
        &snapshot.its_word,
        ItsWord::Not { code: Some(code), .. } if code == NOTHING
    );
    match report {
        Some(report) if report.count > 0 => Some(number(report.count)),
        Some(report) if report.is_complete => Some(0),
        _ => says_nothing.then_some(0),
    }
}

/// Whether the computer asks for the permission of a device when a yes of it arrives. Older ones refuse the yes for good.
fn asks_first(snapshot: &Snapshot) -> bool {
    let is_since = |its: Option<&Version>, since: &str| {
        let order = its.zip(Version::read(since));
        order.is_some_and(|(its, since)| {
            matches!(its.order(&since), Some(Ordering::Equal | Ordering::Greater))
        })
    };
    let passes_on = snapshot.parts.get(PASSED_ON_BY);
    is_since(snapshot.cortexkit.as_ref(), ASKS_SINCE)
        && is_since(
            passes_on.and_then(|part| part.version.as_ref()),
            PASSED_ON_SINCE,
        )
}
