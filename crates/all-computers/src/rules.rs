//! The rules that every page shares. Each of them stands here once: what needs attention, which version is the newest one, what is behind
//! it, what a part is called and in which order the computers stand.

use std::cmp::Reverse;

use sentences::{Millis, outside};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::{
    causes::Causes,
    phone::ComputerName,
    snapshot::{Health, Part, Served, Snapshot, State},
    version::Version,
};

/// One computer as the app knows it at this moment.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    /// The key by which the app knows it. Two computers can have the same name.
    pub id: &'a str,
    /// What it's called.
    pub name: &'a str,
    /// Whether the app runs on it. On a phone that's never so.
    pub here: bool,
    /// Whether it's the account's main computer.
    pub main: bool,
    /// Whether it can be asked.
    pub reach: Reach,
    /// What it says about itself now, or what was known last if it's off. An answer that was asked for before this one and comes later doesn't replace
    /// it.
    pub snapshot: Option<&'a Snapshot>,
    /// Whether it offers this device to update it. For the computer that the app runs on, this and the next one don't count.
    pub updates_from_here: FromHere,
    /// Whether what the person confirms on this device counts there.
    pub counts_there: CountsThere,
    /// By how much its clock is ahead of this device's: [`Snapshot::read_at_ms`] less the time on this device when that answer came. Negative if it's
    /// behind, `None` if nobody knows. An answer that was kept says nothing about it. A computer refuses what was confirmed by a clock that differs
    /// by more than five minutes from its own.
    pub clock_ahead_ms: Option<Millis>,
    /// Whether the snapshot was asked for and came since the app was last opened or came back to the front, **and** since the present connection to this
    /// computer began. Only a run of updates looks at it: an old answer lets nothing begin there, because that computer may have begun to fail
    /// since.
    ///
    /// After 90 seconds an answer isn't current any more, also on the same connection. A computer whose CortexKit hangs sends no news either, so silence
    /// doesn't say that all is as before. While a run goes on, ask the connected ones often enough.
    ///
    /// Right after the app was opened, a computer of which nobody knows yet whether it can be reached is [`Reach::Connected`], with its kept answer and
    /// `false` here. As [`Reach::Off`] its line would say for a moment that it's gone. One that is connected and hasn't answered for three minutes is
    /// [`Reach::Off`], counted from its last answer and not from the start of the connection.
    pub is_current: bool,
}

/// Whether what the person confirms on this device counts on a computer. It's what `callosum.approval_key_standing` says there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountsThere {
    /// This device doesn't know it.
    NotKnown,
    /// It counts.
    Yes,
    /// Somebody has to allow this device on the computer itself first (`waits`). If its CortexKit and its Connected Devices can ask for that, it takes
    /// updates all the same: it asks when the yes arrives ([`Refusal::AllowThere`](crate::Refusal::AllowThere)).
    AsksFirst,
    /// It doesn't count, and nobody is asked (`not_listed`, `no_key`).
    No,
}

impl CountsThere {
    /// From the member `approving` of that answer. That this device's key is registered there proves nothing: somebody may still have to allow it.
    #[must_use]
    pub fn of(approving: &str) -> Self {
        match approving {
            "counts" => Self::Yes,
            "waits" => Self::AsksFirst,
            // With `no_key` the computer has no key of this device, so nothing that it signs can count.
            "not_listed" | "no_key" => Self::No,
            // `not_known`, and whatever comes later.
            _ => Self::NotKnown,
        }
    }
}

/// Whether another computer offers this device to update it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FromHere {
    /// It does.
    Offered,
    /// It's new enough, and it doesn't: the person has switched that off there for this device.
    SwitchedOff,
    /// Its Connected Devices is too old for that.
    TooOld,
    /// This device doesn't know it.
    #[default]
    NotKnown,
}

/// Whether a computer can be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// The connection stands.
    Connected,
    /// It's off or can't be reached. Its snapshot is then what was known last.
    Off {
        /// Since when, if somebody knows.
        since_ms: Option<Millis>,
    },
    /// Its CortexKit doesn't know the question.
    TooOld,
    /// This device may not see its parts.
    Refused,
}

impl<'a> Seen<'a> {
    /// What may be shown of it: now, or what was known last. Nothing from before counts for a computer that doesn't show its parts.
    pub(crate) fn known(&self) -> Option<&'a Snapshot> {
        match self.reach {
            Reach::Connected | Reach::Off { .. } => self.snapshot,
            Reach::TooOld | Reach::Refused => None,
        }
    }

    /// What it says now.
    pub(crate) fn live(&self) -> Option<&'a Snapshot> {
        self.snapshot.filter(|_| self.reach == Reach::Connected)
    }
}

/// What a row is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Which {
    /// CortexKit itself.
    CortexKit,
    /// The app Alfonso on a computer. Only updates name it.
    Alfonso,
    /// A part of CortexKit, by its id.
    Part(String),
}

impl Which {
    /// The id in a computer's report on updates. It's also the `part` in the question for the notes of one part.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::CortexKit => "core",
            Self::Alfonso => "alfonso-desktop",
            Self::Part(id) => id,
        }
    }

    /// From an id that isn't from the list of parts. Computers have several for CortexKit itself.
    pub(crate) fn named(id: &str) -> Self {
        match id {
            "core" | "cortexkit" | "subc" => Self::CortexKit,
            "alfonso-desktop" => Self::Alfonso,
            id => Self::Part(id.to_owned()),
        }
    }
}

/// How it stands with a part on its own computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Condition {
    /// The person has switched it off, so it doesn't have to run.
    SwitchedOff,
    /// It runs, and it says that it's well, or can't say anything about that.
    Fine,
    /// It starts, or stands still for a while and goes on by itself. That's nothing to worry about, and nothing to call good yet.
    OnItsWay,
    /// It should run and doesn't.
    NotRunning,
    /// It runs and has a problem.
    Troubled,
    /// The computer doesn't say enough, or says something that this version doesn't know.
    Unknown,
}

impl Condition {
    pub(crate) fn of(part: &Part) -> Self {
        match part.enabled {
            None => return Self::Unknown,
            Some(false) => return Self::SwitchedOff,
            Some(true) => {}
        }
        match part.state {
            State::Unknown => Self::Unknown,
            State::Starting | State::Restarting | State::Draining | State::Restoring => {
                Self::OnItsWay
            }
            State::Stopped if part.goes_on => Self::OnItsWay,
            State::Stopped | State::Failed | State::Disabled => Self::NotRunning,
            State::Unresponsive => Self::Troubled,
            State::Running => Self::of_running(part),
        }
    }

    fn of_running(part: &Part) -> Self {
        match part.health {
            Health::Degraded | Health::Failing | Health::Unresponsive => Self::Troubled,
            Health::Unknown => Self::Unknown,
            // That it runs is all that can be known of it. Nobody has a connection to it, so `live` says nothing either.
            Health::NotReported => Self::Fine,
            // It has said so before, and at the moment nobody can reach it.
            Health::Ok if part.live == Some(false) => Self::Unknown,
            Health::Ok => Self::Fine,
        }
    }

    pub(crate) fn needs_attention(self) -> bool {
        matches!(self, Self::NotRunning | Self::Troubled)
    }
}

/// What stands beside a computer's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// Every part that is switched on runs, and each says that it's well.
    Healthy,
    /// So many parts need attention, at least one.
    NeedAttention(u32),
    /// No part is known to need attention, and it isn't known either that all are well. There are no words for it: nothing stands there.
    Unclear,
    /// It's connected and hasn't said anything yet.
    Unread,
    /// It's off. What the page shows of it is what was known last.
    Off {
        /// Since when, if somebody knows.
        since_ms: Option<Millis>,
    },
    /// Its CortexKit is too old to say anything.
    TooOld,
    /// It doesn't show its parts to this device.
    Refused,
}

impl Line {
    pub(crate) fn of(seen: &Seen<'_>) -> Self {
        match seen.reach {
            Reach::Off { since_ms } => return Self::Off { since_ms },
            Reach::TooOld => return Self::TooOld,
            Reach::Refused => return Self::Refused,
            Reach::Connected => {}
        }
        let Some(snapshot) = seen.live() else {
            return Self::Unread;
        };
        let conditions = || snapshot.parts.values().map(Condition::of);
        let count = conditions().filter(|one| one.needs_attention()).count();
        if count > 0 {
            return Self::NeedAttention(number(count));
        }
        let is_fine = |one| matches!(one, Condition::Fine | Condition::SwitchedOff);
        if snapshot.has_all_parts() && conditions().all(is_fine) {
            Self::Healthy
        } else {
            Self::Unclear
        }
    }
}

pub(crate) fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// How a version stands beside those on the connected computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No connected computer is known to have a newer one. On a computer that's off it can be newer than on all others.
    Newest,
    /// A connected computer has a newer one.
    Behind,
    /// The part isn't installed there.
    Missing,
    /// It comes with another part and has no version of its own, so there's nothing to compare.
    NotCompared,
    /// The version isn't known, or it can't be compared with others.
    Unknown,
}

/// What a computer has of a part.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Has<'a> {
    Version(&'a Version),
    With(&'a [String]),
    Missing,
    Unknown,
}

impl<'a> Has<'a> {
    pub(crate) fn of(snapshot: &'a Snapshot, which: &Which) -> Self {
        let known = |version: Option<&'a Version>| version.map_or(Self::Unknown, Self::Version);
        match which {
            Which::CortexKit => known(snapshot.cortexkit.as_ref()),
            Which::Alfonso => known(
                snapshot
                    .report
                    .as_ref()
                    .and_then(|report| report.app.as_ref()),
            ),
            Which::Part(id) => match snapshot.parts.get(id) {
                Some(part) if !part.comes_with.is_empty() => Self::With(&part.comes_with),
                Some(part) => known(part.version.as_ref()),
                None if snapshot.has_all_parts() => Self::Missing,
                None => Self::Unknown,
            },
        }
    }

    fn comparable(self) -> Option<&'a Version> {
        match self {
            Self::Version(version) if version.can_be_compared() => Some(version),
            _ => None,
        }
    }

    /// The one place that decides what is behind.
    pub(crate) fn standing(self, newest: Option<&Version>) -> Standing {
        match self {
            Self::Missing => Standing::Missing,
            Self::With(_) => Standing::NotCompared,
            Self::Unknown => Standing::Unknown,
            Self::Version(version) if !version.can_be_compared() => Standing::Unknown,
            Self::Version(version)
                if newest.is_some_and(|newest| newest.is_newer_than(version)) =>
            {
                Standing::Behind
            }
            Self::Version(_) => Standing::Newest,
        }
    }
}

/// The newest of these versions. Of two equal ones it's the first.
pub(crate) fn newest_of<'a>(
    versions: impl IntoIterator<Item = &'a Version>,
) -> Option<&'a Version> {
    versions
        .into_iter()
        .filter(|version| version.can_be_compared())
        .reduce(|best, one| if one.is_newer_than(best) { one } else { best })
}

/// The newest version of a part on the connected computers.
pub(crate) fn newest<'a>(all: &[&Seen<'a>], which: &Which) -> Option<&'a Version> {
    newest_of(
        all.iter()
            .filter_map(|seen| Has::of(seen.live()?, which).comparable()),
    )
}

/// How texts are ordered: without capitals and accents.
pub(crate) fn folded(text: &str) -> String {
    text.nfd()
        .filter(|part| !is_combining_mark(*part))
        .flat_map(char::to_lowercase)
        .map(|letter| if letter == 'ı' { 'i' } else { letter })
        .collect()
}

/// This computer, then the main one, then by name. The id decides between two of the same name, so that the order is always the same.
pub(crate) fn in_order<'s, 'a>(all: &'s [Seen<'a>]) -> Vec<&'s Seen<'a>> {
    let mut ordered: Vec<_> = all.iter().collect();
    ordered.sort_by_cached_key(|seen| {
        (
            Reverse(seen.here),
            Reverse(seen.main),
            folded(seen.name),
            seen.name,
            seen.id,
        )
    });
    ordered
}

/// What a part is called: as on the connected computer that has its newest version, else as a computer that's off called it last, else by
/// its id. It's never empty. The names come from the computers, in English, and stay the same in every language.
pub(crate) fn name(all: &[&Seen<'_>], which: &Which) -> String {
    let id = match which {
        Which::CortexKit => return "CortexKit".to_owned(),
        Which::Alfonso => return "Alfonso".to_owned(),
        Which::Part(id) => id,
    };
    let best = |is_live: bool| {
        let mut best: Option<(&str, Option<&Version>)> = None;
        for seen in all {
            let snapshot = seen.known().filter(|_| seen.live().is_some() == is_live);
            let Some(part) = snapshot.and_then(|snapshot| snapshot.parts.get(id)) else {
                continue;
            };
            let Some(name) = part.name.as_deref() else {
                continue;
            };
            let version = part.version.as_ref().filter(|one| one.can_be_compared());
            let is_better = match (&best, version) {
                (None, _) | (Some((_, None)), Some(_)) => true,
                (Some((_, Some(before))), Some(version)) => version.is_newer_than(before),
                (Some(_), None) => false,
            };
            if is_better {
                best = Some((name, version));
            }
        }
        best.map(|(name, _)| name.to_owned())
    };
    best(true)
        .or_else(|| best(false))
        .or_else(|| outside(id))
        .unwrap_or_else(|| "…".to_owned())
}

/// What one computer has of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// What stands there.
    pub shows: Shows,
    /// How that stands beside the other computers.
    pub standing: Standing,
    /// Whether the part needs attention there. Never on a computer that's off, because nobody knows it.
    pub attention: bool,
    /// Whether it needs attention because it should run and doesn't. What the computer says may then be only that it has heard nothing of
    /// the part.
    pub not_running: bool,
    /// What the computer says about the part's health, in English. `None` if it's off.
    ///
    /// An app shows [`words::says`](crate::words::says), which takes it only where there's no sentence in the person's language.
    pub says: Option<Served>,
    /// What the computer says is wrong with it, for that sentence. Nothing if it's off.
    pub causes: Causes,
}

/// What stands in a cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The version that runs there.
    Version(String),
    /// The names of the parts that bring it along.
    With(Vec<String>),
    /// It isn't installed there.
    Missing,
    /// Nobody can say which version is there, or whether there's one.
    Unknown,
    /// The computer has said nothing at all. What stands beside its name says why, and the cell stays empty.
    Nothing,
}

impl Cell {
    pub(crate) fn of(
        all: &[&Seen<'_>],
        seen: &Seen<'_>,
        which: &Which,
        newest: Option<&Version>,
    ) -> Self {
        let Some(snapshot) = seen.known() else {
            return Self {
                shows: Shows::Nothing,
                standing: Standing::Unknown,
                attention: false,
                not_running: false,
                says: None,
                causes: Causes::default(),
            };
        };
        let has = Has::of(snapshot, which);
        let part = match which {
            Which::Part(id) => seen.live().and_then(|live| live.parts.get(id)),
            _ => None,
        };
        let causes = |part: &Part| {
            let computer = (!seen.here).then(|| ComputerName::of(seen));
            Causes::new(&part.causes, which.id(), name(all, which), computer)
        };
        let condition = part.map(Condition::of);
        Self {
            shows: match has {
                Has::Version(version) => Shows::Version(version.shown().to_owned()),
                Has::With(ids) => {
                    Shows::With(ids.iter().map(|id| name(all, &Which::named(id))).collect())
                }
                Has::Missing => Shows::Missing,
                Has::Unknown => Shows::Unknown,
            },
            standing: has.standing(newest),
            attention: condition.is_some_and(Condition::needs_attention),
            not_running: condition == Some(Condition::NotRunning),
            says: part.and_then(|part| part.health_line.clone()),
            causes: part
                .filter(|part| !part.causes.is_empty())
                .map(causes)
                .unwrap_or_default(),
        }
    }
}
