//! Every step in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use new_fonso::{
    Abilities, Head, List, Lists, Pick, Problem, Project, Space, Spot, Step, Workspace, above,
    around, making, own_project, rows,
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
const PHONE: Abilities = Abilities {
    from_folder: false,
    without_project: true,
    ..EVERYTHING
};
/// A phone at a computer that doesn't let it make anything.
const OLD_COMPUTER: Abilities = Abilities {
    can_make_project: false,
    can_make_workspace: false,
    ..PHONE
};

fn workspace(
    id: Option<&str>,
    name: &str,
    projects: Option<u64>,
    fonsos: Option<u64>,
) -> Workspace {
    Workspace {
        id: id.map(str::to_owned),
        name: name.into(),
        projects,
        fonsos,
        known_by: Vec::new(),
    }
}

fn project(workspace: Option<&str>, name: &str, head: Head) -> Project {
    Project {
        id: format!("{}/{name}", workspace.unwrap_or("none")),
        workspace: workspace.map(str::to_owned),
        name: name.into(),
        head,
    }
}

fn long() -> Lists {
    let mut workspaces = vec![
        workspace(None, "", Some(2), Some(0)),
        workspace(Some("w-studio"), "Studio", Some(14), Some(9)),
        workspace(Some("w-bakery"), "Bakery", Some(1), Some(1)),
        workspace(Some("w-garden"), "Garden", Some(3), None),
        workspace(Some("w-shed"), "Garden shed", None, None),
    ];
    workspaces.extend((1..=9).map(|n| {
        let (id, name) = (format!("w-{n}"), format!("Market {n}"));
        workspace(Some(&id), &name, Some(n - 1), Some(n))
    }));
    let studio = Some("w-studio");
    let mut projects = vec![
        project(studio, "Bakery", Head::Named("Clio".into())),
        project(studio, "Bakery oven", Head::None),
        project(studio, "Microbakery", Head::Unknown),
        project(studio, "Recipes", Head::Named("Ada".into())),
        project(Some("w-garden"), "Beds", Head::None),
        project(None, "Bakery", Head::None),
        project(None, "Letters", Head::Named("Ada".into())),
        project(Some("w-garden"), "Bakery", Head::None),
        project(Some("w-shed"), "Bakery", Head::Unknown),
        project(Some("w-shed"), "Letters", Head::Named(String::new())),
    ];
    projects.extend((1..=10).map(|n| project(studio, &format!("Poster {n:02}"), Head::None)));
    Lists {
        workspaces: List::Read(workspaces),
        projects: List::Read(projects),
        computers: vec!["Shed".into(), "Attic".into()],
    }
}

fn empty() -> Lists {
    Lists {
        workspaces: List::Read(Vec::new()),
        projects: List::Read(Vec::new()),
        computers: Vec::new(),
    }
}

fn picked(pick: &Pick) -> String {
    match pick {
        Pick::Space(Space::Listed { id, .. }) => format!("workspace {id}"),
        Pick::Space(Space::Unassigned) => "no workspace".into(),
        Pick::Space(Space::New { name }) => format!("make workspace {name}"),
        Pick::Project { id, .. } => format!("project {id}"),
        Pick::NoProject(space) => {
            format!("no project in {}", text(&space.crumb(Language::English)))
        }
        Pick::WithoutFolder { name } => format!("make project {name}"),
        other => format!("{other:?}"),
    }
}

fn page(
    name: &str,
    lists: &Lists,
    can: Abilities,
    step: &Step,
    typed: &str,
    l: Language,
) -> String {
    let mut out = format!("{name}\n");
    let mut line = |mark: &str, words: &str| writeln!(out, "  {mark}{words}").unwrap();
    let stands = above(lists, can, step, l);
    if let Some(question) = &stands.question {
        line("", &text(question));
    }
    let hint = text(&stands.search);
    line(
        "",
        &format!("[{}]", if typed.is_empty() { &hint } else { typed }),
    );
    if let Some(state) = &stands.line {
        line("", &text(state));
    }
    let sections = rows(lists, can, step, typed, l);
    if sections.is_empty() {
        line("", "no rows");
    }
    for section in &sections {
        let heading = section.title.as_ref().map(text).unwrap_or_default();
        line("", &format!("({:?}) {heading}", section.kind));
        for row in &section.rows {
            let detail = row.detail.as_ref().map(text).unwrap_or_default();
            let words = format!("{:?}: {} | {detail} | ", row.lead, text(&row.title));
            line("  ", &format!("{words}{}", picked(&row.pick)));
        }
    }
    out.push('\n');
    out
}

fn pages(l: Language) -> String {
    let (long, empty) = (long(), empty());
    let reading = Lists::default();
    let unread = Lists {
        workspaces: List::Unread,
        projects: List::Unread,
        computers: vec!["Shed".into()],
    };
    let listed = |id: &str, name: &str| Space::Listed {
        id: id.into(),
        name: name.into(),
    };
    let studio = Step::Project(listed("w-studio", "Studio"));
    let any = Step::AnyProject {
        chosen: Some(listed("w-studio", "Studio")),
    };
    let heads = Step::AnyWorkspace {
        chosen: Some(listed("w-studio", "Studio")),
    };
    let none = Step::Project(Space::Unassigned);
    let new = Step::Project(Space::New {
        name: "Orchard".into(),
    });
    let question = Step::WorkspaceFor {
        id: "p-Bakery".into(),
        name: "Bakery".into(),
    };
    let nameless = Step::WorkspaceFor {
        id: "p-1".into(),
        name: String::new(),
    };
    let mut out = String::new();
    for (step, name) in [
        (&Step::Workspace, "workspaces"),
        (&studio, "projects of Studio"),
        (&none, "projects in no workspace"),
        (&question, "a workspace for Bakery"),
    ] {
        let there = match step {
            Step::Workspace | Step::WorkspaceFor { .. } => " garden ",
            Step::Project(_) | Step::AnyProject { .. } => "bakery",
            Step::AnyWorkspace { .. } => "head",
        };
        let part = &there.trim()[1..4];
        for (what, lists, typed) in [
            ("a long list", &long, ""),
            ("an empty list", &empty, ""),
            ("a name that is there", &long, there),
            ("a name that isn’t there", &long, "Lighthouse"),
            ("a part of names", &long, part),
            ("still reading", &reading, ""),
            ("couldn’t be read", &unread, ""),
            ("couldn’t be read, with a name", &unread, "Lighthouse"),
        ] {
            let title = format!("{name}: {what}");
            out.push_str(&page(&title, lists, EVERYTHING, step, typed, l));
        }
    }
    for (name, lists, can, step, typed) in [
        (
            "projects of a new workspace",
            &reading,
            EVERYTHING,
            &new,
            "",
        ),
        (
            "projects of a new workspace: a name",
            &reading,
            EVERYTHING,
            &new,
            "Trees",
        ),
        (
            "projects of Studio: the workspace’s name",
            &long,
            EVERYTHING,
            &studio,
            "Studio",
        ),
        ("projects of Studio on a phone", &long, PHONE, &studio, ""),
        (
            "projects of Studio on a phone: a part of names",
            &long,
            PHONE,
            &studio,
            "pro",
        ),
        (
            "projects of Studio on a phone: an empty list",
            &empty,
            PHONE,
            &studio,
            "",
        ),
        (
            "projects of Studio on a phone: still reading",
            &reading,
            PHONE,
            &studio,
            "",
        ),
        (
            "projects in no workspace on a phone",
            &long,
            PHONE,
            &none,
            "",
        ),
        (
            "workspaces, where nothing can be made",
            &long,
            OLD_COMPUTER,
            &Step::Workspace,
            "ard",
        ),
        (
            "workspaces, where nothing can be made: no list",
            &unread,
            OLD_COMPUTER,
            &Step::Workspace,
            "",
        ),
        (
            "projects, where nothing can be made",
            &empty,
            OLD_COMPUTER,
            &studio,
            "",
        ),
        (
            "projects, where nothing can be made: a part of names",
            &long,
            OLD_COMPUTER,
            &any,
            "ake",
        ),
        ("projects of all workspaces", &long, PHONE, &any, ""),
        ("workspaces, with Studio chosen", &long, PHONE, &heads, ""),
        (
            "workspaces, with Studio chosen, where nothing can be made",
            &long,
            OLD_COMPUTER,
            &heads,
            "",
        ),
        (
            "projects of all workspaces: a workspace’s name",
            &long,
            PHONE,
            &any,
            "Garden",
        ),
        (
            "projects of all workspaces: a name that is there",
            &long,
            PHONE,
            &any,
            "bakery",
        ),
        (
            "projects of all workspaces: an empty list",
            &empty,
            PHONE,
            &any,
            "",
        ),
        (
            "projects of all workspaces: couldn’t be read",
            &unread,
            PHONE,
            &any,
            "",
        ),
        (
            "projects of a new workspace on a phone",
            &empty,
            PHONE,
            &new,
            "",
        ),
        ("one other computer", &unread, PHONE, &new, ""),
        (
            "an app that can do nothing of it",
            &long,
            Abilities::default(),
            &studio,
            "bakery",
        ),
        (
            "a workspace for a project without a name",
            &empty,
            PHONE,
            &nameless,
            "Lighthouse",
        ),
    ] {
        out.push_str(&page(name, lists, can, step, typed, l));
    }

    out.push_str("around the lists\n");
    for sentence in [
        around::start(l),
        around::start_detail(l),
        around::create(l),
        around::new_fonso(l),
        around::choose_folder(l),
        around::pick(l),
        around::back(l),
        Space::New {
            name: "Orchard".into(),
        }
        .crumb(l),
        Spot::NewProject {
            name: "Trees".into(),
            folder: None,
        }
        .crumb(l)
        .unwrap(),
    ] {
        writeln!(out, "  {}", text(&sentence)).unwrap();
    }

    out.push_str("\nno project, which makes one\n");
    for name in ["Mira", ""] {
        writeln!(out, "  {}", text(&own_project(name, l))).unwrap();
    }
    out.push_str("\nmaking the project\n");
    for with_workspace in [false, true] {
        writeln!(out, "  {}", text(&making(with_workspace, l))).unwrap();
    }
    for problem in [
        Problem::ProjectTaken,
        Problem::WorkspaceTaken,
        Problem::NoProjectTaken,
        Problem::TooLong,
        Problem::WorkspaceGone,
        Problem::Characters,
        Problem::MaybeMade,
        Problem::NotMade,
        Problem::MadeNotHired,
    ] {
        writeln!(out, "  {problem:?}: {}", text(&problem.says("Orchard", l))).unwrap();
    }
    out
}

/// To write the files anew after a change: `WRITE_NEW_FONSO_PAGES=1 cargo test -p new-fonso --test pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_NEW_FONSO_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}
