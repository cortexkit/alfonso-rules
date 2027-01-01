//! The rows of a phone, which has no room for columns, and the line on a Fonso's page.

use crate::{
    offer::waiting,
    rules::{Cell, Has, Line, Reach, Seen, Standing, Which, folded, in_order, name, newest},
    table::version,
    version::Version,
};

/// What stands at the end of a computer's row in a phone's list of computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brief {
    /// So many parts need attention.
    NeedAttention(u32),
    /// So many updates are there.
    Updates(u32),
}

/// The one thing about a computer that is most important. `None` if there's nothing, or if it isn't connected: then the phone's own line says
/// how it is.
#[must_use]
pub fn line(seen: &Seen<'_>) -> Option<Brief> {
    if let Line::NeedAttention(count) = Line::of(seen) {
        return Some(Brief::NeedAttention(count));
    }
    waiting(seen.live()?)
        .filter(|count| *count > 0)
        .map(Brief::Updates)
}

/// The parts of one computer, for a page of their own and for the row that opens it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parts {
    /// The version of its CortexKit, in the row.
    pub version: Option<String>,
    /// What stands below the version, if there's anything to say.
    pub below: Option<Below>,
    /// How the computer is. If it's off, this has the time as of which everything here was known.
    pub line: Line,
    /// The parts, CortexKit itself among them, by their [`Group`]. In each one CortexKit is first, and the others stand by name. Empty for a
    /// computer that says nothing.
    pub rows: Vec<PartRow>,
}

/// What stands below the version of a computer's CortexKit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Below {
    /// So many parts need attention.
    NeedAttention(u32),
    /// So many parts are older than on a connected computer.
    Older {
        /// How many.
        count: u32,
        /// The one computer that has the newest version of all of them. `None` if it takes several computers for that.
        than_on: Option<ComputerName>,
    },
}

/// A computer in a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// Its key.
    pub id: String,
    /// Its name as the app gave it.
    pub name: String,
}

impl ComputerName {
    pub(crate) fn of(seen: &Seen<'_>) -> Self {
        Self {
            id: seen.id.to_owned(),
            name: seen.name.to_owned(),
        }
    }
}

/// One part in the list of a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRow {
    /// What it is.
    pub which: Which,
    /// What it's called.
    pub name: String,
    /// The same as in the table of all computers.
    pub cell: Cell,
    /// The newest version on a connected computer, if this one is older.
    pub newest: Option<String>,
    /// The connected computer that has this newest version. Of several it's the first in the order of the columns.
    pub newest_on: Option<ComputerName>,
}

/// The groups of the rows, in their order on the page. A group without a row has no heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// The parts that need attention, also if they're older.
    NeedsAttention,
    /// The parts that are older than on another computer.
    Older,
    /// All others.
    Other,
}

impl PartRow {
    /// The heading under which the row stands. [`words::heading`](crate::words::heading) says it.
    #[must_use]
    pub fn group(&self) -> Group {
        match &self.cell {
            cell if cell.attention => Group::NeedsAttention,
            cell if cell.standing == Standing::Behind => Group::Older,
            _ => Group::Other,
        }
    }
}

/// The parts of the computer with this id. If there's no such computer, nothing is in it.
#[must_use]
pub fn parts(seen: &[Seen<'_>], id: &str) -> Parts {
    let all = in_order(seen);
    let Some(this) = all.iter().copied().find(|seen| seen.id == id) else {
        return Parts {
            version: None,
            below: None,
            line: Line::Unread,
            rows: Vec::new(),
        };
    };
    let mut rows: Vec<PartRow> = this
        .known()
        .into_iter()
        .flat_map(|snapshot| snapshot.parts.keys())
        .map(|id| Which::Part(id.clone()))
        .chain(this.known().map(|_| Which::CortexKit))
        .map(|which| {
            let newest = newest(&all, &which);
            let cell = Cell::of(&all, this, &which, newest);
            PartRow {
                newest_on: newest
                    .filter(|_| cell.standing == Standing::Behind)
                    .and_then(|newest| has_it(&all, &which, newest)),
                name: name(&all, &which),
                newest: newest
                    .filter(|_| cell.standing == Standing::Behind)
                    .map(|version| version.shown().to_owned()),
                cell,
                which,
            }
        })
        .collect();
    rows.sort_by_cached_key(|row| {
        let is_part = row.which != Which::CortexKit;
        (row.group(), is_part, folded(&row.name), row.which.clone())
    });
    let line = Line::of(this);
    Parts {
        version: version(this),
        below: match line {
            Line::NeedAttention(count) => Some(Below::NeedAttention(count)),
            _ => older(&all, this, &rows),
        },
        line,
        rows,
    }
}

/// The first connected computer that has this version of a part.
fn has_it(all: &[&Seen<'_>], which: &Which, version: &Version) -> Option<ComputerName> {
    all.iter()
        .find(|seen| {
            let has = seen.live().map(|snapshot| Has::of(snapshot, which));
            matches!(has, Some(Has::Version(one)) if one.is_same_as(version))
        })
        .map(|seen| ComputerName::of(seen))
}

fn older(all: &[&Seen<'_>], this: &Seen<'_>, rows: &[PartRow]) -> Option<Below> {
    let behind: Vec<&Which> = rows
        .iter()
        .filter(|row| row.cell.standing == Standing::Behind)
        .map(|row| &row.which)
        .collect();
    if behind.is_empty() {
        return None;
    }
    let has_all = |seen: &Seen<'_>| {
        seen.id != this.id
            && seen.live().is_some_and(|snapshot| {
                behind.iter().all(|which| {
                    Has::of(snapshot, which).standing(newest(all, which)) == Standing::Newest
                })
            })
    };
    Some(Below::Older {
        count: crate::rules::number(behind.len()),
        than_on: all
            .iter()
            .find(|seen| has_all(seen))
            .map(|seen| ComputerName::of(seen)),
    })
}

/// For the page of a Fonso that lives on the computer `home`: whether that computer has an older version of `part` than another connected one,
/// as the version there and the newest one. `None` if nobody can say so, also while the computer isn't connected.
#[must_use]
pub fn home_lags(seen: &[Seen<'_>], home: &str, part: &str) -> Option<(String, String)> {
    let all = in_order(seen);
    let home = all.iter().find(|seen| seen.id == home)?;
    if home.reach != Reach::Connected {
        return None;
    }
    let which = Which::named(part);
    let has = Has::of(home.live()?, &which);
    let newest = newest(&all, &which)?;
    match has {
        Has::Version(installed) if has.standing(Some(newest)) == Standing::Behind => {
            Some((installed.shown().to_owned(), newest.shown().to_owned()))
        }
        _ => None,
    }
}
