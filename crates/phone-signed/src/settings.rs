//! The card of a change of the computer's settings.
//!
//! **What is signed here is only a digest of the plan, and nobody but the computer can work it out,** because it covers
//! things that never leave it. So the facts come from the card, and the card alone says that they belong to that digest.
//! That's why nothing on it may go unread: each member is either in the facts, or the card can only be declined.

use crate::{
    card::{Choice, Expected, Facts, Frame, Offer, OnlyNo, Reach, Reading, What},
    hidden::{all_visible, hides},
    json::{Json, has_twice},
    keys::is_hex,
    value::{Compared, Value, compare},
};

const MAX_ROWS: usize = 64;
const MAX_PROGRAMS: usize = 16;
const MAX_ID: usize = 128;
const MAX_WORD: usize = 64;
const MAX_PATH: usize = 1_024;
const MAX_PROSE: usize = 512;
const MAX_VALUE: usize = 4_096;

/// A change of the computer's settings. "This computer's settings" asks for it, never a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// How often the card has come back because its answer couldn't be verified. Signed.
    pub round: u64,
    /// Why the last answer couldn't be verified: `time`, `plan`, `decision`, `signature` or `key`. Nothing was changed then.
    pub unverified: Option<String>,
    /// The computer's digest of the whole plan. Signed.
    pub plan_digest: String,
    /// The version of the settings that it changes. Signed.
    pub base_revision: String,
    /// The settings that change.
    pub changes: Vec<Change>,
    /// How it takes effect. `None` if the card doesn't say so, and then it can only be declined.
    pub effect: Option<TakesEffect>,
    /// The ids of the projects that it touches.
    pub projects: Vec<String>,
    /// Changes of what is permitted, and settings files that change without a setting.
    pub policies: Vec<Policy>,
    /// Modules that will start with other programs.
    pub starts: Vec<ModuleStart>,
    /// The settings files that are written or accepted.
    pub files: Vec<File>,
    /// The safety level that it sets for the whole computer.
    pub safety_level: Option<SafetyLevelChange>,
    /// A module whose settings can't be read and are replaced completely.
    pub replaces: Option<ReplacesUnreadable>,
    /// The names of the parts that this app isn't shown or doesn't know. If there's one, the card can only be declined.
    pub not_shown: Vec<String>,
}

/// One setting that changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The module it belongs to. `daemon` is CortexKit's own core.
    pub module_id: String,
    /// The project it's for. `None`: not for a single project.
    pub project_id: Option<String>,
    /// Which setting.
    pub path: String,
    /// The value before.
    pub old: Value,
    /// The value afterwards.
    pub new: Value,
    /// Whether they differ.
    pub compared: Compared,
    /// Where the old value comes from.
    pub old_source: Source,
    /// Where the new one comes from.
    pub new_source: Source,
    /// When it takes effect.
    pub applies: Applies,
    /// It could take effect at once, but its module holds it back until this happens.
    pub held_until: Option<Transition>,
}

/// Where a value comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Nobody has set it.
    Default,
    /// The person's own setting.
    User,
    /// A setting of the workspace.
    Workspace,
    /// A setting of the project.
    Project,
    /// A word that this version doesn't know. The card can only be declined.
    Other(String),
}

/// When a setting takes effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Applies {
    /// At once.
    Live,
    /// When the module restarts.
    ModuleRestart,
    /// When CortexKit restarts.
    DaemonRestart,
    /// When the module starts the next time.
    NextStart,
    /// When the module's connections have been opened again.
    RouteRebind,
    /// For chats that begin afterwards.
    NewSessions,
    /// A word that this version doesn't know. The card can only be declined.
    Other(String),
}

/// What happens to a module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    /// Nothing, it takes the change at once.
    Live,
    /// It restarts.
    ModuleRestart,
    /// Its open connections close and open again.
    RouteRebind,
    /// Nothing until it starts the next time.
    NextStart,
    /// Nothing until CortexKit restarts.
    DaemonRestart,
}

/// How the whole change takes effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakesEffect {
    /// The earlier version of the settings that it goes back to. `None`: it's an ordinary change.
    pub rolls_back_to: Option<String>,
    /// What happens to each module.
    pub modules: Vec<ModuleEffect>,
    /// The computer compares what runs with the new settings afterwards, so modules may start, stop or restart.
    pub reconciles: bool,
    /// The programs that would run after going back.
    pub programs: Vec<RollbackProgram>,
}

/// What happens to one module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleEffect {
    /// Which one.
    pub module_id: String,
    /// What happens.
    pub transition: Transition,
    /// All its new settings take effect together.
    pub all_together: bool,
    /// It isn't running, and it waits until it starts.
    pub waits_for_start: bool,
    /// It waits until CortexKit restarts.
    pub waits_for_daemon: bool,
    /// Settings that could take effect at once and wait with the rest.
    pub held: Vec<String>,
    /// The computer's own words about it, in English and for developers. **A page leaves them out:** each transition that can be read here has its own
    /// sentence in `approval-words`, which says the same in the person's language. A plan with another transition can't be read at all.
    pub explanation: String,
}

/// A program that would run after going back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollbackProgram {
    /// The module that starts it.
    pub module_id: String,
    /// What it's for.
    pub input: String,
    /// The one that was allowed then.
    pub approved_then: ProgramFile,
    /// The one that is there now.
    pub on_disk_now: ProgramFile,
}

/// A program as a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramFile {
    /// There's none.
    Absent,
    /// This one.
    File {
        /// Its path.
        program: String,
        /// The digest of its contents.
        sha256: String,
    },
    /// Something that this version doesn't understand. The card can only be declined.
    Other(Value),
}

/// A change beside the settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Policy {
    /// What a module says that it needs.
    Declaration {
        /// Which module.
        module_id: String,
        /// Each part of it.
        entries: Vec<Entry>,
        /// There was none before.
        is_new: bool,
        /// There's none afterwards.
        is_gone: bool,
        /// The computer's words.
        reason: Option<String>,
    },
    /// CortexKit's own settings file.
    OwnSettings {
        /// Each part of it that the card names. The rest of the file stays as it is. `None` if it's hidden.
        entries: Option<Vec<Entry>>,
        /// The computer's words.
        reason: Option<String>,
    },
    /// The program that a module was checked with.
    ReviewedProgram {
        /// Which module.
        module_id: String,
        /// The one before, if any.
        old: Option<String>,
        /// The one afterwards, if any.
        new: Option<String>,
        /// The computer's words.
        reason: Option<String>,
    },
    /// A settings file that changes without any setting changing.
    LayerFile {
        /// Which module.
        module_id: String,
        /// Whose settings the file holds, for example `user`.
        layer: String,
        /// The file before.
        old: FileState,
        /// The file afterwards.
        new: FileState,
    },
}

/// One part of a declaration or of a settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The names that lead to it, from the outside in.
    pub path: Vec<String>,
    /// The value before. `None`: it wasn't there.
    pub old: Option<Value>,
    /// The value afterwards. `None`: it's gone.
    pub new: Option<Value>,
    /// Whether they differ.
    pub compared: Compared,
}

/// A file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileState {
    /// It isn't there.
    Absent,
    /// It is.
    There {
        /// The digest of its contents.
        sha256: String,
        /// Its size.
        bytes: u64,
    },
}

/// A module that will start with something else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleStart {
    /// Which one.
    pub module_id: String,
    /// Where that comes from, if the card says so.
    pub origin: Option<Source>,
    /// Its programs.
    pub programs: Vec<ProgramChange>,
    /// Its program has changed since the version that this goes to. It restarts on the program that's on the disk now.
    pub changed_since_target: bool,
    /// It runs an older program. It restarts on the program of this plan.
    pub changed_since_active: bool,
}

/// A program that changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramChange {
    /// What it's for.
    pub input: String,
    /// The one before.
    pub old: Launch,
    /// The one afterwards.
    pub new: Launch,
}

/// How a program is started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Launch {
    /// Not at all.
    Absent,
    /// Like this.
    Program {
        /// The program.
        program: String,
        /// What it's started with, each part for itself. A part can hold spaces, so the page mustn't join them.
        arguments: Vec<String>,
    },
    /// Something that this version doesn't understand. The card can only be declined.
    Other(Value),
}

/// A settings file of a project or a workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The module whose settings it holds.
    pub module_id: String,
    /// What happens.
    pub operation: FileOperation,
    /// Whether it belongs to a project or a workspace.
    pub scope: FileScope,
    /// Which one.
    pub scope_id: String,
    /// The folder.
    pub folder: String,
    /// The file in it.
    pub file: String,
}

/// What happens to a settings file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOperation {
    /// The computer writes the change into it.
    Write,
    /// A person or a Fonso has changed it, and it's accepted as it is.
    Adopt,
    /// A person or a Fonso has deleted it, and that's accepted.
    Removed,
}

/// Whom a settings file belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileScope {
    /// A project.
    Project,
    /// A workspace.
    Workspace,
}

/// A change of the safety level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SafetyLevelChange {
    /// The one before. `None`: the computer doesn't say. It can be the same as the new one.
    pub old: Option<SafetyLevel>,
    /// The one afterwards, never [`SafetyLevel::Custom`].
    pub new: SafetyLevel,
}

/// How much modules may do without asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafetyLevel {
    /// Open.
    Open,
    /// Balanced.
    Balanced,
    /// Careful.
    Careful,
    /// Locked.
    Locked,
    /// The settings matched none of them.
    Custom,
}

/// Settings that can't be read, and that a yes replaces completely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplacesUnreadable {
    /// The module.
    pub module_id: String,
    /// The computer's words about why they can't be read.
    pub message: String,
    /// The file, if it's known.
    pub path: Option<String>,
}

pub(crate) fn read(mut frame: Frame<'_>) -> Reading {
    let made_at_ms = frame.made_at_ms();
    let round = match frame.members.json("round") {
        Ok(None) => Some(0),
        Ok(Some(round)) => round.integer(),
        Err(_) => None,
    };
    let plan = frame.members.json("configPlan").ok().flatten();
    let plan = plan.filter(|plan| matches!(plan, Json::Object(_)));
    let (Some(round), Some(plan)) = (round, plan) else {
        let part = if round.is_none() {
            "round"
        } else {
            "configPlan"
        };
        frame.only_no.push(OnlyNo::Unreadable(part));
        return frame.finish(None, Vec::new(), round);
    };
    let hidden = hides(&plan);
    let plan = if hidden { all_visible(&plan) } else { plan };
    if hidden {
        frame.only_no.push(OnlyNo::HiddenCharacters);
    }
    let unverified = frame.members.json("unverified");
    let Some(mut settings) = settings(&plan, round, &mut frame.only_no) else {
        return frame.finish(None, Vec::new(), Some(round));
    };
    match unverified {
        Ok(None) => {}
        Ok(Some(why)) if why.member("code").and_then(Json::text).is_some_and(is_word) => {
            settings.unverified = why.member("code").and_then(Json::text).map(str::to_owned);
        }
        _ => frame.only_no.push(OnlyNo::Unreadable("unverified")),
    }
    frame.check_options(&[
        Expected::new("approve", "choose"),
        Expected::new("decline", "decline"),
    ]);
    let offer = Offer {
        option: "approve".to_owned(),
        choice: Choice {
            id: "approve".to_owned(),
            lasts: None,
            workers: None,
            reach: Reach::ThisComputer,
            reaches_far: false,
            grant_id: None,
        },
        what: What::Plan {
            round,
            plan_digest: settings.plan_digest.clone(),
            base_revision: settings.base_revision.clone(),
            made_at_ms,
        },
    };
    frame.finish(Some(Facts::Settings(settings)), vec![offer], Some(round))
}

fn is_word(text: &str) -> bool {
    (1..=MAX_WORD).contains(&text.len()) && text.bytes().all(|sign| sign.is_ascii_graphic())
}

const MEMBERS: [&str; 11] = [
    "plan_digest",
    "base_revision",
    "changes",
    "apply",
    "affected_projects",
    "policy_changes",
    "launch_manifests",
    "files",
    "safety_level",
    "replaces_unreadable_settings",
    "other_sections",
];

/// Reads each section for itself, so that the page can show as much as possible of a card that can only be declined. `None`
/// if not even what would be signed can be read.
fn settings(plan: &Json, round: u64, only_no: &mut Vec<OnlyNo>) -> Option<Settings> {
    let Some((plan_digest, base_revision)) = text(plan, "plan_digest", MAX_ID)
        .zip(text(plan, "base_revision", MAX_WORD).filter(|digits| is_decimal(digits)))
    else {
        only_no.push(OnlyNo::Unreadable("plan_digest"));
        return None;
    };
    let mut section = Sections { plan, only_no };
    let effect = section.needed("apply", takes_effect);
    let mut changes = section
        .needed("changes", |rows| list(rows, 0, MAX_ROWS, change))
        .unwrap_or_default();
    for change in &mut changes {
        change.held_until = effect
            .as_ref()
            .and_then(|effect| held_until(change, effect));
    }
    let projects = section.optional("affected_projects", |ids| {
        let ids = list(ids, 0, MAX_ROWS, |id| bounded(id, MAX_ID))?;
        distinct(&ids, |id| id.clone()).then_some(ids)
    });
    let policies = section.optional("policy_changes", |rows| list(rows, 0, MAX_ROWS, policy));
    let starts = section.optional("launch_manifests", |rows| {
        let rows = list(rows, 0, MAX_ROWS, module_start)?;
        distinct(&rows, |row| row.module_id.clone()).then_some(rows)
    });
    let files = section.optional("files", |rows| {
        let rows = list(rows, 1, MAX_ROWS, file)?;
        let same_place = |row: &File| {
            let place = (
                row.module_id.clone(),
                row.scope_id.clone(),
                row.folder.clone(),
            );
            (place, row.file.clone(), row.scope == FileScope::Project)
        };
        distinct(&rows, same_place).then_some(rows)
    });
    let safety_level = section.optional("safety_level", safety_level);
    let replaces = section.optional("replaces_unreadable_settings", replaces_unreadable);
    let settings = Settings {
        round,
        unverified: None,
        plan_digest,
        base_revision,
        changes,
        effect,
        projects: projects.unwrap_or_default(),
        policies: policies.unwrap_or_default(),
        starts: starts.unwrap_or_default(),
        files: files.unwrap_or_default(),
        safety_level,
        replaces,
        not_shown: not_shown(plan),
    };
    if !settings.not_shown.is_empty() {
        only_no.push(OnlyNo::MoreThanShown);
    }
    only_no.extend(settings.doubts());
    Some(settings)
}

/// The names of what this version isn't told or doesn't know.
fn not_shown(plan: &Json) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    if let Json::Object(members) = plan {
        let unknown = (members.iter()).filter(|(name, _)| !MEMBERS.contains(&name.as_str()));
        names.extend(unknown.map(|(name, _)| name.clone()));
    }
    match plan.member("other_sections") {
        None => {}
        Some(Json::Object(sections)) => {
            for (name, section) in sections {
                match (name.as_str(), section.list()) {
                    ("not_shown", Some(left_out)) if !left_out.is_empty() => {
                        names.extend(
                            left_out
                                .iter()
                                .map(|name| name.text().unwrap_or("?").to_owned()),
                        );
                    }
                    _ => names.push(name.clone()),
                }
            }
        }
        Some(_) => names.push("other_sections".to_owned()),
    }
    names
}

struct Sections<'a> {
    plan: &'a Json,
    only_no: &'a mut Vec<OnlyNo>,
}

impl Sections<'_> {
    fn needed<T>(
        &mut self,
        name: &'static str,
        read: impl FnOnce(&Json) -> Option<T>,
    ) -> Option<T> {
        if self.plan.member(name).is_none() {
            self.only_no.push(OnlyNo::Unreadable(name));
        }
        self.optional(name, read)
    }

    fn optional<T>(
        &mut self,
        name: &'static str,
        read: impl FnOnce(&Json) -> Option<T>,
    ) -> Option<T> {
        let section = self.plan.member(name)?;
        let value = read(section);
        if value.is_none() {
            self.only_no.push(OnlyNo::Unreadable(name));
        }
        value
    }
}

impl Settings {
    /// What can be shown and still isn't understood well enough for a yes.
    fn doubts(&self) -> Vec<OnlyNo> {
        let mut doubts = Vec::new();
        let sources =
            (self.changes.iter()).flat_map(|change| [&change.old_source, &change.new_source]);
        let origins = self.starts.iter().filter_map(|start| start.origin.as_ref());
        if sources
            .chain(origins)
            .any(|source| matches!(source, Source::Other(_)))
        {
            doubts.push(OnlyNo::UnknownWord("source"));
        }
        if (self.changes.iter()).any(|change| matches!(change.applies, Applies::Other(_))) {
            doubts.push(OnlyNo::UnknownWord("apply"));
        }
        let entries = |policy: &Policy| match policy {
            Policy::Declaration { entries, .. } => entries.iter().any(Entry::is_unknown),
            Policy::OwnSettings { entries, .. } => {
                (entries.as_ref()).is_none_or(|entries| entries.iter().any(Entry::is_unknown))
            }
            Policy::ReviewedProgram { .. } | Policy::LayerFile { .. } => false,
        };
        if (self.changes.iter()).any(|change| change.compared == Compared::NotKnown)
            || self.policies.iter().any(entries)
        {
            doubts.push(OnlyNo::HiddenValue);
        }
        let launches = (self.starts.iter().flat_map(|start| &start.programs)).any(|program| {
            [&program.old, &program.new]
                .iter()
                .any(|launch| matches!(launch, Launch::Other(_)))
        });
        let rollbacks = (self.effect.iter().flat_map(|effect| &effect.programs)).any(|program| {
            let both = [&program.approved_then, &program.on_disk_now];
            both.iter()
                .any(|file| matches!(file, ProgramFile::Other(_)))
        });
        if launches || rollbacks {
            doubts.push(OnlyNo::UnknownWord("program"));
        }
        // The computer never files a plan that does nothing. So something got lost.
        if self.changes.is_empty()
            && self.policies.is_empty()
            && self.starts.is_empty()
            && self.files.is_empty()
            && self.replaces.is_none()
        {
            doubts.push(OnlyNo::Contradiction("configPlan"));
        }
        doubts
    }
}

impl Entry {
    fn is_unknown(&self) -> bool {
        self.compared == Compared::NotKnown
    }
}

/// A setting that could apply at once waits when its module says so.
fn held_until(change: &Change, effect: &TakesEffect) -> Option<Transition> {
    if change.applies != Applies::Live {
        return None;
    }
    (effect.modules.iter())
        .find(|module| module.module_id == change.module_id && module.held.contains(&change.path))
        .map(|module| module.transition)
        .filter(|transition| *transition != Transition::Live)
}

fn takes_effect(apply: &Json) -> Option<TakesEffect> {
    let apply = apply.closed(
        &["operation", "rollback_to", "modules", "review"],
        &["rollback_programs"],
    )?;
    let rolls_back_to = match (
        apply.member("operation")?.text()?,
        apply.member("rollback_to")?,
    ) {
        ("change", Json::Null) => None,
        ("rollback", Json::Text(revision))
            if is_decimal(revision) && revision.len() <= MAX_WORD =>
        {
            Some(revision.clone())
        }
        _ => return None,
    };
    let reconciles = match apply.member("review")? {
        Json::Null => false,
        review => {
            let review = review.closed(&["supervisor_reconcile"], &[])?;
            review
                .member("supervisor_reconcile")?
                .flag()
                .filter(|flag| *flag)?
        }
    };
    let modules = list(apply.member("modules")?, 0, MAX_ROWS, module_effect)?;
    if !distinct(&modules, |module| module.module_id.clone()) {
        return None;
    }
    let programs = match apply.member("rollback_programs") {
        None => Vec::new(),
        // They belong to a way back. Beside an ordinary change nobody knows what they'd mean.
        Some(_) if rolls_back_to.is_none() => return None,
        Some(rows) => list(rows, 0, MAX_ROWS, rollback_program)?,
    };
    Some(TakesEffect {
        rolls_back_to,
        modules,
        reconciles,
        programs,
    })
}

fn module_effect(row: &Json) -> Option<ModuleEffect> {
    let row = row.closed(
        &[
            "module_id",
            "transition",
            "whole_generation",
            "waits_for_next_start",
            "waits_for_daemon_restart",
            "deferred_live_fields",
            "explanation",
        ],
        &[],
    )?;
    Some(ModuleEffect {
        module_id: text(row, "module_id", MAX_ID)?,
        transition: match row.member("transition")?.text()? {
            "live" => Transition::Live,
            "module_restart" => Transition::ModuleRestart,
            "route_rebind" => Transition::RouteRebind,
            "next_start" => Transition::NextStart,
            "daemon_restart" => Transition::DaemonRestart,
            _ => return None,
        },
        all_together: row.member("whole_generation")?.flag()?,
        waits_for_start: row.member("waits_for_next_start")?.flag()?,
        waits_for_daemon: row.member("waits_for_daemon_restart")?.flag()?,
        held: list(row.member("deferred_live_fields")?, 0, MAX_ROWS, |path| {
            bounded(path, MAX_PATH)
        })?,
        explanation: text(row, "explanation", MAX_PROSE)?,
    })
}

fn rollback_program(row: &Json) -> Option<RollbackProgram> {
    let row = row.closed(&["module_id", "input", "approved_then", "on_disk_now"], &[])?;
    let file = |name| {
        let value = value(row, name)?;
        let read = || {
            let file = value.closed(&["program", "sha256"], &[])?;
            Some(ProgramFile::File {
                program: text(file, "program", MAX_PATH)?,
                sha256: text(file, "sha256", 64).filter(|digits| is_hex(digits, 64))?,
            })
        };
        Some(match value {
            Json::Null => ProgramFile::Absent,
            _ => read().unwrap_or_else(|| ProgramFile::Other(Value::of(value))),
        })
    };
    Some(RollbackProgram {
        module_id: text(row, "module_id", MAX_ID)?,
        input: text(row, "input", MAX_PATH)?,
        approved_then: file("approved_then")?,
        on_disk_now: file("on_disk_now")?,
    })
}

fn change(row: &Json) -> Option<Change> {
    let row = row.closed(
        &[
            "module_id",
            "path",
            "old",
            "new",
            "old_source",
            "new_source",
            "apply",
        ],
        &["project_id"],
    )?;
    let (old, new) = (value(row, "old")?, value(row, "new")?);
    Some(Change {
        module_id: text(row, "module_id", MAX_ID)?,
        project_id: maybe(row, "project_id", MAX_ID)?,
        path: text(row, "path", MAX_PATH)?,
        old: Value::of(old),
        new: Value::of(new),
        compared: compare(old, new),
        old_source: source(&text(row, "old_source", MAX_WORD)?),
        new_source: source(&text(row, "new_source", MAX_WORD)?),
        applies: match text(row, "apply", MAX_WORD)?.as_str() {
            "live" => Applies::Live,
            "module_restart" => Applies::ModuleRestart,
            "daemon_restart" => Applies::DaemonRestart,
            "next_supervision" => Applies::NextStart,
            "route_rebind" => Applies::RouteRebind,
            "new_sessions" => Applies::NewSessions,
            other => Applies::Other(other.to_owned()),
        },
        held_until: None,
    })
}

fn source(word: &str) -> Source {
    match word {
        "default" => Source::Default,
        "user" => Source::User,
        "workspace" => Source::Workspace,
        "project" => Source::Project,
        other => Source::Other(other.to_owned()),
    }
}

fn policy(row: &Json) -> Option<Policy> {
    let kind = row.member("kind")?.text()?;
    let (needed, optional): (&[&str], &[&str]) = match kind {
        "subc_jsonc" => (&["kind", "old", "new"], &["reason"]),
        "layer_file" => (&["kind", "module_id", "layer", "old", "new"], &[]),
        "declaration" | "reviewed_program" => (&["kind", "module_id", "old", "new"], &["reason"]),
        _ => return None,
    };
    let row = row.closed(needed, optional)?;
    let reason = maybe(row, "reason", MAX_PROSE)?;
    let (old, new) = (value(row, "old")?, value(row, "new")?);
    Some(match kind {
        "subc_jsonc" => Policy::OwnSettings {
            entries: match (old, new) {
                // Not even the names of what changes are known.
                _ if is_hidden(old) || is_hidden(new) => None,
                (Json::Object(_), Json::Object(_)) => Some(entries(old, new)),
                _ => return None,
            },
            reason,
        },
        "layer_file" => Policy::LayerFile {
            module_id: text(row, "module_id", MAX_ID)?,
            layer: text(row, "layer", MAX_WORD)?,
            old: file_state(old)?,
            new: file_state(new)?,
        },
        "reviewed_program" => {
            let program = |value: &Json| match value {
                Json::Null => Some(None),
                Json::Text(path) if !path.is_empty() => Some(Some(path.clone())),
                _ => None,
            };
            Policy::ReviewedProgram {
                module_id: text(row, "module_id", MAX_ID)?,
                old: program(old)?,
                new: program(new)?,
                reason,
            }
        }
        _ => {
            let shape = |value: &Json| value.is_null() || matches!(value, Json::Object(_));
            if !shape(old) || !shape(new) || (old.is_null() && new.is_null()) {
                return None;
            }
            let hidden = is_hidden(old) || is_hidden(new);
            Policy::Declaration {
                module_id: text(row, "module_id", MAX_ID)?,
                entries: if hidden {
                    vec![entry(Vec::new(), Some(old), Some(new))]
                } else {
                    entries(old, new)
                },
                is_new: old.is_null(),
                is_gone: new.is_null(),
                reason,
            }
        }
    })
}

fn is_hidden(value: &Json) -> bool {
    value.member("redacted").is_some()
}

/// Each part of two objects by itself, so that the page needn't look for what differs. Parts that stay the same are there,
/// too.
fn entries(old: &Json, new: &Json) -> Vec<Entry> {
    fn walk(path: &mut Vec<String>, old: &Json, new: &Json, found: &mut Vec<Entry>) {
        let members = |value: &Json| match value {
            Json::Object(members) => members.clone(),
            _ => Vec::new(),
        };
        let (before, after) = (members(old), members(new));
        let added = (after.iter()).filter(|(name, _)| old.member(name).is_none());
        for (name, _) in before.iter().chain(added) {
            path.push(name.clone());
            let is_plain = |value: &&Json| {
                !is_hidden(value) && matches!(value, Json::Object(members) if !members.is_empty())
            };
            let sides = (old.member(name), new.member(name));
            match (sides.0.filter(is_plain), sides.1.filter(is_plain)) {
                (Some(old), Some(new)) => walk(path, old, new, found),
                _ => found.push(entry(path.clone(), sides.0, sides.1)),
            }
            path.pop();
        }
    }
    let mut found = Vec::new();
    walk(&mut Vec::new(), old, new, &mut found);
    found
}

fn entry(path: Vec<String>, old: Option<&Json>, new: Option<&Json>) -> Entry {
    let (before, after) = (old.map(Value::of), new.map(Value::of));
    let unknown = [&before, &after]
        .into_iter()
        .flatten()
        .any(Value::is_unknown);
    Entry {
        compared: match (old, new) {
            _ if unknown => Compared::NotKnown,
            (Some(old), Some(new)) => compare(old, new),
            _ => Compared::Changed,
        },
        path,
        old: before,
        new: after,
    }
}

fn file_state(value: &Json) -> Option<FileState> {
    if let Some(absent) = value.closed(&["absent"], &[]) {
        return absent
            .member("absent")?
            .flag()?
            .then_some(FileState::Absent);
    }
    let file = value.closed(&["sha256", "bytes"], &[])?;
    Some(FileState::There {
        sha256: text(file, "sha256", 64).filter(|digits| is_hex(digits, 64))?,
        bytes: file.member("bytes")?.integer()?,
    })
}

fn module_start(row: &Json) -> Option<ModuleStart> {
    const TARGET: &str = "program_changed_since_target";
    const ACTIVE: &str = "program_changed_since_active";
    let row = row.closed(&["module_id", "programs"], &["origin", TARGET, ACTIVE])?;
    // The flags are there only when they hold.
    let flag = |name| match row.member(name) {
        None => Some(false),
        Some(flag) => flag.flag().filter(|flag| *flag),
    };
    let programs = list(row.member("programs")?, 0, MAX_PROGRAMS, |program| {
        let program = program.closed(&["input", "old", "new"], &[])?;
        Some(ProgramChange {
            input: text(program, "input", MAX_PATH)?,
            old: launch(value(program, "old")?),
            new: launch(value(program, "new")?),
        })
    })?;
    let start = ModuleStart {
        module_id: text(row, "module_id", MAX_ID)?,
        origin: maybe(row, "origin", MAX_WORD)?.map(|word| source(&word)),
        programs,
        changed_since_target: flag(TARGET)?,
        changed_since_active: flag(ACTIVE)?,
    };
    let says_something =
        !start.programs.is_empty() || start.changed_since_target || start.changed_since_active;
    says_something.then_some(start)
}

fn launch(value: &Json) -> Launch {
    let read = || {
        let launch = value.closed(&["program", "args"], &[])?;
        let arguments: Option<Vec<String>> = (launch.member("args")?.list()?.iter())
            .map(|part| part.text().map(str::to_owned))
            .collect();
        Some(Launch::Program {
            program: text(launch, "program", MAX_VALUE)?,
            arguments: arguments?,
        })
    };
    match value {
        Json::Null => Launch::Absent,
        _ => read().unwrap_or_else(|| Launch::Other(Value::of(value))),
    }
}

fn file(row: &Json) -> Option<File> {
    let row = row.closed(
        &[
            "module_id",
            "operation",
            "scope",
            "scope_id",
            "folder",
            "file",
        ],
        &[],
    )?;
    let file = text(row, "file", MAX_PATH)?;
    // It stands below its folder. Anything else would name another file than the page says.
    let below = file.as_bytes().get(1) != Some(&b':');
    let parts = file
        .split(['/', '\\'])
        .all(|part| !matches!(part, "" | "." | ".."));
    (below && parts).then_some(())?;
    Some(File {
        module_id: text(row, "module_id", MAX_ID)?,
        operation: match row.member("operation")?.text()? {
            "write" => FileOperation::Write,
            "adopt" => FileOperation::Adopt,
            "removed" => FileOperation::Removed,
            _ => return None,
        },
        scope: match row.member("scope")?.text()? {
            "project" => FileScope::Project,
            "workspace" => FileScope::Workspace,
            _ => return None,
        },
        scope_id: text(row, "scope_id", MAX_ID)?,
        folder: text(row, "folder", MAX_PATH)?,
        file,
    })
}

fn safety_level(change: &Json) -> Option<SafetyLevelChange> {
    let change = change.closed(&["old", "new"], &[])?;
    let level = |word: &Json| {
        Some(match word.text()? {
            "open" => SafetyLevel::Open,
            "balanced" => SafetyLevel::Balanced,
            "careful" => SafetyLevel::Careful,
            "locked" => SafetyLevel::Locked,
            "custom" => SafetyLevel::Custom,
            _ => return None,
        })
    };
    Some(SafetyLevelChange {
        old: match change.member("old")? {
            Json::Null => None,
            word => Some(level(word)?),
        },
        new: level(change.member("new")?).filter(|level| *level != SafetyLevel::Custom)?,
    })
}

fn replaces_unreadable(row: &Json) -> Option<ReplacesUnreadable> {
    let row = row.closed(&["module_id", "message"], &["path"])?;
    Some(ReplacesUnreadable {
        module_id: text(row, "module_id", MAX_ID)?,
        message: text(row, "message", MAX_PROSE)?,
        path: maybe(row, "path", MAX_PATH)?,
    })
}

/// A text of 1 to `most` bytes.
fn bounded(value: &Json, most: usize) -> Option<String> {
    let text = value.text()?;
    (1..=most).contains(&text.len()).then(|| text.to_owned())
}

fn text(of: &Json, name: &str, most: usize) -> Option<String> {
    bounded(of.member(name)?, most)
}

/// The inner `None` if the member isn't there. Null isn't the same as absent.
#[allow(clippy::option_option)]
fn maybe(of: &Json, name: &str, most: usize) -> Option<Option<String>> {
    match of.member(name) {
        None => Some(None),
        Some(value) => bounded(value, most).map(Some),
    }
}

fn value<'a>(of: &'a Json, name: &str) -> Option<&'a Json> {
    of.member(name).filter(|value| value.size() <= MAX_VALUE)
}

fn list<T>(
    value: &Json,
    least: usize,
    most: usize,
    read: impl Fn(&Json) -> Option<T>,
) -> Option<Vec<T>> {
    let rows = value
        .list()
        .filter(|rows| (least..=most).contains(&rows.len()))?;
    rows.iter().map(read).collect()
}

fn distinct<T, K: Ord>(rows: &[T], key: impl Fn(&T) -> K) -> bool {
    let mut keys: Vec<K> = rows.iter().map(key).collect();
    keys.sort_unstable();
    !has_twice(&keys)
}

fn is_decimal(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|sign| sign.is_ascii_digit())
}
