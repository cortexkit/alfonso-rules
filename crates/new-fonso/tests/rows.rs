//! Which rows stand where, for one small set of workspaces: Studio with Recipes, which Clio leads, and Sketches without a head; Bakery with
//! bakery-web; and Field Notes, which belongs to no workspace.

use new_fonso::{
    Abilities, Head, LONGEST_NAME, Lead, List, Lists, Pick, Project, Row, Section, SectionKind,
    Space, Spot, Step, Workspace, above,
};
use sentences::{Language, text};

const EVERYTHING: Abilities = Abilities {
    can_make_project: true,
    can_make_workspace: true,
    from_folder: true,
    on_another_computer: true,
    workspace_head: true,
    without_project: false,
};
/// A phone: it can't choose a folder on the computer, and it can hire a Fonso without a project.
const PHONE: Abilities = Abilities {
    from_folder: false,
    without_project: true,
    ..EVERYTHING
};
const NEW_WORKSPACE: (&str, &str) = ("New workspace…", "Type its name");
const FROM_FOLDER: (&str, &str) = ("New project from a folder…", "Opens the folder picker");
const WITHOUT_FOLDER: (&str, &str) = ("New project without a folder…", "Type its name");
const NO_FOLDER: &str = "No folder: for work that isn’t code or files";

fn space(id: Option<&str>, name: &str, projects: u64, fonsos: u64) -> Workspace {
    Workspace {
        id: id.map(str::to_owned),
        name: name.into(),
        projects: Some(projects),
        fonsos: Some(fonsos),
        known_by: Vec::new(),
    }
}

fn project(id: &str, workspace: Option<&str>, name: &str, head: Head) -> Project {
    Project {
        id: id.into(),
        workspace: workspace.map(str::to_owned),
        name: name.into(),
        head,
    }
}

fn lists() -> Lists {
    Lists {
        workspaces: List::Read(vec![
            space(None, "", 1, 0),
            space(Some("w-studio"), "Studio", 2, 2),
            space(Some("w-bakery"), "Bakery", 1, 0),
        ]),
        projects: List::Read(vec![
            project("p-sketches", Some("w-studio"), "Sketches", Head::None),
            project(
                "p-recipes",
                Some("w-studio"),
                "Recipes",
                Head::Named("Clio".into()),
            ),
            project("p-web", Some("w-bakery"), "bakery-web", Head::None),
            project("p-notes", None, "Field Notes", Head::None),
        ]),
        computers: Vec::new(),
    }
}

fn workspaces(lists: &mut Lists) -> &mut Vec<Workspace> {
    let List::Read(workspaces) = &mut lists.workspaces else {
        panic!("the lists were read")
    };
    workspaces
}

fn projects(lists: &mut Lists) -> &mut Vec<Project> {
    let List::Read(projects) = &mut lists.projects else {
        panic!("the lists were read")
    };
    projects
}

fn studio() -> Space {
    Space::Listed {
        id: "w-studio".into(),
        name: "Studio".into(),
    }
}

fn garden() -> Space {
    Space::New {
        name: "Garden".into(),
    }
}

fn asking() -> Step {
    Step::WorkspaceFor {
        id: "p-notes".into(),
        name: "Field Notes".into(),
    }
}

fn rows(lists: &Lists, step: &Step, typed: &str) -> Vec<Section> {
    new_fonso::rows(lists, EVERYTHING, step, typed, Language::English)
}

/// Heading, title and small line of each row.
fn words(sections: &[Section]) -> Vec<(Option<String>, String, Option<String>)> {
    let mut out = Vec::new();
    for section in sections {
        for row in &section.rows {
            out.push((
                section.title.as_ref().map(text),
                text(&row.title),
                row.detail.as_ref().map(text),
            ));
        }
    }
    out
}

fn said(
    heading: Option<&str>,
    title: &str,
    detail: &str,
) -> (Option<String>, String, Option<String>) {
    (
        heading.map(str::to_owned),
        title.into(),
        Some(detail.into()),
    )
}

fn titles(sections: &[Section]) -> Vec<String> {
    words(sections)
        .into_iter()
        .map(|(_, title, _)| title)
        .collect()
}

fn all(sections: Vec<Section>) -> Vec<Row> {
    sections
        .into_iter()
        .flat_map(|section| section.rows)
        .collect()
}

#[test]
fn the_workspace_step_lists_each_workspace_with_its_counts_then_new_workspace() {
    let lists = lists();
    let shown = rows(&lists, &Step::Workspace, "");
    assert_eq!(
        words(&shown),
        [
            said(None, "Bakery", "1 project · 0 Fonsos"),
            said(None, "Studio", "2 projects · 2 Fonsos"),
            said(None, "No workspace", "1 project · 0 Fonsos"),
            said(None, NEW_WORKSPACE.0, NEW_WORKSPACE.1),
        ]
    );
    assert_eq!(shown[0].rows[1].pick, Pick::Space(studio()));
    assert_eq!(shown[0].rows[2].pick, Pick::Space(Space::Unassigned));
    assert_eq!(shown[1].kind, SectionKind::New);
    assert_eq!(shown[1].rows[0].pick, Pick::NameWorkspace);
}

#[test]
fn a_count_that_nobody_has_read_is_left_out_and_never_zero() {
    let mut lists = lists();
    for workspace in workspaces(&mut lists) {
        workspace.fonsos = None;
    }
    let details = |lists: &Lists| -> Vec<Option<String>> {
        words(&rows(lists, &Step::Workspace, ""))
            .into_iter()
            .map(|(.., detail)| detail)
            .collect()
    };
    assert_eq!(details(&lists)[0].as_deref(), Some("1 project"));
    workspaces(&mut lists)[2].projects = None;
    assert_eq!(details(&lists)[0], None);
    workspaces(&mut lists)[2].fonsos = Some(1);
    assert_eq!(details(&lists)[0].as_deref(), Some("1 Fonso"));
}

#[test]
fn a_name_no_workspace_has_gives_one_row_that_makes_it() {
    let lists = lists();
    let typed = rows(&lists, &Step::Workspace, "Garden");
    assert_eq!(
        words(&typed),
        [said(
            None,
            "Create workspace “Garden”",
            "Next, make its first project"
        )]
    );
    assert_eq!(typed[0].rows[0].pick, Pick::Space(garden()));
    // A part of a name shows the workspaces it matches, then the new one.
    let shown = |typed: &str| titles(&rows(&lists, &Step::Workspace, typed));
    assert_eq!(shown("stu"), ["Studio", "Create workspace “stu”"]);
    // A workspace's own name, in any case, offers no second one of it.
    assert_eq!(shown(" studio "), ["Studio"]);
}

/// Letters outside of English have capitals, too, so “GÄRTNEREI” must not offer a second “Gärtnerei”.
/// The registry takes every name as it comes, so what nobody sees is left out here, and the row shows exactly what will be made.
#[test]
fn a_new_name_is_what_a_person_sees_of_it() {
    let made = |typed: &str| {
        let found = all(rows(&lists(), &Step::Workspace, typed));
        found.into_iter().find_map(|row| match row.pick {
            Pick::Space(Space::New { name, .. }) => Some(name),
            _ => None,
        })
    };
    assert_eq!(
        made("  Green\n\thouse \u{202e}"),
        Some("Green house".to_owned())
    );
    assert_eq!(made("\u{200b}\u{2066}"), None);
    // Letters from right to left stay as they were typed, without the marks for a sentence around them.
    assert_eq!(made("גינה"), Some("גינה".to_owned()));
    let long = "a ".repeat(LONGEST_NAME);
    let name = made(&long).unwrap();
    assert!(
        name.chars().count() <= LONGEST_NAME && !name.ends_with(' '),
        "{name:?}"
    );
}

#[test]
fn a_name_is_the_same_whatever_its_capitals_and_spaces() {
    let mut lists = lists();
    workspaces(&mut lists).push(space(Some("w-3"), "  Gärtnerei  Süd", 0, 0));
    projects(&mut lists).push(project("p-5", Some("w-studio"), "Éclairs", Head::None));
    let shown = |step: &Step, typed: &str| titles(&rows(&lists, step, typed));
    assert_eq!(
        shown(&Step::Workspace, "GÄRTNEREI SÜD"),
        ["Gärtnerei Süd"],
        "as a person sees it, with one space"
    );
    assert_eq!(shown(&Step::Project(studio()), "éCLAIRS "), ["Éclairs"]);
}

#[test]
fn unassigned_projects_are_searchable_without_any_create_or_head_actions() {
    let mut lists = lists();
    projects(&mut lists).push(project("p-loose", Some(""), "Loose project", Head::None));
    workspaces(&mut lists)[0].projects = Some(2);
    lists.computers = vec!["Shed".into()];
    let matched = rows(&lists, &Step::Workspace, "no workspace");
    assert_eq!(
        words(&matched),
        [said(None, "No workspace", "2 projects · 0 Fonsos")]
    );
    assert_eq!(matched[0].rows[0].pick, Pick::Space(Space::Unassigned));

    let step = Step::Project(Space::Unassigned);
    assert_eq!(
        titles(&rows(&lists, &step, "")),
        ["Field Notes", "Loose project"]
    );
    for typed in ["Brand new project", "shed", "folder", "head of"] {
        assert!(rows(&lists, &step, typed).is_empty(), "{typed}");
    }
    assert_eq!(titles(&rows(&lists, &step, "loose")), ["Loose project"]);

    // With no project in it, or while nobody knows, there's nothing to pick there.
    for projects in [Some(0), None] {
        workspaces(&mut lists)[0].projects = projects;
        let shown = all(rows(&lists, &Step::Workspace, ""));
        assert!(
            shown
                .iter()
                .all(|row| row.pick != Pick::Space(Space::Unassigned))
        );
    }
}

#[test]
fn each_project_says_what_the_new_fonso_becomes_there() {
    let mut lists = lists();
    let step = Step::Project(studio());
    let shown = rows(&lists, &step, "");
    let projects_heading = Some("Projects");
    assert_eq!(
        words(&shown),
        [
            said(
                projects_heading,
                "Recipes",
                "Has a head: the new Fonso joins under Clio"
            ),
            said(
                projects_heading,
                "Sketches",
                "No head yet: the new Fonso becomes its head"
            ),
            said(None, FROM_FOLDER.0, FROM_FOLDER.1),
            said(None, WITHOUT_FOLDER.0, WITHOUT_FOLDER.1),
            said(
                Some("Workspace"),
                "Head of Studio",
                "Leads every project in Studio, reports to you"
            ),
        ]
    );
    let leads: Vec<Lead> = all(shown).iter().map(|row| row.lead).collect();
    assert_eq!(
        leads,
        [
            Lead::Project,
            Lead::Project,
            Lead::New,
            Lead::New,
            Lead::Workspace
        ]
    );
    // Typing narrows the rows, and a name no project has can make one.
    assert_eq!(
        titles(&rows(&lists, &step, "sket")),
        ["Sketches", "Create project “sket”"]
    );
    // While nobody knows whether a project has a head, no project says what the new Fonso becomes there.
    for project in projects(&mut lists) {
        project.head = Head::Unknown;
    }
    let unknown = rows(&lists, &step, "");
    assert!(unknown[0].rows[..2].iter().all(|row| row.detail.is_none()));
}

#[test]
fn a_name_no_project_has_gives_one_row_that_makes_it_with_no_folder() {
    let lists = lists();
    let step = Step::Project(studio());
    let typed = rows(&lists, &step, " Hiring plan ");
    assert_eq!(
        words(&typed),
        [said(
            Some("Projects"),
            "Create project “Hiring plan”",
            NO_FOLDER
        )]
    );
    assert_eq!(
        typed[0].rows[0].pick,
        Pick::WithoutFolder {
            name: "Hiring plan".into()
        }
    );
    // A project's own name, in any case, offers no second one of it.
    assert_eq!(titles(&rows(&lists, &step, "recipes")), ["Recipes"]);
    // The name of a project somewhere else is free here.
    assert_eq!(
        titles(&rows(&lists, &step, "bakery-web")),
        ["Create project “bakery-web”"]
    );
    // A new workspace's step offers both ways to make its first project, and with a name typed, the one without a folder.
    let new = Step::Project(garden());
    assert_eq!(
        words(&rows(&lists, &new, "")),
        [
            said(Some("Projects"), FROM_FOLDER.0, FROM_FOLDER.1),
            said(Some("Projects"), WITHOUT_FOLDER.0, WITHOUT_FOLDER.1),
        ]
    );
    assert_eq!(
        words(&rows(&lists, &new, "Beds")),
        [said(Some("Projects"), "Create project “Beds”", NO_FOLDER)]
    );
}

#[test]
fn the_head_of_a_workspace_is_offered_only_where_it_can_be_hired() {
    let lists = lists();
    let has_head = |abilities: Abilities, space: Space| {
        let step = Step::Project(space);
        let shown = new_fonso::rows(&lists, abilities, &step, "", Language::English);
        all(shown).iter().any(|row| row.pick == Pick::WorkspaceHead)
    };
    assert!(has_head(EVERYTHING, studio()));
    let not_now = Abilities {
        workspace_head: false,
        ..EVERYTHING
    };
    assert!(!has_head(not_now, studio()));
    // One that isn't there yet has no folder, and without a workspace there's nothing to lead.
    assert!(!has_head(EVERYTHING, garden()));
    assert!(!has_head(EVERYTHING, Space::Unassigned));
}

#[test]
fn an_app_that_cannot_choose_a_folder_has_no_row_for_it() {
    let lists = lists();
    let phone = Abilities {
        from_folder: false,
        ..EVERYTHING
    };
    for space in [studio(), garden()] {
        for typed in ["", "folder", "new project"] {
            let step = Step::Project(space.clone());
            let shown = new_fonso::rows(&lists, phone, &step, typed, Language::English);
            assert!(all(shown).iter().all(|row| row.pick != Pick::FromFolder));
            // Only the row for a project without a folder is left, so its title doesn't mention folders.
            let shown = new_fonso::rows(&lists, phone, &step, "", Language::English);
            assert!(titles(&shown).contains(&"New project…".to_owned()));
        }
    }
}

#[test]
fn the_question_lists_the_workspaces_without_no_workspace_and_makes_the_one_typed() {
    let lists = lists();
    let step = asking();
    let stands = above(&lists, EVERYTHING, &step, Language::English);
    assert_eq!(
        stands.question.as_ref().map(text).as_deref(),
        Some("Which workspace should Field Notes go into?")
    );
    assert_eq!(
        text(&stands.search),
        "Pick a workspace, or type a new one’s name"
    );
    let shown = rows(&lists, &step, "");
    assert_eq!(titles(&shown), ["Bakery", "Studio", NEW_WORKSPACE.0]);
    assert_eq!(shown[0].rows[1].pick, Pick::Space(studio()));

    let typed = rows(&lists, &step, "Garden");
    assert_eq!(
        words(&typed),
        [said(
            None,
            "Create workspace “Garden”",
            "Its first project is Field Notes"
        )]
    );
    assert_eq!(typed[0].rows[0].pick, Pick::Space(garden()));
    // Neither a workspace's own name nor the words for having none makes one.
    assert_eq!(titles(&rows(&lists, &step, "studio")), ["Studio"]);
    assert!(rows(&lists, &step, "no workspace").is_empty());
}

#[test]
fn another_computer_matches_each_name_without_interrupting_project_matches() {
    let named = |id: &str, name: &str| project(id, Some("w-studio"), name, Head::Unknown);
    let mut lists = lists();
    *projects(&mut lists) = vec![
        named("p-1", "Garden beds"),
        named("p-2", "Overgarden"),
        named("p-3", "Garden"),
    ];
    lists.computers = vec!["Garden".into(), "Shed".into()];
    let step = Step::Project(studio());
    for typed in ["garden", "SHED", "computer", "server"] {
        let shown = all(rows(&lists, &step, typed));
        assert_eq!(shown.last().unwrap().pick, Pick::AnotherComputer, "{typed}");
        if typed == "garden" {
            let titles: Vec<String> = shown.iter().map(|row| text(&row.title)).collect();
            assert_eq!(
                titles,
                [
                    "Garden",
                    "Garden beds",
                    "Overgarden",
                    "On another computer…"
                ]
            );
        }
    }
    let shown = all(rows(&lists, &step, "unrelated"));
    assert!(shown.iter().all(|row| row.pick != Pick::AnotherComputer));

    // One computer is named, and one that has no visible name isn't.
    let detail = |computers: &[&str]| {
        let lists = Lists {
            computers: computers.iter().map(|&name| name.into()).collect(),
            ..Lists::default()
        };
        let shown = all(rows(&lists, &Step::Workspace, ""));
        shown
            .last()
            .and_then(|row| row.detail.as_ref())
            .map(text)
            .unwrap()
    };
    let several = "Make the project on one of your other computers first";
    assert_eq!(detail(&["Shed"]), "Make the project on Shed first");
    assert_eq!(detail(&["Shed", "Garden"]), several);
    assert_eq!(detail(&["\u{200b}"]), several);
    // The question is about a project that is there already.
    assert!(
        all(rows(&lists, &asking(), ""))
            .iter()
            .all(|row| row.pick != Pick::AnotherComputer)
    );
    let old = Abilities {
        on_another_computer: false,
        ..EVERYTHING
    };
    let shown = new_fonso::rows(&lists, old, &step, "shed", Language::English);
    assert!(
        all(shown)
            .iter()
            .all(|row| row.pick != Pick::AnotherComputer)
    );
}

/// The Return key takes the first row, so it never makes something while a row below it matches what was typed.
#[test]
fn a_row_that_makes_something_never_stands_above_a_match() {
    let mut lists = lists();
    lists.computers = vec!["Shed".into()];
    projects(&mut lists).extend([
        project("p-6", Some("w-studio"), "Greenprojects", Head::None),
        project(
            "p-7",
            Some("w-studio"),
            "Renewal",
            Head::Named("Ada".into()),
        ),
    ]);
    let steps = [
        Step::Workspace,
        Step::Project(studio()),
        Step::Project(garden()),
        Step::AnyProject {
            chosen: Some(studio()),
        },
        Step::AnyWorkspace {
            chosen: Some(studio()),
        },
        asking(),
    ];
    for language in Language::ALL {
        for step in &steps {
            for typed in [
                "s", "stu", "studio", "new", "project", "folder", "head", "work", "e", "a", "r",
                "Clio", "ada", "1", "2",
            ] {
                for can in [EVERYTHING, PHONE] {
                    let shown = new_fonso::rows(&lists, can, step, typed, language);
                    let kinds: Vec<_> = shown.iter().map(|section| section.kind).collect();
                    let is_there =
                        |kind| matches!(kind, SectionKind::Listed | SectionKind::WorkspaceHead);
                    let first_new = kinds.iter().position(|kind| !is_there(*kind));
                    let after = &kinds[first_new.unwrap_or(kinds.len())..];
                    assert!(
                        after.iter().all(|kind| !is_there(*kind)),
                        "{language:?} {step:?} {typed}: {shown:#?}"
                    );
                }
            }
        }
    }
    let shown = |typed: &str| titles(&rows(&lists, &Step::Project(studio()), typed));
    assert_eq!(shown("studio")[..1], ["Head of Studio"]);
    // Its own title begins with "New", and the names only have it inside.
    // The words of the row for a folder begin with "New", those of the projects only have it inside or in the small line.
    assert_eq!(
        shown("new"),
        [
            "Renewal",
            "Greenprojects",
            "Recipes",
            "Sketches",
            FROM_FOLDER.0,
            "Create project “new”"
        ]
    );
}

#[test]
fn an_app_that_can_hire_without_a_project_has_a_row_for_it() {
    let mut lists = lists();
    let step = Step::Project(studio());
    let shown = |lists: &Lists, step: &Step, typed: &str| {
        new_fonso::rows(lists, PHONE, step, typed, Language::English)
    };
    let there = shown(&lists, &step, "");
    let headings: Vec<_> = words(&there)
        .into_iter()
        .map(|(heading, title, _)| (heading.unwrap_or_default(), title))
        .collect();
    let row = |heading: &str, title: &str| (heading.to_owned(), title.to_owned());
    // The desktop's order. The section has a kind, so that a phone can show it above the others.
    assert_eq!(
        headings,
        [
            row("2 projects", "Recipes"),
            row("2 projects", "Sketches"),
            row("", "No project"),
            row("", "New project…"),
            row("Workspace", "Head of Studio"),
        ]
    );
    let kinds: Vec<_> = there.iter().map(|section| section.kind).collect();
    assert_eq!(
        kinds,
        [
            SectionKind::Listed,
            SectionKind::New,
            SectionKind::WorkspaceHead
        ]
    );
    assert_eq!(there[1].rows[0].pick, Pick::NoProject(studio()));
    // A search finds it like the others, also by a word that it doesn't show.
    projects(&mut lists).push(project("p-9", Some("w-studio"), "Notes", Head::Unknown));
    assert_eq!(
        titles(&shown(&lists, &step, "no t"))[..1],
        ["Create project “no t”"]
    );
    assert_eq!(
        titles(&shown(&lists, &step, "no")),
        ["Notes", "Sketches", "No project", "Create project “no”"]
    );
    assert_eq!(
        titles(&shown(&lists, &step, "none")),
        ["No project", "Create project “none”"]
    );
    let found = words(&shown(&lists, &step, "sket"));
    assert_eq!(found[0].0.as_deref(), Some("Projects"), "not their number");
    assert_eq!(found.len(), 2);
    // A new workspace can have it, and "No workspace" can't.
    let new = shown(&lists, &Step::Project(garden()), "");
    assert_eq!(titles(&new), ["No project", "New project…"]);
    assert_eq!(new[0].rows[0].pick, Pick::NoProject(garden()));
    let none = all(shown(&lists, &Step::Project(Space::Unassigned), ""));
    assert!(
        none.iter()
            .all(|row| matches!(row.pick, Pick::Project { .. }))
    );
    // It needs no list. A new project does: nobody knows yet which names are taken.
    for unread in [List::Reading, List::Unread] {
        lists.projects = unread;
        assert_eq!(titles(&shown(&lists, &step, "")), ["No project"]);
        assert!(shown(&lists, &step, "Beds").is_empty());
        assert!(shown(&lists, &Step::Project(Space::Unassigned), "").is_empty());
    }
}

#[test]
fn the_projects_of_all_workspaces_say_where_they_are_only_when_two_share_a_name() {
    let mut lists = lists();
    projects(&mut lists).extend([
        project("p-2", Some("w-bakery"), "recipes ", Head::None),
        project("p-3", None, "Recipes", Head::Unknown),
        project("p-4", Some("w-gone"), "Recipes", Head::None),
        project("p-5", Some("w-gone"), "Orders", Head::None),
    ]);
    let step = Step::AnyProject {
        chosen: Some(studio()),
    };
    let shown =
        |lists: &Lists, typed: &str| new_fonso::rows(lists, PHONE, &step, typed, Language::English);
    let becomes = "No head yet: the new Fonso becomes its head";
    let (own, others) = (Some("Studio"), Some("Other projects"));
    let all_of_them = shown(&lists, "");
    assert_eq!(
        words(&all_of_them[..2]),
        [
            said(
                own,
                "Recipes",
                "In Studio, has a head: the new Fonso joins under Clio"
            ),
            said(own, "Sketches", becomes),
            said(others, "bakery-web", becomes),
            said(others, "Field Notes", becomes),
            said(others, "Orders", becomes),
            said(others, "Recipes", "In no workspace"),
            // Nobody knows the name of its workspace.
            said(others, "Recipes", becomes),
            said(
                others,
                "recipes",
                "In Bakery, no head yet: the new Fonso becomes its head"
            ),
        ]
    );
    // As long as no workspace is chosen, and in one that has no project, they're one list by name.
    let empty = Space::Listed {
        id: "w-empty".into(),
        name: "Attic".into(),
    };
    for chosen in [None, Some(garden()), Some(empty)] {
        let step = Step::AnyProject { chosen };
        let shown = new_fonso::rows(&lists, PHONE, &step, "", Language::English);
        let listed: Vec<_> = shown
            .iter()
            .filter(|section| section.kind == SectionKind::Listed)
            .collect();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            listed[0].title.as_ref().map(text).as_deref(),
            Some("8 projects")
        );
        let names: Vec<_> = listed[0].rows.iter().map(|row| text(&row.title)).collect();
        assert_eq!(names[..3], ["bakery-web", "Field Notes", "Orders"]);
    }
    // Where a new one would go nobody knows yet.
    let nothing_chosen = Step::AnyProject { chosen: None };
    let shown_then = new_fonso::rows(&lists, PHONE, &nothing_chosen, "", Language::English);
    assert_eq!(shown_then.len(), 1);
    let new: Vec<_> = all_of_them[2].rows.iter().map(|row| &row.pick).collect();
    assert_eq!(new, [&Pick::NoProject(studio()), &Pick::NameProject]);

    // The name of a workspace finds its projects, after those that are called so, although no row shows it.
    let found = |typed: &str| {
        let shown = shown(&lists, typed);
        let listed = shown.iter().find(|one| one.kind == SectionKind::Listed);
        words(listed.map(std::slice::from_ref).unwrap_or_default())
            .into_iter()
            .map(|(_, title, _)| title)
            .collect::<Vec<_>>()
    };
    assert_eq!(found("bakery"), ["bakery-web", "recipes"]);
    assert_eq!(found("studio"), ["Recipes", "Sketches"]);
    assert_eq!(found("no workspace"), ["Field Notes", "Recipes"]);

    // A new one goes into the workspace of the step. Without one, only what is there can be picked.
    let none = Step::AnyProject {
        chosen: Some(Space::Unassigned),
    };
    let there = new_fonso::rows(&lists, PHONE, &none, "", Language::English);
    let titles_of = |sections: &[Section]| -> Vec<_> {
        let titles = sections.iter().map(|one| one.title.as_ref().map(text));
        titles.collect()
    };
    assert_eq!(
        titles_of(&there),
        [
            Some("No workspace".to_owned()),
            Some("Other projects".to_owned())
        ]
    );
    assert_eq!(all(there).len(), 8);
    let stands = above(&lists, EVERYTHING, &none, Language::English);
    assert_eq!(text(&stands.search), "Pick a project");
    // The names of the workspaces wait for their list, the rows don't.
    lists.workspaces = List::Reading;
    let early = shown(&lists, "");
    assert_eq!(early[0].rows.len() + early[1].rows.len(), 8);
    assert_eq!(
        early[0].rows[0].detail.as_ref().map(text).as_deref(),
        Some("Has a head: the new Fonso joins under Clio")
    );
}

/// The heading of the projects stands above a row that makes one, but not twice.
#[test]
fn the_row_that_makes_a_project_stands_below_the_head_of_the_workspace_too() {
    let mut lists = lists();
    let step = Step::Project(studio());
    let headings = |lists: &Lists, typed: &str| -> Vec<(Option<String>, String)> {
        words(&rows(lists, &step, typed))
            .into_iter()
            .map(|(heading, title, _)| (heading, title))
            .collect()
    };
    let row = |heading: Option<&str>, title: &str| (heading.map(str::to_owned), title.to_owned());
    assert_eq!(
        headings(&lists, "stu"),
        [
            row(Some("Workspace"), "Head of Studio"),
            row(Some("Projects"), "Create project “stu”"),
        ]
    );
    projects(&mut lists).push(project(
        "p-8",
        Some("w-studio"),
        "Studio notes",
        Head::Unknown,
    ));
    assert_eq!(
        headings(&lists, "stu"),
        [
            row(Some("Projects"), "Studio notes"),
            row(Some("Workspace"), "Head of Studio"),
            row(None, "Create project “stu”"),
        ]
    );
}

#[test]
fn a_list_that_was_not_read_has_no_rows_and_says_so() {
    let unread = |read: bool| Lists {
        workspaces: if read { List::Unread } else { List::Reading },
        projects: if read { List::Unread } else { List::Reading },
        computers: Vec::new(),
    };
    let line = |lists: &Lists, step: &Step| {
        above(lists, EVERYTHING, step, Language::English)
            .line
            .as_ref()
            .map(text)
    };
    for (is_over, workspaces, projects) in [
        (false, "Reading the workspaces…", "Reading the projects…"),
        (
            true,
            "The workspaces can’t be read right now.",
            "The projects can’t be read right now.",
        ),
    ] {
        let lists = unread(is_over);
        for step in [Step::Workspace, asking()] {
            assert_eq!(line(&lists, &step).as_deref(), Some(workspaces));
        }
        for space in [studio(), Space::Unassigned] {
            let step = Step::Project(space);
            assert_eq!(line(&lists, &step).as_deref(), Some(projects));
        }
        for step in [Step::Workspace, asking(), Step::Project(studio())] {
            // Nobody can say whether the name is free.
            for typed in ["", "Garden"] {
                assert!(rows(&lists, &step, typed).is_empty());
            }
        }
        // A workspace that isn't there yet has no list that would have to be read.
        let new = Step::Project(garden());
        assert_eq!(line(&lists, &new), None);
        assert_eq!(rows(&lists, &new, "")[0].rows.len(), 2);
    }
    // One list doesn't wait for the other.
    let half = Lists {
        projects: List::Reading,
        ..lists()
    };
    assert_eq!(line(&half, &Step::Workspace), None);
    assert_eq!(rows(&half, &Step::Workspace, "")[0].rows.len(), 3);
}

#[test]
fn the_search_hint_offers_a_new_name_only_where_one_can_be_made() {
    let lists = lists();
    let hint = |step: &Step| text(&above(&lists, EVERYTHING, step, Language::English).search);
    assert_eq!(
        hint(&Step::Workspace),
        "Pick a workspace, or type a new one’s name"
    );
    assert_eq!(
        hint(&Step::Project(studio())),
        "Pick a project, or type a new one’s name"
    );
    assert_eq!(hint(&Step::Project(Space::Unassigned)), "Pick a project");
    assert_eq!(
        above(&lists, EVERYTHING, &Step::Workspace, Language::English).question,
        None
    );
}

/// A phone may make neither until the computer allows it. What is there can be picked all the same.
#[test]
fn what_the_computer_cannot_make_has_no_row_and_no_hint() {
    let mut lists = lists();
    lists.computers = vec!["Shed".into()];
    let both = Abilities {
        from_folder: true,
        ..PHONE
    };
    let no_project = Abilities {
        can_make_project: false,
        ..both
    };
    let no_workspace = Abilities {
        can_make_workspace: false,
        ..both
    };
    let hint =
        |can: Abilities, step: &Step| text(&above(&lists, can, step, Language::English).search);
    let makes = |can: Abilities, step: &Step| {
        ["", "no", "project", "Lighthouse"].iter().any(|typed| {
            new_fonso::rows(&lists, can, step, typed, Language::English)
                .iter()
                .any(|section| section.kind == SectionKind::New)
        })
    };
    let or_type = |what: &str| format!("Pick a {what}, or type a new one’s name");
    let spaces = [studio(), garden()];
    let projects = spaces.map(|space| {
        [
            Step::Project(space.clone()),
            Step::AnyProject {
                chosen: Some(space),
            },
        ]
    });
    for step in projects.as_flattened() {
        assert!(!makes(no_project, step), "{step:?}");
        assert_eq!(hint(no_project, step), "Pick a project");
        assert!(makes(no_workspace, step), "{step:?}");
        assert_eq!(hint(no_workspace, step), or_type("project"));
    }
    // A workspace is made with its first project. The question is about one that is there already.
    for (can, step, is_made) in [
        (no_workspace, Step::Workspace, false),
        (no_workspace, asking(), false),
        (no_project, Step::Workspace, false),
        (no_project, asking(), true),
        (both, Step::Workspace, true),
        (both, asking(), true),
    ] {
        assert_eq!(makes(can, &step), is_made, "{can:?} {step:?}");
        let says = if is_made {
            or_type("workspace")
        } else {
            "Pick a workspace".to_owned()
        };
        assert_eq!(hint(can, &step), says, "{can:?} {step:?}");
    }
    // All that is there stays, the head of the workspace and the other computer, too.
    let shown = new_fonso::rows(
        &lists,
        no_project,
        &Step::Project(studio()),
        "",
        Language::English,
    );
    assert_eq!(
        titles(&shown),
        [
            "Recipes",
            "Sketches",
            "Head of Studio",
            "On another computer…"
        ]
    );
}

#[test]
fn a_later_title_marks_what_the_last_press_makes() {
    let l = Language::English;
    assert_eq!(text(&studio().crumb(l)), "Studio");
    assert_eq!(text(&garden().crumb(l)), "Garden (new)");
    assert_eq!(text(&Space::Unassigned.crumb(l)), "No workspace");
    let (id, name) = ("p-notes".to_owned(), "Field Notes".to_owned());
    let new = Spot::NewProject {
        name: "Beds".into(),
        folder: Some("/work/beds".into()),
    };
    for (spot, says) in [
        (
            Spot::Project {
                id: id.clone(),
                name: name.clone(),
            },
            Some("Field Notes"),
        ),
        (Spot::Unplaced { id, name }, Some("Field Notes")),
        (new, Some("Beds (new)")),
        (Spot::WorkspaceHead, None),
    ] {
        assert_eq!(spot.crumb(l).as_ref().map(text).as_deref(), says);
    }
}

/// A pick goes to the computer, so it has what was typed or listed and not what is shown in its place.
#[test]
fn a_name_that_cannot_be_seen_has_words_in_its_place_and_makes_nothing() {
    let lists = Lists {
        workspaces: List::Read(vec![
            space(Some("w-1"), "\u{200b}", 1, 0),
            space(Some(""), "Lost", 1, 0),
        ]),
        projects: List::Read(vec![project(
            "p-1",
            Some("w-1"),
            "",
            Head::Named(" ".into()),
        )]),
        computers: Vec::new(),
    };
    let shown = rows(&lists, &Step::Workspace, "");
    assert_eq!(titles(&shown), ["Unnamed workspace", NEW_WORKSPACE.0]);
    let hidden = Space::Listed {
        id: "w-1".into(),
        name: "\u{200b}".into(),
    };
    assert_eq!(shown[0].rows[0].pick, Pick::Space(hidden.clone()));
    let shown = words(&rows(&lists, &Step::Project(hidden), ""));
    assert_eq!(
        shown[0],
        said(
            Some("Projects"),
            "Unnamed project",
            "Has a head: the new Fonso joins under it"
        )
    );
    assert_eq!(
        shown[3],
        said(
            Some("Workspace"),
            "Head of the workspace",
            "Leads every project in this workspace, reports to you"
        )
    );
    // Typing something that can't be seen is typing nothing.
    let typed = all(rows(&lists, &Step::Project(garden()), "\u{200b}"));
    assert!(
        typed
            .iter()
            .all(|row| !matches!(row.pick, Pick::WithoutFolder { .. }))
    );
}

/// In a form with a row for the workspace, its head is picked there and not among the projects.
#[test]
fn the_head_of_the_chosen_workspace_stands_below_the_workspaces() {
    let lists = lists();
    let head = |chosen: Option<Space>, typed: &str| -> Vec<String> {
        rows(&lists, &Step::AnyWorkspace { chosen }, typed)
            .iter()
            .filter(|section| section.kind == SectionKind::WorkspaceHead)
            .flat_map(|section| &section.rows)
            .inspect(|row| assert_eq!(row.pick, Pick::WorkspaceHead))
            .map(|row| text(&row.title))
            .collect()
    };
    assert_eq!(head(Some(studio()), ""), ["Head of Studio"]);
    assert_eq!(head(Some(studio()), "head"), ["Head of Studio"]);
    assert!(head(Some(studio()), "garden").is_empty());
    let others = [
        None,
        Some(Space::Unassigned),
        Some(Space::New {
            name: "Attic".into(),
        }),
    ];
    for chosen in others {
        assert!(head(chosen, "").is_empty());
    }
    let any = Step::AnyProject {
        chosen: Some(studio()),
    };
    let kinds = |step| {
        rows(&lists, step, "")
            .into_iter()
            .map(|section| section.kind)
    };
    assert!(kinds(&any).all(|kind| kind != SectionKind::WorkspaceHead));
    // Everything else is as in the list without a chosen one.
    let without = |step: &Step| -> Vec<Section> {
        let mut shown = rows(&lists, step, "");
        shown.retain(|section| section.kind != SectionKind::WorkspaceHead);
        shown
    };
    let chosen = Step::AnyWorkspace {
        chosen: Some(studio()),
    };
    assert_eq!(without(&chosen), rows(&lists, &Step::Workspace, ""));
}

/// Two computers were set up on their own, and each made a workspace "Personal".
#[test]
fn two_workspaces_with_one_name_say_who_works_in_them() {
    let known = |id: &str, name: &str, known_by: &[&str]| Workspace {
        known_by: known_by.iter().map(|name| (*name).to_owned()).collect(),
        ..space(Some(id), name, 1, 1)
    };
    let mut lists = lists();
    *workspaces(&mut lists) = vec![
        known("w-1", "Personal", &["Reedling", "", "Clio", "Ada"]),
        known("w-2", "Personal", &["Sorrelo"]),
        known("w-3", "Personal", &[]),
        known("w-4", "Studio", &["Basil"]),
        known("w-5", "", &["Juniper"]),
        known("w-6", " ", &["Maple"]),
    ];
    let details = |typed: &str| {
        let sections = new_fonso::rows(&lists, PHONE, &Step::Workspace, typed, Language::English);
        let listed = sections
            .into_iter()
            .find(|section| section.kind == SectionKind::Listed);
        let rows = listed.map(|section| section.rows).unwrap_or_default();
        rows.iter()
            .map(|row| (text(&row.title), row.detail.as_ref().map(text)))
            .map(|(title, detail)| format!("{title}: {}", detail.unwrap_or_default()))
            .collect::<Vec<_>>()
    };
    let personal = [
        "Personal: Reedling, Clio · 1 project · 1 Fonso",
        "Personal: Sorrelo · 1 project · 1 Fonso",
        "Personal: 1 project · 1 Fonso",
    ];
    let all = details("");
    assert_eq!(all.len(), 6, "{all:?}");
    for one in personal.iter().chain(&[
        "Studio: 1 project · 1 Fonso",
        "Unnamed workspace: Juniper · 1 project · 1 Fonso",
        "Unnamed workspace: Maple · 1 project · 1 Fonso",
    ]) {
        assert!(all.iter().any(|said| said == one), "{one} in {all:?}");
    }
    assert_eq!(details("pers"), personal);
    // The name that tells them apart finds its workspace.
    assert_eq!(details("sorr"), personal[1..2]);
}
