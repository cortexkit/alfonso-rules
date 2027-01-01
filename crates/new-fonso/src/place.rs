//! The places that a person can pick, and the step at which they pick.

use sentences::{Language, Sentence};
use serde::{Deserialize, Serialize};

use crate::{say, words::new_fonso as w};

/// The workspace that the new Fonso goes into.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Space {
    /// One that is there.
    Listed {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
    },
    /// None: where the projects are that belong to no workspace.
    Unassigned,
    /// One that the last press makes, together with its first project.
    New {
        /// Its name: what a person sees of what was typed, at most [`LONGEST_NAME`](crate::LONGEST_NAME) characters.
        name: String,
    },
}

impl Space {
    /// Its name for the title of a later step. A new one is marked, so that the person sees everything that the last press makes.
    #[must_use]
    pub fn crumb(&self, language: Language) -> Sentence {
        match self {
            Self::Listed { id, name } => {
                say::alone(language, say::workspace(language, name, Some(id)))
            }
            Self::New { name } => w::made_new(language, say::workspace(language, name, None)),
            Self::Unassigned => w::no_workspace(language),
        }
    }
}

/// Where in that workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spot {
    /// A project that is there.
    Project {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
    },
    /// A project that belongs to no workspace yet. The last press moves it into the one that was picked for it.
    Unplaced {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
    },
    /// A project that the last press makes.
    NewProject {
        /// Its name: as it was typed, or that of the folder.
        name: String,
        /// The path of its folder. `None`: it gets none.
        folder: Option<String>,
    },
    /// Over all projects of the workspace, as its head.
    WorkspaceHead,
}

impl Space {
    /// The id of a workspace that's there. "No workspace" and a new one have none.
    pub(crate) fn listed_id(&self) -> Option<&str> {
        match self {
            Self::Listed { id, .. } => Some(id),
            Self::Unassigned | Self::New { .. } => None,
        }
    }
}

impl Spot {
    /// The project's name for the title of a later step, marked when the last press makes it. A head of a workspace is in no project.
    #[must_use]
    pub fn crumb(&self, language: Language) -> Option<Sentence> {
        match self {
            Self::Project { id, name } | Self::Unplaced { id, name } => {
                Some(say::alone(language, say::project(language, name, Some(id))))
            }
            Self::NewProject { name, .. } => {
                Some(w::made_new(language, say::project(language, name, None)))
            }
            Self::WorkspaceHead => None,
        }
    }
}

/// The list that the person looks at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Step {
    /// Pick or make a workspace.
    #[default]
    Workspace,
    /// Pick or make a project in this workspace.
    Project(Space),
    /// Pick a project of any workspace. For an app whose form has a row for the project and one for the workspace, so that a person can pick
    /// them in any order.
    AnyProject {
        /// The workspace that the form has now. Its projects come first, and a new one, or none, is for it. `None` while nothing is picked:
        /// then nothing can be made.
        chosen: Option<Space>,
    },
    /// Pick or make a workspace, or go on with the head of the one that the form has now. It belongs to [`Self::AnyProject`], whose list
    /// hasn't got the head.
    AnyWorkspace {
        /// The workspace that the form has now.
        chosen: Option<Space>,
    },
    /// Pick or make the workspace for this project, which belongs to none yet.
    WorkspaceFor {
        /// The project's id.
        id: String,
        /// The project's name.
        name: String,
    },
}

/// What picking a row means. Nothing of it is made yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Go on with this workspace.
    Space(Space),
    /// Type the name of a new workspace.
    NameWorkspace,
    /// Choose the folder of a new project.
    FromFolder,
    /// Type the name of a new project without a folder.
    NameProject,
    /// Go on with a new project without a folder.
    WithoutFolder {
        /// Its name: what a person sees of what was typed, at most [`LONGEST_NAME`](crate::LONGEST_NAME) characters.
        name: String,
    },
    /// Go on with this project. One that belongs to no workspace needs one first, by [`Step::WorkspaceFor`]. After [`Step::AnyProject`] the app
    /// looks up by the id in which workspace it is.
    Project {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
    },
    /// Go on without a project in this workspace. A Fonso always works in one, so the last press makes a project without a folder there and
    /// calls it like the new Fonso.
    NoProject(Space),
    /// Go on with the head of the workspace.
    WorkspaceHead,
    /// Make the project on another computer first.
    AnotherComputer,
}
