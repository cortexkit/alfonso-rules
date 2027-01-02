//! What stays on the disk for the next start of the app: the public list, and the last answer of each computer.
//!
//! Both are shown at once and are marked as old until they're read anew. Bytes that this version can't read are as good as
//! none, because everything in them comes again.

use std::{borrow::Cow, sync::Arc};

use phone_merge::Millis;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    installed::{Blocked, Held, Installed, Setting, UpdateCheck},
    limits,
    names::PackageId,
    public::Listing,
    walk::{Listed, Public},
};

/// The format of the bytes. Raise it whenever a type in them changes.
const FORMAT: u32 = 2;

#[derive(Serialize, Deserialize)]
struct Kept<T> {
    format: u32,
    what: T,
}

/// Only the first member, which every format has.
#[derive(Deserialize)]
struct Which {
    format: u32,
}

#[derive(Serialize, Deserialize)]
struct KeptPublic<'a> {
    read_at: Option<Millis>,
    unreadable: u32,
    is_cut: bool,
    rows: Vec<Cow<'a, Listing>>,
}

#[derive(Serialize, Deserialize)]
struct KeptInstalled<'a> {
    read_at: Millis,
    nameless: u32,
    setting: Option<Cow<'a, Setting>>,
    blocked: Option<Cow<'a, Blocked>>,
    check: Option<Cow<'a, UpdateCheck>>,
    packages: Vec<(Cow<'a, PackageId>, Cow<'a, Held>)>,
    #[serde(default)]
    uses_behind: bool,
}

fn write<T: Serialize>(what: T) -> Vec<u8> {
    let kept = Kept {
        format: FORMAT,
        what,
    };
    serde_json::to_vec(&kept).unwrap_or_default()
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    if bytes.len() > limits::KEPT {
        return None;
    }
    let which: Which = serde_json::from_slice(bytes).ok()?;
    if which.format != FORMAT {
        return None;
    }
    let kept: Kept<T> = serde_json::from_slice(bytes).ok()?;
    Some(kept.what)
}

/// `None` if there's nothing yet that would be worth it.
pub(crate) fn write_public(public: &Public) -> Option<Vec<u8>> {
    if public.rows.is_empty() && public.read_at.is_none() {
        return None;
    }
    Some(write(KeptPublic {
        read_at: public.read_at,
        unreadable: public.unreadable,
        is_cut: public.is_cut,
        rows: (public.rows.iter())
            .map(|row| Cow::Borrowed(&*row.listing))
            .collect(),
    }))
}

/// Returns whether it's there now.
pub(crate) fn read_public(bytes: &[u8], into: &mut Public) -> bool {
    let Some(kept) = read::<KeptPublic<'static>>(bytes) else {
        return false;
    };
    let rows = (kept.rows.into_iter())
        .map(|listing| Listed {
            listing: Arc::new(listing.into_owned()),
            is_new: false,
        })
        .collect();
    into.restore(rows, kept.read_at, kept.unreadable, kept.is_cut)
}

pub(crate) fn write_installed(installed: &Installed, read_at: Millis) -> Vec<u8> {
    write(KeptInstalled {
        read_at,
        nameless: installed.nameless,
        setting: installed.setting.as_ref().map(Cow::Borrowed),
        blocked: installed.blocked.as_ref().map(Cow::Borrowed),
        check: installed.check.as_ref().map(Cow::Borrowed),
        packages: (installed.packages.iter())
            .map(|(id, held)| (Cow::Borrowed(id), Cow::Borrowed(held)))
            .collect(),
        uses_behind: installed.uses_behind,
    })
}

pub(crate) fn read_installed(bytes: &[u8]) -> Option<(Installed, Millis)> {
    let kept: KeptInstalled<'static> = read(bytes)?;
    let installed = Installed {
        packages: (kept.packages.into_iter())
            .map(|(id, held)| (id.into_owned(), held.into_owned()))
            .collect(),
        nameless: kept.nameless,
        setting: kept.setting.map(Cow::into_owned),
        blocked: kept.blocked.map(Cow::into_owned),
        check: kept.check.map(Cow::into_owned),
        uses_behind: kept.uses_behind,
    };
    Some((installed, kept.read_at))
}
