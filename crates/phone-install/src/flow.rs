//! What Automations says about a flow: what it may do, its program, and what an update would change.

use serde_json::value::RawValue;

use crate::growth::More;
use crate::limits::LONGEST_SOURCE;
use crate::reading::{Notes, Reader, Wrong};
use crate::review::{Prose, read_whose};

/// A flow that belongs to a review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    /// Its package.
    pub package: String,
    /// The package's version.
    pub version: String,
    /// It's there already and stays as it is.
    pub is_present: bool,
    /// Its title.
    pub title: Prose,
    /// What it's for.
    pub purpose: Prose,
    /// When it runs.
    pub runs: Prose,
    /// The author's account of what it does.
    pub explanation: Prose,
    /// What it can read, one row for each.
    pub can_read: Vec<String>,
    /// What it can change, one row for each.
    pub can_change: Vec<String>,
    /// What the person has to know first.
    pub warnings: Vec<Prose>,
    /// More that it may do: whom it notifies, what it may spend, which sign-ins it uses. The heading and what it says.
    pub more: Vec<(String, String)>,
    /// Its program.
    pub source: Source,
    /// What an update would change.
    pub update: Option<FlowUpdate>,
}

/// The program of a flow. Its text is asked for only when somebody wants to read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Its language, such as `javascript`.
    pub language: String,
    /// How long it is.
    pub bytes: u64,
    /// Its SHA-256.
    pub digest: String,
    /// The computer's own name for it.
    pub(crate) reference: String,
}

/// What an update of a flow would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowUpdate {
    /// The number of the version that is there now. Automations counts its versions by itself.
    pub from: u64,
    /// The author's account of what is new.
    pub changes: Option<Prose>,
    /// What is another thing than before.
    pub rows: Vec<Row>,
    /// Whether it may do more than before. `None` if the computer couldn't compare it.
    pub access: Option<AccessChange>,
}

/// One thing that would be another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it is.
    pub label: String,
    /// What would happen to it.
    pub change: Changed,
    /// What it is now.
    pub before: Option<String>,
    /// What it would be.
    pub after: Option<String>,
}

/// What would happen to something in an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    /// It's new.
    Added,
    /// It goes.
    Removed,
    /// It would be another one.
    Changed,
    /// Something that this version doesn't know.
    Other(String),
}

impl Changed {
    pub(crate) fn known(word: &str) -> Option<Self> {
        Some(match word {
            "added" => Self::Added,
            "removed" => Self::Removed,
            "changed" => Self::Changed,
            _ => return None,
        })
    }
}

/// What a flow may do more than before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessChange {
    /// Each new thing. Empty if it may do nothing more.
    pub more: Vec<More>,
    /// What it has saved is erased when it runs for the first time after the update.
    pub erases_values: bool,
}

impl Flow {
    pub(crate) fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let known = ["package", "version", "status", "flow"];
        let mut fact = Reader::of(raw, place, &known, notes)?;
        let (package, version) = read_whose(&mut fact)?;
        let status = |word: &str| match word {
            "added" => Some(false),
            "present" => Some(true),
            _ => None,
        };
        let is_present = fact.word("status", status, |_| false)?;
        let known = [
            "title",
            "purpose",
            "runs",
            "explanation",
            "can_read",
            "can_change",
            "warnings",
            "extra",
            "source",
            "update",
        ];
        let mut flow = fact.inner("flow", &known)?;
        let empty = Prose::default;
        Some(Self {
            package,
            version,
            is_present,
            title: flow.prose("title").unwrap_or_else(empty),
            purpose: flow.prose("purpose").unwrap_or_else(empty),
            runs: flow.prose("runs").unwrap_or_else(empty),
            explanation: flow.prose("explanation").unwrap_or_else(empty),
            can_read: flow.exacts("can_read"),
            can_change: flow.exacts("can_change"),
            warnings: flow.proses("warnings"),
            more: flow.list("extra", |raw, place| {
                let mut row = Reader::of(raw, place, &["label", "value"], notes)?;
                Some((row.exact_or_empty("label")?, row.exact_or_empty("value")?))
            }),
            source: Source::read(&mut flow)?,
            update: match flow.has("update") {
                true => FlowUpdate::read(&mut flow),
                false => None,
            },
        })
    }
}

impl Source {
    fn read(flow: &mut Reader<'_, '_>) -> Option<Self> {
        let known = ["bytes", "language", "sha256", "source_ref"];
        let mut source = flow.inner("source", &known)?;
        let bytes = source.need("bytes")?;
        if bytes > LONGEST_SOURCE {
            source.wrong("bytes", Wrong::NotReadable);
        }
        Some(Self {
            language: source.label("language")?,
            bytes,
            digest: source.digest("sha256")?,
            reference: source.need("source_ref")?,
        })
    }
}

impl FlowUpdate {
    fn read(flow: &mut Reader<'_, '_>) -> Option<Self> {
        let known = ["from_version", "changes", "rows", "access"];
        let mut update = flow.inner("update", &known)?;
        let notes = update.notes;
        Some(Self {
            from: update.need("from_version")?,
            changes: update.prose_or_null("changes"),
            rows: update.list("rows", |raw, place| Row::read(raw, place, notes)),
            access: match update.has("access") {
                true => AccessChange::read(&mut update),
                false => None,
            },
        })
    }
}

impl Row {
    fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<Self> {
        let known = ["label", "change", "before", "after"];
        let mut row = Reader::of(raw, place, &known, notes)?;
        let mut side = |name: &str| match row.is_null(name) {
            true => None,
            false => row.exact_or_empty(name),
        };
        let (before, after) = (side("before"), side("after"));
        let change = row.word("change", Changed::known, Changed::Other)?;
        let is_sound = match change {
            Changed::Added => before.is_none(),
            Changed::Removed => after.is_none(),
            Changed::Changed | Changed::Other(_) => true,
        };
        if !is_sound {
            row.contradicts("change");
        }
        Some(Self {
            label: row.exact("label")?,
            change,
            before,
            after,
        })
    }
}

impl AccessChange {
    fn read(update: &mut Reader<'_, '_>) -> Option<Self> {
        let mut access = update.inner("access", &["wider", "growth", "clears_values"])?;
        let notes = access.notes;
        let mut has_growth = false;
        let more = access.list("growth", |raw, place| {
            has_growth = true;
            More::read(raw, place, notes)
        });
        // A list that says "more" and a word that says "not more" can't both be right.
        if access.need::<bool>("wider")? != has_growth {
            access.contradicts("wider");
        }
        Some(Self {
            more,
            erases_values: access.need("clears_values")?,
        })
    }
}
