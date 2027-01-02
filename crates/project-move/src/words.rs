//! The sentences, from names that may have nothing in them that can be seen.

use cause_words::{Asked, Cause, Causes, Reader, Told, Where, on_computer, tell};
use sentences::{Filling, Language, Of, Piece, Sentence, outside};

use crate::{
    Computer, SERVICE,
    read::{Blocker, Named, Preview},
    state::Why,
    table::project_move as w,
};

pub(crate) use w::{
    cancel, change, changed, close, move_now, no_workspace, not_known, try_again, unread, workspace,
};

/// So many Fonsos have their name in the sentence. Of more than these, only the number.
const FONSOS: usize = 3;
/// So many links have a sentence of their own.
const LINKS: usize = 2;
/// So many projects tell apart two workspaces with the same name.
const PROJECTS: usize = 2;

/// A name. Without one that can be seen, a sentence takes the form that it has for that, and these empty words never stand there.
fn named(one: &Named, of: Of) -> Filling {
    Filling::name(&one.name, of, Some(&one.id)).unwrap_or_else(|| Filling::unnamed("", ""))
}

fn place(language: Language, computer: &Computer) -> Where {
    match computer {
        Computer::This => Where::Here,
        Computer::Other { id, name } => on_computer(name, Some(id), language),
    }
}

/// The name of a workspace as a whole line.
pub(crate) fn space(language: Language, space: &Named) -> Sentence {
    match Filling::name(&space.name, Of::Workspace, Some(&space.id)) {
        Some(name) => alone(language, &name),
        None => w::unnamed_workspace(language),
    }
}

fn alone(language: Language, name: &Filling) -> Sentence {
    Sentence {
        language,
        pieces: name.pieces().to_vec(),
    }
}

/// Above the list.
pub(crate) fn choose(language: Language, computer: &Computer, project: &Named) -> Sentence {
    w::choose(
        language,
        place(language, computer),
        named(project, Of::Project),
    )
}

/// Below a workspace: how many projects it has, and the first of them if another workspace has the same name.
pub(crate) fn projects(language: Language, all: &[&Named], has_twin: bool) -> Sentence {
    let count = w::project_count(language, all.len() as u64);
    let seen: Vec<&str> = (all.iter().map(|one| one.name.as_str()))
        .filter(|name| outside(name).is_some())
        .take(PROJECTS)
        .collect();
    let is_cut = seen.len() < all.len();
    match Filling::first_names(language, seen, Of::Project).filter(|_| has_twin) {
        None => count,
        Some(names) if is_cut => w::known_by_more(language, Filling::words(count), names),
        Some(names) => w::known_by(language, Filling::words(count), names),
    }
}

/// The question over every sheet.
pub(crate) fn title(language: Language, project: &Named, to: &Named) -> Sentence {
    w::title(
        language,
        named(project, Of::Project),
        named(to, Of::Workspace),
    )
}

/// What a move does.
pub(crate) fn what(language: Language, preview: &Preview) -> Vec<Sentence> {
    let to = named(&preview.to, Of::Workspace);
    let mut says = vec![
        comes_along(language, preview),
        match &preview.from {
            Some(from) => w::shares(language, named(from, Of::Workspace), to),
            None => w::shares_first(language, to),
        },
    ];
    let seen = preview.links.iter().filter_map(|link| {
        let fonso = Filling::name(&link.fonso, Of::Fonso, None)?;
        let supervisor = Filling::name(&link.supervisor, Of::Fonso, None)?;
        let workspace =
            (link.workspace.as_ref()).and_then(|name| Filling::name(name, Of::Workspace, None));
        Some(w::ends(language, fonso, supervisor, workspace))
    });
    let seen: Vec<Sentence> = seen.take(LINKS).collect();
    let more = preview.links_total.saturating_sub(seen.len() as u64);
    let is_first = seen.is_empty();
    says.extend(seen);
    if more > 0 {
        says.push(if is_first {
            w::some_end(language, more)
        } else {
            w::more_end(language, more)
        });
    }
    says
}

fn comes_along(language: Language, preview: &Preview) -> Sentence {
    let total = preview.fonsos_total;
    if total == 0 {
        return w::stays(language);
    }
    let seen = (preview.fonsos.iter())
        .filter_map(|one| Filling::name(&one.name, Of::Fonso, Some(&one.id)));
    let seen: Vec<Filling> = seen.take(FONSOS).collect();
    // A name that nobody can see is counted among the others.
    let more = total.saturating_sub(seen.len() as u64);
    match Filling::named_list(language, seen, more) {
        Some(names) => w::comes_along(language, total, names),
        None => w::some_come_along(language, total),
    }
}

/// Why the project can't be moved, as the preview has it.
pub(crate) fn blocked(
    language: Language,
    computer: &Computer,
    blockers: &[Blocker],
) -> Vec<Sentence> {
    let reasons = blockers.iter().map(|blocker| {
        let told = (blocker.cause.as_ref()).and_then(|cause| told(language, computer, cause));
        let message = blocker.message.as_deref();
        match told {
            Some(told) if told.is_known => Reason::from(told),
            told => match message.and_then(|message| said(computer, message)) {
                Some(said) => Reason::only(said),
                None => told.map_or_else(|| Reason::only(w::not_moved(language)), Reason::from),
            },
        }
    });
    lines(reasons)
}

/// Why the computer has refused.
pub(crate) fn stopped(language: Language, computer: &Computer, why: &Why) -> Vec<Sentence> {
    let only = match why {
        Why::CantAgree => w::cant_agree(language),
        Why::Gone => w::gone(language),
        Why::WorkspaceGone => w::workspace_gone(language),
        Why::NotPermitted => w::not_permitted(language, place(language, computer)),
        Why::Unsaid | Why::NotSent => w::not_moved(language),
        Why::Said(message) => said(computer, message).unwrap_or_else(|| w::not_moved(language)),
        Why::Causes(causes) => {
            let told = causes
                .iter()
                .filter_map(|one| told(language, computer, one));
            return lines(told.map(Reason::from));
        }
    };
    vec![only]
}

/// A reason, and what the person can do about it.
struct Reason {
    says: Sentence,
    help: Option<Sentence>,
}

impl Reason {
    fn only(says: Sentence) -> Self {
        Self { says, help: None }
    }
}

impl From<Told> for Reason {
    fn from(told: Told) -> Self {
        Self {
            says: told.says,
            help: told.help,
        }
    }
}

/// First all reasons and then what helps, because several names that are taken have the same help. Nothing stands there twice.
fn lines(reasons: impl Iterator<Item = Reason>) -> Vec<Sentence> {
    let (says, helps): (Vec<_>, Vec<_>) = reasons.map(|one| (one.says, one.help)).unzip();
    let mut lines: Vec<Sentence> = Vec::new();
    for line in says.into_iter().chain(helps.into_iter().flatten()) {
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

/// Whether there are words for exactly this cause. Without them only its kind is known.
pub(crate) fn is_known(cause: &Cause) -> bool {
    told(Language::English, &Computer::This, cause).is_some_and(|told| told.is_known)
}

fn told(language: Language, computer: &Computer, cause: &Cause) -> Option<Told> {
    let causes = Causes::new(vec![cause.clone()]).ok()?;
    let asked = Asked {
        module: SERVICE,
        changes: true,
        same_again: false,
        on: place(language, computer),
    };
    let names = ();
    let reader = Reader {
        language,
        names: &names,
    };
    tell(causes.as_slice(), &asked, &reader).into_iter().next()
}

/// The computer's own sentence, as a quote and in English, in which a service writes. Only its piece says whose words they are, so nothing of the
/// app's own stands around it. `None` if nothing of it can be seen.
fn said(computer: &Computer, message: &str) -> Option<Sentence> {
    let from = match computer {
        Computer::This => None,
        Computer::Other { name, .. } => outside(name),
    };
    let text = outside(message)?;
    Some(Sentence {
        language: Language::English,
        pieces: vec![Piece::Quote { text, from }],
    })
}
