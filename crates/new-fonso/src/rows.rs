//! Which rows stand in each list, and what stands above them.

use std::collections::HashMap;

use sentences::{Filling, Language, Sentence, outside_up_to, text};

use crate::{
    Pick, Space, Step,
    say::{self, Place},
    search::{Query, Rank},
    words::new_fonso as w,
};

/// A list as far as the app knows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum List<T> {
    /// It was asked for, and no answer has come yet.
    #[default]
    Reading,
    /// It couldn't be read.
    Unread,
    /// It was read. It can be empty.
    Read(Vec<T>),
}

/// What the app knows. The order doesn't matter: the rows get theirs here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// The workspaces, and an entry without an id for the projects that belong to none.
    pub workspaces: List<Workspace>,
    /// The projects of all workspaces.
    pub projects: List<Project>,
    /// The names of the paired computers on which a project could be made.
    pub computers: Vec<String>,
}

/// A workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    /// Its id. `None` is the entry for the projects that belong to no workspace. It stands in the list only when its number of projects is
    /// known and isn't 0. An empty id is a mistake of the computer: nothing could go into such a workspace, so it's left out.
    pub id: Option<String>,
    /// Its name. The entry without an id gets its words here.
    pub name: String,
    /// How many projects it has. `None`: nobody has read that.
    pub projects: Option<u64>,
    /// How many Fonsos work in its projects. `None`: nobody has read that.
    pub fonsos: Option<u64>,
    /// The names of its Fonsos as the app shows them, or those of its projects if it has no Fonso. Two computers can each have made a
    /// workspace "Personal": only then the first two of these stand below each, before the numbers. Empty: nobody has read that.
    pub known_by: Vec<String>,
}

/// A project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// Its id.
    pub id: String,
    /// The id of its workspace. `None` or empty: it belongs to none.
    pub workspace: Option<String>,
    /// Its name.
    pub name: String,
    /// Who leads it.
    pub head: Head,
}

impl Project {
    /// The id of its workspace, if it belongs to one.
    pub(crate) fn workspace_id(&self) -> Option<&str> {
        self.workspace.as_deref().filter(|id| !id.is_empty())
    }
}

/// The Fonso that leads a project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Head {
    /// Nobody has read that yet.
    #[default]
    Unknown,
    /// It has none.
    None,
    /// This one, by its name.
    Named(String),
}

/// What the app and the computer can do. A `false` leaves the row out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Abilities {
    /// A project can be made on this computer. Without it no row makes one here, "No project" included.
    pub can_make_project: bool,
    /// A workspace can be made on this computer. It's made only together with its first project, so [`Step::Workspace`] offers a new one only
    /// with `can_make_project`, too. For [`Step::WorkspaceFor`] the project is there already.
    pub can_make_workspace: bool,
    /// A folder on the computer can be chosen from here.
    pub from_folder: bool,
    /// The app has a page on which a project can be made on another computer. What this computer can make doesn't matter for that.
    pub on_another_computer: bool,
    /// The workspace of this step can get a head now: its folder is set, and the person has approved it on this computer.
    pub workspace_head: bool,
    /// The app can hire a Fonso without a project, as [`Pick::NoProject`] says. That row then leads those for a new project. While
    /// nothing is typed, the projects have their number as the heading, because such an app shows the rows for new ones above them.
    pub without_project: bool,
}

impl Abilities {
    /// Whether a project can be made in `space`. "No workspace" takes none.
    fn makes_project_in(self, space: &Space) -> bool {
        self.can_make_project && *space != Space::Unassigned
    }

    /// Whether a workspace can be made, with a project that is there already or with a new one.
    fn makes_workspace(self, has_project: bool) -> bool {
        self.can_make_workspace && (has_project || self.can_make_project)
    }
}

/// Rows that belong together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// What its rows are.
    pub kind: SectionKind,
    /// Its heading, if it has one.
    pub title: Option<Sentence>,
    /// Its rows, never none.
    pub rows: Vec<Row>,
}

/// What the rows of a section are.
///
/// While nothing is typed, an app can show [`SectionKind::New`] above the others, as the phones do. Once something is typed, the sections stay in
/// the order in which they come, because nothing may be made as long as a row below fits what was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    /// The workspaces or projects that are there.
    Listed,
    /// Those that make something, and "No project".
    New,
    /// The one for the head of the workspace.
    WorkspaceHead,
    /// The one that leads to other computers.
    AnotherComputer,
}

/// A row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it is.
    pub title: Sentence,
    /// Small, below the title.
    pub detail: Option<Sentence>,
    /// The picture before it.
    pub lead: Lead,
    /// What picking it means.
    pub pick: Pick,
}

/// The picture before a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// That of a workspace.
    Workspace,
    /// That of a project. "No project" has it, too.
    Project,
    /// Something is made here that isn't there yet.
    New,
}

/// What stands above the rows of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Above {
    /// What the person is asked, when the rows alone don't say what they're picked for.
    pub question: Option<Sentence>,
    /// In the empty search field.
    pub search: Sentence,
    /// That the list is still read or couldn't be. The rows can have one all the same that needs no list.
    pub line: Option<Sentence>,
}

/// The rows of a step for what is typed, best match first. No sections: nothing matches, or the list wasn't read ([`Above::line`]).
#[must_use]
pub fn rows(
    lists: &Lists,
    abilities: Abilities,
    step: &Step,
    typed: &str,
    language: Language,
) -> Vec<Section> {
    let picker = Picker {
        language,
        abilities,
        query: Query::new(typed),
        name: new_name(typed),
    };
    let mut sections = match (step, &lists.workspaces, &lists.projects) {
        (Step::Workspace, List::Read(workspaces), _) => picker.workspaces(workspaces, None, None),
        (Step::AnyWorkspace { chosen }, List::Read(workspaces), _) => {
            picker.workspaces(workspaces, None, chosen.as_ref())
        }
        (Step::WorkspaceFor { name, .. }, List::Read(workspaces), _) => {
            picker.workspaces(workspaces, Some(name), None)
        }
        // It isn't there yet, so no list can say more about it.
        (Step::Project(space @ Space::New { .. }), ..) => picker.projects(&[], space),
        (Step::Project(space), _, List::Read(projects)) => picker.projects(projects, space),
        (Step::AnyProject { chosen }, workspaces, List::Read(projects)) => {
            let workspaces = match workspaces {
                List::Read(workspaces) => workspaces.as_slice(),
                List::Reading | List::Unread => &[],
            };
            picker.projects_everywhere(projects, chosen.as_ref(), workspaces)
        }
        // This row says the same whatever the list has.
        (
            Step::Project(space)
            | Step::AnyProject {
                chosen: Some(space),
            },
            ..,
        ) => {
            let row = picker.no_project(space).into_iter().collect();
            section(SectionKind::New, None, row).into_iter().collect()
        }
        _ => Vec::new(),
    };
    let has_other_computers = match step {
        Step::Workspace | Step::AnyWorkspace { .. } => true,
        Step::Project(space)
        | Step::AnyProject {
            chosen: Some(space),
        } => *space != Space::Unassigned,
        Step::AnyProject { chosen: None } | Step::WorkspaceFor { .. } => false,
    };
    if has_other_computers {
        // After all others and never ranked with them, so that a computer's name doesn't come before a project of that name.
        sections.extend(picker.another_computer(&lists.computers));
    }
    sections
}

/// The question, the search hint and the state of the list for a step.
#[must_use]
pub fn above(lists: &Lists, abilities: Abilities, step: &Step, language: Language) -> Above {
    fn state<T>(list: &List<T>, reading: Sentence, unread: Sentence) -> Option<Sentence> {
        match list {
            List::Reading => Some(reading),
            List::Unread => Some(unread),
            List::Read(_) => None,
        }
    }
    let line = match step {
        Step::Workspace | Step::AnyWorkspace { .. } | Step::WorkspaceFor { .. } => state(
            &lists.workspaces,
            w::reading_workspaces(language),
            w::workspaces_unread(language),
        ),
        Step::Project(Space::New { .. }) => None,
        Step::Project(_) | Step::AnyProject { .. } => state(
            &lists.projects,
            w::reading_projects(language),
            w::projects_unread(language),
        ),
    };
    Above {
        question: match step {
            Step::WorkspaceFor { id, name } => {
                let project = say::project(language, name, Some(id));
                Some(w::which_workspace(language, project))
            }
            _ => None,
        },
        // A name is asked for only where something can be made by it.
        search: match step {
            Step::Workspace | Step::AnyWorkspace { .. } if abilities.makes_workspace(false) => {
                w::pick_workspace(language)
            }
            Step::WorkspaceFor { .. } if abilities.makes_workspace(true) => {
                w::pick_workspace(language)
            }
            Step::Workspace | Step::AnyWorkspace { .. } | Step::WorkspaceFor { .. } => {
                w::pick_listed_workspace(language)
            }
            Step::Project(space)
            | Step::AnyProject {
                chosen: Some(space),
            } if abilities.makes_project_in(space) => w::pick_project(language),
            Step::Project(_) | Step::AnyProject { .. } => w::pick_listed_project(language),
        },
        line,
    }
}

/// Everything about a list but its entries.
struct Picker {
    language: Language,
    abilities: Abilities,
    query: Query,
    /// What is typed, as the name of something new. `None` while nothing is.
    name: Option<String>,
}

/// A row before the search, with words that find it although it doesn't show them.
struct Candidate {
    row: Row,
    other_words: String,
}

impl From<Row> for Candidate {
    fn from(row: Row) -> Self {
        Self {
            row,
            other_words: String::new(),
        }
    }
}

type Group = ((SectionKind, Option<Sentence>), Vec<Candidate>);

impl Picker {
    /// `project`: the one for which a workspace is asked, if that is the question. `chosen`: the one whose head can be picked here.
    fn workspaces(
        &self,
        listed: &[Workspace],
        project: Option<&str>,
        chosen: Option<&Space>,
    ) -> Vec<Section> {
        let l = self.language;
        let mut sorted: Vec<(&str, &Workspace)> = listed
            .iter()
            .filter_map(|workspace| Some((workspace.id.as_deref()?, workspace)))
            .filter(|(id, _)| !id.is_empty())
            .collect();
        sorted.sort_by_cached_key(|(id, workspace)| order(&workspace.name, id));
        // As the names are drawn: two without one look the same, too. What is typed doesn't count, so a row never changes while somebody types.
        let titles: Vec<String> = sorted
            .iter()
            .map(|(id, workspace)| {
                text(&say::alone(l, say::workspace(l, &workspace.name, Some(id))))
            })
            .collect();
        let mut rows: Vec<Candidate> = sorted
            .into_iter()
            .zip(&titles)
            .map(|((id, workspace), title)| {
                let is_twice = titles.iter().filter(|other| *other == title).count() > 1;
                let counts = say::counts(l, workspace.projects, workspace.fonsos);
                Candidate::from(Row {
                    title: say::alone(l, say::workspace(l, &workspace.name, Some(id))),
                    detail: if is_twice {
                        say::known_by(l, &workspace.known_by, counts)
                    } else {
                        counts
                    },
                    lead: Lead::Workspace,
                    pick: Pick::Space(Space::Listed {
                        id: id.to_owned(),
                        name: workspace.name.clone(),
                    }),
                })
            })
            .collect();
        let unassigned = listed.iter().find(|workspace| workspace.id.is_none());
        // A project that needs a workspace is there already.
        if let (Some(unassigned), None) = (unassigned, project)
            && unassigned.projects.is_some_and(|count| count > 0)
        {
            rows.push(Candidate::from(Row {
                title: w::no_workspace(l),
                detail: say::counts(l, unassigned.projects, unassigned.fonsos),
                lead: Lead::Workspace,
                pick: Pick::Space(Space::Unassigned),
            }));
        }
        let new = match &self.name {
            _ if !self.abilities.makes_workspace(project.is_some()) => None,
            None => Some(new(
                w::new_workspace(l),
                w::type_name(l),
                Pick::NameWorkspace,
            )),
            Some(name) => {
                let no_workspace = unassigned.map(|_| text(&w::no_workspace(l)));
                let taken = listed
                    .iter()
                    .filter(|workspace| workspace.id.is_some())
                    .map(|workspace| workspace.name.as_str())
                    .chain(no_workspace.as_deref());
                self.create(name, taken, w::create_workspace).map(|title| {
                    let next = match project {
                        None => w::first_project_next(l),
                        Some(project) => w::first_project_is(l, say::project(l, project, None)),
                    };
                    let space = Space::New { name: name.into() };
                    new(title, next, Pick::Space(space))
                })
            }
        };
        let head = chosen.and_then(|space| self.workspace_head(space));
        let mut found = self.matching(vec![
            ((SectionKind::Listed, None), rows),
            (
                (SectionKind::WorkspaceHead, None),
                head.into_iter().collect(),
            ),
        ]);
        found.extend(section(SectionKind::New, None, new.into_iter().collect()));
        found
    }

    /// The projects of one workspace, and its head.
    fn projects(&self, listed: &[Project], space: &Space) -> Vec<Section> {
        let l = self.language;
        let mut here: Vec<&Project> = listed
            .iter()
            .filter(|project| project.workspace_id() == space.listed_id())
            .collect();
        here.sort_by_cached_key(|project| order(&project.name, &project.id));
        let groups = vec![
            (
                (SectionKind::Listed, Some(self.heading(here.len()))),
                self.listed_projects(&here, None),
            ),
            (
                (SectionKind::WorkspaceHead, Some(w::workspace(l))),
                self.workspace_head(space).into_iter().collect(),
            ),
        ];
        self.with_new(self.matching(groups), space, &here)
    }

    /// The projects of all workspaces, those of the chosen one first. `workspaces`: as far as they were read.
    fn projects_everywhere(
        &self,
        listed: &[Project],
        chosen: Option<&Space>,
        workspaces: &[Workspace],
    ) -> Vec<Section> {
        let l = self.language;
        let mut here: Vec<&Project> = listed.iter().collect();
        here.sort_by_cached_key(|project| order(&project.name, &project.id));
        let rows = self.listed_projects(&here, Some(workspaces));
        // A search orders everything by how well it fits, so there the workspace doesn't come first. A new one has no projects yet.
        let first = match chosen {
            Some(Space::Listed { id, name }) => Some((
                Some(id.as_str()),
                say::alone(l, say::workspace(l, name, Some(id))),
            )),
            Some(Space::Unassigned) => Some((None, w::no_workspace(l))),
            Some(Space::New { .. }) | None => None,
        }
        .filter(|_| self.name.is_none());
        let groups = if let Some((id, title)) = first {
            let (own, others): (Vec<_>, Vec<_>) = here
                .iter()
                .zip(rows)
                .partition(|(project, _)| project.workspace_id() == id);
            let rows =
                |its: Vec<(&&Project, Candidate)>| its.into_iter().map(|(_, row)| row).collect();
            if own.is_empty() || others.is_empty() {
                let all = own.into_iter().chain(others).collect();
                vec![(
                    (SectionKind::Listed, Some(self.heading(here.len()))),
                    rows(all),
                )]
            } else {
                vec![
                    ((SectionKind::Listed, Some(title)), rows(own)),
                    (
                        (SectionKind::Listed, Some(w::other_projects(l))),
                        rows(others),
                    ),
                ]
            }
        } else {
            vec![((SectionKind::Listed, Some(self.heading(here.len()))), rows)]
        };
        let found = self.matching(groups);
        match chosen {
            Some(space) => self.with_new(found, space, &here),
            None => found,
        }
    }

    /// Above the listed projects.
    fn heading(&self, count: usize) -> Sentence {
        if self.abilities.without_project && self.name.is_none() {
            w::project_count(self.language, count as u64)
        } else {
            w::projects(self.language)
        }
    }

    /// Puts the rows that make a project in `space` where they belong among what was found. `here` are the projects of the list.
    fn with_new(&self, mut found: Vec<Section>, space: &Space, here: &[&Project]) -> Vec<Section> {
        let new: Vec<Row> = self
            .no_project(space)
            .into_iter()
            .chain(self.new_projects(space, here.iter().map(|project| project.name.as_str())))
            .collect();
        let after_projects = found
            .iter()
            .rposition(|section| section.kind == SectionKind::Listed)
            .map(|at| at + 1);
        // Below the projects their heading holds for these rows, too.
        let heading = after_projects.is_none().then(|| w::projects(self.language));
        // While something is typed, below everything that matches, the head of the workspace included.
        let at = if self.name.is_some() {
            found.len()
        } else {
            after_projects.unwrap_or(0)
        };
        if let Some(new) = section(SectionKind::New, heading, new) {
            found.insert(at, new);
        }
        found
    }

    fn listed_projects(
        &self,
        here: &[&Project],
        everywhere: Option<&[Workspace]>,
    ) -> Vec<Candidate> {
        let l = self.language;
        let mut times: HashMap<Option<String>, usize> = HashMap::new();
        for project in here {
            *times.entry(compared(&project.name)).or_default() += 1;
        }
        here.iter()
            .map(|project| {
                let place = everywhere.map(|workspaces| Place::of(project, workspaces));
                let has_twin = times
                    .get(&compared(&project.name))
                    .is_some_and(|times| *times > 1);
                let detail = match &place {
                    // Two projects of one name can be told apart only by where they are.
                    Some(place) if has_twin => say::becomes_in(l, &project.head, place),
                    _ => say::becomes(l, &project.head),
                };
                Candidate {
                    row: Row {
                        title: say::alone(l, say::project(l, &project.name, Some(&project.id))),
                        detail,
                        lead: Lead::Project,
                        pick: Pick::Project {
                            id: project.id.clone(),
                            name: project.name.clone(),
                        },
                    },
                    other_words: place.map(|place| place.search(l)).unwrap_or_default(),
                }
            })
            .collect()
    }

    fn workspace_head(&self, space: &Space) -> Option<Candidate> {
        let l = self.language;
        let Space::Listed { id, name } = space else {
            return None;
        };
        let workspace = || say::workspace(l, name, Some(id));
        self.abilities.workspace_head.then(|| {
            Candidate::from(Row {
                title: w::workspace_head(l, workspace()),
                detail: Some(w::leads(l, workspace())),
                lead: Lead::Workspace,
                pick: Pick::WorkspaceHead,
            })
        })
    }

    /// The row for a Fonso without a project, if there is one and it fits what is typed.
    fn no_project(&self, space: &Space) -> Option<Row> {
        let l = self.language;
        if !self.abilities.without_project || !self.abilities.makes_project_in(space) {
            return None;
        }
        let row = Candidate {
            row: Row {
                title: w::no_project(l),
                detail: Some(w::no_project_detail(l)),
                lead: Lead::Project,
                pick: Pick::NoProject(space.clone()),
            },
            other_words: text(&w::no_project_search(l)),
        };
        self.rank(&row).map(|_| row.row)
    }

    /// The rows that make a project in `space`, where `taken` are the names of those that are listed.
    fn new_projects<'a>(&self, space: &Space, taken: impl Iterator<Item = &'a str>) -> Vec<Row> {
        let l = self.language;
        if !self.abilities.makes_project_in(space) {
            return Vec::new();
        }
        let from_folder = Candidate::from(new(
            w::from_folder(l),
            w::opens_folder_picker(l),
            Pick::FromFolder,
        ));
        let has_from_folder = self.abilities.from_folder && self.rank(&from_folder).is_some();
        let without_folder = match &self.name {
            None => {
                // The two rows for a new project differ by the folder. Where only one is there, a folder says nothing.
                let title = if self.abilities.from_folder {
                    w::without_folder(l)
                } else {
                    w::new_project(l)
                };
                Some(new(title, w::type_name(l), Pick::NameProject))
            }
            Some(name) => self.create(name, taken, w::create_project).map(|title| {
                new(
                    title,
                    w::without_folder_detail(l),
                    Pick::WithoutFolder { name: name.into() },
                )
            }),
        };
        has_from_folder
            .then_some(from_folder.row)
            .into_iter()
            .chain(without_folder)
            .collect()
    }

    /// The title of the row that makes something called `name`, unless something is called that already.
    fn create<'a>(
        &self,
        name: &str,
        mut taken: impl Iterator<Item = &'a str>,
        title: impl Fn(Language, Filling) -> Sentence,
    ) -> Option<Sentence> {
        let own = compared(name)?;
        if taken.any(|taken| compared(taken).as_ref() == Some(&own)) {
            return None;
        }
        let quote = Filling::quote(self.language, name, None)?;
        Some(title(self.language, quote))
    }

    fn another_computer(&self, computers: &[String]) -> Option<Section> {
        let l = self.language;
        if computers.is_empty() || !self.abilities.on_another_computer {
            return None;
        }
        let row = Candidate {
            row: new(
                w::another_computer(l),
                say::elsewhere(l, computers),
                Pick::AnotherComputer,
            ),
            // The row names only a single computer, but the name of each one finds it.
            other_words: format!(
                "{} {}",
                text(&w::another_computer_search(l)),
                computers.join(" ")
            ),
        };
        self.rank(&row)?;
        section(SectionKind::AnotherComputer, None, vec![row.row])
    }

    fn matching(&self, groups: Vec<Group>) -> Vec<Section> {
        self.query
            .filter(groups, |row| self.rank(row))
            .into_iter()
            .filter_map(|((kind, title), rows)| {
                section(kind, title, rows.into_iter().map(|row| row.row).collect())
            })
            .collect()
    }

    fn rank(&self, candidate: &Candidate) -> Option<Rank> {
        let row = &candidate.row;
        let detail = row.detail.as_ref().map(text).unwrap_or_default();
        let quieter = format!("{detail} {}", candidate.other_words);
        self.query.rank(&text(&row.title), Some(&quieter))
    }
}

fn new(title: Sentence, detail: Sentence, pick: Pick) -> Row {
    Row {
        title,
        detail: Some(detail),
        lead: Lead::New,
        pick,
    }
}

/// A section, if it has rows.
fn section(kind: SectionKind, title: Option<Sentence>, rows: Vec<Row>) -> Option<Section> {
    (!rows.is_empty()).then_some(Section { kind, title, rows })
}

/// By name without capitals. Names that are equal so far have a fixed order, too, so that no row moves between two readings.
fn order(name: &str, id: &str) -> (String, String, String) {
    (name.to_lowercase(), name.to_owned(), id.to_owned())
}

/// The longest name that a new project or workspace can get here, in characters. The registry has no limit, and no list has room for more, so
/// let the field take no more than that.
pub const LONGEST_NAME: usize = 100;

/// What is typed as the name of something new: what a person sees of it, and nothing that nobody sees. So the row shows exactly the name that
/// will be made. `None` if nothing of it can be seen.
fn new_name(typed: &str) -> Option<String> {
    let seen = outside_up_to(typed, usize::MAX)?;
    // These two only keep the direction of a sentence around the name. They aren't part of it.
    let seen = seen.trim_matches(['\u{2068}', '\u{2069}']);
    let name: String = seen.chars().take(LONGEST_NAME).collect();
    Some(name.trim_end().to_owned())
}

/// A name as it's compared: what a person sees of it, whole and without capitals.
fn compared(name: &str) -> Option<String> {
    outside_up_to(name, usize::MAX).map(|name| name.to_lowercase())
}
