//! What a publisher says about the new versions of a package.
//!
//! **These are claims, and nobody has checked them.** They stand below what a computer has found out, they change nothing about a yes,
//! and no request and no signature has a word of them. So notes that can't be read are left out, while everything else in a review that
//! can't be read takes the yes away.

use phone_approval::hidden::is_blank;
use phone_approval::raw::Object;
use phone_catalog::PackageVersion as Version;
use serde_json::value::RawValue;

use crate::digests::content_of;
use crate::limits::{LONGEST_CHANGE, MOST_CHANGES, MOST_NOTES, MOST_VERSIONS};
use crate::reading::{Notes, Reader, Wrong, prose};
use crate::review::{From, Package, Prose, Status};

/// The publisher's own notes about what is new in a package. **Draw them as plain text, below everything that the computer has checked,
/// and say who has written them.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changelog {
    /// The newest version comes first. A package that would be installed only has the one for its version.
    pub entries: Vec<ChangelogEntry>,
    /// There can be versions between the installed one and the new one of which these notes say nothing.
    pub earlier_are_missing: bool,
}

/// What is new in one version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangelogEntry {
    /// The version.
    pub version: String,
    /// Each is one point of the list.
    pub changes: Vec<Prose>,
}

/// Reads the notes of a package, and counts their bytes in `size`.
///
/// Only a package that would be installed or updated can have some. For any other one the member is as unknown as it always was.
pub(crate) fn read(
    package: &mut Reader<'_, '_>,
    from: &From,
    status: &Status,
    version: &str,
    size: &mut usize,
) -> Option<Changelog> {
    if !package.has("changelog") {
        return None;
    }
    if !can_have_notes(status) {
        package.wrong("changelog", Wrong::NotKnown { word: None });
        return None;
    }
    let raw = package.raw("changelog")?;
    *size = size.saturating_add(raw.get().len());
    // Below the notes stands who has written them, and a place on GitHub is nobody.
    let has_publisher = matches!(from, From::Publisher { .. });
    has_publisher
        .then(|| read_notes(raw, status, version))
        .flatten()
}

/// Takes all notes away if there are too many of them.
pub(crate) fn keep_only_what_fits(packages: &mut [Package], size: usize) {
    if size > MOST_NOTES {
        for package in packages {
            package.changelog = None;
        }
    }
}

fn can_have_notes(status: &Status) -> bool {
    matches!(status, Status::Added | Status::Updated { .. })
}

fn read_notes(raw: &RawValue, status: &Status, version: &str) -> Option<Changelog> {
    // What is wrong in here stays in here: it's no reason against a yes.
    let notes = Notes::default();
    let known = ["source", "entries", "earlier_missing"];
    let mut its = Reader::of(raw, String::new(), &known, &notes)?;
    let source = its.need::<String>("source")?;
    let says_missing = its.maybe::<bool>("earlier_missing");
    let entries = its.list("entries", |raw, place| read_entry(raw, place, &notes));
    let is_sound = source == "publisher"
        && notes.into_flaws().is_empty()
        && (1..=MOST_VERSIONS).contains(&entries.len());
    let is_update = matches!(status, Status::Updated { .. });
    // Without a word about it, an update might leave something out. A first installation has nothing before it.
    let earlier_are_missing = says_missing.unwrap_or(is_update);
    let fits = match status {
        Status::Updated { from } => lie_between(&entries, from, version),
        _ => !earlier_are_missing && matches!(&entries[..], [one] if one.version == version),
    };
    (is_sound && fits).then_some(Changelog {
        entries,
        earlier_are_missing,
    })
}

fn read_entry(raw: &RawValue, place: String, notes: &Notes) -> Option<ChangelogEntry> {
    let mut entry = Reader::of(raw, place, &["version", "changes"], notes)?;
    let version = entry.plain("version")?;
    let changes = entry.list("changes", |raw, place| {
        let text = serde_json::from_str::<String>(raw.get()).ok();
        let text = text.filter(|text| is_one_change(text));
        if text.is_none() {
            notes.add(place, Wrong::NotReadable);
        }
        text.map(|text| prose(&text))
    });
    if !(1..=MOST_CHANGES).contains(&changes.len()) {
        entry.wrong("changes", Wrong::NotReadable);
    }
    Some(ChangelogEntry { version, changes })
}

/// One line that says something, and that no character can turn around or break.
fn is_one_change(text: &str) -> bool {
    let steers = |sign: char| {
        sign.is_control()
            || matches!(sign,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
    };
    !is_blank(text) && text.chars().count() <= LONGEST_CHANGE && !text.chars().any(steers)
}

/// Whether the versions go down from the new one, and none is as old as the installed one.
fn lie_between(entries: &[ChangelogEntry], from: &str, to: &str) -> bool {
    let mut all = entries.iter().map(|entry| Version::read(&entry.version));
    let Some((from, to)) = Version::read(from).zip(Version::read(to)) else {
        return false;
    };
    let mut before: Option<Version<'_>> = None;
    all.all(|version| {
        let Some(version) = version else {
            return false;
        };
        let is_below = match &before {
            Some(before) => before.is_newer_than(&version),
            None => !version.is_newer_than(&to),
        };
        let is_new = version.is_newer_than(&from);
        before = Some(version);
        is_below && is_new
    })
}

/// The digest of a review without its notes. A computer can send the same review with and without them, and its own digest doesn't count
/// them either. So a review that comes back without them is still the one that the person said yes to.
pub(crate) fn content_without_notes(review: &RawValue) -> Option<String> {
    match without_notes(review) {
        None => content_of(review),
        Some(text) => content_of(&RawValue::from_string(text).ok()?),
    }
}

/// `None` if there are none, or if a member is there twice. Then the digest is made of all of it, and that fails for the latter.
fn without_notes(review: &RawValue) -> Option<String> {
    let mut members = members(review)?;
    let (_, packages) = members.iter_mut().find(|(name, _)| name == "packages")?;
    let rows: Vec<&RawValue> = serde_json::from_str(packages).ok()?;
    let mut has_notes = false;
    let rows: Vec<String> = rows
        .into_iter()
        .map(|row| {
            let its = self::members(row).filter(|its| {
                let is_there = its.iter().any(|(name, _)| name == "changelog");
                let status = its.iter().find(|(name, _)| name == "status");
                let status =
                    status.and_then(|(_, status)| serde_json::from_str::<String>(status).ok());
                is_there && matches!(status.as_deref(), Some("added" | "updated"))
            });
            let Some(mut its) = its else {
                return row.get().to_owned();
            };
            has_notes = true;
            its.retain(|(name, _)| name != "changelog");
            object(&its)
        })
        .collect();
    *packages = format!("[{}]", rows.join(","));
    has_notes.then(|| object(&members))
}

/// The members of an object as they are written. `None` if one is there twice.
fn members(raw: &RawValue) -> Option<Vec<(String, String)>> {
    let mut object = Object::read(raw)?;
    let names: Vec<String> = object.names().map(str::to_owned).collect();
    (names.into_iter())
        .map(|name| {
            let value = object.take_with(&name, Some)?;
            Some((name, value.get().to_owned()))
        })
        .collect()
}

fn object(members: &[(String, String)]) -> String {
    let members = members.iter().map(|(name, value)| {
        let name = serde_json::Value::from(name.as_str());
        format!("{name}:{value}")
    });
    format!("{{{}}}", members.collect::<Vec<_>>().join(","))
}
