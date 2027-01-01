//! Where a new Fonso works: the lists in which a person picks a workspace and then a project, or makes new ones.
//!
//! A Fonso is one of the person's long-lived AI partners. It's hired into a project, and a project belongs to a workspace. Every app asks for
//! the two in steps, each a list with a search field above it. This crate decides which rows stand in each list, in which order, what a
//! search finds and what the rows say, in the six languages of the apps. An app draws them and acts on what is picked.
//!
//! **What the app gives:** what it knows of the workspaces, projects and paired computers ([`Lists`]), what it and the computer can do
//! ([`Abilities`]), at which [`Step`] the person is, and what is typed. What nobody has read yet has a value of its own and is never an empty
//! list or a zero.
//!
//! **What it gets:** the rows with their [`Pick`] from [`rows`], and from [`above`] what stands above them. A pick carries ids and names.
//! A sentence is only for reading: never decide by one. Which row is the current choice, for a check mark, the app knows by its own last
//! pick.
//!
//! **What the app does with a pick.** Moving between the steps, going back, the form and everything that is sent stay in the app:
//!
//! | Pick | What comes next |
//! |---|---|
//! | [`Pick::Space`] | [`Step::Project`] with it, or the form when a project was waiting for its workspace ([`Step::WorkspaceFor`]) |
//! | [`Pick::NameWorkspace`], [`Pick::NameProject`] | The caret goes into the search field. The typed name then has a row of its own |
//! | [`Pick::FromFolder`] | The system's window for choosing a folder, then the form with [`Spot::NewProject`] |
//! | [`Pick::WithoutFolder`] | The form with [`Spot::NewProject`] |
//! | [`Pick::Project`] | The form with [`Spot::Project`]. From [`Space::Unassigned`] first [`Step::WorkspaceFor`], then [`Spot::Unplaced`] |
//! | [`Pick::NoProject`] | The form. Its last press makes a project without a folder, called like the new Fonso: [`Spot::NewProject`] |
//! | [`Pick::WorkspaceHead`] | The form with [`Spot::WorkspaceHead`] |
//! | [`Pick::AnotherComputer`] | The page on which projects are made on other computers |
//!
//! An app whose form has a row for the project and one for the workspace takes [`Step::AnyProject`] and [`Step::AnyWorkspace`] in place of
//! [`Step::Project`] and [`Step::Workspace`]: the projects of all workspaces in one list, those of the chosen one first, and the head of the
//! chosen workspace below the workspaces.
//!
//! **Nothing is made before the last press on the form.** A picked place is only words until then, also one that is new. The workspace, the
//! project and the Fonso are made by that one confirmed press, behind the app's own check of the person.
//!
//! ```
//! use new_fonso::{Abilities, List, Lists, Pick, Space, Step, Workspace, rows};
//! use sentences::{Language, text};
//!
//! let garden = Workspace { id: Some("w1".into()), name: "Garden".into(), projects: Some(2), fonsos: None, known_by: Vec::new() };
//! let lists = Lists { workspaces: List::Read(vec![garden]), projects: List::Reading, computers: Vec::new() };
//! let can = Abilities { can_make_project: true, can_make_workspace: true, ..Abilities::default() };
//! let shown = rows(&lists, can, &Step::Workspace, "gar", Language::English);
//! let titles: Vec<String> = shown.iter().flat_map(|section| &section.rows).map(|row| text(&row.title)).collect();
//! assert_eq!(titles, ["Garden", "Create workspace “gar”"]);
//! assert_eq!(shown[0].rows[0].detail.as_ref().map(text).as_deref(), Some("2 projects"));
//! assert_eq!(shown[1].rows[0].pick, Pick::Space(Space::New { name: "gar".into() }));
//! ```
//!
//! The rules:
//!
//! - **A row that makes something never stands above a match.** The Return key takes the first row, and it must not make a second "Garden shed" for
//!   somebody who has typed "shed". While nothing is typed there are no matches. An app may then show the section [`SectionKind::New`] at the top.
//! - **"Create …" comes only for a name that nothing in the list has.** Capitals and spaces around it don't count.
//! - **Nothing can be made in "No workspace".** A project from there first gets a workspace, and that list has no "No workspace".
//! - **What isn't known isn't said.** A count or a head that nobody has read is left out.
//! - **A search looks at the title and the small line below it.** A match at the beginning of a word comes first.

// A panic in this crate would end the whole app on a phone.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod making;
mod place;
mod rows;
mod say;
mod search;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use making::{Problem, making, own_project};
pub use place::{Pick, Space, Spot, Step};
pub use rows::{
    Abilities, Above, Head, LONGEST_NAME, Lead, List, Lists, Project, Row, Section, SectionKind,
    Workspace, above, rows,
};

/// The words around the lists. Each takes the language.
pub mod around {
    pub use crate::words::new_fonso::{
        back, choose_folder, create, new_fonso, pick, start, start_detail,
    };
}
