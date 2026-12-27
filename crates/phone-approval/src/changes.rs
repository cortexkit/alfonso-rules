//! The changes of settings in words: what the computer calls the module and the setting, and both values as a person reads them.
//!
//! **Nobody signs these words,** and they stand beside the plan, not in it. So they never decide whether the card can be allowed, and
//! path and raw values stay on the page, one tap away. Because the person reads them in place of those, they count only
//! when there's exactly one for each change of the plan, in its order. A single one that doesn't fit could stand at another setting
//! than its own. Then all of them are dropped, and the page shows path and values.

use phone_signed::Change;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::authors::{self, ChangedBy};
use crate::hidden::is_blank;
use crate::path::one_line;
use crate::raw::Object;
use crate::unseen::Part;

/// The service cuts each text here. A longer one isn't from it.
const LONGEST: usize = 120;

/// The word of a change that the page marks. Every other one, also one that comes later, gets no mark.
const LOOSENS: &str = "loosens";

/// One change of settings, at its place on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRow {
    /// Which of [`Settings::changes`](phone_signed::Settings::changes) it is. There are its path and its raw values, for "Details".
    pub change: usize,
    /// "Loosens a protection". These stand first, and so do their modules.
    pub loosens: bool,
    /// The change in words. `None` if the computer hasn't said them, or if they don't fit the plan. Then path and raw values
    /// stand here. Either all changes of a card have words or none has.
    pub words: Option<ChangeWords>,
    /// Who changed the file that it stands in. `None` if the computer says nothing about it.
    pub changed_by: Option<ChangedBy>,
}

/// A change in words, each on one line. A character that nobody can see is a code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeWords {
    /// The name of the module.
    pub module: Vec<Part>,
    /// What the setting is called.
    pub title: Vec<Part>,
    /// The value before.
    pub from: Vec<Part>,
    /// The value afterwards.
    pub to: Vec<Part>,
}

/// Which change a row is about.
#[derive(Deserialize)]
struct About {
    module_id: String,
    path: String,
    project_id: Option<String>,
}

#[derive(Deserialize)]
struct Texts {
    module_name: String,
    title: String,
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct Direction {
    direction: String,
}

/// The changes of this plan in the order of the page. What doesn't fit the plan is noted and left out.
pub(crate) fn rows(
    card: &Object<'_>,
    changes: &[Change],
    unknown: &mut Vec<String>,
) -> Vec<ChangeRow> {
    let mut changed_by = authors::read(card, changes, unknown).into_iter();
    let mut note = |name: &str| {
        if card.has(name) {
            unknown.push(format!("{name} beside the plan"));
        }
    };
    let words = fitting(card, "fieldTexts", changes, Texts::words);
    if words.is_none() {
        note("fieldTexts");
    }
    let directions = fitting(card, "fieldDirections", changes, |row: Direction| {
        Some(row.direction == LOOSENS)
    });
    if directions.is_none() {
        note("fieldDirections");
    }
    let mut words = words.into_iter().flatten();
    let mut directions = directions.into_iter().flatten();
    let mut rows: Vec<ChangeRow> = (0..changes.len())
        .map(|change| ChangeRow {
            change,
            loosens: directions.next().unwrap_or(false),
            words: words.next(),
            changed_by: changed_by.next().flatten(),
        })
        .collect();

    let module_of = |row: &ChangeRow| changes.get(row.change).map(|change| &change.module_id);
    // Where each module with a loosened protection begins. All others stay behind them, in the order of the plan.
    let begins: Vec<Option<usize>> = (rows.iter())
        .map(|row| {
            let mut its = rows
                .iter()
                .filter(|other| module_of(other) == module_of(row));
            let first = its.clone().next().map(|first| first.change);
            first.filter(|_| its.any(|other| other.loosens))
        })
        .collect();
    rows.sort_by_key(|row| {
        let begins = begins.get(row.change).copied().flatten();
        (begins.is_none(), begins, !row.loosens, row.change)
    });
    rows
}

/// What stands under this name, one for each change. `None` if it isn't there or if a single row doesn't fit.
fn fitting<R, T>(
    card: &Object<'_>,
    name: &str,
    changes: &[Change],
    read: impl Fn(R) -> Option<T>,
) -> Option<Vec<T>>
where
    R: for<'de> Deserialize<'de>,
{
    let rows: Vec<Box<RawValue>> = card.glance(name)?;
    if rows.len() != changes.len() {
        return None;
    }
    let one = |(raw, change): (&str, &Change)| {
        let about: About = serde_json::from_str(raw).ok()?;
        let fits = about.module_id == change.module_id
            && about.path == change.path
            && about.project_id == change.project_id;
        read(serde_json::from_str(raw).ok()?).filter(|_| fits)
    };
    let rows = rows.iter().map(|raw| raw.get());
    rows.zip(changes).map(one).collect()
}

impl Texts {
    fn words(self) -> Option<ChangeWords> {
        let line = |text: &str| {
            let is_one = !is_blank(text) && text.chars().count() <= LONGEST;
            is_one.then(|| one_line(text))
        };
        Some(ChangeWords {
            module: line(&self.module_name)?,
            title: line(&self.title)?,
            from: line(&self.from)?,
            to: line(&self.to)?,
        })
    }
}
