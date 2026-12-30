//! What stays on the disk for the next start of the app: the last list of one computer.
//!
//! It says which reader has made it and for which features. When one of them has changed, the rows are still shown, but the
//! version isn't used: the computer would answer that nothing has changed, and what the new reader understands would never
//! come.

use std::{borrow::Cow, sync::Arc};

use phone_merge::Millis;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use service_answers::Why;

use crate::{
    CLIENT_FEATURES,
    held::HeldKept,
    limits,
    list::{Carried, HeldModule, Standing, WentBack},
};

/// The format of the bytes. Another one is no list.
const FORMAT: u32 = 3;

/// The longest file that is read again, in bytes.
const KEPT: usize = 2 * limits::ANSWER;

/// Which reader has made the rows. Raise it whenever the same answer gives other rows than before.
const READER: u32 = 6;

#[derive(Serialize, Deserialize)]
struct Kept<'a> {
    format: u32,
    reader: u32,
    features: Vec<Cow<'a, str>>,
    checked_at: Millis,
    version: Option<Arc<str>>,
    modules: Vec<HeldModule>,
    #[serde(
        default,
        deserialize_with = "read_notice",
        skip_serializing_if = "Option::is_none"
    )]
    went_back: Option<WentBack>,
    /// Since when the lists of this computer have lacked modules that are still starting. A file without it is from a list that
    /// didn't say so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    starting_since: Option<Millis>,
    /// This file has the reasons why modules couldn't be read, as far as there were any. An older version of the app has left them out.
    #[serde(default)]
    has_reasons: bool,
}

fn read_notice<'de, D: Deserializer<'de>>(from: D) -> Result<Option<WentBack>, D::Error> {
    let raw = Option::<&RawValue>::deserialize(from)?;
    Ok(raw.and_then(WentBack::read))
}

/// Only the first member, which every format has.
#[derive(Deserialize)]
struct Which {
    format: u32,
}

/// Rows that may have a mail address in them are left out and counted. Then the version is left out, too, so that the whole
/// list is asked for. It's the same for a reason with a mail address, but nobody counts those. Links to other rows and display
/// identities aren't written either, and their version is left out: an unchanged list would never bring that evidence back.
pub(crate) fn write(
    checked_at: Millis,
    version: Option<&Arc<str>>,
    modules: &[HeldModule],
    went_back: Option<WentBack>,
    starting_since: Option<Millis>,
) -> Vec<u8> {
    let write_with = |with_reasons| {
        write_with(
            checked_at,
            version,
            modules,
            went_back,
            starting_since,
            with_reasons,
        )
    };
    let bytes = write_with(true);
    if bytes.len() <= KEPT || modules.iter().all(|module| module.why.is_none()) {
        return bytes;
    }
    // Reasons must not cost the next start its rows.
    write_with(false)
}

fn write_with(
    checked_at: Millis,
    version: Option<&Arc<str>>,
    modules: &[HeldModule],
    went_back: Option<WentBack>,
    starting_since: Option<Millis>,
    with_reasons: bool,
) -> Vec<u8> {
    let mut is_whole = true;
    let modules = (modules.iter())
        .map(|module| {
            let public = |row: &Arc<crate::held::Held>| !row.is_private();
            let rows: Vec<_> = module
                .rows
                .iter()
                .filter(|row| public(row))
                .cloned()
                .collect();
            let carried: Vec<Carried> = (module.carried.iter())
                .filter(|old| public(&old.row))
                .cloned()
                .collect();
            let left_out = module.rows.len() + module.carried.len() - rows.len() - carried.len();
            let why = (module.why.as_ref()).filter(|why| with_reasons && !is_private(why));
            is_whole &= left_out == 0
                && module.not_kept == 0
                && why.is_some() == module.why.is_some()
                && module.identities.is_empty()
                && module.rows.iter().all(|row| row.ends_with_row.is_none());
            HeldModule {
                id: module.id.clone(),
                standing: module.standing,
                rows,
                identities: Default::default(),
                carried,
                unreadable: module.unreadable,
                incomplete: module.incomplete,
                not_kept: (module.not_kept)
                    .saturating_add(u32::try_from(left_out).unwrap_or(u32::MAX)),
                why: why.cloned(),
            }
        })
        .collect();
    let kept = Kept {
        format: FORMAT,
        reader: READER,
        features: CLIENT_FEATURES
            .iter()
            .map(|one| Cow::Borrowed(*one))
            .collect(),
        checked_at,
        version: version.filter(|_| is_whole).cloned(),
        modules,
        went_back,
        starting_since,
        has_reasons: with_reasons,
    };
    serde_json::to_vec(&kept).unwrap_or_default()
}

/// The cache writes the original JSON. A map would discard earlier values of repeated keys.
/// If the text can contain an address, keep it in memory only and ask for the whole list next time.
fn is_private(why: &Why) -> bool {
    why.json().contains('@') || why.json().contains(r"\u0040")
}

pub(crate) struct Restored {
    pub checked_at: Millis,
    pub version: Option<Arc<str>>,
    pub modules: Vec<HeldModule>,
    pub went_back: Option<WentBack>,
    pub starting_since: Option<Millis>,
}

/// `None` if there's no list in it that this version of the app can read.
pub(crate) fn read(bytes: &[u8]) -> Option<Restored> {
    if bytes.len() > KEPT {
        return None;
    }
    let which: Which = serde_json::from_slice(bytes).ok()?;
    if which.format != FORMAT {
        return None;
    }
    let mut kept: Kept<'_> = serde_json::from_slice(bytes).ok()?;
    for module in &mut kept.modules {
        if kept.reader != READER && module.standing == Standing::Listed {
            module.standing = Standing::Remembered {
                read_at: Some(kept.checked_at),
            };
        }
        let carried = module.carried.iter_mut().map(|old| &mut old.row);
        for row in module.rows.iter_mut().chain(carried) {
            let row = Arc::make_mut(row);
            // Older caches kept the completion claim, but not the proof needed to validate it.
            if kept.reader != READER && matches!(row.kept, Some(HeldKept::Everywhere(_))) {
                row.kept = Some(HeldKept::Unreadable);
            }
            row.fold();
        }
    }
    // An unchanged list says no reason, so where one could be missing, the whole list is asked for.
    let all_listed = (kept.modules.iter()).all(|module| module.standing == Standing::Listed);
    let is_same = kept.reader == READER && kept.features.iter().eq(CLIENT_FEATURES.iter());
    Some(Restored {
        checked_at: kept.checked_at,
        version: (kept.version).filter(|_| is_same && (kept.has_reasons || all_listed)),
        modules: kept.modules,
        went_back: kept.went_back,
        starting_since: kept.starting_since,
    })
}
