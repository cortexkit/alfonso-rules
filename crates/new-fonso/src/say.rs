//! What the rows say, from names that may be missing or have nothing in them that can be seen.

use sentences::{Filling, Language, Of, Sentence, text};

use crate::{Head, Project, Workspace, words::new_fonso as w};

/// A name, or the word for a missing one. By that a sentence takes its form without a name.
fn named(name: &str, of: Of, id: Option<&str>, unnamed: impl FnOnce() -> Sentence) -> Filling {
    Filling::name(name, of, id).unwrap_or_else(|| {
        let words = text(&unnamed());
        Filling::unnamed(&words, &words)
    })
}

pub(crate) fn workspace(language: Language, name: &str, id: Option<&str>) -> Filling {
    named(name, Of::Workspace, id, || w::unnamed_workspace(language))
}

pub(crate) fn project(language: Language, name: &str, id: Option<&str>) -> Filling {
    named(name, Of::Project, id, || w::unnamed_project(language))
}

/// A name that is the whole line.
pub(crate) fn alone(language: Language, name: Filling) -> Sentence {
    Sentence {
        language,
        pieces: name.pieces().to_vec(),
    }
}

/// "2 projects · 3 Fonsos", without a count that nobody has read.
pub(crate) fn counts(
    language: Language,
    projects: Option<u64>,
    fonsos: Option<u64>,
) -> Option<Sentence> {
    let projects = projects.map(|count| w::project_count(language, count));
    let fonsos = fonsos.map(|count| w::fonso_count(language, count));
    match (projects, fonsos) {
        (Some(projects), Some(fonsos)) => Some(w::counts(
            language,
            Filling::words(fonsos),
            Filling::words(projects),
        )),
        (one, other) => one.or(other),
    }
}

/// "Reedling, Sorrelo · 2 projects · 3 Fonsos": the first two names come first, so they also stand there when the line is cut. Without a name
/// that can be seen it's only the numbers.
pub(crate) fn known_by(
    language: Language,
    names: &[String],
    counts: Option<Sentence>,
) -> Option<Sentence> {
    let seen = names
        .iter()
        .map(String::as_str)
        .filter(|name| Filling::name(name, Of::Other, None).is_some());
    let Some(names) = Filling::first_names(language, seen.take(2), Of::Other) else {
        return counts;
    };
    Some(match counts {
        Some(counts) => w::known_by(language, Filling::words(counts), names),
        None => alone(language, names),
    })
}

/// What the new Fonso becomes in a project: its head, or one more below the head it has. `None` while nobody knows.
pub(crate) fn becomes(language: Language, head: &Head) -> Option<Sentence> {
    match head {
        Head::Unknown => None,
        Head::None => Some(w::becomes_head(language)),
        Head::Named(name) => Some(w::joins_head(language, leader(name))),
    }
}

/// Where a project is, in a list that has those of all workspaces.
pub(crate) enum Place {
    /// In the workspace of this name.
    In(String),
    /// It belongs to none.
    Nowhere,
    /// Nobody has read the name of its workspace.
    Unknown,
}

impl Place {
    pub(crate) fn of(project: &Project, workspaces: &[Workspace]) -> Self {
        let Some(id) = project.workspace_id() else {
            return Self::Nowhere;
        };
        workspaces
            .iter()
            .find(|workspace| workspace.id.as_deref() == Some(id))
            .map_or(Self::Unknown, |workspace| Self::In(workspace.name.clone()))
    }

    /// The words by which a search finds the projects there.
    pub(crate) fn search(self, language: Language) -> String {
        match self {
            Self::In(name) => name,
            Self::Nowhere => text(&w::no_workspace(language)),
            Self::Unknown => String::new(),
        }
    }
}

/// Where the project is, and what the new Fonso becomes there. A place that nobody knows is left out.
pub(crate) fn becomes_in(language: Language, head: &Head, place: &Place) -> Option<Sentence> {
    let workspace = match place {
        Place::Nowhere => None,
        Place::In(name) => match Filling::name(name, Of::Workspace, None) {
            Some(name) => Some(name),
            None => return becomes(language, head),
        },
        Place::Unknown => return becomes(language, head),
    };
    Some(match head {
        Head::Unknown => w::in_workspace(language, workspace),
        Head::None => w::in_workspace_becomes_head(language, workspace),
        Head::Named(name) => w::in_workspace_joins_head(language, leader(name), workspace),
    })
}

/// A Fonso that leads a project. Without a name, the sentence has a form of its own, and the empty words are never shown.
fn leader(name: &str) -> Filling {
    Filling::name(name, Of::Fonso, None).unwrap_or_else(|| Filling::unnamed("", ""))
}

/// Where a project can be made when it isn't this computer.
pub(crate) fn elsewhere(language: Language, computers: &[String]) -> Sentence {
    let only = match computers {
        [only] => Filling::name(only, Of::Computer, None),
        _ => None,
    };
    match only {
        Some(only) => w::project_on_computer(language, only),
        None => w::project_on_other_computers(language),
    }
}
