//! The page with all computers side by side.

use std::collections::{BTreeMap, BTreeSet};

use crate::rules::{Cell, Line, Seen, Which, folded, in_order, name, newest};

/// One column for each computer, and one row for each part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// This computer, then the main one, then by name.
    pub columns: Vec<Column>,
    /// CortexKit, then by name every part that any computer has.
    pub rows: Vec<TableRow>,
}

/// The head of a computer's column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// The computer's key.
    pub id: String,
    /// Its name as the app gave it. To show it, take [`words::computer`](crate::words::computer).
    pub name: String,
    /// Whether the app runs on it.
    pub here: bool,
    /// Whether it's the main computer.
    pub main: bool,
    /// The version of its CortexKit.
    pub version: Option<String>,
    /// How it is.
    pub line: Line,
}

/// One part on all computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    /// What it is.
    pub which: Which,
    /// What it's called.
    pub name: String,
    /// One for each column, in the same order.
    pub cells: Vec<Cell>,
}

/// The parts of all computers side by side.
#[must_use]
pub fn table(seen: &[Seen<'_>]) -> Table {
    let all = in_order(seen);
    let columns = all
        .iter()
        .map(|seen| Column {
            id: seen.id.to_owned(),
            name: seen.name.to_owned(),
            here: seen.here,
            main: seen.main,
            version: version(seen),
            line: Line::of(seen),
        })
        .collect();
    let ids: BTreeSet<&String> = all
        .iter()
        .filter_map(|seen| seen.known())
        .flat_map(|snapshot| snapshot.parts.keys())
        .collect();
    let parts: BTreeMap<_, _> = ids
        .into_iter()
        .map(|id| {
            let which = Which::Part(id.clone());
            let name = name(&all, &which);
            ((folded(&name), name, id), which)
        })
        .collect();
    let row = |which: Which| {
        let newest = newest(&all, &which);
        TableRow {
            name: name(&all, &which),
            cells: all
                .iter()
                .map(|seen| Cell::of(&all, seen, &which, newest))
                .collect(),
            which,
        }
    };
    Table {
        columns,
        rows: std::iter::once(Which::CortexKit)
            .chain(parts.into_values())
            .map(row)
            .collect(),
    }
}

/// The version of a computer's CortexKit.
pub(crate) fn version(seen: &Seen<'_>) -> Option<String> {
    let version = seen.known()?.cortexkit.as_ref()?;
    Some(version.shown().to_owned())
}
