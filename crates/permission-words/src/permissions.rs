//! The page of standing permissions and refusals, and the questions that change them.

mod change;
mod rows;

use phone_permissions::{
    ConfirmAll, Found, HolderKey, HolderRow, Note, Page, Permissions, Said, WentBackNotice,
};
use sentences::{Filling, Of};

use crate::names::FillSentence;
use crate::{
    App, Heading, Language, Millis, Reading, Reason, Sentence, Timed, names,
    words::permissions as w,
};

pub use change::{
    AskingSays, ChoiceSays, LeftOutSays, LinkedEndSays, QuestionSays, SheetPartSays, SheetSays,
    asking, linked_ends, question, sheet,
};
pub use rows::{Button, Command, Line, Role, RowSays, row};

/// Introduce the group only once, above its first child. A link alone says
/// nothing about a repository, so the specific wording needs a known GitHub bot.
pub fn linked(lang: Language, parent: &phone_permissions::Row) -> Sentence {
    if matches!(
        parent.identity,
        Some(phone_permissions::PermissionIdentity::GitHub)
    ) {
        w::perm_linked_bot(lang)
    } else {
        w::perm_linked(lang)
    }
}

/// Heading above the nonempty list from `Question::also_ends_for` for the
/// selected choice. The complete list can include other computers.
pub fn also_ends(lang: Language) -> Sentence {
    w::perm_also_ends(lang)
}

/// The app facts and moment at which the person sees the permissions page.
pub struct Around<'a> {
    /// The language, device, identity check, and names available to the app.
    pub app: &'a App<'a>,
    /// Whether this person's list spans several computers.
    pub several_computers: bool,
    /// The moment at which these words are shown, in milliseconds since 1970.
    pub now: Millis,
}

/// Search the rules' own text and names, then the displayed title and lines. Buttons aren't indexed.
pub fn search(permissions: &Permissions, text: &str, around: &Around<'_>) -> Vec<Found> {
    permissions.search_also(text, around.now, &|record| {
        let says = row(record, around);
        std::iter::once(says.title.plain())
            .chain(says.lines.iter().map(|line| line.says.plain()))
            .collect::<Vec<_>>()
            .join("\n")
    })
}

/// Words around the list of people, projects, and programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageWords {
    /// The page title.
    pub title: Sentence,
    /// What the page is about.
    pub intro: Sentence,
    /// Placeholder for the search field.
    pub search: Sentence,
    /// Heading over the Fonsos.
    pub fonsos: Sentence,
    /// Heading over everything else.
    pub other: Sentence,
    /// What stands in place of the list when it has no rows. Nothing when no computer is being waited for and some couldn't be
    /// read: the notes say so. When a computer is still starting, it's the sentence about that, and then it isn't among the notes.
    pub empty: Option<Sentence>,
    /// What isn't known about the list, and isn't said by [`empty`](Self::empty).
    pub notes: Vec<NoteSays>,
    /// Where permissions were brought back from a backup, and the offered dismiss buttons.
    pub restored: Vec<(Sentence, Option<Sentence>)>,
}

/// The titles and notes around the list. Call [`checked`] with `page.checked_at` for its age.
pub fn page(page: &Page, app: &App<'_>) -> PageWords {
    let l = app.language;
    let is_reading = page.notes.is_empty() || page.notes.iter().any(is_awaited);
    let starting = (page.holders.is_empty() && !is_reading)
        .then(|| first_starting(&page.notes, l))
        .flatten();
    PageWords {
        title: w::perm_title(l),
        intro: w::perm_intro(l),
        search: w::perm_search(l),
        fonsos: w::perm_heading_fonsos(l),
        other: w::perm_heading_other(l),
        notes: if starting.is_some() {
            notes_beside(&page.notes, app)
        } else {
            notes(&page.notes, app)
        },
        empty: match starting {
            _ if !page.holders.is_empty() => None,
            _ if page.nothing => Some(w::perm_nothing(l)),
            _ if is_reading => Some(w::perm_reading(l)),
            starting => starting,
        },
        restored: page.went_back.iter().map(|one| went_back(one, l)).collect(),
    }
}

fn is_awaited(note: &Note) -> bool {
    matches!(note, Note::NotYetRead { .. })
}

/// What an empty page says in place of its list when a computer can still add something to it.
fn first_starting(notes: &[Note], lang: Language) -> Option<Sentence> {
    notes.iter().find_map(|note| match note {
        Note::StillStarting {
            computer,
            takes_long,
        } => Some(starting(computer, *takes_long, lang)),
        _ => None,
    })
}

/// The notes without the one that [`first_starting`] has said already.
fn notes_beside(all: &[Note], app: &App<'_>) -> Vec<NoteSays> {
    let mut left = all.to_vec();
    if let Some(at) = (left.iter()).position(|note| matches!(note, Note::StillStarting { .. })) {
        left.remove(at);
    }
    notes(&left, app)
}

fn starting(
    computer: &phone_permissions::ComputerName,
    takes_long: bool,
    lang: Language,
) -> Sentence {
    let name = names::computer(lang, computer);
    if takes_long {
        w::perm_note_starting_long(lang, name)
    } else {
        w::perm_note_starting(lang, name)
    }
}

/// What stands in place of results when nobody matches the search.
pub fn no_match(query: &str, lang: Language) -> Sentence {
    Filling::quote(lang, query, None)
        .map_or_else(|| w::perm_no_matches(lang), |q| w::perm_no_match(lang, q))
}

/// One line in the list of people, projects and programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolderSays {
    /// Who the permissions are for.
    pub title: Sentence,
    /// Number of permissions and refusals that count.
    pub count: Sentence,
    /// The category of an installed plugin, whose name is only what it calls itself.
    pub note: Option<Sentence>,
    /// The distinguishing id or project path to show beside the name when required.
    pub identity: Option<Sentence>,
}

/// The name, count and distinguishing id or folder on one line of the list.
pub fn holder(row: &HolderRow, lang: Language) -> HolderSays {
    HolderSays {
        title: holder_title(&row.key, row.name.as_deref(), lang),
        count: w::perm_count(lang, row.count.into()),
        note: (matches!(row.key, HolderKey::Installed(_)) && row.name.is_some())
            .then(|| w::perm_installed(lang)),
        identity: identity(&row.key, row.needs_id, lang),
    }
}

pub(super) fn identity(key: &HolderKey, needed: bool, lang: Language) -> Option<Sentence> {
    if !needed && !matches!(key, HolderKey::Installed(_)) {
        return None;
    }
    let id = match key {
        HolderKey::Fonso(id) | HolderKey::FonsoAndWorkers(id) => id.as_str(),
        HolderKey::Installed(id) | HolderKey::Project(id) => id,
        _ => return None,
    };
    Filling::name(id, Of::Address, None).map(|id| names::alone(lang, id))
}

/// The holder as a title that stands by itself.
fn holder_title(key: &HolderKey, name: Option<&str>, lang: Language) -> Sentence {
    match key {
        HolderKey::Fonso(id) => names::fonso_alone(lang, name, id.as_str()),
        _ => names::alone(lang, holder_name(key, name, lang)),
    }
}

/// The holder inside a sentence.
pub(super) fn holder_name(key: &HolderKey, name: Option<&str>, lang: Language) -> Filling {
    let words = match key {
        HolderKey::Fonso(id) => return names::fonso(lang, name, Some(id.as_str())),
        HolderKey::FonsoAndWorkers(id) => {
            match name.and_then(|name| Filling::name(name, Of::Fonso, Some(id.as_str()))) {
                Some(name) => w::holder_with_workers(lang, name),
                None => w::holder_with_workers_unknown(lang),
            }
        }
        HolderKey::AnyFonso => w::perm_any_fonso(lang),
        HolderKey::Project(_) => name
            .and_then(|name| Filling::quote(lang, name, None))
            .map_or_else(
                || w::perm_a_project(lang),
                |name| w::holder_project(lang, name),
            ),
        HolderKey::Modules => w::perm_services(lang),
        HolderKey::Installed(id) => {
            match name.and_then(|name| Filling::name(name, Of::Other, Some(id))) {
                Some(name) => return name,
                None => w::perm_installed(lang),
            }
        }
        HolderKey::Programs => w::perm_programs(lang),
        HolderKey::Flows => w::perm_flows(lang),
        HolderKey::Yours => w::perm_yours(lang),
        HolderKey::Others => w::perm_others(lang),
    };
    words.fill()
}

/// The empty line on a page for one person, project or program. When a computer is still starting, it says that, and no page says
/// that there are no permissions. Draw [`holder_notes`] beside it, so that the sentence doesn't stand there twice.
pub fn empty_holder(page: &phone_permissions::HolderPage, lang: Language) -> Option<Sentence> {
    page.rows.is_empty().then(|| {
        if page.notes.is_empty() {
            w::perm_none(lang)
        } else {
            first_starting(&page.notes, lang).unwrap_or_else(|| w::perm_none_here(lang))
        }
    })
}

/// What isn't known about the permissions on a page for one person, project or program, and isn't said by [`empty_holder`].
pub fn holder_notes(page: &phone_permissions::HolderPage, app: &App<'_>) -> Vec<NoteSays> {
    if page.rows.is_empty() {
        notes_beside(&page.notes, app)
    } else {
        notes(&page.notes, app)
    }
}

/// The title, count and button above several permissions waiting for confirmation.
pub fn confirm_all(all: &ConfirmAll, lang: Language) -> (Heading, Sentence) {
    (
        Heading::new(
            w::perm_needs_confirm(lang, names::computer(lang, &all.computer)),
            w::perm_count(lang, all.count.into()),
        ),
        w::perm_confirm_all(lang),
    )
}

/// What the app knows and doesn't know about part of the list.
pub fn note(note: &Note, app: &App<'_>) -> Heading {
    let l = app.language;
    let name = |computer| names::computer(l, computer);
    let from = |at: Option<_>| at.map(|at| w::perm_note_from(l, Filling::time(at)));
    match note {
        Note::NotYetRead { computer, since } => {
            Heading::new(w::perm_note_not_yet(l, name(computer)), from(*since))
        }
        Note::Silent {
            computer, since, ..
        } => Heading::new(
            if since.is_some() {
                w::perm_note_quiet(l, name(computer))
            } else {
                w::perm_note_silent(l, name(computer))
            },
            from(*since),
        ),
        Note::NotAllowed { computer, .. } => Heading::new(not_allowed(computer, app), None),
        Note::StillStarting {
            computer,
            takes_long,
        } => Heading::new(starting(computer, *takes_long, l), None),
        Note::ModuleOff {
            computer,
            module,
            read_at,
            ..
        } => Heading::new(
            w::perm_note_off(l, name(computer), names::service(l, module)),
            read_at.map(|at| w::perm_note_off_from(l, Filling::time(at))),
        ),
        Note::ModuleUnread {
            computer,
            module,
            has_older_rows,
            ..
        } => {
            let (computer, service) = (name(computer), names::service(l, module));
            Heading::new(
                if *has_older_rows {
                    w::perm_note_unread_older(l, computer, service)
                } else {
                    w::perm_note_unread(l, computer, service)
                },
                None,
            )
        }
        Note::NotKept {
            computer, count, ..
        } => Heading::new(
            w::perm_note_not_kept(l, name(computer), (*count).into()),
            None,
        ),
        Note::ModuleIncomplete { computer, module } => Heading::new(
            w::perm_note_incomplete(l, name(computer), names::service(l, module)),
            None,
        ),
        Note::RowsUnreadable {
            computer, count, ..
        } => Heading::new(w::perm_note_rows(l, name(computer), (*count).into()), None),
    }
    .because(reasons(note))
}

/// The reason that a computer gave for what a note says.
fn reasons(note: &Note) -> Vec<Reason> {
    match note {
        Note::Silent { computer, why, .. } | Note::NotAllowed { computer, why } => {
            Reason::list(why.as_ref(), computer, None)
        }
        Note::ModuleOff {
            computer,
            module,
            why,
            ..
        }
        | Note::ModuleUnread {
            computer,
            module,
            why,
            ..
        } => Reason::list(why.as_ref(), computer, Some(&module.id)),
        Note::NotYetRead { .. }
        | Note::StillStarting { .. }
        | Note::NotKept { .. }
        | Note::ModuleIncomplete { .. }
        | Note::RowsUnreadable { .. } => Vec::new(),
    }
}

fn not_allowed(computer: &phone_permissions::ComputerName, app: &App<'_>) -> Sentence {
    w::perm_note_not_allowed(
        app.language,
        names::computer(app.language, computer),
        app.device.into(),
    )
}

/// The notice about a restored list, with a dismiss button only when offered.
pub fn went_back(notice: &WentBackNotice, lang: Language) -> (Sentence, Option<Sentence>) {
    (
        w::perm_went_back(lang, names::computer(lang, &notice.computer), notice.to_ms),
        notice.can_dismiss.then(|| w::perm_went_back_dismiss(lang)),
    )
}

/// The age on the permissions page and the next minute, hour, or day boundary it uses.
/// Both moments are of the steady clock, by which [`phone_permissions::Page::checked_at`] counts.
pub fn checked(at: Millis, now: Millis, lang: Language) -> Timed {
    const MINUTE: Millis = 60_000;
    const HOUR: Millis = 60 * MINUTE;
    const DAY: Millis = 24 * HOUR;
    let age = now.saturating_sub(at).max(0);
    let (words, unit) = match age {
        0..MINUTE => (w::perm_checked_now(lang), MINUTE),
        MINUTE..HOUR => (w::perm_checked_minutes(lang, (age / MINUTE) as u64), MINUTE),
        HOUR..DAY => (w::perm_checked_hours(lang, (age / HOUR) as u64), HOUR),
        _ => (w::perm_checked_days(lang, (age / DAY) as u64), DAY),
    };
    let base = at.max(now.saturating_sub(age % unit));
    Timed {
        words,
        changes_at: base.checked_add(unit),
    }
}

/// An app note on the list, with its own time kept on a separate line.
pub type NoteSays = Heading;

/// What isn't known about the list. Computers with no time of their own can share a line.
pub fn notes(notes: &[Note], app: &App<'_>) -> Vec<NoteSays> {
    let l = app.language;
    let quiet = notes
        .iter()
        .filter_map(|one| match one {
            Note::Silent {
                computer,
                since: None,
                ..
            } => Some(names::computer(l, computer)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut group = (quiet.len() > 1).then(|| names::listed(l, quiet)).flatten();
    let mut seen_group = false;
    notes
        .iter()
        .filter_map(|one| match one {
            Note::Silent { since: None, .. } if seen_group => None,
            Note::Silent { since: None, .. } if group.is_some() => {
                seen_group = true;
                group
                    .take()
                    .map(|names| Heading::new(w::perm_note_silent_many(l, names), None))
                    .map(|heading| {
                        let without_a_time =
                            |one: &&Note| matches!(one, Note::Silent { since: None, .. });
                        let silent = notes.iter().filter(without_a_time);
                        heading.because(silent.flat_map(reasons).collect())
                    })
            }
            _ => Some(note(one, app)),
        })
        .collect()
}

/// The computer, subject and message about the last change, with its own words set apart, and the reason that came with it.
pub fn said(said: &Said, lang: Language) -> (Sentence, Reading, Reading, Option<Reason>) {
    (
        names::alone(lang, names::computer_alone(lang, &said.computer)),
        Reading::own(said.subject.as_str()),
        Reading::own(said.message.as_str()),
        Reason::list(said.why.as_ref(), &said.computer, Some(&said.module.id)).pop(),
    )
}
