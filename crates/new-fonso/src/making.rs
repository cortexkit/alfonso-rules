//! What the form says while the last press makes the project, and why that didn't work.
//!
//! It happens before the Fonso is hired: the computer makes the workspace and the project together or neither, and then the hire goes into
//! the project that is there.

use sentences::{Filling, Language, Sentence};

use crate::{rows::LONGEST_NAME, words::new_fonso as w};

/// While the computer makes the project, `with_workspace` when it makes a workspace for it, too.
#[must_use]
pub fn making(with_workspace: bool, language: Language) -> Sentence {
    if with_workspace {
        w::making_both(language)
    } else {
        w::making_project(language)
    }
}

/// Below the rows of the form while [`Pick::NoProject`](crate::Pick::NoProject) is chosen: the last press makes a project for the Fonso all the
/// same. Nobody may read of it for the first time when the computer asks. `name` is what the form has as the Fonso's name, and may be empty.
#[must_use]
pub fn own_project(name: &str, language: Language) -> Sentence {
    match Filling::quote(language, name.trim(), None).filter(|_| !name.trim().is_empty()) {
        Some(name) => w::own_project(language, name),
        None => w::own_project_unnamed(language),
    }
}

/// Why nobody has been hired, as far as it's about the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Another project there is called that. It stands at the row of the project.
    ProjectTaken,
    /// Another workspace is called that. It stands at the row of the workspace.
    WorkspaceTaken,
    /// The person chose [`Pick::NoProject`](crate::Pick::NoProject), and a project is called like the new Fonso. It stands at that row.
    NoProjectTaken,
    /// The same, and the Fonso's name is longer than that of a project can be. It stands at that row, too.
    TooLong,
    /// The chosen workspace isn't there any more. It stands at the row of the workspace.
    WorkspaceGone,
    /// The computer didn't accept the name.
    Characters,
    /// The answer got lost. The same request again can't make a second project.
    MaybeMade,
    /// The computer asked whether it's the person, and that failed or was closed. Nothing was made.
    NotMade,
    /// The project is there now, and the hire after it didn't work. It stands above the reason of the hire.
    MadeNotHired,
}

impl Problem {
    /// The sentence. `name` is that of the project, or of the workspace for [`Self::WorkspaceTaken`].
    #[must_use]
    pub fn says(self, name: &str, language: Language) -> Sentence {
        let with_name: fn(Language, Filling) -> Sentence = match self {
            Self::ProjectTaken => w::project_taken,
            Self::WorkspaceTaken => w::workspace_taken,
            Self::NoProjectTaken => w::no_project_taken,
            Self::MadeNotHired => w::made_not_hired,
            Self::TooLong => {
                let most = Filling::count(u64::try_from(LONGEST_NAME).unwrap_or(u64::MAX));
                return w::no_project_too_long(language, most);
            }
            Self::WorkspaceGone => return w::workspace_gone(language),
            Self::Characters => return w::name_characters(language),
            Self::MaybeMade => return w::maybe_made(language),
            Self::NotMade => return w::not_made(language),
        };
        // A name that can't be shown is one that the computer hasn't accepted either.
        match Filling::quote(language, name, None) {
            Some(name) => with_name(language, name),
            None => w::name_characters(language),
        }
    }
}
