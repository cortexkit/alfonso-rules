//! What's new, once for all computers.

use std::{cmp::Ordering, collections::BTreeMap};

use crate::{
    offer::waiting,
    phone::ComputerName,
    rules::{Has, Seen, Which, folded, in_order, name, newest_of},
    snapshot::Row,
    version::Version,
};

/// A part that at least one computer can update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// What it is. [`Which::id`] is the `part` with which a computer is asked for its [`Notes`](crate::Notes).
    pub which: Which,
    /// What it's called.
    pub name: String,
    /// The oldest version on any computer. `None` if nobody knows one.
    pub from: Option<String>,
    /// The version that the update brings.
    pub to: String,
    /// Which version each of the other computers has, if they don't all have the same. The computer that the app runs on isn't among them.
    pub others: Vec<OnComputer>,
    /// The part in whose row the notes of this one stand, because the two are released together. Then this row doesn't open, and it can lead to
    /// that one. [`words::notes_in`](crate::words::notes_in) says it. `None` if no computer says so.
    pub notes_in: Option<Which>,
}

/// A version on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnComputer {
    /// The computer's key.
    pub id: String,
    /// Its name as the app gave it.
    pub name: String,
    /// The version that is installed there.
    pub version: String,
}

/// Every computer whose last word has at least one update, for the row that leads to the page with the updates. In the order of the columns.
/// If none has one, that row isn't there. [`words::for_computers`](crate::words::for_computers) has the sentence.
///
/// [`line()`](crate::line) can't say it: a computer that needs attention says only that there, also when it has updates.
#[must_use]
pub fn with_updates(seen: &[Seen<'_>]) -> Vec<ComputerName> {
    in_order(seen)
        .into_iter()
        .filter(|seen| {
            seen.known()
                .and_then(waiting)
                .is_some_and(|count| count > 0)
        })
        .map(ComputerName::of)
        .collect()
}

/// One row for each part in any computer's report: CortexKit first, then Alfonso, then by name. Of a computer that's off, what it said last
/// counts.
#[must_use]
pub fn updates(seen: &[Seen<'_>]) -> Vec<Update> {
    let all = in_order(seen);
    let mut updates: Vec<Update> = reported(&all)
        .into_iter()
        .filter_map(|(which, rows)| update(&all, which, &rows))
        .collect();
    updates.sort_by_cached_key(|update| {
        let place = match update.which {
            Which::CortexKit => 0,
            Which::Alfonso => 1,
            Which::Part(_) => 2,
        };
        (place, folded(&update.name), update.which.clone())
    });
    updates
}

/// Which computer to ask for the notes of this update: the connected one that has the oldest version of it, because its notes go back
/// furthest. Of several with the same version it's the first in the order of the columns. `None` if nobody can be asked, and then the row
/// doesn't open.
///
/// `without` are the computers that can't answer: those that have refused since the page was opened, and those whose Connected Devices doesn't
/// offer the question to this device. Only a computer that would go to the version in the row is asked, so after the refusal `no_update` it has
/// to be read anew, too.
#[must_use]
pub fn ask_notes<'a>(seen: &[Seen<'a>], which: &Which, without: &[&str]) -> Option<&'a str> {
    let all = in_order(seen);
    let rows = reported(&all).remove(which)?;
    let to = leads_to(&rows)?;
    if notes_elsewhere(&rows, to).is_some() {
        return None;
    }
    rows.iter()
        .filter(|(seen, row)| {
            seen.live().is_some() && row.to.is_same_as(to) && !without.contains(&seen.id)
        })
        .map(|(seen, _)| (seen.id, installed(seen, which, &rows)))
        .reduce(|best, one| match (one.1, best.1) {
            (Some(version), Some(before)) if is_older(version, before) => one,
            (Some(_), None) => one,
            _ => best,
        })
        .map(|(id, _)| id)
}

/// The rows of all reports by what they're about, in the order of the computers.
type Rows<'s, 'a> = Vec<(&'s Seen<'a>, &'a Row)>;

fn reported<'s, 'a>(all: &[&'s Seen<'a>]) -> BTreeMap<Which, Rows<'s, 'a>> {
    let mut found: BTreeMap<Which, Rows<'s, 'a>> = BTreeMap::new();
    for seen in all {
        let report = seen.known().and_then(|snapshot| snapshot.report.as_ref());
        for row in report.into_iter().flat_map(|report| &report.rows) {
            let which = Which::named(&row.id);
            found.entry(which).or_default().push((seen, row));
        }
    }
    found
}

/// The version that an update brings: the newest one that a connected computer would go to.
fn leads_to<'a>(rows: &[(&Seen<'a>, &'a Row)]) -> Option<&'a Version> {
    let versions = |is_live: bool| {
        newest_of(
            rows.iter()
                .filter(|(seen, _)| seen.live().is_some() == is_live)
                .map(|(_, row)| &row.to),
        )
    };
    // A computer that's off may know a version that has been taken back since.
    versions(true)
        .or_else(|| versions(false))
        .or_else(|| rows.first().map(|(_, row)| &row.to))
}

/// Where the notes of this version stand, if it's in another part's row.
fn notes_elsewhere(rows: &[(&Seen<'_>, &Row)], to: &Version) -> Option<Which> {
    rows.iter()
        .filter(|(_, row)| row.to.is_same_as(to))
        .find_map(|(_, row)| row.notes_in.clone())
}

/// One that can be compared counts as older than one that can't.
fn is_older(version: &Version, than: &Version) -> bool {
    version.order(than).map_or_else(
        || version.can_be_compared() && !than.can_be_compared(),
        |order| order == Ordering::Less,
    )
}

fn update(all: &[&Seen<'_>], which: Which, rows: &[(&Seen<'_>, &Row)]) -> Option<Update> {
    let to = leads_to(rows)?;
    let installed: Vec<(&Seen<'_>, &Version)> = all
        .iter()
        .filter_map(|seen| Some((*seen, installed(seen, &which, rows)?)))
        .collect();
    let oldest = installed
        .iter()
        .map(|(_, version)| *version)
        .reduce(|oldest, one| if is_older(one, oldest) { one } else { oldest });
    let is_same = installed
        .iter()
        .all(|(_, version)| oldest.is_some_and(|oldest| version.is_same_as(oldest)));
    let others = installed
        .iter()
        .filter(|(seen, _)| !is_same && !seen.here)
        .map(|(seen, version)| OnComputer {
            id: seen.id.to_owned(),
            name: seen.name.to_owned(),
            version: version.shown().to_owned(),
        })
        .collect();
    // The list of parts has names for people. A report can have the id in place of one.
    let called = name(all, &which);
    let has_name = called != which.id();
    let reported = || rows.iter().find_map(|(_, row)| row.name.clone());
    Some(Update {
        name: if has_name {
            called
        } else {
            reported().unwrap_or(called)
        },
        from: oldest.map(|version| version.shown().to_owned()),
        to: to.shown().to_owned(),
        notes_in: notes_elsewhere(rows, to),
        others,
        which,
    })
}

/// What is installed on a computer: what its report says, else what its list of parts has. A part that was updated and not restarted yet
/// has the new version here, because the update is done.
fn installed<'a>(
    seen: &Seen<'a>,
    which: &Which,
    rows: &[(&Seen<'a>, &'a Row)],
) -> Option<&'a Version> {
    let snapshot = seen.known()?;
    let from = rows
        .iter()
        .filter(|(one, _)| std::ptr::eq(*one, seen) || one.id == seen.id)
        .find_map(|(_, row)| row.from.as_ref());
    from.or_else(|| match which {
        Which::Part(id) => snapshot.parts.get(id)?.installed.as_ref(),
        _ => None,
    })
    .or(match Has::of(snapshot, which) {
        Has::Version(version) => Some(version),
        _ => None,
    })
}
