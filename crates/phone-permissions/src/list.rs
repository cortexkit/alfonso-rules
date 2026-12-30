//! What one computer allows: its last answer, and what an older one had that the new one doesn't disprove.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::Millis;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use service_answers::Why;

use crate::{
    held::{Grant, Held, read_row},
    json::{Members, Unexpected},
    limits, links,
    mail::{HeldMailRule, rule_of_a_row},
    rows::PermissionIdentity,
};

/// What an answer to `permissions.list_all` says.
pub(crate) enum Answer {
    /// The list is still the one whose version the question named.
    Unchanged {
        version: Option<Arc<str>>,
        parts: Parts,
    },
    /// All modules.
    Whole {
        version: Option<Arc<str>>,
        modules: Vec<Sent>,
        went_back: Option<WentBack>,
        parts: Parts,
    },
}

/// Whether every module that a computer has is in its answer.
///
/// **An answer that doesn't say that some are missing isn't proof that none is:** an older computer can't say it. See
/// [`follow`] for when it proves something all the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Parts {
    /// It doesn't say that one is missing.
    All,
    /// The member that would say it has a value that nobody knows. It counts as if it weren't there.
    Odd,
    /// The computer is still starting, and modules are missing that it can't name.
    Missing,
}

impl Parts {
    fn read(members: &Members<'_>) -> Self {
        match members.get("catalog_incomplete") {
            crate::json::Member::Absent => Self::All,
            _ if members.is_true("catalog_incomplete") => Self::Missing,
            _ => Self::Odd,
        }
    }

    /// For the record.
    pub fn unexpected(self) -> Option<Unexpected> {
        (self == Self::Odd).then(|| Unexpected::new("`catalog_incomplete` is there and not `true`"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct WentBack {
    pub to_ms: Millis,
    pub noticed_at_ms: Millis,
}

impl WentBack {
    pub fn read(raw: &RawValue) -> Option<Self> {
        let notice = Members::of(raw)?;
        let to_ms = notice.number("to_ms")?;
        let noticed_at_ms = notice.number("noticed_at_ms")?;
        (to_ms >= 0 && noticed_at_ms >= 0).then_some(Self {
            to_ms,
            noticed_at_ms,
        })
    }
}

/// One module as it stands in an answer.
pub(crate) struct Sent {
    module: HeldModule,
    /// The ids of the rows that can't be read. Such a permission isn't gone.
    unreadable_ids: HashSet<Arc<str>>,
    /// There is a row of which not even the id can be read. It can be any.
    has_nameless: bool,
}

/// One module of a computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct HeldModule {
    pub id: Arc<str>,
    pub standing: Standing,
    pub rows: Vec<Arc<Held>>,
    /// Evidence for display from these rows only, separate from the grants used by revoke or signing.
    #[serde(skip)]
    pub identities: HashMap<Arc<str>, PermissionIdentity>,
    /// Rows of an older answer that no later one has disproved.
    pub carried: Vec<Carried>,
    /// How many rows can't be read.
    pub unreadable: u32,
    /// The module couldn't read all of its own permissions.
    pub incomplete: bool,
    /// How many rows weren't written to the disk.
    pub not_kept: u32,
    /// Why the module couldn't be read or is off, as its answer says it. It's kept because an unchanged list doesn't say it again. It
    /// never says anything about the rows, and an old file has none.
    #[serde(
        default,
        deserialize_with = "read_why",
        skip_serializing_if = "Option::is_none"
    )]
    pub why: Option<Why>,
}

/// A reason on the disk that isn't one any more costs only itself.
fn read_why<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Why>, D::Error> {
    let raw = Option::<&RawValue>::deserialize(from)?;
    Ok(raw.and_then(|raw| serde_json::from_str(raw.get()).ok()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Carried {
    /// When it was seen last.
    pub seen_at: Option<Millis>,
    pub row: Arc<Held>,
}

/// Where the rows of a module come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Standing {
    /// From the module itself.
    Listed,
    /// From the memory of Approvals, because the module is off.
    Remembered { read_at: Option<Millis> },
    /// There are none: the module couldn't be read, or the answer uses a word that isn't known.
    Unread,
    /// The answer didn't name the module, and an older one did. Services come late after a start of the computer, and an
    /// older Approvals can't say that it hasn't seen all of them. So this is no proof that nothing is allowed there any more.
    Unnamed,
}

/// Reads an answer to `permissions.list_all`.
///
/// What can't be read costs as little as possible: a broken row costs that row, and an unknown word that module. But an
/// entry that doesn't name its module, or names it twice, makes the whole answer unusable, because nobody could say what is
/// missing.
pub(crate) fn read_answer(body: &[u8]) -> Result<Answer, Unexpected> {
    let members = Members::of_answer(body)?;
    let version = (members.text("version"))
        .filter(|version| !version.trim().is_empty() && version.len() <= limits::VERSION)
        .map(Into::into);
    let parts = Parts::read(&members);
    if members.is_true("unchanged") {
        return Ok(Answer::Unchanged { version, parts });
    }
    let modules = modules(&members)?
        .into_iter()
        .map(|(name, entry)| module(&entry, name))
        .collect();
    let went_back = match members.get("went_back") {
        crate::json::Member::Value(raw) => WentBack::read(raw),
        _ => None,
    };
    Ok(Answer::Whole {
        version,
        modules,
        went_back,
        parts,
    })
}

type Modules<'a> = Vec<(Arc<str>, Members<'a>)>;

fn modules<'a>(members: &Members<'a>) -> Result<Modules<'a>, Unexpected> {
    let sent = (members.list("modules"))
        .ok_or_else(|| Unexpected::new("the list `modules` is missing or not a list"))?;
    if sent.len() > limits::MODULES {
        return Err(Unexpected::new(format!("{} modules", sent.len())));
    }
    let mut names = HashSet::new();
    let mut modules = Vec::with_capacity(sent.len());
    for raw in sent {
        let entry = Members::of(raw);
        let name = entry.as_ref().and_then(|entry| entry.id("module"));
        let (Some(entry), Some(name)) = (entry, name) else {
            return Err(Unexpected::new("an entry of `modules` names no module"));
        };
        if !names.insert(name.clone()) {
            return Err(Unexpected::new("`modules` names a module twice"));
        }
        modules.push((name, entry));
    }
    Ok(modules)
}

/// A fresh, complete list of a module's grants, before the screen parser folds rows with the same id together.
pub(crate) fn listed_grants<'a>(body: &'a [u8], name: &str) -> Option<Vec<&'a RawValue>> {
    let members = Members::of_answer(body).ok()?;
    if members.is_true("unchanged") {
        return None;
    }
    let entry = modules(&members)
        .ok()?
        .into_iter()
        .find(|(id, _)| **id == *name);
    let Some((_, entry)) = entry else {
        // On a computer that is still starting it's only not there yet.
        return (Parts::read(&members) != Parts::Missing).then(Vec::new);
    };
    if entry.text("status").as_deref() != Some("ok")
        || (entry.has("incomplete") && !entry.is_false("incomplete"))
    {
        return None;
    }
    entry
        .list("grants")
        .filter(|rows| rows.len() <= limits::ROWS)
}

fn module(entry: &Members<'_>, id: Arc<str>) -> Sent {
    let (standing, from) = match entry.text("status").as_deref() {
        Some("ok") => (Standing::Listed, None),
        Some("unreachable") => {
            let last = entry.object("last_read");
            let read_at = last.as_ref().and_then(|last| last.number("read_at_ms"));
            (Standing::Remembered { read_at }, Some(last))
        }
        _ => (Standing::Unread, Some(None)),
    };
    let from = match &from {
        None => Some(entry),
        Some(last) => last.as_ref(),
    };
    let rows = from.and_then(|from| from.list("grants"));
    let standing = if rows.is_some() {
        standing
    } else {
        Standing::Unread
    };
    let mut sent = Sent {
        module: HeldModule {
            id,
            standing,
            rows: Vec::new(),
            identities: HashMap::new(),
            carried: Vec::new(),
            unreadable: 0,
            // Anything but a plain no means that something may be missing.
            incomplete: from
                .is_some_and(|from| from.has("incomplete") && !from.is_false("incomplete")),
            not_kept: 0,
            why: (standing != Standing::Listed)
                .then(|| entry.why())
                .flatten(),
        },
        unreadable_ids: HashSet::new(),
        has_nameless: false,
    };
    sent.read(rows.unwrap_or_default());
    sent
}

/// The rules about sending mail that one module of a computer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedMailRules {
    /// The rules, also those that forbid.
    pub rules: Vec<HeldMailRule>,
    /// These are surely all, by the module's own word, and each of its rows could be read. **Only then a rule that isn't here isn't
    /// there either.**
    pub is_whole: bool,
}

/// The rules about sending mail in an answer to `permissions.list_all`, for the sheet that has made one and doesn't know what became
/// of it. The question has to name [`CLIENT_FEATURES`](crate::CLIENT_FEATURES): without them a computer leaves out who may write to
/// whom, and doesn't say that rows are missing.
///
/// `None` when the answer can't be read, or when the module itself wasn't read for it. An older list proves nothing.
pub fn listed_mail_rules(body: &[u8], module: &str) -> Option<ListedMailRules> {
    let Ok(Answer::Whole { modules, .. }) = read_answer(body) else {
        return None;
    };
    let its = modules.into_iter().find(|its| *its.module.id == *module)?;
    if its.module.standing != Standing::Listed {
        return None;
    }
    let entries = Members::of_answer(body).ok()?.list("modules")?;
    let entries = entries.into_iter().filter_map(Members::of);
    let mut entries = entries.filter(|entry| entry.text("module").as_deref() == Some(module));
    let rows = entries.next()?.list("grants")?.into_iter();
    Some(ListedMailRules {
        rules: (rows.filter_map(|raw| rule_of_a_row(raw, module))).collect(),
        is_whole: its.module.is_complete(),
    })
}

impl Sent {
    fn read(&mut self, rows: Vec<&RawValue>) {
        let links = if rows.len() <= limits::ROWS {
            links::checked(&rows)
        } else {
            HashMap::new()
        };
        let module = &mut self.module;
        module.rows.reserve(rows.len().min(limits::ROWS));
        let mut seen: HashSet<Arc<str>> = HashSet::new();
        for (index, raw) in rows.iter().enumerate() {
            if index == limits::ROWS {
                // Each of these can be one that was there before.
                self.has_nameless = true;
                module.unreadable += u32::try_from(rows.len() - index).unwrap_or(u32::MAX);
                break;
            }
            match read_row(raw, &module.id) {
                Ok((row, identity)) if seen.insert(row.id.clone()) => {
                    if let Some(identity) = identity {
                        module.identities.insert(row.id.clone(), identity);
                    }
                    module.rows.push(Arc::new(row));
                }
                // A second one with the same id can't be shown: nobody could say which of them a revoke would end.
                Ok((row, _)) => {
                    module.unreadable += 1;
                    self.unreadable_ids.insert(row.id);
                }
                Err(unreadable) => {
                    module.unreadable += 1;
                    match unreadable.id {
                        Some(id) => _ = self.unreadable_ids.insert(id),
                        None => self.has_nameless = true,
                    }
                }
            }
        }
        // A malformed copy with a readable id can precede the good one, too.
        if !self.unreadable_ids.is_empty() {
            for row in &mut module.rows {
                if self.unreadable_ids.contains(&row.id) {
                    module.identities.remove(&row.id);
                    Arc::make_mut(row).ambiguous = true;
                }
            }
        }
        if !links.is_empty() {
            let readable: HashSet<_> = (module.rows.iter())
                .filter(|row| !row.ambiguous && row.kept.is_none())
                .map(|row| row.id.clone())
                .collect();
            for row in &mut module.rows {
                if readable.contains(&row.id)
                    && let Some(parent) = links.get(&*row.id)
                    && let Some(parent) = readable.get(parent.as_str())
                {
                    Arc::make_mut(row).ends_with_row = Some(parent.clone());
                }
            }
        }
    }

    /// Whether a permission that isn't in this answer is gone. Approvals takes a row out of its memory only when the module
    /// has confirmed that it's gone, so the memory proves it as well as the module does.
    fn disproves(&self, id: &str) -> bool {
        let is_read = matches!(
            self.module.standing,
            Standing::Listed | Standing::Remembered { .. }
        );
        is_read
            && !self.module.incomplete
            && !self.has_nameless
            && !self.unreadable_ids.contains(id)
    }
}

impl HeldModule {
    /// Whether the phone has ever heard that something is allowed there.
    fn had_something(&self) -> bool {
        self.standing == Standing::Unnamed
            || !self.rows.is_empty()
            || !self.carried.is_empty()
            || self.unreadable > 0
            || self.incomplete
            || self.not_kept > 0
    }

    /// Whether these are surely all permissions of the module, by its own word.
    pub(crate) fn is_complete(&self) -> bool {
        self.standing == Standing::Listed
            && !self.incomplete
            && self.unreadable == 0
            && self.not_kept == 0
            && self.carried.is_empty()
    }

    /// Whether a permission that isn't here isn't there either.
    pub(crate) fn is_proof(&self) -> bool {
        let is_read = matches!(
            self.standing,
            Standing::Listed | Standing::Remembered { .. }
        );
        is_read && !self.incomplete && self.unreadable == 0 && self.not_kept == 0
    }

    /// The permission with this id, and when it was seen if it's an old one.
    pub(crate) fn find(&self, id: &str) -> Option<(&Arc<Held>, Option<Option<Millis>>)> {
        let row = self.rows.iter().find(|row| *row.id == *id);
        row.map(|row| (row, None)).or_else(|| {
            let carried = self.carried.iter().find(|old| *old.row.id == *id);
            carried.map(|old| (&old.row, Some(old.seen_at)))
        })
    }

    /// The shared permissions that aren't removed here.
    pub(crate) fn grants(&self) -> impl Iterator<Item = &Grant> {
        let all = (self.rows.iter()).chain(self.carried.iter().map(|old| &old.row));
        all.filter(|row| row.kept.is_none())
            .filter_map(|row| row.grant())
    }
}

/// Puts a new answer in the place of the old one. **Whatever was allowed and isn't disproved stays,** with the moment at
/// which it was seen last.
///
/// `are_all_named` says that the new answer proves that a module which it doesn't name isn't there any more: the one before
/// said that some were missing, so this computer can say it, and now it doesn't.
pub(crate) fn follow(
    old: Vec<HeldModule>,
    old_checked_at: Option<Millis>,
    new: Vec<Sent>,
    are_all_named: bool,
) -> Vec<HeldModule> {
    let mut old: HashMap<Arc<str>, HeldModule> =
        old.into_iter().map(|one| (one.id.clone(), one)).collect();
    let mut all = Vec::with_capacity(new.len());
    for sent in new {
        let before = old.remove(&sent.module.id);
        let mut module = match before {
            Some(before) => carry(before, old_checked_at, sent),
            None => sent.module,
        };
        module.rows.shrink_to_fit();
        all.push(module);
    }
    if are_all_named {
        old.clear();
    }
    // In the order of their ids, as the computer sends them.
    let mut unnamed: Vec<HeldModule> =
        (old.into_values().filter(HeldModule::had_something)).collect();
    unnamed.sort_by(|one, other| one.id.cmp(&other.id));
    for before in unnamed {
        let nothing = Sent {
            module: HeldModule {
                id: before.id.clone(),
                standing: Standing::Unnamed,
                rows: Vec::new(),
                identities: HashMap::new(),
                carried: Vec::new(),
                unreadable: 0,
                incomplete: false,
                not_kept: 0,
                why: None,
            },
            unreadable_ids: HashSet::new(),
            has_nameless: false,
        };
        all.push(carry(before, old_checked_at, nothing));
    }
    all
}

fn carry(before: HeldModule, checked_at: Option<Millis>, sent: Sent) -> HeldModule {
    let seen_at = match before.standing {
        Standing::Remembered { read_at } => read_at,
        _ => checked_at,
    };
    let is_there: HashSet<Arc<str>> = (sent.module.rows.iter())
        .map(|row| row.id.clone())
        .collect();
    let stays = |row: &Arc<Held>| !is_there.contains(&row.id) && !sent.disproves(&row.id);
    let rows = (before.rows.into_iter())
        .map(|row| Carried { seen_at, row })
        .chain(before.carried);
    let carried: Vec<Carried> = rows
        .filter(|old| stays(&old.row))
        .take(limits::ROWS)
        .map(|mut old| {
            if old.row.ends_with_row.is_some() {
                Arc::make_mut(&mut old.row).ends_with_row = None;
            }
            old
        })
        .collect();
    let not_kept = if sent.disproves("") {
        0
    } else {
        before.not_kept
    };
    HeldModule {
        carried,
        not_kept,
        ..sent.module
    }
}
