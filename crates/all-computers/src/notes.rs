//! What the new versions of one part bring, as the computer that was asked for it says.
//!
//! Everything that knows the form of this answer stands in this file.

use chrono::DateTime;
use sentences::Millis;
use serde_json::value::RawValue;
use service_answers::answer::Fields;

use crate::{
    rules::Which,
    snapshot::{SHORT, Served, Unreadable, flag, list, object, short, version},
    updates::Update,
    version::Version,
};

/// The notes of one part in bytes. The computer leaves out the oldest ones before it sends more.
const BODY: usize = 256 * 1024;
/// What an answer may have around the notes that are passed on in it.
const AROUND: usize = 1_024;
/// The versions of one part.
const VERSIONS: usize = 50;

/// What the new versions of one part bring. The answer to `computer.notes`.
///
/// **Show it only beside an update to which it [belongs](Notes::belongs_to).** No versions in it doesn't mean that nothing has changed: then
/// the row says nothing more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notes {
    which: Which,
    /// The version to which the computer that was asked would go.
    to: Version,
    versions: Vec<VersionNotes>,
    earlier_missing: bool,
    left_out: usize,
    notes_in: Option<Which>,
}

/// What one version brings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionNotes {
    /// The version.
    pub version: String,
    /// When it was published. `None` if nobody can say.
    pub published_at_ms: Option<Millis>,
    /// What it brings, in English and in Markdown, with its line breaks. An app draws it as somebody else's words, without a link that leads
    /// anywhere and without a picture.
    pub text: Served,
    /// Whether the text was longer and was cut before it was sent.
    pub truncated: bool,
}

impl Notes {
    /// Reads the service's own answer to `computer.notes`.
    ///
    /// # Errors
    ///
    /// If it's no JSON, if it's too large, or if it doesn't say about which part and which version it is. Every other thing that can't be
    /// read is left out.
    pub fn read(body: &[u8]) -> Result<Self, Unreadable> {
        Self::of(object(body, BODY)?)
    }

    /// Reads `{"notes": …}`, which is how the service for paired devices passes that answer on.
    ///
    /// # Errors
    ///
    /// If it isn't such an answer, or if [`Notes::read`] couldn't read the notes in it.
    pub fn read_answer(body: &[u8]) -> Result<Self, Unreadable> {
        let notes = Fields::of(object(body, BODY + AROUND)?)
            .one("notes")
            .ok_or_else(|| Unreadable::new("no notes in it"))?;
        Self::of(object(notes.get().as_bytes(), BODY)?)
    }

    /// Whether these notes still say what this row brings: they're about the same part, and about the version to which it leads now.
    ///
    /// Ask it each time that the page is drawn, because a computer can find a newer version while the notes are on their way or in sight. The
    /// version from which they go doesn't matter. Each text says for which version it is.
    #[must_use]
    pub fn belongs_to(&self, update: &Update) -> bool {
        self.which == update.which
            && Version::read(&update.to).is_some_and(|to| to.is_same_as(&self.to))
    }

    /// What they're about. An app that keeps the notes of several rows finds them by it.
    #[must_use]
    pub fn which(&self) -> &Which {
        &self.which
    }

    /// The versions, the newest first.
    #[must_use]
    pub fn versions(&self) -> &[VersionNotes] {
        &self.versions
    }

    /// Whether there are older versions with notes that aren't in here. [`words::older_notes`](crate::words::older_notes) says it.
    #[must_use]
    pub fn earlier_missing(&self) -> bool {
        self.earlier_missing
    }

    /// The same as [`Update::notes_in`], from a computer whose report didn't say it.
    #[must_use]
    pub fn notes_in(&self) -> Option<&Which> {
        self.notes_in.as_ref()
    }

    /// How many versions aren't in here because they couldn't be read, for a log.
    #[must_use]
    pub fn left_out(&self) -> usize {
        self.left_out
    }

    /// `from` isn't read, because nothing depends on it.
    fn of(raw: &RawValue) -> Result<Self, Unreadable> {
        let fields = Fields::of(raw);
        // A row of the report calls it `id`.
        let part = fields.first_text(&["part", "id"]);
        let part = part
            .filter(|part| part.len() <= SHORT)
            .ok_or_else(|| Unreadable::new("no part in it"))?;
        let to = version(&fields, "to").ok_or_else(|| Unreadable::new("no version in it"))?;
        let which = Which::named(&part);
        let changelog = fields.one("changelog").map(Fields::of);
        let entries = changelog
            .as_ref()
            .and_then(|changelog| list(changelog.one("entries")?))
            .unwrap_or_default();
        let (versions, left_out) = read_entries(&entries, &to);
        let is_cut = versions.len() > VERSIONS;
        Ok(Self {
            notes_in: notes_in(&fields, &which),
            versions: (versions.into_iter().take(VERSIONS))
                .map(|(_, notes)| notes)
                .collect(),
            earlier_missing: is_cut
                || changelog.is_some_and(|one| flag(&one, "earlier_missing") == Some(true)),
            left_out,
            which,
            to,
        })
    }
}

/// The other part that has the notes of this one, too, from a row of a report or from the answer for one part. Any other value than
/// CortexKit's id counts as none: then the part's own notes are asked for, as for every other part.
pub(crate) fn notes_in(row: &Fields<'_>, this: &Which) -> Option<Which> {
    short(row, "changelog_in")
        .map(|id| Which::named(&id))
        .filter(|which| *which == Which::CortexKit && which != this)
}

/// The versions, the newest first, and how many entries were left out.
fn read_entries(entries: &[&RawValue], to: &Version) -> (Vec<(Version, VersionNotes)>, usize) {
    let mut read: Vec<(Version, VersionNotes)> = entries
        .iter()
        .filter_map(|raw| read_entry(raw))
        // Notes of a version that this update doesn't bring would promise too much.
        .filter(|(version, _)| !version.is_newer_than(to))
        .collect();
    // All of them can be compared, so this is their one order. Of two for the same version the first one counts.
    read.sort_by(|(one, _), (other, _)| other.order(one).unwrap_or(std::cmp::Ordering::Equal));
    read.dedup_by(|(later, _), (first, _)| later.is_same_as(first));
    let left_out = entries.len() - read.len();
    (read, left_out)
}

fn read_entry(raw: &RawValue) -> Option<(Version, VersionNotes)> {
    let fields = Fields::of(raw);
    let version = version(&fields, "version").filter(Version::can_be_compared)?;
    let notes = VersionNotes {
        version: version.shown().to_owned(),
        published_at_ms: short(&fields, "published_at")
            .and_then(|at| DateTime::parse_from_rfc3339(&at).ok())
            .map(|at| at.timestamp_millis()),
        text: Served::with_lines(&fields.text("notes")?)?,
        truncated: flag(&fields, "truncated") == Some(true),
    };
    Some((version, notes))
}
