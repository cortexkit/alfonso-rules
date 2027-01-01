//! Words beside the signed settings facts. The computer's prose remains separate and can never stand in for the plan itself.

use phone_approval::{Author, ChangeRow, ChangedBy, ChangedSettings, NoDoes, Part, Who};
use phone_signed::{
    Applies, Change, Compared, Entry, FileOperation, FileScope, Launch, ModuleEffect, Policy,
    ProgramFile, SafetyLevel, Settings, Source, Transition, Value,
};

use crate::{
    Heading,
    parts::{home_name, marked, name, render, unnamed},
    w,
};
use sentences::{Filling, Language, Of, Sentence};

/// Words around the changes and their effects, in the order of the page and the settings facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsWords {
    /// Two small labels, above the value before and above the one afterwards. The two values are what the page is about. `None` only in an empty value of
    /// this type.
    pub before_and_after: Option<(Sentence, Sentence)>,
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
    /// What the setting is called, in the person's language. It stands in the place of [`title`](phone_approval::ChangeWords::title). `None` if the
    /// computer's title isn't exactly the one that the module publishes for this setting: then the computer's words stand there, as English.
    pub title: Option<Sentence>,
    /// The value before in the person's language, where the computer's word for it is the label of one of this setting's choices, such as "Ask me
    /// first", or one that every setting can have, such as "On". It stands in the place of [`from`](phone_approval::ChangeWords::from). `None` for
    /// every other value, so also for all that a person wrote: then the computer's words stand there.
    pub from: Option<Sentence>,
    /// The same for the value afterwards, in the place of [`to`](phone_approval::ChangeWords::to).
    pub to: Option<Sentence>,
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

/// The words of a card of changed settings, for an app with a page and an answer of its own for it: [`settings_card`] makes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsCardWords {
    /// What has happened, and that it doesn't count yet. Without that line once the card is answered.
    pub question: Heading,
    /// What stands beside the changes. Its `no_note` belongs to the no, so it goes away with the buttons.
    pub settings: SettingsWords,
    /// What stands on the no. It says what happens to the file, as a plain "Decline" wouldn't.
    pub no: Sentence,
}

/// The words of a card that [`changed_settings`](phone_approval::changed_settings) has read. They're the ones on the page of an approval.
///
/// `computer` is the name of the computer whose settings these are. The card's `requesterName` belongs nowhere on the page: it's the part of
/// CortexKit that brought the card, and not somebody who asks for anything.
pub fn settings_card(
    changed: &ChangedSettings,
    computer: Option<&str>,
    lang: Language,
) -> SettingsCardWords {
    let lang = crate::language(lang);
    let ChangedSettings {
        plan,
        rows,
        no_does,
    } = changed;
    SettingsCardWords {
        question: question(lang, plan, *no_does, computer),
        settings: show(lang, plan, rows, *no_does, computer),
        no: no(lang, *no_does, plan.changes.len()),
    }
}

pub(crate) fn question(
    lang: Language,
    settings: &Settings,
    no_does: NoDoes,
    home: Option<&str>,
) -> Heading {
    let changes = settings.changes.len();
    let returns = settings
        .effect
        .as_ref()
        .is_some_and(|effect| effect.rolls_back_to.is_some());
    if changes == 0 || returns {
        return Heading {
            title: w::signed::settings_on(lang, home_name(home, None)),
            line: None,
            spoken: None,
        };
    }
    Heading {
        title: match no_does {
            NoDoes::PutsBack | NoDoes::LeavesTheFile => {
                w::signed::settings_changed_in_files(lang, changes as u64)
            }
            // A program can ask before it writes anything, and older services say nothing about it.
            NoDoes::NotSaid | NoDoes::NotKnown => w::signed::settings_change(lang, changes as u64),
        },
        line: Some(w::signed::settings_not_yet(lang, changes as u64)),
        spoken: None,
    }
}

pub(crate) fn no(lang: Language, no_does: NoDoes, changes: usize) -> Sentence {
    match no_does {
        NoDoes::LeavesTheFile => w::approval::settings_keep(lang),
        NoDoes::PutsBack if changes > 0 => w::approval::settings_undo(lang, changes as u64),
        NoDoes::NotSaid if changes > 0 => w::approval::settings_leave(lang),
        NoDoes::PutsBack | NoDoes::NotSaid | NoDoes::NotKnown => w::approval::act_decline(lang),
    }
}

/// Who changed a setting, for the page of an approval and for every other place that lists changed settings.
pub fn changed_by(by: &ChangedBy, lang: Language) -> ChangedByWords {
    let lang = crate::language(lang);
    ChangedByWords {
        authors: by.authors.iter().map(|value| author(lang, value)).collect(),
        others: match (by.authors.is_empty(), by.others) {
            (true, _) => Some(w::settings::changed_unknown(lang)),
            (false, true) => Some(w::settings::changed_others(lang)),
            (false, false) => None,
        },
    }
}

fn author(lang: Language, author: &Author) -> AuthorWords {
    let (kind, fonso) = match &author.who {
        Who::Fonso(fonso) => (w::Asker::Fonso, Some(fonso)),
        Who::Worker { of, .. } => (w::Asker::Worker, Some(of)),
        // A program never comes here: the computer names only Fonsos, their workers and quick sessions.
        Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed => (w::Asker::Quick, None),
    };
    let fonso = fonso
        .and_then(|one| name(one.name.as_deref(), Of::Fonso, Some(&one.id)))
        .unwrap_or_else(unnamed);
    let line = if author.by_command {
        w::settings::changed_while(lang, kind, fonso.clone())
    } else {
        w::settings::changed_by(lang, kind, fonso.clone())
    };
    AuthorWords {
        line,
        wrote: author.wrote.as_ref().map(|one| {
            w::settings::changed_wrote(lang, kind, fonso, marked(lang, Some(&one.text)))
        }),
    }
}

pub(crate) fn show(
    lang: Language,
    settings: &Settings,
    rows: &[ChangeRow],
    no_does: NoDoes,
    home: Option<&str>,
) -> SettingsWords {
    let names = &Names {
        rows,
        changes: &settings.changes,
    };
    let safety = settings.safety_level.map(|level| {
        let (_, new) = safety(level.new);
        let value = match level.old {
            Some(old) => w::settings::safety_from_to(lang, new, safety(old).0),
            None => w::settings::safety_value(lang, new),
        };
        (w::settings::settings_safety(lang), value)
    });
    let mut result = SettingsWords {
        before_and_after: Some((
            w::settings::settings_value_before(lang),
            w::settings::settings_value_after(lang),
        )),
        changes: rows
            .iter()
            .map(|row| change(lang, row, settings, home, names))
            .collect(),
        exact: rows
            .iter()
            .any(|row| row.words.is_some())
            .then(|| w::settings::settings_exact(lang)),
        safety,
        replaces: settings.replaces.as_ref().map(|one| {
            w::settings::replaces_unreadable(
                lang,
                home_name(home, None),
                module(&one.module_id),
                names.of(&one.module_id),
            )
        }),
        policies: settings
            .policies
            .iter()
            .map(|value| policy(lang, value, names))
            .collect(),
        programs_title: (!settings.starts.is_empty()).then(|| w::settings::settings_programs(lang)),
        starts: settings
            .starts
            .iter()
            .map(|one| StartWords {
                title: heading(lang, &one.module_id, names),
                note: if one.changed_since_target {
                    Some(w::settings::starts_changed_target(lang))
                } else if one.changed_since_active {
                    Some(w::settings::starts_changed_active(lang))
                } else {
                    None
                },
                programs: one
                    .programs
                    .iter()
                    .map(|one| (launch(lang, &one.old), launch(lang, &one.new)))
                    .collect(),
            })
            .collect(),
        files_title: (!settings.files.is_empty()).then(|| w::settings::settings_files(lang)),
        files: settings
            .files
            .iter()
            .map(|one| {
                (
                    render(
                        lang,
                        match one.operation {
                            FileOperation::Write => w::settings::file_writes,
                            FileOperation::Adopt => w::settings::file_adopts,
                            FileOperation::Removed => w::settings::file_gone,
                        },
                    ),
                    render(
                        lang,
                        match one.scope {
                            FileScope::Project => w::settings::scope_project,
                            FileScope::Workspace => w::settings::scope_workspace,
                        },
                    ),
                )
            })
            .collect(),
        projects_title: (!settings.projects.is_empty())
            .then(|| w::settings::folders_projects(lang)),
        not_shown: (!settings.not_shown.is_empty()).then(|| w::settings::settings_not_shown(lang)),
        no_note: (no_does == NoDoes::LeavesTheFile).then(|| w::settings::settings_keep_note(lang)),
        ..SettingsWords::default()
    };
    if let Some(effect) = &settings.effect {
        if effect.rolls_back_to.is_some() {
            result.effects.push(w::settings::effect_goes_back(lang));
        }
        if effect.reconciles {
            result.effects.push(w::settings::effect_matches(lang));
        }
        result.effects_title = (!result.effects.is_empty() || !effect.modules.is_empty())
            .then(|| w::settings::settings_when(lang));
        result.modules = effect
            .modules
            .iter()
            .map(|one| {
                (
                    heading(lang, &one.module_id, names),
                    module_effect(lang, one, home, names),
                )
            })
            .collect();
        result.rollback = effect
            .programs
            .iter()
            .map(|one| RollbackWords {
                title: heading(lang, &one.module_id, names),
                approved_then: program_file(lang, &one.approved_then),
                on_disk_now: program_file(lang, &one.on_disk_now),
            })
            .collect();
    }
    result
}

fn change(
    lang: Language,
    row: &ChangeRow,
    settings: &Settings,
    home: Option<&str>,
    names: &Names<'_>,
) -> ChangeWords {
    let change = settings.changes.get(row.change);
    let known = change.and_then(|one| Known::at(&one.module_id, &one.path));
    let value_words = |value: &[Part]| {
        let english = plain(value)?;
        let label = known.as_ref().and_then(|one| one.choice(lang, english));
        label.or_else(|| common(lang, english))
    };
    ChangeWords {
        module: row
            .words
            .is_none()
            .then(|| heading(lang, change.map_or("", |one| &one.module_id), names)),
        title: (row.words.as_ref().zip(known.as_ref()))
            .and_then(|(one, known)| known.title(lang, plain(&one.title)?)),
        from: row.words.as_ref().and_then(|one| value_words(&one.from)),
        to: row.words.as_ref().and_then(|one| value_words(&one.to)),
        values: change.map(|one| {
            (
                value(lang, &one.old),
                after(lang, Some(&one.old), &one.new, one.compared),
            )
        }),
        sources: change.map(|one| (source(lang, &one.old_source), source(lang, &one.new_source))),
        applies: change.map(|one| applies(lang, one, home, names)),
        loosens: row.loosens.then(|| w::settings::settings_loosens(lang)),
        changed_by: row.changed_by.as_ref().map(|value| changed_by(value, lang)),
    }
}

/// A text without anything in it that nobody can see. With such a character it isn't one that a module publishes.
fn plain(text: &[Part]) -> Option<&str> {
    match text {
        [Part::Words(text)] => Some(text),
        _ => None,
    }
}

/// A setting whose texts are published.
struct Known<'a> {
    module: &'a str,
    path: &'static str,
}

impl<'a> Known<'a> {
    fn at(module_id: &'a str, pointer: &str) -> Option<Self> {
        let module = match module_id {
            // Earlier computers used other ids for the same part.
            "subc" => "daemon",
            "prefrontal-core" | "reserved:prefrontal-core" => "prefrontal",
            "thalamus" => "thalamus-harness",
            same => same,
        };
        let path = settings_words::path_at(module, pointer)?;
        Some(Self { module, path })
    }

    fn choice(&self, lang: Language, english: &str) -> Option<Sentence> {
        settings_words::choice(lang, self.module, self.path, english)
    }

    /// The setting's own title, or one with the title of its group before it, as in "Search: Enabled". If one of the two isn't known, all of it
    /// stays English.
    fn title(&self, lang: Language, english: &str) -> Option<Sentence> {
        const MARK: &str = ": ";
        let own = |english| settings_words::title(lang, self.module, self.path, english);
        own(english).or_else(|| {
            english.match_indices(MARK).find_map(|(at, _)| {
                let (group, rest) = english.split_at_checked(at)?;
                let setting = own(rest.strip_prefix(MARK)?)?;
                let group = self.group(lang, group)?;
                Some(w::settings::settings_in_group(
                    lang,
                    Filling::words(group),
                    Filling::words(setting),
                ))
            })
        })
    }

    /// What stands above this setting: another one that it belongs to, or a heading on the module's page of settings.
    fn group(&self, lang: Language, english: &str) -> Option<Sentence> {
        let above = self.path.rmatch_indices('.');
        above
            .filter_map(|(at, _)| self.path.get(..at))
            .find_map(|path| settings_words::title(lang, self.module, path, english))
            .or_else(|| settings_words::group(lang, self.module, english))
    }
}

/// A value that every setting can have. The computer writes it in English, and nothing else can be meant by exactly these letters.
fn common(lang: Language, value: &str) -> Option<Sentence> {
    Some(match value {
        "On" => w::settings::settings_value_on(lang),
        "Off" => w::settings::settings_value_off(lang),
        "not set" => w::settings::settings_not_set(lang),
        "no entries" => w::settings::settings_value_no_entries(lang),
        _ => return None,
    })
}

/// When the change counts. One that its module holds back counts only when that happens, and the part about the module on the
/// same page says the same.
fn applies(lang: Language, change: &Change, home: Option<&str>, names: &Names<'_>) -> Sentence {
    let id = &change.module_id;
    let applies = match change.held_until {
        None | Some(Transition::Live) => &change.applies,
        Some(Transition::ModuleRestart) => &Applies::ModuleRestart,
        Some(Transition::DaemonRestart) => &Applies::DaemonRestart,
        Some(Transition::NextStart) => &Applies::NextStart,
        Some(Transition::RouteRebind) => &Applies::RouteRebind,
    };
    match applies {
        Applies::Live => w::settings::applies_now(lang),
        Applies::ModuleRestart => w::settings::applies_restart(lang, module(id), names.of(id)),
        Applies::DaemonRestart => w::settings::applies_core(lang, home_name(home, None)),
        Applies::NextStart => w::settings::applies_next(lang, module(id), names.of(id)),
        Applies::RouteRebind => w::settings::applies_reconnect(lang, module(id), names.of(id)),
        Applies::NewSessions => w::settings::applies_new_chats(lang),
        Applies::Other(_) => w::settings::applies_unknown(lang),
    }
}

fn module_effect(
    lang: Language,
    effect: &ModuleEffect,
    home: Option<&str>,
    names: &Names<'_>,
) -> Vec<Sentence> {
    let id = &effect.module_id;
    let mut result = vec![match effect.transition {
        Transition::Live => w::settings::applies_now(lang),
        Transition::ModuleRestart => w::settings::effect_restart(lang, module(id), names.of(id)),
        Transition::RouteRebind => w::settings::effect_reconnect(lang, module(id), names.of(id)),
        Transition::NextStart => w::settings::applies_next(lang, module(id), names.of(id)),
        Transition::DaemonRestart => w::settings::effect_core(lang, home_name(home, None)),
    }];
    if effect.all_together {
        result.push(w::settings::effect_together(lang, module(id), names.of(id)));
    }
    if effect.waits_for_start {
        result.push(w::settings::effect_waits_start(
            lang,
            module(id),
            names.of(id),
        ));
    }
    if effect.waits_for_daemon {
        result.push(w::settings::effect_waits_core(lang, home_name(home, None)));
    }
    result
}

fn policy(lang: Language, policy: &Policy, names: &Names<'_>) -> PolicyWords {
    let (title, note, entries, programs) = match policy {
        Policy::Declaration {
            module_id, entries, ..
        } => (
            w::settings::policy_permissions(lang, module(module_id), names.of(module_id)),
            entries.is_empty().then(|| w::settings::policy_same(lang)),
            entries.as_slice(),
            None,
        ),
        Policy::OwnSettings { entries, .. } => (
            w::settings::policy_own(lang),
            match entries {
                None => Some(w::settings::policy_hidden(lang)),
                Some(list) if list.is_empty() => Some(w::settings::policy_same(lang)),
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
            w::settings::policy_program(lang, module(module_id), names.of(module_id)),
            None,
            &[][..],
            Some((
                optional_program(lang, old.as_deref()),
                optional_program(lang, new.as_deref()),
            )),
        ),
        Policy::LayerFile { module_id, .. } => (
            w::settings::policy_file(lang, module(module_id), names.of(module_id)),
            Some(w::settings::policy_same(lang)),
            &[][..],
            None,
        ),
    };
    PolicyWords {
        title,
        note,
        entries: entries.iter().map(|value| entry(lang, value)).collect(),
        programs,
    }
}

fn entry(lang: Language, entry: &Entry) -> EntryWords {
    EntryWords {
        title: match (entry.old.is_some(), entry.new.is_some()) {
            (true, true) => None,
            (false, _) => Some(w::approval::entry_added(lang)),
            (true, false) => Some(w::approval::entry_removed(lang)),
        },
        before: entry.old.as_ref().map(|old| value(lang, old)),
        after: entry
            .new
            .as_ref()
            .map(|new| after(lang, entry.old.as_ref(), new, entry.compared)),
    }
}

fn after(lang: Language, old: Option<&Value>, new: &Value, compared: Compared) -> SettingValue {
    if matches!(new, Value::Hidden { .. }) {
        SettingValue::App(render(
            lang,
            match (compared, old) {
                (Compared::NotKnown, _) => w::settings::settings_hidden_unknown,
                (Compared::Changed, Some(Value::Hidden { .. })) => {
                    w::settings::settings_hidden_other
                }
                (Compared::Same, Some(Value::Hidden { .. })) => w::settings::settings_hidden_same,
                (Compared::Changed | Compared::Same, _) => w::settings::settings_hidden,
            },
        ))
    } else {
        value(lang, new)
    }
}

fn value(lang: Language, value: &Value) -> SettingValue {
    SettingValue::App(render(
        lang,
        match value {
            Value::Null => w::settings::settings_not_set,
            Value::Bool(true) => w::settings::settings_yes,
            Value::Bool(false) => w::settings::settings_no,
            Value::Hidden { .. } => w::settings::settings_hidden,
            Value::Number(_) | Value::Text(_) | Value::List(_) | Value::Object(_) => {
                let written = written(value);
                if !written.trim().is_empty() {
                    return SettingValue::Own(written);
                }
                w::settings::settings_empty
            }
        },
    ))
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

fn source(lang: Language, source: &Source) -> Sentence {
    render(
        lang,
        match source {
            Source::Default => w::settings::source_default,
            Source::User => w::settings::source_yours,
            Source::Workspace => w::settings::source_workspace,
            Source::Project => w::settings::source_project,
            Source::Other(_) => w::settings::source_unknown,
        },
    )
}

fn launch(lang: Language, launch: &Launch) -> Vec<SettingValue> {
    match launch {
        Launch::Absent => vec![SettingValue::App(w::settings::program_none(lang))],
        Launch::Program { program, arguments } => std::iter::once(program)
            .chain(arguments)
            .cloned()
            .map(SettingValue::Own)
            .collect(),
        Launch::Other(_) => vec![SettingValue::App(w::settings::program_unreadable(lang))],
    }
}

fn program_file(lang: Language, file: &ProgramFile) -> SettingValue {
    match file {
        ProgramFile::Absent => optional_program(lang, None),
        ProgramFile::File { program, .. } => optional_program(lang, Some(program)),
        ProgramFile::Other(_) => SettingValue::App(w::settings::program_unreadable(lang)),
    }
}

fn optional_program(lang: Language, program: Option<&str>) -> SettingValue {
    program.map_or_else(
        || SettingValue::App(w::settings::program_none(lang)),
        |program| SettingValue::Own(program.to_owned()),
    )
}

fn safety(level: SafetyLevel) -> (w::Before, w::After) {
    match level {
        SafetyLevel::Open => (w::Before::Open, w::After::Open),
        SafetyLevel::Balanced => (w::Before::Balanced, w::After::Balanced),
        SafetyLevel::Careful => (w::Before::Careful, w::After::Careful),
        SafetyLevel::Locked => (w::Before::Locked, w::After::Locked),
        SafetyLevel::Custom => (w::Before::Custom, w::After::Custom),
    }
}

fn heading(lang: Language, id: &str, names: &Names<'_>) -> Sentence {
    w::settings::module_title(lang, module(id), names.of(id))
}

/// What the services on this card are called that aren't parts of CortexKit. The computer sends such a name only beside the changes, so a service that
/// stands elsewhere on the card and has no change stays without one.
struct Names<'a> {
    rows: &'a [ChangeRow],
    changes: &'a [Change],
}

impl Names<'_> {
    /// The name for a sentence. A part of CortexKit has its words there already, whatever the card calls it.
    fn of(&self, id: &str) -> Filling {
        let its = |row: &&ChangeRow| {
            let change = self.changes.get(row.change);
            change.is_some_and(|change| change.module_id == id)
        };
        let called = || plain(&self.rows.iter().find(its)?.words.as_ref()?.module);
        match module(id) {
            w::Module::OtherService => name(called(), Of::Module, Some(id)),
            _ => None,
        }
        .unwrap_or_else(unnamed)
    }
}

pub(crate) fn module(id: &str) -> w::Module {
    match id {
        "aft" => w::Module::Aft,
        "astrocyte" => w::Module::Astrocyte,
        "basal" => w::Module::Basal,
        "broca" => w::Module::Broca,
        "callosum" => w::Module::Callosum,
        "cerebellum" => w::Module::Cerebellum,
        "cingulate" => w::Module::Cingulate,
        "ckbus" => w::Module::Ckbus,
        "claustrum" => w::Module::Claustrum,
        "colliculus" => w::Module::Colliculus,
        "daemon" | "subc" => w::Module::Core,
        "engram" => w::Module::Engram,
        "entorhinal" => w::Module::Entorhinal,
        "fusiform" => w::Module::Fusiform,
        "inspect" => w::Module::Inspect,
        "insula" => w::Module::Insula,
        "magic-context" => w::Module::MagicContext,
        "motor" => w::Module::Motor,
        "nats-hub" => w::Module::NatsHub,
        "nats-server" => w::Module::NatsServer,
        "occipital" => w::Module::Occipital,
        "plexus" => w::Module::Plexus,
        // Earlier computers used these ids for the same part.
        "prefrontal" | "prefrontal-core" | "reserved:prefrontal-core" => w::Module::Prefrontal,
        "striatum" => w::Module::Striatum,
        "subc-mcp" => w::Module::Mcp,
        "synapse" => w::Module::Synapse,
        "thalamus" | "thalamus-harness" => w::Module::Thalamus,
        "wernicke" => w::Module::Wernicke,
        _ => w::Module::OtherService,
    }
}
