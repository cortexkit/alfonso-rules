//! One page of the public list, read once.

use std::sync::Arc;

use phone_merge::Millis;
use serde::{Deserialize, Serialize};

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    names::PackageId,
    words::{is_exact, is_hex, is_title, readable},
};

/// The format of the answers.
const SCHEMA: &str = "ck-catalog-browse/v1";

/// A package as the public list has it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Listing {
    pub id: PackageId,
    /// The latest version that the registry offers.
    pub version: Arc<str>,
    pub title: Option<Arc<str>>,
    /// An unsigned grouping hint from the registry, not part of a package's access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Arc<str>>,
    /// The SHA-256 of its picture.
    pub picture: Option<Arc<str>>,
    pub summary: Option<Arc<str>>,
    /// Whether the registry has certified it as CortexKit's own. `None` if it doesn't say so either way.
    pub certified: Option<bool>,
    pub published_at: Option<Millis>,
    pub memory: Option<Memory>,
    pub ability: Option<Ability>,
    pub plugin: Option<Plugin>,
}

/// What a memory pack is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    /// Whose memory it is: `project`, `agent`, `base`, or a word of a later version.
    pub role: Option<Arc<str>>,
    /// The kinds of projects that it serves, by their names. `None` if that isn't said, which is another thing than none.
    pub serves: Option<Arc<[Arc<str>]>>,
    /// The kinds of projects that take it by themselves.
    pub default_for: Option<Arc<[Arc<str>]>>,
    /// What this installed version says about itself. Only a computer sends it.
    pub summary: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ability {
    pub reads: Option<i64>,
    pub acts: Option<i64>,
    pub platforms: Option<Arc<[Arc<str>]>>,
    pub namespace: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Plugin {
    pub reads: Option<i64>,
    pub writes: Option<i64>,
    /// Its tools are known only when it's connected.
    pub tools_from_server: bool,
}

/// One page.
#[derive(Debug)]
pub(crate) struct Page {
    pub listings: Vec<Listing>,
    /// `None` on the last page.
    pub cursor: Option<Arc<str>>,
    /// Rows that can't be read, each with its package if at least that is known.
    pub unreadable: Vec<Option<PackageId>>,
}

pub(crate) fn read_page(body: &[u8]) -> Result<Page, Unexpected> {
    let members = Members::of_answer(body, limits::PAGE_BYTES)?;
    if members.text("schema").as_deref() != Some(SCHEMA) {
        return Err(Unexpected::new("`schema` is another one"));
    }
    let rows = (members.list("packages"))
        .ok_or_else(|| Unexpected::new("the list `packages` is missing or not a list"))?;
    if rows.len() > limits::PAGE {
        return Err(Unexpected::new(format!(
            "{} packages in one page",
            rows.len()
        )));
    }
    let cursor = match members.get("cursor") {
        Member::Absent | Member::Null => None,
        _ => {
            let cursor = members.text("cursor");
            let is_one = |text: &String| !text.trim().is_empty() && text.len() <= limits::CURSOR;
            let cursor = cursor.filter(is_one);
            Some(cursor.ok_or_else(|| Unexpected::new("`cursor` isn't one"))?)
        }
    };
    let mut page = Page {
        listings: Vec::with_capacity(rows.len()),
        cursor: cursor.map(Into::into),
        unreadable: Vec::new(),
    };
    for raw in rows {
        let row = Members::of(raw);
        let id = row.as_ref().and_then(package);
        match (row.as_ref(), id) {
            (Some(row), Some(id)) => match listing(row, id.clone()) {
                Some(listing) => page.listings.push(listing),
                None => page.unreadable.push(Some(id)),
            },
            _ => page.unreadable.push(None),
        }
    }
    Ok(page)
}

/// Which package a row is about.
pub(crate) fn package(row: &Members<'_>) -> Option<PackageId> {
    Some(PackageId {
        kind: row.exact("kind")?,
        name: row.exact("name")?,
    })
}

/// Only its version has to be there. Whatever else can't be read is as if it weren't said.
fn listing(row: &Members<'_>, id: PackageId) -> Option<Listing> {
    let count = |of: &Members<'_>, name| of.count(name);
    let ability = row.object("ability").map(|of| Ability {
        reads: count(&of, "reads"),
        acts: count(&of, "acts"),
        platforms: of.names("platforms"),
        namespace: of.exact("namespace"),
    });
    let plugin = row.object("plugin").map(|of| Plugin {
        reads: count(&of, "reads"),
        writes: count(&of, "writes"),
        tools_from_server: of.text("tools").as_deref() == Some("from_server"),
    });
    Some(Listing {
        id,
        version: row.exact("latest_version")?,
        title: title(row),
        category: row.exact("category").filter(|word| {
            word.len() <= 64 && word.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
        }),
        // There's an address beside it, and nothing is ever fetched from it: the picture is known by its digest alone.
        picture: row
            .object("icon")
            .and_then(|icon| icon.text("sha256"))
            .filter(|digest| is_hex(digest, 64))
            .map(Into::into),
        summary: summary(row),
        certified: row.flag("first_party"),
        published_at: row.text("published_at").and_then(|text| moment(&text)),
        memory: row.object("memory").map(|of| memory(&of)),
        ability,
        plugin,
    })
}

pub(crate) fn title(row: &Members<'_>) -> Option<Arc<str>> {
    row.text("title")
        .filter(|title| is_title(title))
        .map(Into::into)
}

fn summary(row: &Members<'_>) -> Option<Arc<str>> {
    readable(&row.text("summary")?, limits::SUMMARY).map(Into::into)
}

pub(crate) fn memory(of: &Members<'_>) -> Memory {
    Memory {
        role: of.exact("role"),
        serves: of.names("serves"),
        default_for: of.names("default_for"),
        summary: summary(of),
    }
}

/// A moment as the registry writes it, such as `2030-10-08T09:00:00Z`, in Unix milliseconds. Fractions of a second are read
/// over, and any other form is none.
fn moment(text: &str) -> Option<Millis> {
    if !is_exact(text) || !text.is_ascii() {
        return None;
    }
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let numbers = |text: &str, by: char, lengths: [usize; 3]| {
        let mut parts = text.split(by).zip(lengths).map(|(part, length)| {
            let is_one = part.len() == length && part.bytes().all(|b| b.is_ascii_digit());
            part.parse::<i64>().ok().filter(|_| is_one)
        });
        let read = [parts.next()??, parts.next()??, parts.next()??];
        (text.split(by).count() == 3).then_some(read)
    };
    let (time, fraction) = time.split_once('.').unwrap_or((time, "0"));
    if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let [year, month, day] = numbers(date, '-', [4, 2, 2])?;
    let [hour, minute, second] = numbers(time, ':', [2, 2, 2])?;
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + i64::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=days).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // The year begins in March here, so that a leap day is its last one.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let day_of_year = (153 * month + 2) / 5 + day - 1;
    let days = 365 * year + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + day_of_year
        // The days from the first of March of the year 0 to the first of January 1970.
        - 719_468;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1_000)
}

#[cfg(test)]
mod tests {
    use super::moment;

    #[test]
    fn a_moment_is_read_or_there_is_none() {
        for (text, expected) in [
            ("1970-01-01T00:00:00Z", Some(0)),
            ("2000-02-29T12:30:45Z", Some(951_827_445_000)),
            ("2030-10-08T09:00:00Z", Some(1_917_680_400_000)),
            ("2030-10-08T09:00:00.123Z", Some(1_917_680_400_000)),
            ("2100-02-29T00:00:00Z", None),
            ("2030-13-08T09:00:00Z", None),
            ("2030-10-08", None),
            ("2030-10-08T09:00:00+02:00", None),
            ("2030-10-08T09:00:00:00Z", None),
            ("yesterday", None),
        ] {
            assert_eq!(moment(text), expected, "{text}");
        }
    }
}
