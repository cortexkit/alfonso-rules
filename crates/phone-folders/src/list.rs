//! Reads the list of a computer, and says of each folder whether anybody can say for certain which one it is.
//!
//! **One entry that isn't clear never makes another one unclear, and never disappears without a word.** But a folder that stands
//! there twice, or that looks like another one, is never offered: a yes could go to the one that the person didn't mean.

use std::{collections::HashMap, sync::Arc};

use phone_approval::{Part, PathStep, is_plain_to_see, one_line, path_steps};
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::{
    limits,
    page::{Kind, RowKey},
};

/// One folder in one registration. What is approved is exactly this.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Target {
    pub kind: Kind,
    /// The id of the project or the workspace.
    pub owner: Arc<str>,
    /// The path as the computer has sent it.
    pub path: Arc<str>,
    /// For a project the number of the registration, for a workspace the id of the folder in the computer's file system. Both are
    /// others when the folder is replaced.
    pub registration: Arc<str>,
}

impl Target {
    /// The parameters of the approval. Both operations refuse any other member, and an older computer refuses `expected_root`.
    pub fn params(&self, names_path: bool) -> String {
        let mut params = match self.kind {
            Kind::Project => json!({
                "root": &*self.path,
                "expected_registration_epoch": &*self.registration,
            }),
            Kind::Workspace => json!({
                "workspaceId": &*self.owner,
                "expected_file_id": &*self.registration,
            }),
        };
        if names_path && self.kind == Kind::Workspace {
            // A folder that was only moved keeps its id.
            params["expected_root"] = json!(&*self.path);
        }
        params.to_string()
    }

    /// Whether this answer says that exactly this folder is approved. One about another folder, or one that can't be read, says
    /// nothing.
    pub fn is_confirmed_by(&self, body: &[u8]) -> bool {
        let Some(answer) = members(body) else {
            return false;
        };
        let is = |name: &str, expected: &str| text(&answer, name) == Some(expected);
        match self.kind {
            Kind::Project => {
                is("canonicalRoot", &self.path) && is("registrationEpoch", &self.registration)
            }
            Kind::Workspace => {
                is("workspaceId", &self.owner)
                    && is("root", &self.path)
                    && approval(&answer) == Some("approved")
            }
        }
    }
}

/// A folder as the page shows it.
#[derive(Debug)]
pub(crate) struct Folder {
    pub key: RowKey,
    pub kind: Kind,
    /// The id of its project or workspace, if its entry has one.
    pub owner: Option<Arc<str>>,
    pub name: Arc<[Part]>,
    pub steps: Arc<[PathStep]>,
    pub stands: Stands,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Approved(Target),
    Unapproved(Target),
    NotClear,
}

impl Folder {
    pub fn target(&self) -> Option<&Target> {
        match &self.stands {
            Stands::Approved(target) | Stands::Unapproved(target) => Some(target),
            Stands::NotClear => None,
        }
    }
}

/// What a list says about a folder that somebody has seen before.
pub(crate) enum Found<'a> {
    Approved,
    Unapproved(&'a Folder),
    /// It isn't there any more as it was.
    Changed,
    /// The list can't tell.
    NotClear,
}

/// The last list of a computer.
#[derive(Debug, Default)]
pub(crate) struct List {
    pub folders: Vec<Folder>,
    /// Entries that can't be shown.
    pub unreadable: u32,
    /// The kinds of which every entry was read. Only then a folder that isn't there is gone.
    whole: Vec<Kind>,
    /// The projects that have exactly one entry, with the number of its folders that can't be shown.
    projects: HashMap<Arc<str>, u32>,
}

impl List {
    /// `None` if it isn't a list of folders at all.
    pub fn read(body: &[u8]) -> Option<Self> {
        let answer = members(body)?;
        let projects = answer.get("projects")?.as_array()?;
        let workspaces = answer.get("workspaces")?.as_array()?;
        let mut list = Self::default();
        list.take(Kind::Workspace, workspaces, workspace);
        list.take(Kind::Project, projects, project);
        Some(list)
    }

    fn take(&mut self, kind: Kind, entries: &[Value], read: fn(&Map<String, Value>) -> Entry) {
        let read = |entry: &Value| entry.as_object().map(read).unwrap_or_default();
        let entries: Vec<Entry> = entries.iter().map(read).collect();
        let is_whole = entries.iter().all(|entry| entry.unreadable == 0);
        // One without an id could be a second entry of any other one.
        let has_nameless = entries.iter().any(|entry| entry.id.is_none());
        let mut ids: HashMap<&str, u32> = HashMap::new();
        let mut looks: HashMap<String, u32> = HashMap::new();
        for entry in &entries {
            if let Some(id) = &entry.id {
                *ids.entry(id).or_default() += 1;
            }
            let paths = (entry.folders.iter().map(|folder| &folder.path)).chain(&entry.stray);
            for path in paths {
                *looks.entry(look(path)).or_default() += 1;
            }
        }
        let mut keys: HashMap<String, u32> = HashMap::new();
        let mut left_out = 0;
        let mut count = 0;
        for entry in &entries {
            self.unreadable += entry.unreadable;
            let id: Option<Arc<str>> = entry.id.as_deref().map(Into::into);
            let mut not_shown = entry.unreadable;
            for folder in &entry.folders {
                count += 1;
                if count > limits::FOLDERS {
                    left_out += 1;
                    not_shown += 1;
                    continue;
                }
                let is_one = entry.id.as_deref().is_some_and(|id| ids[id] == 1)
                    && looks[&look(&folder.path)] == 1
                    && is_plain_to_see(&folder.path);
                let target = (entry.id.as_ref().zip(folder.registration.as_ref()))
                    .filter(|_| is_one)
                    .map(|(owner, registration)| Target {
                        kind,
                        owner: owner.clone(),
                        path: folder.path.clone(),
                        registration: registration.clone(),
                    });
                let stands = match (target, folder.is_approved) {
                    (Some(target), Some(true)) => Stands::Approved(target),
                    (Some(target), Some(false)) if !has_nameless => Stands::Unapproved(target),
                    _ => Stands::NotClear,
                };
                // Two rows never have the same key, however broken the list is.
                let owner = entry.id.as_deref().unwrap_or_default();
                let registration = folder.registration.as_deref().unwrap_or_default();
                let key = format!("{kind:?}\n{owner}\n{registration}\n{}", folder.path);
                let same = keys.entry(key.clone()).or_default();
                *same += 1;
                let key = format!("{same}\n{key}");
                self.folders.push(Folder {
                    key: RowKey(key.into()),
                    kind,
                    owner: id.clone(),
                    name: one_line(entry.name.as_deref().unwrap_or_default()).into(),
                    steps: path_steps(&folder.path).into(),
                    stands,
                });
            }
            if let Some(id) = id.filter(|id| kind == Kind::Project && ids[&**id] == 1) {
                self.projects.insert(id, not_shown);
            }
        }
        self.unreadable += left_out;
        if is_whole && left_out == 0 {
            self.whole.push(kind);
        }
    }

    /// Whether the computer has said that there is no folder.
    pub fn is_empty(&self) -> bool {
        self.folders.is_empty() && self.whole.len() == 2
    }

    /// How many folders of this project can't be shown. `None` if the list doesn't say which folders it has: the project isn't there, or
    /// two entries have its id.
    pub fn unreadable_of(&self, project: &str) -> Option<u32> {
        self.projects.get(project).copied()
    }

    pub fn find(&self, target: &Target) -> Found<'_> {
        let found = (self.folders.iter()).find(|folder| folder.target() == Some(target));
        match found {
            Some(folder) if matches!(folder.stands, Stands::Approved(_)) => Found::Approved,
            Some(folder) => Found::Unapproved(folder),
            None => {
                let its = |folder: &&Folder| {
                    folder.kind == target.kind && folder.stands == Stands::NotClear
                };
                let steps: Arc<[PathStep]> = path_steps(&target.path).into();
                let is_unclear = (self.folders.iter().filter(its)).any(|it| it.steps == steps);
                match is_unclear || !self.whole.contains(&target.kind) {
                    true => Found::NotClear,
                    false => Found::Changed,
                }
            }
        }
    }
}

/// A project or a workspace, as far as it could be read.
struct Entry {
    id: Option<Arc<str>>,
    name: Option<String>,
    folders: Vec<Sent>,
    /// Paths that the entry names somewhere and doesn't list. They can still be the second entry of a folder.
    stray: Vec<Arc<str>>,
    unreadable: u32,
}

/// What an entry becomes that isn't even an object.
impl Default for Entry {
    fn default() -> Self {
        Self {
            id: None,
            name: None,
            folders: Vec::new(),
            stray: Vec::new(),
            unreadable: 1,
        }
    }
}

struct Sent {
    path: Arc<str>,
    /// Only if the computer knows the folder for certain.
    registration: Option<Arc<str>>,
    is_approved: Option<bool>,
}

fn project(from: &Map<String, Value>) -> Entry {
    let id = id(from, "projectId");
    let mut unreadable = u32::from(id.is_none());
    let mut list = |name: &str| {
        let list = from.get(name).and_then(Value::as_array);
        unreadable += u32::from(list.is_none());
        list.map(Vec::as_slice).unwrap_or_default()
    };
    let (roots, records) = (list("roots"), list("rootRecords"));
    let records: Vec<(&str, &Map<String, Value>)> = (records.iter())
        .filter_map(Value::as_object)
        .filter_map(|record| Some((text(record, "root")?, record)))
        .collect();
    let mut folders = Vec::new();
    for root in roots {
        let Some(path) = root.as_str() else {
            unreadable += 1;
            continue;
        };
        let mut its = (records.iter()).filter(|(root, _)| *root == path);
        let record = match (its.next(), its.next()) {
            (Some((_, record)), None) => Some(record),
            _ => None,
        };
        let registration = record
            .filter(|record| text(record, "identity") == Some("bound"))
            .and_then(|record| text(record, "registrationEpoch"))
            .filter(|number| number.len() == 32 && number.bytes().all(|b| b.is_ascii_hexdigit()));
        folders.push(Sent {
            path: path.into(),
            registration: registration.map(Into::into),
            is_approved: record.and_then(|record| is_approved(record)),
        });
    }
    let is_listed = |path: &str| folders.iter().any(|folder| *folder.path == *path);
    let stray: Vec<Arc<str>> = (records.iter())
        .filter(|(root, _)| !is_listed(root))
        .map(|(root, _)| (*root).into())
        .collect();
    unreadable += u32::try_from(stray.len()).unwrap_or(u32::MAX);
    Entry {
        id,
        name: text(from, "name").map(Into::into),
        folders,
        stray,
        unreadable,
    }
}

fn workspace(from: &Map<String, Value>) -> Entry {
    let id = id(from, "workspaceId");
    let mut unreadable = u32::from(id.is_none());
    let mut folders = Vec::new();
    match from.get("root") {
        // A workspace needn't have a folder.
        Some(Value::Null) => {}
        Some(Value::String(path)) => folders.push(Sent {
            path: path.as_str().into(),
            registration: self::id(from, "fileId"),
            is_approved: is_approved(from),
        }),
        _ => unreadable += 1,
    }
    Entry {
        id,
        name: text(from, "name").map(Into::into),
        folders,
        stray: Vec::new(),
        unreadable,
    }
}

/// How a path looks: "é" as one character and as two are the same to a reader.
fn look(path: &str) -> String {
    path.nfc().collect()
}

/// The members of an answer, bare or inside `{"result": ...}`.
fn members(body: &[u8]) -> Option<Map<String, Value>> {
    if body.len() > limits::ANSWER {
        return None;
    }
    let Ok(Value::Object(mut answer)) = serde_json::from_slice(body) else {
        return None;
    };
    match answer.get_mut("result") {
        Some(Value::Object(result)) => Some(std::mem::take(result)),
        Some(_) => None,
        None => Some(answer),
    }
}

fn text<'a>(from: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    from.get(name)?.as_str()
}

/// Something that is only compared and sent back.
fn id(from: &Map<String, Value>, name: &str) -> Option<Arc<str>> {
    let id = text(from, name)?;
    (!id.trim().is_empty()).then(|| id.into())
}

fn approval(from: &Map<String, Value>) -> Option<&str> {
    text(from.get("approval")?.as_object()?, "state")
}

/// `None` for a word that this version doesn't know.
fn is_approved(from: &Map<String, Value>) -> Option<bool> {
    match approval(from)? {
        "approved" => Some(true),
        "unapproved" => Some(false),
        _ => None,
    }
}
