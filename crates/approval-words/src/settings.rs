//! Words beside the signed settings facts. The computer's prose remains separate and can never stand in for the plan itself.

use phone_approval::{Author, ChangeRow, ChangedBy, Fonso, NoDoes, Who};
use phone_signed::{
    Applies, Compared, Entry, FileOperation, FileScope, Launch, ModuleEffect, Policy, ProgramFile,
    SafetyLevel, Settings, Source, Transition, Value,
};

use crate::{
    Key, Sentence,
    en::{say, words},
    parts::{Filling, Whose, computer, marked, name},
};

/// Words around the changes and their effects, in the order of the page and the settings facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsWords {
    /// What to say beside the exact values, in the same order as `Signed::changes`.
    pub changes: Vec<ChangeWords>,
    /// The button to see the exact values, if the computer has also explained them.
    pub exact: Option<Sentence>,
    /// The safety heading and the change in safety level.
    pub safety: Option<(Sentence, Sentence)>,
    /// A warning about replacing unreadable settings.
    pub replaces: Option<Sentence>,
    /// The changes that stand beside the settings themselves.
    pub policies: Vec<PolicyWords>,
    /// The heading above the programs that will run.
    pub programs_title: Option<Sentence>,
    /// What to say about each module and the programs it starts with.
    pub starts: Vec<StartWords>,
    /// The heading above the settings files.
    pub files_title: Option<Sentence>,
    /// What happens to each file, with its scope.
    pub files: Vec<(Sentence, Sentence)>,
    /// The heading above the projects this affects.
    pub projects_title: Option<Sentence>,
    /// The heading above when the change takes effect.
    pub effects_title: Option<Sentence>,
    /// What happens when the whole change takes effect.
    pub effects: Vec<Sentence>,
    /// The title and effects on each part, in order.
    pub modules: Vec<(Sentence, Vec<Sentence>)>,
    /// The programs that will run after rolling back.
    pub rollback: Vec<RollbackWords>,
    /// The heading above the things that aren't shown.
    pub not_shown: Option<Sentence>,
    /// What the no means where it doesn't put the approved settings back. It stands right above the buttons.
    pub no_note: Option<Sentence>,
}

/// The app's words for a single change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeWords {
    /// The app's name for the module when the computer hasn't provided one.
    pub module: Option<Sentence>,
    /// The signed values, when shown in their exact form.
    pub values: Option<(SettingValue, SettingValue)>,
    /// Where the before and after values come from.
    pub sources: Option<(Sentence, Sentence)>,
    /// When the change takes effect.
    pub applies: Option<Sentence>,
    /// The warning that a protection is loosened.
    pub loosens: Option<Sentence>,
    /// Who changed it, below the values. Nobody signed it. `None` if the computer says nothing about it.
    pub changed_by: Option<ChangedByWords>,
}

/// Who changed a setting: [`changed_by`] makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedByWords {
    /// One for each of [`ChangedBy::authors`], in the same order, so a face can stand beside it.
    pub authors: Vec<AuthorWords>,
    /// That somebody else had a part in it, or that nobody knows who it was. It has to stand there: the names alone say too much.
    pub others: Option<Sentence>,
}

/// One of those who changed a setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorWords {
    /// What they did.
    pub line: Sentence,
    /// What they wrote about their command, as a quotation below it.
    pub wrote: Option<Sentence>,
}

/// A setting written by the app or by its author.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    /// The app's words for a value, for example when it is hidden.
    App(Sentence),
    /// The value in the computer's words, to draw separately from app sentences.
    Own(String),
}

/// Words around a declaration or file beside the settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyWords {
    /// What kind of policy changes.
    pub title: Sentence,
    /// What to say when its changes aren't listed as entries.
    pub note: Option<Sentence>,
    /// What to say about its entries, in order.
    pub entries: Vec<EntryWords>,
    /// The reviewed program before and after, on a policy that reviews one.
    pub programs: Option<(SettingValue, SettingValue)>,
}

/// Words and values beside one entry in a policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryWords {
    /// Whether it was added or removed, when there is no pair to show.
    pub title: Option<Sentence>,
    /// What was there before, if any.
    pub before: Option<SettingValue>,
    /// What is there afterwards, if any.
    pub after: Option<SettingValue>,
}

/// A module and the programs it will start with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartWords {
    /// The module's app name.
    pub title: Sentence,
    /// Why the module starts with a different program, when the plan says so.
    pub note: Option<Sentence>,
    /// The programs before and after, each with its arguments in separate parts.
    pub programs: Vec<(Vec<SettingValue>, Vec<SettingValue>)>,
}

/// What program the plan will return to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollbackWords {
    /// The name of its module.
    pub title: Sentence,
    /// The program approved then.
    pub approved_then: SettingValue,
    /// The program now on disk.
    pub on_disk_now: SettingValue,
}

/// Who changed a setting, for the page of an approval and for every other place that lists changed settings.
pub fn changed_by(by: &ChangedBy) -> ChangedByWords {
    ChangedByWords {
        authors: by.authors.iter().map(author).collect(),
        others: match (by.authors.is_empty(), by.others) {
            (true, _) => Some(words(Key::ChangedUnknown)),
            (false, true) => Some(words(Key::ChangedOthers)),
            (false, false) => None,
        },
    }
}

fn author(author: &Author) -> AuthorWords {
    let named = |fonso: &Fonso| name(fonso.name.as_deref(), Whose::Fonso(Some(fonso.id.clone())));
    let text = |wrote: &phone_approval::CardText| marked(Some(&wrote.0));
    let wrote = author.wrote.as_ref();
    match &author.who {
        Who::Fonso(fonso) => {
            let who = named(fonso).unwrap_or_else(|| words(Key::AFonso).parts);
            let first = named(fonso).unwrap_or_else(|| words(Key::AFonsoFirst).parts);
            AuthorWords {
                line: say(
                    if author.by_command {
                        Key::ChangedWhile
                    } else {
                        Key::ChangedBy
                    },
                    [who],
                ),
                wrote: wrote.map(|it| say(Key::ChangedWrote, [first, text(it)])),
            }
        }
        Who::Worker { of, .. } => AuthorWords {
            line: say(
                if author.by_command {
                    Key::ChangedWhileWorker
                } else {
                    Key::ChangedByWorker
                },
                [named(of).unwrap_or_else(|| words(Key::AFonso).parts)],
            ),
            wrote: wrote.map(|it| say(Key::ChangedWroteWorker, [text(it)])),
        },
        // A program never comes here: the computer names only Fonsos, their workers and quick sessions.
        Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed => AuthorWords {
            line: words(if author.by_command {
                Key::ChangedWhileQuick
            } else {
                Key::ChangedQuick
            }),
            wrote: wrote.map(|it| say(Key::ChangedWroteQuick, [text(it)])),
        },
    }
}

pub(crate) fn show(
    settings: &Settings,
    rows: &[ChangeRow],
    no_does: NoDoes,
    home: Option<&str>,
) -> SettingsWords {
    let safety = settings.safety_level.map(|level| {
        let new = words(level_key(level.new)).parts;
        let value = match level.old {
            Some(old) => say(Key::SafetyFromTo, [words(level_key(old)).parts, new]),
            None => say(Key::NameAlone, [new]),
        };
        (words(Key::SettingsSafety), value)
    });
    let mut result = SettingsWords {
        changes: rows.iter().map(|row| change(row, settings, home)).collect(),
        exact: rows
            .iter()
            .any(|row| row.words.is_some())
            .then(|| words(Key::SettingsExact)),
        safety,
        replaces: settings.replaces.as_ref().map(|one| {
            say(
                Key::ReplacesUnreadable,
                [part(&one.module_id), computer(home, None, false)],
            )
        }),
        policies: settings.policies.iter().map(policy).collect(),
        programs_title: (!settings.starts.is_empty()).then(|| words(Key::SettingsPrograms)),
        starts: settings
            .starts
            .iter()
            .map(|one| StartWords {
                title: heading(&one.module_id),
                note: if one.changed_since_target {
                    Some(words(Key::StartsChangedTarget))
                } else if one.changed_since_active {
                    Some(words(Key::StartsChangedActive))
                } else {
                    None
                },
                programs: one
                    .programs
                    .iter()
                    .map(|one| (launch(&one.old), launch(&one.new)))
                    .collect(),
            })
            .collect(),
        files_title: (!settings.files.is_empty()).then(|| words(Key::SettingsFiles)),
        files: settings
            .files
            .iter()
            .map(|one| {
                (
                    words(match one.operation {
                        FileOperation::Write => Key::FileWrites,
                        FileOperation::Adopt => Key::FileAdopts,
                        FileOperation::Removed => Key::FileGone,
                    }),
                    words(match one.scope {
                        FileScope::Project => Key::ScopeProject,
                        FileScope::Workspace => Key::ScopeWorkspace,
                    }),
                )
            })
            .collect(),
        projects_title: (!settings.projects.is_empty()).then(|| words(Key::FoldersProjects)),
        not_shown: (!settings.not_shown.is_empty()).then(|| words(Key::SettingsNotShown)),
        no_note: (no_does == NoDoes::LeavesTheFile).then(|| words(Key::SettingsKeepNote)),
        ..SettingsWords::default()
    };
    if let Some(effect) = &settings.effect {
        if effect.rolls_back_to.is_some() {
            result.effects.push(words(Key::EffectGoesBack));
        }
        if effect.reconciles {
            result.effects.push(words(Key::EffectMatches));
        }
        result.effects_title = (!result.effects.is_empty() || !effect.modules.is_empty())
            .then(|| words(Key::SettingsWhen));
        result.modules = effect
            .modules
            .iter()
            .map(|one| (heading(&one.module_id), module_effect(one, home)))
            .collect();
        result.rollback = effect
            .programs
            .iter()
            .map(|one| RollbackWords {
                title: heading(&one.module_id),
                approved_then: program_file(&one.approved_then),
                on_disk_now: program_file(&one.on_disk_now),
            })
            .collect();
    }
    result
}

fn change(row: &ChangeRow, settings: &Settings, home: Option<&str>) -> ChangeWords {
    let change = settings.changes.get(row.change);
    ChangeWords {
        module: row
            .words
            .is_none()
            .then(|| heading(change.map_or("", |one| &one.module_id))),
        values: change.map(|one| {
            (
                value(&one.old),
                after(Some(&one.old), &one.new, one.compared),
            )
        }),
        sources: change.map(|one| (source(&one.old_source), source(&one.new_source))),
        applies: change.map(|one| match one.applies {
            Applies::Live => words(Key::AppliesNow),
            Applies::ModuleRestart => say(Key::AppliesRestart, [part(&one.module_id)]),
            Applies::DaemonRestart => say(Key::AppliesCore, [computer(home, None, false)]),
            Applies::NextStart => say(Key::AppliesNext, [part(&one.module_id)]),
            Applies::RouteRebind => say(Key::AppliesReconnect, [part(&one.module_id)]),
            Applies::NewSessions => words(Key::AppliesNewChats),
            Applies::Other(_) => words(Key::AppliesUnknown),
        }),
        loosens: row.loosens.then(|| words(Key::SettingsLoosens)),
        changed_by: row.changed_by.as_ref().map(changed_by),
    }
}

fn module_effect(effect: &ModuleEffect, home: Option<&str>) -> Vec<Sentence> {
    let id = &effect.module_id;
    let mut result = vec![match effect.transition {
        Transition::Live => words(Key::AppliesNow),
        Transition::ModuleRestart => say(Key::EffectRestart, [part(id)]),
        Transition::RouteRebind => say(Key::EffectReconnect, [part(id)]),
        Transition::NextStart => say(Key::AppliesNext, [part(id)]),
        Transition::DaemonRestart => say(Key::EffectCore, [computer(home, None, false)]),
    }];
    if effect.all_together {
        result.push(say(Key::EffectTogether, [part(id)]));
    }
    if effect.waits_for_start {
        result.push(say(Key::EffectWaitsStart, [part(id)]));
    }
    if effect.waits_for_daemon {
        result.push(say(Key::EffectWaitsCore, [computer(home, None, false)]));
    }
    result
}

fn policy(policy: &Policy) -> PolicyWords {
    let (title, note, entries, programs) = match policy {
        Policy::Declaration {
            module_id, entries, ..
        } => (
            say(Key::PolicyPermissions, [part(module_id)]),
            entries.is_empty().then(|| words(Key::PolicySame)),
            entries.as_slice(),
            None,
        ),
        Policy::OwnSettings { entries, .. } => (
            words(Key::PolicyOwn),
            match entries {
                None => Some(words(Key::PolicyHidden)),
                Some(list) if list.is_empty() => Some(words(Key::PolicySame)),
                Some(_) => None,
            },
            entries.as_deref().unwrap_or_default(),
            None,
        ),
        Policy::ReviewedProgram {
            module_id,
            old,
            new,
            ..
        } => (
            say(Key::PolicyProgram, [part(module_id)]),
            None,
            &[][..],
            Some((
                optional_program(old.as_deref()),
                optional_program(new.as_deref()),
            )),
        ),
        Policy::LayerFile { module_id, .. } => (
            say(Key::PolicyFile, [part(module_id)]),
            Some(words(Key::PolicySame)),
            &[][..],
            None,
        ),
    };
    PolicyWords {
        title,
        note,
        entries: entries.iter().map(entry).collect(),
        programs,
    }
}

fn entry(entry: &Entry) -> EntryWords {
    EntryWords {
        title: match (entry.old.is_some(), entry.new.is_some()) {
            (true, true) => None,
            (false, _) => Some(words(Key::EntryAdded)),
            (true, false) => Some(words(Key::EntryRemoved)),
        },
        before: entry.old.as_ref().map(value),
        after: entry
            .new
            .as_ref()
            .map(|new| after(entry.old.as_ref(), new, entry.compared)),
    }
}

fn after(old: Option<&Value>, new: &Value, compared: Compared) -> SettingValue {
    if matches!(new, Value::Hidden { .. }) {
        SettingValue::App(words(match (compared, old) {
            (Compared::NotKnown, _) => Key::SettingsHiddenUnknown,
            (Compared::Changed, Some(Value::Hidden { .. })) => Key::SettingsHiddenOther,
            (Compared::Same, Some(Value::Hidden { .. })) => Key::SettingsHiddenSame,
            (Compared::Changed | Compared::Same, _) => Key::SettingsHidden,
        }))
    } else {
        value(new)
    }
}

fn value(value: &Value) -> SettingValue {
    SettingValue::App(words(match value {
        Value::Null => Key::SettingsNotSet,
        Value::Bool(true) => Key::SettingsYes,
        Value::Bool(false) => Key::SettingsNo,
        Value::Hidden { .. } => Key::SettingsHidden,
        Value::Number(_) | Value::Text(_) | Value::List(_) | Value::Object(_) => {
            let written = written(value);
            if !written.trim().is_empty() {
                return SettingValue::Own(written);
            }
            Key::SettingsEmpty
        }
    }))
}

fn written(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(digits) | Value::Text(digits) => digits.clone(),
        Value::List(values) => values.iter().map(written).collect::<Vec<_>>().join(", "),
        Value::Object(members) => members
            .iter()
            .map(|(name, one)| format!("{name}: {}", written(one)))
            .collect::<Vec<_>>()
            .join(", "),
        Value::Hidden { .. } => "•••".to_owned(),
    }
}

fn source(source: &Source) -> Sentence {
    words(match source {
        Source::Default => Key::SourceDefault,
        Source::User => Key::SourceYours,
        Source::Workspace => Key::SourceWorkspace,
        Source::Project => Key::SourceProject,
        Source::Other(_) => Key::SourceUnknown,
    })
}

fn launch(launch: &Launch) -> Vec<SettingValue> {
    match launch {
        Launch::Absent => vec![SettingValue::App(words(Key::ProgramNone))],
        Launch::Program { program, arguments } => std::iter::once(program)
            .chain(arguments)
            .cloned()
            .map(SettingValue::Own)
            .collect(),
        Launch::Other(_) => vec![SettingValue::App(words(Key::ProgramUnreadable))],
    }
}

fn program_file(file: &ProgramFile) -> SettingValue {
    match file {
        ProgramFile::Absent => optional_program(None),
        ProgramFile::File { program, .. } => optional_program(Some(program)),
        ProgramFile::Other(_) => SettingValue::App(words(Key::ProgramUnreadable)),
    }
}

fn optional_program(program: Option<&str>) -> SettingValue {
    program.map_or_else(
        || SettingValue::App(words(Key::ProgramNone)),
        |program| SettingValue::Own(program.to_owned()),
    )
}

fn level_key(level: SafetyLevel) -> Key {
    match level {
        SafetyLevel::Open => Key::SafetyOpen,
        SafetyLevel::Balanced => Key::SafetyBalanced,
        SafetyLevel::Careful => Key::SafetyCareful,
        SafetyLevel::Locked => Key::SafetyLocked,
        SafetyLevel::Custom => Key::SafetyCustom,
    }
}

fn heading(id: &str) -> Sentence {
    say(Key::NameAlone, [part(id)])
}

/// What a part of CortexKit is called. One that this version doesn't know gets words that stand like a name, so that no
/// language has to bend them.
pub(crate) fn part(id: &str) -> Filling {
    words(known_part(id).unwrap_or(Key::PartOfOther)).parts
}

pub(crate) fn known_part(id: &str) -> Option<Key> {
    Some(match id {
        "aft" => Key::PartOfAft,
        "astrocyte" => Key::PartOfAstrocyte,
        "basal" => Key::PartOfBasal,
        "broca" => Key::PartOfBroca,
        "callosum" => Key::PartOfCallosum,
        "cerebellum" => Key::PartOfCerebellum,
        "cingulate" => Key::PartOfCingulate,
        "ckbus" => Key::PartOfCkbus,
        "claustrum" => Key::PartOfClaustrum,
        "colliculus" => Key::PartOfColliculus,
        "daemon" | "subc" => Key::PartOfCore,
        "engram" => Key::PartOfEngram,
        "entorhinal" => Key::PartOfEntorhinal,
        "fusiform" => Key::PartOfFusiform,
        "inspect" => Key::PartOfInspect,
        "insula" => Key::PartOfInsula,
        "magic-context" => Key::PartOfMagicContext,
        "motor" => Key::PartOfMotor,
        "nats-hub" => Key::PartOfNatsHub,
        "nats-server" => Key::PartOfNatsServer,
        "occipital" => Key::PartOfOccipital,
        "plexus" => Key::PartOfPlexus,
        // Earlier computers used these ids for the same part.
        "prefrontal" | "prefrontal-core" | "reserved:prefrontal-core" => Key::PartOfPrefrontal,
        "striatum" => Key::PartOfStriatum,
        "subc-mcp" => Key::PartOfMcp,
        "synapse" => Key::PartOfSynapse,
        "thalamus" => Key::PartOfThalamus,
        "wernicke" => Key::PartOfWernicke,
        _ => return None,
    })
}
