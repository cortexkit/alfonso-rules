//! Words about the folders Fonsos can work in, and approving a folder.

use std::sync::Arc;

use approval_words::outside;
use phone_folders::{
    Kind, NotNow, Page, Part, PathStep, Row, Sheet, SheetState, State, Tapped, TappedState,
    Trouble, Why,
};

use crate::{Language, Sentence, names, words::folders as w};

/// What the app knows about the computer whose folders are shown.
pub struct Around<'a> {
    /// The app's language.
    pub language: Language,
    /// The computer's label and its distinguishing mark, if known by the app.
    pub computer: Option<&'a phone_permissions::ComputerName>,
    /// The computer's services are still starting and can offer folders later.
    pub is_starting: bool,
}

impl Around<'_> {
    fn computer(&self) -> sentences::Filling {
        self.computer.map_or_else(
            || names::computer_name(self.language, None, None, None),
            |one| names::computer(self.language, one),
        )
    }
}

/// The headings and warning above the folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageSays {
    /// The page title.
    pub title: Sentence,
    /// Why approving a folder matters.
    pub warning: Sentence,
    /// Heading over the workspaces.
    pub workspaces: Sentence,
    /// Heading over the projects.
    pub projects: Sentence,
    /// What is noteworthy about this computer's list.
    pub notes: NotesSays,
}

/// The titles and notes around the folders of one computer.
pub fn page(page: &Page, around: &Around<'_>) -> PageSays {
    let l = around.language;
    PageSays {
        title: w::folders_title(l),
        warning: w::folders_warning(l),
        workspaces: w::folders_workspaces(l),
        projects: w::folders_projects(l),
        notes: notes(page, around),
    }
}

/// The notes about the whole list and the retry, when offered with a problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotesSays {
    /// The reason for the whole list's refusal, if the first line reports one.
    pub causes: Option<phone_folders::Causes>,
    /// The lines to show in order.
    pub lines: Vec<Sentence>,
    /// A retry when the list couldn't be read.
    pub retry: Option<Sentence>,
}

/// What isn't known or changed, and whether the app should show reading or an empty list.
pub fn notes(page: &Page, around: &Around<'_>) -> NotesSays {
    let l = around.language;
    let trouble = page.trouble.and_then(|trouble| match trouble {
        Trouble::Away => Some(outside::cannot_reach(l, around.computer())),
        // A service still coming up can offer approval once it starts.
        Trouble::NotOffered if around.is_starting => None,
        Trouble::NotOffered => Some(w::folders_too_old(l, around.computer())),
        Trouble::NoAnswer | Trouble::Unreadable if shows_a_list(page) => {
            Some(w::folders_not_read_older(l, around.computer()))
        }
        Trouble::NoAnswer | Trouble::Unreadable => {
            Some(w::folders_not_read_any(l, around.computer()))
        }
        Trouble::Refused => Some(w::folders_not_shown(l, around.computer())),
    });
    let retry = trouble.as_ref().map(|_| outside::try_again(l));
    let mut lines: Vec<_> = trouble.into_iter().collect();
    if page.was_changed {
        lines.push(w::folders_changed(l));
    }
    if page.is_reading
        && page.workspaces.is_empty()
        && page.projects.is_empty()
        && page.trouble.is_none()
    {
        lines.push(w::folders_reading(l));
    }
    if page.nothing && page.unreadable == 0 {
        lines.push(w::folders_none(l));
    }
    if page.unreadable > 0 {
        lines.push(w::folders_unreadable(
            l,
            around.computer(),
            page.unreadable.into(),
        ));
    }
    NotesSays {
        lines,
        retry,
        causes: page.causes.clone(),
    }
}

/// Whether the page still says something from the last list. That there are no folders is from that list, too.
fn shows_a_list(page: &Page) -> bool {
    !page.workspaces.is_empty() || !page.projects.is_empty() || page.nothing || page.unreadable > 0
}

/// The visible name, path, status and action on a folder row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSays {
    /// The reason that came with the last approval attempt, if shown.
    pub causes: Option<phone_folders::Causes>,
    /// The folder name, with any invisible characters marked by the rules.
    pub name: Arc<[Part]>,
    /// The path, with its original segments and markings.
    pub path: Arc<[PathStep]>,
    /// A label for the kind of folder, also used when reading the row aloud.
    pub kind: Sentence,
    /// What stands in place of its approval button.
    pub status: Option<Sentence>,
    /// What became of the last attempt to approve it.
    pub why: Option<Sentence>,
    /// What a tap opens, only when approval is offered.
    pub button: Option<Sentence>,
}

/// What one folder row says and offers.
pub fn row(row: &Row, kind: Kind, around: &Around<'_>) -> RowSays {
    let l = around.language;
    RowSays {
        name: row.name.clone(),
        causes: row.causes.clone(),
        path: row.path.clone(),
        kind: kind_name(kind, l),
        status: match row.state {
            State::Approved => Some(w::folders_approved(l)),
            State::ToApprove => None,
            State::Waiting => Some(w::folders_waiting(l)),
            State::Reading => Some(w::folders_checking(l)),
            State::CannotVerify => Some(w::folders_cant_verify(l, around.computer())),
            State::NotNow(not_now) => match not_now {
                NotNow::Away => Some(outside::cannot_reach(l, around.computer())),
                NotNow::NotOffered if around.is_starting => None,
                NotNow::NotOffered => Some(w::folders_on_computer(l, around.computer())),
                NotNow::NotRead => Some(w::folders_not_read(l, around.computer())),
            },
        },
        why: row.why.map(|why| match (why, row.state) {
            // Only a list that was read after the approval leads to these states, and it says that the folder isn't approved.
            (Why::NotConfirmed, State::ToApprove | State::NotNow(NotNow::NotOffered)) => {
                w::folders_not_approved(l, around.computer())
            }
            _ => reason(why, around),
        }),
        button: (row.state == State::ToApprove).then(|| w::folders_approve(l)),
    }
}

/// An approval in progress whose folder no longer has a row.
pub fn tapped(tapped: &Tapped, around: &Around<'_>) -> RowSays {
    let l = around.language;
    RowSays {
        name: tapped.name.clone(),
        causes: tapped.causes.clone(),
        path: tapped.path.clone(),
        kind: kind_name(tapped.kind, l),
        status: Some(match tapped.state {
            TappedState::Waiting => w::folders_waiting(l),
            TappedState::Reading => w::folders_checking(l),
            TappedState::Ended(why) => reason(why, around),
        }),
        why: None,
        button: None,
    }
}

fn reason(why: Why, around: &Around<'_>) -> Sentence {
    let l = around.language;
    match why {
        Why::Changed => w::folders_changed(l),
        Why::Declined => w::folders_declined(l),
        Why::NoCheck => w::folders_no_check(l, around.computer()),
        Why::Refused => w::folders_refused(l, around.computer()),
        Why::NotSent => w::folders_not_sent(l, around.computer()),
        Why::NotConfirmed => w::folders_not_confirmed(l, around.computer()),
    }
}

fn kind_name(kind: Kind, l: Language) -> Sentence {
    match kind {
        Kind::Workspace => w::folders_workspace(l),
        Kind::Project => w::folders_project(l),
    }
}

/// What stands on a folder approval sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetSays {
    /// The kind of folder and the computer a yes is for.
    pub title: Sentence,
    /// The folder's displayed name, retaining the rules' own markings.
    pub name: Arc<[Part]>,
    /// The exact path, as separate segments with the rules' markings.
    pub path: Arc<[PathStep]>,
    /// Why approving a folder matters.
    pub warning: Sentence,
    /// What stands in place of a yes when the rules don't offer one.
    pub status: Option<Sentence>,
    /// The yes, only when the rules actually offer it.
    pub approve: Option<Sentence>,
}

/// The whole sheet before a folder approval, with the computer named in its title.
pub fn sheet(sheet: &Sheet, around: &Around<'_>) -> SheetSays {
    let l = around.language;
    SheetSays {
        title: names::join(
            l,
            kind_name(sheet.kind, l),
            outside::on(l, around.computer()),
        ),
        name: sheet.name.clone(),
        path: sheet.path.clone(),
        warning: w::folders_warning(l),
        status: match sheet.state {
            SheetState::Reading => Some(w::folders_checking_one(l)),
            SheetState::Ready => None,
            SheetState::NotRead => Some(w::folders_not_read_this(l, around.computer())),
            SheetState::Away => Some(outside::cannot_reach(l, around.computer())),
            SheetState::NotOffered if around.is_starting => None,
            SheetState::NotOffered => Some(w::folders_on_computer(l, around.computer())),
            SheetState::Changed => Some(w::folders_changed(l)),
            SheetState::CannotVerify => Some(w::folders_cant_verify(l, around.computer())),
        },
        approve: (sheet.state == SheetState::Ready).then(|| w::folders_yes(l)),
    }
}
