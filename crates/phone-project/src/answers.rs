//! What each answer of the computer says. Every one names its project, and one about another project is no answer.

use std::{collections::BTreeMap, sync::Arc};

use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected, id, readable},
    limits,
    rows::{Folders, Origin, PackId, PackStatus, Wish},
};

type Read<T> = Result<T, Unexpected>;

fn wrong(what: &str) -> Unexpected {
    Unexpected::new(what)
}

/// The members of an answer about exactly this project.
fn about<'a>(body: &'a [u8], project: &str) -> Read<Members<'a>> {
    let members = Members::of_answer(body)?;
    match members.text("project_id") {
        Some(its) if its == project => Ok(members),
        Some(_) => Err(wrong("`project_id` is another project")),
        None => Err(wrong("`project_id` isn't there")),
    }
}

/// What the list of projects says about one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub name: Option<Arc<str>>,
    pub folders: Folders,
}

/// The answer to `enumerate`. `None` if the project isn't in the list.
pub(crate) fn read_listed(body: &[u8], project: &str) -> Read<Option<Listed>> {
    let members = Members::of_answer(body)?;
    let projects = members
        .list("projects")
        .ok_or_else(|| wrong("`projects` isn't a list"))?;
    let mut ours = None;
    for one in projects {
        // A broken row could be ours.
        let one = Members::of(one).ok_or_else(|| wrong("a project isn't an object"))?;
        let its = (one.text("projectId")).ok_or_else(|| wrong("a project has no `projectId`"))?;
        if its == project && ours.replace(one).is_some() {
            return Err(wrong("the project is there twice"));
        }
    }
    let Some(ours) = ours else {
        return Ok(None);
    };
    let roots = ours
        .list("roots")
        .ok_or_else(|| wrong("`roots` isn't a list"))?;
    let path = |raw: &RawValue| {
        let path: String = serde_json::from_str(raw.get()).ok()?;
        readable(&path, limits::TEXT)
    };
    let paths: Option<Vec<_>> = roots.into_iter().map(path).collect();
    Ok(Some(Listed {
        name: ours
            .text("name")
            .and_then(|name| readable(&name, limits::NAME)),
        folders: Folders {
            paths: paths.ok_or_else(|| wrong("a folder in `roots` isn't a path"))?,
            never_has_any: ours.flag("rootless") == Some(true),
        },
    }))
}

/// The answer to `project.get_domain`, and to `project.set_domain`. No kind is said with a null: without the member nobody knows.
pub(crate) fn read_kind(body: &[u8], project: &str) -> Read<Option<Arc<str>>> {
    kind(&about(body, project)?)
}

fn kind(members: &Members<'_>) -> Read<Option<Arc<str>>> {
    match members.get("domain") {
        Member::Null => Ok(None),
        _ => (members.id("domain").map(Some)).ok_or_else(|| wrong("`domain` isn't a kind")),
    }
}

/// The memory pack that was chosen for a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chosen {
    pub id: PackId,
    pub status: PackStatus,
}

/// The answer to `project.get_pack`, and to the changes of a pack. `None` if the project follows the default.
pub(crate) fn read_pack(body: &[u8], project: &str) -> Read<Option<Chosen>> {
    pack(&about(body, project)?)
}

fn pack(members: &Members<'_>) -> Read<Option<Chosen>> {
    let named = named_pack(members.get("pack"))?;
    match (members.text("state").as_deref(), named) {
        (Some("unset"), None) => Ok(None),
        (Some("set"), Some(id)) => Ok(Some(Chosen {
            id,
            status: status(members),
        })),
        _ => Err(wrong("`state` and `pack` don't go together")),
    }
}

/// "Ready" needs every word of it. What isn't said is never guessed.
fn status(members: &Members<'_>) -> PackStatus {
    let status = members.object("status");
    let blocked = status.as_ref().and_then(|status| status.flag("blocked"));
    let state = status.as_ref().and_then(|status| status.text("state"));
    match (blocked, members.flag("local")) {
        (Some(true), _) => PackStatus::Blocked,
        (_, Some(false)) => PackStatus::NotHere,
        (Some(false), Some(true)) if state.as_deref() == Some("available") => PackStatus::Ready,
        _ => PackStatus::NotKnown,
    }
}

/// `None` if there's no pack: with a null, or without the member.
fn named_pack(member: Member<'_>) -> Read<Option<PackId>> {
    let raw = match member {
        Member::Absent | Member::Null => return Ok(None),
        Member::Unclear => return Err(wrong("a pack is there twice")),
        Member::Value(raw) => raw,
    };
    let read = || {
        let pack = Members::of(raw)?;
        Some(PackId {
            name: pack.id("name")?,
            version: pack.id("version")?,
        })
    };
    read()
        .map(Some)
        .ok_or_else(|| wrong("a pack without a name and a version"))
}

/// A kind that this computer knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KnownKind {
    pub id: Arc<str>,
    pub title: Option<Arc<str>>,
    pub summary: Option<Arc<str>>,
    /// The name of the pack that is its default.
    pub pack: Option<Arc<str>>,
}

/// The answer to `project.kinds`. A row without an id can't be chosen by anybody, so it's left out.
pub(crate) fn read_kinds(body: &[u8]) -> Read<Vec<KnownKind>> {
    let members = Members::of_answer(body)?;
    let kinds = members
        .list("kinds")
        .ok_or_else(|| wrong("`kinds` isn't a list"))?;
    let one = |raw| {
        let kind = Members::of(raw)?;
        let text = |name, most| kind.text(name).and_then(|text| readable(&text, most));
        Some(KnownKind {
            id: kind.id("domain")?,
            title: text("title", limits::NAME),
            summary: text("summary", limits::TEXT),
            pack: kind.object("default_pack").and_then(|pack| pack.id("name")),
        })
    };
    Ok(kinds.into_iter().filter_map(one).collect())
}

/// The memory packs that are installed on the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Installed {
    pub packs: Vec<InstalledPack>,
    /// Every row of the list could be read, those of other packages, too. If not, a pack may be missing or stand there wrongly.
    pub is_whole: bool,
}

/// One version of a memory pack that is installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InstalledPack {
    pub id: PackId,
    pub title: Option<Arc<str>>,
    pub is_certified: bool,
    /// Whether it's the version that the computers are to use. `None` if the computer doesn't say it.
    pub is_pinned: Option<bool>,
    /// It's for projects. An agent's pack or a base isn't.
    pub is_for_projects: bool,
    /// The kinds that it's made for. `None` if the list can't be read, and then nobody knows what the pack is for.
    pub serves: Option<Vec<Arc<str>>>,
}

/// The kind of package that a memory pack is.
const MEMORY_PACK: &str = "memory-profile";

/// The answer to `catalog.installed`.
pub(crate) fn read_installed(body: &[u8]) -> Read<Installed> {
    let members = Members::of_answer(body)?;
    let rows = (members.list("packages")).ok_or_else(|| wrong("`packages` isn't a list"))?;
    let mut is_whole = true;
    let mut found: BTreeMap<_, Option<InstalledPack>> = BTreeMap::new();
    for raw in rows {
        let row = Members::of(raw);
        let named = (row.as_ref())
            .and_then(|row| Some((row.id("kind")?, row.id("name")?, row.id("version")?)));
        let (Some(row), Some((kind, name, version))) = (row, named) else {
            is_whole = false;
            continue;
        };
        let pack = (*kind == *MEMORY_PACK).then(|| {
            let id = PackId {
                name: name.clone(),
                version: version.clone(),
            };
            installed_pack(&row, id)
        });
        // Of two rows about the same version nobody knows which one is right.
        if let Some(twice) = found.get_mut(&(kind.clone(), name.clone(), version.clone())) {
            *twice = None;
            is_whole = false;
        } else {
            found.insert((kind, name, version), pack);
        }
    }
    Ok(Installed {
        packs: found.into_values().flatten().collect(),
        is_whole,
    })
}

fn installed_pack(row: &Members<'_>, id: PackId) -> InstalledPack {
    let profile = row.object("memory_profile");
    let serves = profile.as_ref().and_then(|profile| {
        // Without the list the pack is made for no kind by name. It can still be the default of one.
        if matches!(profile.get("serves"), Member::Absent) {
            return Some(Vec::new());
        }
        let one = |raw: &RawValue| serde_json::from_str(raw.get()).ok().and_then(self::id);
        profile.list("serves")?.into_iter().map(one).collect()
    });
    InstalledPack {
        id,
        title: row
            .text("title")
            .and_then(|title| readable(&title, limits::NAME)),
        is_certified: (row.object("publisher"))
            .is_some_and(|publisher| publisher.flag("first_party") == Some(true)),
        is_pinned: row.flag("pinned"),
        is_for_projects: profile
            .is_some_and(|profile| profile.text("role").as_deref() == Some("project")),
        serves,
    }
}

/// What a computer says about a change before it's made: the answer to `project.pack_change_preview`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Preview {
    /// The pack that is chosen for the project now.
    pub current: Option<PackId>,
    /// The pack that was asked about.
    pub target: Option<PackId>,
    /// How many memories fall outside. `None` if the computer can't count them now.
    pub outside: Option<u64>,
    pub default: DefaultSaid,
}

/// What a computer says about the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DefaultSaid {
    Pack(PackId, Origin),
    /// No pack fits, or several do.
    Nothing,
    /// It isn't there, or in words that this version of the app doesn't know.
    NotKnown,
}

pub(crate) fn read_preview(body: &[u8], project: &str) -> Read<Preview> {
    let members = about(body, project)?;
    // Without one of these two nobody knows what the count is about.
    for name in ["current_pack", "target_pack"] {
        if matches!(members.get(name), Member::Absent) {
            return Err(wrong("`current_pack` or `target_pack` isn't there"));
        }
    }
    let affected = members.get("affected");
    let outside = match (affected, members.object("count_unavailable")) {
        (Member::Value(_), None) => {
            let count = members.count("affected");
            Some(count.ok_or_else(|| wrong("`affected` isn't a count"))?)
        }
        (Member::Absent, Some(why)) if why.id("reason").is_some() => None,
        _ => return Err(wrong("neither a count nor why there's none")),
    };
    Ok(Preview {
        current: named_pack(members.get("current_pack"))?,
        target: named_pack(members.get("target_pack"))?,
        outside,
        default: default(&members),
    })
}

fn default(members: &Members<'_>) -> DefaultSaid {
    let read = || {
        let default = members.object("default")?;
        let from = match default.text("state")?.as_str() {
            "unresolved" | "conflict" => return Some(DefaultSaid::Nothing),
            "chosen" => match default.text("selected_by")?.as_str() {
                "domain_default" => Origin::KindDefault,
                "bundled_default" => Origin::BuiltIn,
                _ => return None,
            },
            _ => return None,
        };
        let pack = PackId {
            name: default.id("name")?,
            version: default.id("version")?,
        };
        Some(DefaultSaid::Pack(pack, from))
    };
    read().unwrap_or(DefaultSaid::NotKnown)
}

/// How the project stands after a change, by the word of the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Receipt {
    Kind(Option<Arc<str>>),
    Pack(Option<Chosen>),
}

/// Reads the answer to a change. One that doesn't name exactly what was wished is no yes. The second value says whether the
/// change has changed anything.
pub(crate) fn read_receipt(body: &[u8], project: &str, wish: &Wish) -> Read<(Receipt, bool)> {
    let members = about(body, project)?;
    let noop = (members.flag("noop")).ok_or_else(|| wrong("`noop` isn't there"))?;
    let receipt = match wish {
        Wish::Kind(_) => Receipt::Kind(kind(&members)?),
        Wish::Pack(_) | Wish::DefaultPack => Receipt::Pack(pack(&members)?),
    };
    let is_it = match (&receipt, wish) {
        (Receipt::Kind(its), Wish::Kind(wished)) => its == wished,
        (Receipt::Pack(Some(its)), Wish::Pack(wished)) => its.id == *wished,
        (Receipt::Pack(None), Wish::DefaultPack) => true,
        _ => false,
    };
    if !is_it {
        return Err(wrong("the answer is about another change"));
    }
    Ok((receipt, !noop))
}
