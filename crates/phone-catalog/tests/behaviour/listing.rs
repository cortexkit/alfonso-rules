//! The list: what stands in it, how it's searched, and where the person is in it.

use std::sync::Arc;

use crate::support::*;

fn filtered(phone: &mut Phone, filter: Filter, search: &str) -> Vec<String> {
    phone.looks(filter, search);
    phone.names()
}

#[test]
fn what_only_computers_know_stands_behind_the_registry_by_name() {
    let one = installed(&[held("@local/z", "1.0.0"), held("@example/a", "1.0.0")]);
    let github = json!({
        "name": "github:example/skills#mail", "kind": "skill", "version": "0123456789abcdef0123456789abcdef01234567",
        "source": "github", "repository": "example/skills", "skill": "mail", "pinned": true, "here": "active",
        "used_by": {"agents": [], "projects": [], "computer": []},
    });
    let two = installed(&[held("@local/b", "1.0.0"), github, held("@local/z", "1.0.0")]);
    let expected = [
        "@example/z",
        "@example/a",
        "@local/b",
        "@local/z",
        "github:example/skills#mail",
    ];
    let rows = [listing("@example/z"), listing("@example/a")];
    // Whoever answers first.
    for order in [[0, 1], [1, 0]] {
        let mut phone = Phone::open(2);
        phone.lists(&rows);
        for computer in order {
            phone.says(computer, if computer == 0 { &one } else { &two });
        }
        assert_eq!(phone.names(), expected);
        let publisher = phone
            .row("github:example/skills#mail")
            .publisher
            .clone()
            .expect("a repository");
        assert_eq!(
            (
                &*publisher.name,
                publisher.is_repository,
                publisher.is_certified
            ),
            ("example/skills", true, false)
        );
    }
}

/// Two packages can have the same title, and a publisher can take that of CortexKit's.
#[test]
fn a_title_is_only_a_label_and_the_scope_stands_beside_it() {
    let titled = |name: &str, title: &str, certified: bool| {
        with(
            listing(name),
            json!({"title": title, "first_party": certified}),
        )
    };
    let phone = Phone::read(
        &[
            titled("@cortexkit/flow-board", "Tidy the board", true),
            titled("@example/flow-board", "Tidy the board", false),
            titled("@cortexkit/fake", "Tidy the board", false),
            titled("@example/plain", "@example/plain", false),
            titled("@example/turned", "Tidy\u{202e}draob", false),
            titled("@example/long", &"x".repeat(65), false),
        ],
        &[],
    );
    let rows = phone.list().rows;
    let shown: Vec<(&str, Option<&str>, bool)> = (rows.iter())
        .map(|row| {
            let publisher = row.publisher.as_ref().expect("a scope");
            (
                &*row.title.text,
                row.title.scope.as_deref(),
                publisher.is_certified,
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Tidy the board", None, true),
            ("Tidy the board", Some("@example"), false),
            // The name alone makes nobody CortexKit.
            ("Tidy the board", None, false),
            ("@example/plain", None, false),
            ("@example/turned", None, false),
            ("@example/long", None, false),
        ]
    );
    let outside = |name: &str| phone.package(name).outside;
    assert_eq!(outside("@cortexkit/flow-board"), None);
    assert_eq!(outside("@example/flow-board").as_deref(), Some("@example"));
}

/// Without the registry the installed versions say what a package is called, if they all say the same.
#[test]
fn versions_that_disagree_about_the_title_leave_the_name() {
    let titled =
        |version: &str, title: &str| with(held("@local/x", version), json!({"title": title}));
    let title = |one: Value, other: Value| {
        let phone = Phone::read(&[], &[installed(&[one]), installed(&[other])]);
        phone.row("@local/x").title.clone()
    };
    let same = title(titled("1.0.0", "Mail"), titled("2.0.0", "Mail"));
    assert_eq!(
        (&*same.text, same.scope.as_deref()),
        ("Mail", Some("@local"))
    );
    for other in [titled("2.0.0", "Post"), held("@local/x", "2.0.0")] {
        assert_eq!(&*title(titled("1.0.0", "Mail"), other).text, "@local/x");
    }
}

#[test]
fn a_search_finds_each_word_in_title_name_publisher_or_summary() {
    let phone = &mut Phone::read(
        &[
            with(
                listing("@example/post"),
                json!({"title": "Zoë's Mail", "summary": "Reads 100%_! of it."}),
            ),
            with(
                listing("@other/calendar"),
                json!({"summary": "Dates in your mail."}),
            ),
            with(
                listing("@third/skill-x"),
                json!({"kind": "skill", "title": "Calendar"}),
            ),
        ],
        &[installed(&[with(
            held("@example/post", "0.9.0"),
            json!({"title": "Letterbox"}),
        )])],
    );
    for (search, expected) in [
        (
            "",
            &["@example/post", "@other/calendar", "@third/skill-x"][..],
        ),
        (
            "  ",
            &["@example/post", "@other/calendar", "@third/skill-x"],
        ),
        ("MAIL", &["@example/post", "@other/calendar"]),
        ("zoe", &["@example/post"]),
        ("mail zoë", &["@example/post"]),
        ("@other", &["@other/calendar"]),
        ("calendar", &["@other/calendar", "@third/skill-x"]),
        // Nothing stands for anything else.
        ("100%_!", &["@example/post"]),
        ("%", &["@example/post"]),
        // What the installed version is called.
        ("letterbox", &["@example/post"]),
        ("mail nobody", &[]),
    ] {
        assert_eq!(filtered(phone, Filter::All, search), expected, "{search}");
    }
    assert_eq!(
        filtered(phone, Filter::Skills, "calendar"),
        ["@third/skill-x"]
    );
}

#[test]
fn each_filter_has_its_kind_and_an_unknown_kind_is_only_among_all() {
    let kinds = [
        "plugin",
        "skill",
        "flow",
        "persona",
        "memory-profile",
        "ability",
        "domain",
    ];
    let rows: Vec<Value> = (kinds.iter())
        .map(|kind| with(listing(&format!("@example/{kind}")), json!({"kind": kind})))
        .collect();
    let mut phone = Phone::read(&rows, &[installed(&[])]);
    let all = [
        Filter::Plugins,
        Filter::Skills,
        Filter::Flows,
        Filter::Personas,
        Filter::MemoryPacks,
        Filter::Abilities,
    ];
    for (filter, kind) in all.into_iter().zip(kinds) {
        assert_eq!(
            filtered(&mut phone, filter, ""),
            [format!("@example/{kind}")]
        );
    }
    assert_eq!(filtered(&mut phone, Filter::All, "").len(), 7);
    let page = phone.package("@example/domain");
    assert_eq!(page.row.kind, Kind::Other);
    assert_eq!(page.button, Button::None(NoButton::NotUnderstood));
}

fn at(phone: &Phone) -> Option<String> {
    let list = phone.list();
    Some(list.rows[list.top?].id.name.to_string())
}

/// The person reads in the middle of the list, and the registry has others now.
#[test]
fn the_place_in_the_list_survives_a_new_reading() {
    let rows = |names: &[&str]| names.iter().map(|name| listing(name)).collect::<Vec<_>>();
    let mut phone = Phone::read(
        &rows(&["@a/1", "@b/2", "@c/3", "@d/4", "@e/5"]),
        &[installed(&[])],
    );
    let look = |phone: &mut Phone, top: &str| {
        phone.event(Event::Looks(View {
            filter: Filter::Flows,
            search: "@".into(),
            top: Some(id("flow", top)),
        }));
    };
    look(&mut phone, "@c/3");
    let reads = |phone: &mut Phone, names: &[&str]| {
        phone.event(Event::TryAgain);
        phone.lists(&rows(names));
        phone.says(0, &installed(&[]));
    };
    reads(
        &mut phone,
        &["@a/0", "@a/1", "@b/2", "@c/3", "@d/4", "@e/5"],
    );
    assert_eq!(
        (at(&phone).as_deref(), phone.list().top),
        (Some("@c/3"), Some(3))
    );
    // It's gone: the next one takes its place.
    reads(&mut phone, &["@a/0", "@b/2", "@e/5"]);
    assert_eq!(at(&phone).as_deref(), Some("@e/5"));
    // Or the last one before it.
    reads(&mut phone, &["@a/0", "@b/2"]);
    assert_eq!(at(&phone).as_deref(), Some("@b/2"));
    // A look at a package, or at another app, changes nothing.
    phone.event(Event::Closes);
    phone.event(Event::Opens);
    assert_eq!(at(&phone).as_deref(), Some("@b/2"));
    reads(&mut phone, &[]);
    assert_eq!(phone.list().top, None);
}

/// "Nothing there" is only said when it's surely true.
#[test]
fn an_empty_list_is_only_sure_when_everything_was_read() {
    let mut phone = Phone::open(2);
    let is_sure = |phone: &Phone| phone.list().is_surely_empty;
    phone.lists(&[]);
    phone.says(0, &installed(&[]));
    assert!(!is_sure(&phone));
    phone.says(1, &installed(&[json!("broken")]));
    assert!(!is_sure(&phone));
    assert!(matches!(
        phone.list().notes[..],
        [Note::Unreadable { count: 1, .. }]
    ));
    phone.changes(1, 1, &installed(&[]));
    assert!(is_sure(&phone));
    phone.no_session(0);
    assert!(!is_sure(&phone));
}

/// Four different things that would all look like "nobody".
#[test]
fn who_uses_a_package_is_counted_once_or_not_known() {
    let uses = |agents: Value, projects: Value| json!({"used_by": {"agents": agents, "projects": projects, "computer": []}});
    let name = "@example/flow";
    let used = |answers: &[Value]| {
        Phone::read(&[listing(name)], answers)
            .row(name)
            .used
            .clone()
    };
    let by = |fonsos, projects, is_all| Used::By {
        fonsos,
        projects,
        computers: [].into(),
        is_all,
    };

    let one = installed(&[
        with(
            held(name, "1.0.0"),
            with(
                uses(json!(["ada", "bo"]), json!(["p1"])),
                json!({"pinned": false}),
            ),
        ),
        with(held(name, "2.0.0"), uses(json!(["ada"]), json!(["p1"]))),
    ]);
    let other = installed(&[with(
        held(name, "2.0.0"),
        uses(json!(["ada", "cy"]), json!([])),
    )]);
    assert_eq!(used(&[one.clone(), other]), by(3, 1, true));
    assert_eq!(
        used(&[one.clone(), installed(&[json!(1)])]),
        by(2, 1, false)
    );
    assert_eq!(used(&[installed(&[held(name, "1.0.0")])]), Used::ByNobody);
    assert_eq!(used(&[installed(&[])]), Used::NotInstalled);
    let unclear = with(held(name, "1.0.0"), uses(json!("ada"), json!([])));
    assert_eq!(used(&[installed(&[unclear])]), Used::NotKnown);
    assert_eq!(
        used(&[installed(&[without(held(name, "1.0.0"), "used_by")])]),
        Used::NotKnown
    );

    // One of the computers doesn't answer.
    let mut phone = Phone::open(2);
    phone.lists(&[listing(name), listing("@example/other")]);
    phone.says(0, &installed(&[held(name, "1.0.0")]));
    phone.came(1, Came::NoAnswer);
    assert_eq!(phone.row(name).used, Used::NotKnown);
    assert_eq!(phone.row("@example/other").used, Used::NotKnown);
}

#[test]
fn a_catalog_row_names_only_a_known_sole_fonso() {
    let name = "@example/flow";
    let used_by = |agents| {
        installed(&[with(
            held(name, "1.0.0"),
            json!({"used_by": {"agents": agents, "projects": [], "computer": []}}),
        )])
    };
    let one = used_by(json!(["ag_juniper"]));
    let mut phone = Phone::read(
        &[listing(name), listing("@example/other")],
        &[one.clone(), one],
    );
    assert_eq!(phone.row(name).sole_fonso_name, None);
    let other = phone.row("@example/other");
    let names = Event::Names(Names {
        fonsos: vec![("ag_juniper".into(), "Juniper".into())],
        ..Names::default()
    });
    phone.event(names.clone());
    assert_eq!(phone.row(name).sole_fonso_name.as_deref(), Some("Juniper"));
    assert!(Arc::ptr_eq(&other, &phone.row("@example/other")));
    phone.event(Event::Names(Names::default()));
    assert_eq!(phone.row(name).sole_fonso_name, None);
    phone.event(names);
    phone.changes(1, 1, &used_by(json!(["ag_elm"])));
    assert_eq!(phone.row(name).sole_fonso_name, None);
    assert!(matches!(phone.row(name).used, Used::By { fonsos: 2, .. }));
    phone.changes(1, 2, &used_by(json!(null)));
    assert_eq!(phone.row(name).sole_fonso_name, None);
    assert!(matches!(
        phone.row(name).used,
        Used::By {
            fonsos: 1,
            is_all: false,
            ..
        }
    ));
}

/// A computer uses a memory pack for the person themselves. Two computers can have the same id after a restore from a backup.
#[test]
fn a_computer_is_only_named_when_there_is_exactly_one() {
    let name = "@example/base";
    let personal = with(
        held(name, "1.0.0"),
        json!({
            "used_by": {"agents": [], "projects": [], "computer": [MACHINES[1], "f".repeat(32)]},
        }),
    );
    let mut phone = Phone::read(&[], &[installed(&[personal]), installed(&[])]);
    let named = |phone: &Phone| match &phone.row(name).used {
        Used::By {
            computers,
            fonsos: 0,
            projects: 0,
            is_all: true,
        } => (computers.iter())
            .map(|one| one.paired.as_ref().map(|paired| paired.name.to_string()))
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    assert_eq!(named(&phone), [Some("mbp".into()), None]);
    let twin = Computer {
        machine: Some(MACHINES[1].into()),
        ..computer(0)
    };
    phone.event(Event::Computers(vec![twin, computer(1)]));
    assert_eq!(named(&phone), [None, None]);
}
