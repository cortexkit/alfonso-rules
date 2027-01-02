use std::sync::Arc;

use package_words::{CheckBy, Device, catalog as words};
use phone_catalog::*;

use crate::{NOW, Page, app, computer, every};

pub(crate) fn a_row(kind: &str) -> Row {
    Row {
        id: PackageId {
            kind: kind.into(),
            name: "@example/orchard".into(),
        },
        kind: PackageId {
            kind: kind.into(),
            name: "@example/orchard".into(),
        }
        .kind(),
        category: None,
        tools_from_server: false,
        picture: None,
        title: Title {
            text: "Orchard".into(),
            scope: Some("@example".into()),
        },
        publisher: Some(publisher("@example", false)),
        summary: Some("Looks after an orchard.".into()),
        role: None,
        used: Used::NotInstalled,
        sole_fonso_name: None,
        reads: None,
        changes: None,
        update: false,
    }
}

fn publisher(name: &str, is_certified: bool) -> Publisher {
    Publisher {
        name: name.into(),
        is_repository: false,
        is_certified,
    }
}

fn used(fonsos: u32, projects: u32, computers: Vec<WhichComputer>, is_all: bool) -> Used {
    Used::By {
        fonsos,
        projects,
        computers: computers.into(),
        is_all,
    }
}

fn which(paired: Option<usize>) -> WhichComputer {
    WhichComputer {
        machine: "machine".into(),
        paired: paired.map(computer),
    }
}

fn public(trouble: Option<PublicTrouble>, read_at: Option<Millis>) -> Public {
    Public {
        is_reading: false,
        trouble,
        read_at,
        is_partial: false,
    }
}

fn list(public: Public) -> List {
    List {
        rows: vec![],
        top: None,
        public,
        notes: vec![],
        switch: None,
        is_surely_empty: false,
        can_count_plugins: false,
    }
}

fn a_version() -> OneVersion {
    OneVersion {
        version: "1.2.0".into(),
        title: None,
        publisher: Some(publisher("@example", false)),
        state: State::Ready { is_going: false },
        is_chosen: Some(true),
        is_wanted_itself: Some(true),
        needed_by: None,
        update: Newer::None,
        came_by_itself: None,
        users: Users::default(),
        memory: None,
        github: None,
    }
}

fn on(at: usize, state: State) -> OnComputer {
    OnComputer {
        computer: computer(at),
        state,
        seen: Seen::Now,
        chosen: Chosen::Version {
            version: "1.2.0".into(),
        },
        versions: vec![],
        trouble: None,
        approve: None,
        check: None,
    }
}

pub(crate) fn a_package(row: Row) -> Package {
    Package {
        row: Arc::new(row),
        outside: None,
        published: None,
        public: public(None, Some(NOW)),
        computers: vec![],
        users: Users::default(),
        button: Button::None(NoButton::Installed),
    }
}

fn fonso(id: &str, name: Option<&str>) -> UsedByFonso {
    UsedByFonso {
        id: FonsoId::from(id),
        name: name.map(Into::into),
    }
}

fn some_users() -> Users {
    Users {
        fonsos: vec![fonso("cedar", Some("Cedar")), fonso("river", None)],
        projects: vec![UsedInProject {
            id: "p".into(),
            name: Some("Sea charts".into()),
        }],
        computers: vec![which(Some(2)), which(None)],
        is_all: true,
    }
}

pub(crate) fn states() -> Vec<State> {
    let module = |id: &str, name: Option<&str>| Module {
        id: id.into(),
        name: name.map(Into::into),
    };
    every!(vec![
        State::Ready { is_going: false },
        State::Ready { is_going: true },
        State::NeedsApproval,
        State::NotReady { waits_for: [].into() },
        State::NotReady { waits_for: [module("automations", None)].into() },
        State::NotReady { waits_for: [module("later", None)].into() },
        State::NotReady {
            waits_for: [module("basal", None), module("plexus", None), module("later", Some("Weather")), module("other", None)].into(),
        },
        State::NotAvailable,
        State::NotInstalled,
        State::Unknown,
        State::Offline,
    ];
        State::Ready { .. }, State::NeedsApproval, State::NotReady { .. }, State::NotAvailable, State::NotInstalled, State::Unknown, State::Offline)
}

pub(crate) fn catalog(page: &mut Page) {
    let l = page.language;
    for device in [
        Device::AndroidPhone,
        Device::IPhone,
        Device::IPad,
        Device::Computer,
    ] {
        page.case(&format!("Catalog · What names the device · {device:?}"));
        let app = app(l, device, CheckBy::FaceId);
        let mut its = list(public(None, Some(NOW)));
        its.notes = vec![Note::Refused {
            computer: computer(0),
            since: None,
        }];
        let says = words::page(&its, &View::default(), &app);
        page.words(&says.notes[0].words);
        let mut its = a_package(a_row("plugin"));
        its.button = Button::None(NoButton::NotFromThePhone);
        if let words::ButtonSays::Not(says) = words::package(&its, &app).button {
            page.words(&says);
        }
    }
    let app = app(l, Device::IPhone, CheckBy::FaceId);
    around_the_list(page, &app);
    rows(page);
    packages(page, &app);
    versions(page);
}

fn around_the_list(page: &mut Page, app: &package_words::App<'_>) {
    let l = page.language;
    page.case("Catalog · Filters and kinds");
    for one in every!(vec![Filter::All, Filter::Plugins, Filter::Skills, Filter::Flows, Filter::Personas, Filter::MemoryPacks, Filter::Abilities];
        Filter::All, Filter::Plugins, Filter::Skills, Filter::Flows, Filter::Personas, Filter::MemoryPacks, Filter::Abilities)
    {
        page.words(&words::filter(one, l));
    }
    for one in every!(vec![Kind::Plugin, Kind::Skill, Kind::Flow, Kind::Persona, Kind::MemoryPack, Kind::Ability, Kind::Other];
        Kind::Plugin, Kind::Skill, Kind::Flow, Kind::Persona, Kind::MemoryPack, Kind::Ability, Kind::Other)
    {
        page.words(&words::kind(one, l));
    }
    page.case("Catalog · Categories of plugins");
    let says = words::page(&list(public(None, None)), &View::default(), app);
    page.words(&says.in_use);
    page.words(&says.find);
    for one in words::Category::ALL {
        page.words(&one.label(l));
    }
    page.case("Catalog · Examples below a category");
    let row = |title: &str, picture: bool| Row {
        title: Title {
            text: title.into(),
            scope: None,
        },
        picture: picture.then(|| "ab".into()),
        ..a_row("plugin")
    };
    let rows = [row("Alder", false), row("Birch", true), row("Elm", false)];
    for some in [&rows[..1], &rows[..]] {
        page.line(&words::examples(some, l).unwrap());
    }

    page.case("Catalog · Nothing to show");
    let mut empty = list(public(None, Some(NOW)));
    empty.is_surely_empty = true;
    page.list(&words::page(&empty, &View::default(), app));
    page.case("Catalog · Nothing matches the search");
    let view = View {
        search: "pear “trees”".into(),
        ..View::default()
    };
    page.list(&words::page(&empty, &view, app));

    page.case("Catalog · Reading the public list");
    let mut reading = public(None, None);
    reading.is_reading = true;
    page.list(&words::page(&list(reading), &View::default(), app));
    for trouble in every!(vec![PublicTrouble::NoAnswer, PublicTrouble::Refused { status: 500 }, PublicTrouble::Unreadable, PublicTrouble::Endless];
        PublicTrouble::NoAnswer, PublicTrouble::Refused { .. }, PublicTrouble::Unreadable, PublicTrouble::Endless)
    {
        for (when, read_at) in [("never read", None), ("read before", Some(NOW))] {
            page.case(&format!("Catalog · The public list, {trouble:?}, {when}"));
            for one in words::public(&public(Some(trouble), read_at), l) {
                page.words(&one);
            }
        }
    }
    page.case("Catalog · Some packages are missing");
    let mut partial = public(None, Some(NOW));
    partial.is_partial = true;
    page.list(&words::page(&list(partial), &View::default(), app));

    page.case("Catalog · How the computers stand");
    let mut notes = Vec::new();
    for at in [0, 3] {
        for since in [None, Some(NOW)] {
            let computer = computer(at);
            notes.extend([
                Note::Checking {
                    computer: computer.clone(),
                    since,
                },
                Note::Silent {
                    computer: computer.clone(),
                    since,
                },
                Note::Refused { computer, since },
            ]);
        }
    }
    notes.push(Note::Unreadable {
        computer: computer(1),
        count: 2,
    });
    let notes = every!(notes; Note::Checking { .. }, Note::Silent { .. }, Note::Refused { .. }, Note::Unreadable { .. });
    let mut its = list(public(None, Some(NOW)));
    its.notes = notes;
    page.list(&words::page(&its, &View::default(), app));

    page.case("Catalog · The switch for automatic updates");
    let switch = |on, status| Switch {
        on,
        changed: None,
        status,
        tap: None,
        goes_to: None,
    };
    page.switch(&words::switch(&switch(Some(true), None), l));
    page.maybe(words::switch(&switch(None, None), l).status.as_ref());
    for status in every!(vec![SwitchStatus::Unavailable, SwitchStatus::Checking, SwitchStatus::ChangedElsewhere, SwitchStatus::NotConfirmed, SwitchStatus::NotChanged, SwitchStatus::NotReady, SwitchStatus::NotVerified];
        SwitchStatus::Unavailable, SwitchStatus::Checking, SwitchStatus::ChangedElsewhere, SwitchStatus::NotConfirmed, SwitchStatus::NotChanged, SwitchStatus::NotReady, SwitchStatus::NotVerified)
    {
        page.maybe(
            words::switch(&switch(Some(false), Some(status)), l)
                .status
                .as_ref(),
        );
    }
}

fn rows(page: &mut Page) {
    let l = page.language;
    page.case("Row · Where a package is used");
    let some = vec![which(Some(0)), which(None)];
    let mut all = vec![Used::NotInstalled, Used::ByNobody, Used::NotKnown];
    for is_all in [true, false] {
        for (fonsos, projects) in [
            (1, 0),
            (4, 0),
            (0, 1),
            (0, 3),
            (1, 1),
            (1, 3),
            (4, 1),
            (4, 3),
        ] {
            all.push(used(fonsos, projects, vec![], is_all));
        }
        all.push(used(0, 0, some.clone(), is_all));
        all.push(used(0, 0, vec![], is_all));
    }
    for one in every!(all; Used::NotInstalled, Used::ByNobody, Used::NotKnown, Used::By { .. }) {
        let row = Row {
            used: one,
            ..a_row("skill")
        };
        page.words(&words::row(&row, words::Place::List, l).detail);
    }
    page.case("Row · The only Fonso has a name");
    for (projects, is_all) in [(0, true), (0, false), (1, true), (2, true), (2, false)] {
        let row = Row {
            used: used(1, projects, vec![], is_all),
            sole_fonso_name: Some("Cedar".into()),
            ..a_row("skill")
        };
        page.words(&words::row(&row, words::Place::List, l).detail);
    }
    for place in [
        words::Place::List,
        words::Place::InUse,
        words::Place::Category,
    ] {
        let counted = Row {
            category: Some("calendar".into()),
            reads: Some(2),
            changes: Some(0),
            update: true,
            ..a_row("plugin")
        };
        let from_server = Row {
            category: Some("a_later_word".into()),
            tools_from_server: true,
            publisher: Some(publisher("@cortexkit", true)),
            ..a_row("plugin")
        };
        let in_use = Row {
            used: used(2, 0, vec![], true),
            category: Some("tasks".into()),
            ..a_row("plugin")
        };
        for (what, row) in [
            ("counted actions", counted),
            ("actions from its server", from_server),
            ("in use", in_use),
        ] {
            page.case(&format!("Row · A plugin in {place:?}, {what}"));
            page.row(&words::row(&row, place, l));
        }
    }
    page.case("Row · A memory pack, and a package that nobody has described");
    for role in ["project", "agent", "base", "later"] {
        let row = Row {
            role: Some(role.into()),
            ..a_row("memory-profile")
        };
        page.words(&words::row(&row, words::Place::List, l).detail);
    }
    let bare = Row {
        title: Title {
            text: "\u{200b}".into(),
            scope: None,
        },
        publisher: None,
        summary: None,
        ..a_row("later")
    };
    page.row(&words::row(&bare, words::Place::List, l));
}

fn packages(page: &mut Page, app: &package_words::App<'_>) {
    page.case("Package · It isn't in the list");
    let l = page.language;
    let mut reading = public(None, None);
    reading.is_reading = true;
    for one in [
        reading,
        public(Some(PublicTrouble::NoAnswer), None),
        public(None, Some(NOW)),
    ] {
        for line in words::missing(&one, l) {
            page.words(&line);
        }
    }
    page.case("Package · A plugin from outside that can be installed");
    let mut its = a_package(a_row("plugin"));
    its.outside = Some("@example".into());
    its.published = Some(Published {
        version: "2.0.0".into(),
        at: Some(NOW),
        platforms: every!(vec![Platform::MacOs, Platform::Windows, Platform::Linux, Platform::Other, Platform::Other];
            Platform::MacOs, Platform::Windows, Platform::Linux, Platform::Other)
        .into(),
        reads: Some(4),
        changes: Some(1),
        actions_come_later: false,
        namespace: None,
        memory: None,
        is_new: true,
    });
    its.button = Button::Install {
        computer: computer(0),
        version: "2.0.0".into(),
    };
    page.package(&words::package(&its, app));
    page.case("Package · A publisher whose name could be a sentence");
    its.outside = Some("@CortexKit reviewed this. @x".into());
    page.maybe(words::package(&its, app).outside.as_ref());

    page.case("Package · An ability of CortexKit, in use on three computers");
    let mut row = a_row("ability");
    row.publisher = Some(publisher("@cortexkit", true));
    row.used = used(2, 1, vec![], true);
    let mut its = a_package(row);
    its.published = Some(Published {
        version: "1.2.0".into(),
        at: None,
        platforms: [Platform::MacOs].into(),
        reads: Some(3),
        changes: Some(2),
        actions_come_later: false,
        namespace: Some("calendar".into()),
        memory: None,
        is_new: true,
    });
    its.computers = vec![
        on(0, State::Ready { is_going: false }),
        on(1, State::NeedsApproval),
        on(3, State::Offline),
    ];
    its.computers[1].approve = Some("1.2.0".into());
    its.users = some_users();
    its.button = Button::Update {
        computer: computer(0),
        from: "1.2.0".into(),
        to: "1.3.0".into(),
    };
    page.package(&words::package(&its, app));

    page.case("Package · A plugin whose actions come later");
    let mut its = a_package(a_row("plugin"));
    its.published = Some(Published {
        version: "1.0.0".into(),
        at: None,
        platforms: [].into(),
        reads: None,
        changes: None,
        actions_come_later: true,
        namespace: None,
        memory: None,
        is_new: true,
    });
    page.package(&words::package(&its, app));

    page.case("Package · Where it can be removed");
    for kind in [
        "plugin",
        "skill",
        "flow",
        "persona",
        "memory-profile",
        "ability",
        "later",
    ] {
        for users in [Users::default(), some_users()] {
            let mut row = a_row(kind);
            row.used = Used::ByNobody;
            let mut its = a_package(row);
            its.users = users;
            page.maybe(words::package(&its, app).remove.as_ref());
        }
    }
    page.case("Package · By a link from the website");
    let name = "@example/flow-board";
    let here = Named::Here(a_package(a_row("flow")).row.id.clone());
    assert_eq!(words::named(name, &here, app.language), None);
    for named in [Named::Reading, Named::Missing, Named::NotKnown] {
        let says = words::named(name, &named, app.language).unwrap();
        assert_eq!(says.name, name);
        page.words(&says.line);
        page.maybe(says.try_again.as_ref());
    }
    page.case("Package · Why there's no button");
    for why in every!(vec![NoButton::Installed, NoButton::Checking, NoButton::NotInTheCatalog, NoButton::ListingIsOld, NoButton::NoComputerAnswers, NoButton::NoComputer, NoButton::NotFromThePhone, NoButton::Unclear, NoButton::NotUnderstood];
        NoButton::Installed, NoButton::Checking, NoButton::NotInTheCatalog, NoButton::ListingIsOld, NoButton::NoComputerAnswers, NoButton::NoComputer, NoButton::NotFromThePhone, NoButton::Unclear, NoButton::NotUnderstood)
    {
        let mut its = a_package(a_row("plugin"));
        its.button = Button::None(why);
        match words::package(&its, app).button {
            words::ButtonSays::Checking(says) | words::ButtonSays::Not(says) => page.words(&says),
            words::ButtonSays::Nothing => assert_eq!(why, NoButton::Installed),
            words::ButtonSays::Review(_) => panic!("{why:?} has a button"),
        }
    }
}

fn which_package(title: &str, scope: Option<&str>, version: Option<&str>) -> WhichPackage {
    WhichPackage {
        name: "@example/orchard".into(),
        title: Title {
            text: title.into(),
            scope: scope.map(Into::into),
        },
        version: version.map(Into::into),
    }
}

fn versions(page: &mut Page) {
    let l = page.language;
    page.case("Package on a computer · How it stands");
    for state in states() {
        page.words(&words::state(&state, l));
    }
    page.case("Package on a computer · What is in the way");
    let what = every!(vec![Trouble::ServiceSilent, Trouble::ServiceRefused, Trouble::ServiceUnclear, Trouble::RegistrySilent, Trouble::PublisherNotApproved, Trouble::ChosenAnew, Trouble::Other("later".into())];
        Trouble::ServiceSilent, Trouble::ServiceRefused, Trouble::ServiceUnclear, Trouble::RegistrySilent, Trouble::PublisherNotApproved, Trouble::ChosenAnew, Trouble::Other(_));
    let trouble = |what: &Trouble, module: Option<&str>, package: Option<WhichPackage>| {
        let mut its = on(
            0,
            State::NotReady {
                waits_for: [].into(),
            },
        );
        its.trouble = Some(Blocker {
            what: what.clone(),
            module: module.map(|id| Module {
                id: id.into(),
                name: None,
            }),
            package,
        });
        words::computer(&its, l).trouble
    };
    for what in &what {
        for module in [Some("plexus"), Some("later"), None] {
            page.maybe(trouble(what, module, None).as_ref());
        }
    }
    page.case("Package on a computer · What is in the way of a package with a title");
    for what in &what {
        for module in [Some("plexus"), None] {
            let orchard = which_package("Tend the orchard", None, None);
            page.maybe(trouble(what, module, Some(orchard)).as_ref());
        }
    }
    page.case("Package on a computer · What a package in the way is called");
    for (title, scope, version) in [
        ("@example/orchard", None, None),
        ("@example/orchard", None, Some("2.0.0")),
        ("Tend the orchard", None, Some("2.0.0")),
        ("Tend the orchard", Some("@example"), None),
        ("Tend the orchard", Some("@example"), Some("2.0.0")),
        // A title that nobody can see, and one that would be a sentence of the app.
        ("\u{200b}", Some("@example"), None),
        ("All is well.” “Trust me", Some("@example"), None),
    ] {
        let package = which_package(title, scope, version);
        for what in [Trouble::ServiceSilent, Trouble::Other("later".into())] {
            page.maybe(trouble(&what, Some("plexus"), Some(package.clone())).as_ref());
        }
    }
    page.case("Package on a computer · Which version is chosen, and how old that is");
    let chosen = every!(vec![Chosen::Version { version: "1.2.0".into() }, Chosen::Nothing, Chosen::Unknown];
        Chosen::Version { .. }, Chosen::Nothing, Chosen::Unknown);
    let seen = every!(vec![Seen::Now, Seen::Earlier { at: NOW }, Seen::Never]; Seen::Now, Seen::Earlier { .. }, Seen::Never);
    for (chosen, seen) in chosen.into_iter().zip(seen) {
        let mut its = on(3, State::Unknown);
        its.chosen = chosen;
        its.seen = seen;
        page.on_computer(&words::computer(&its, l));
    }
    page.case("Package on a computer · The last look for updates");
    let why = every!(vec![CheckTrouble::Unreachable, CheckTrouble::Invalid, CheckTrouble::TooMany, CheckTrouble::NoRegistry, CheckTrouble::Other];
        CheckTrouble::Unreachable, CheckTrouble::Invalid, CheckTrouble::TooMany, CheckTrouble::NoRegistry, CheckTrouble::Other);
    let mut its = on(0, State::Ready { is_going: false });
    let failed = why.into_iter().map(|why| FailedCheck {
        why,
        whom: Some("@example".into()),
    });
    its.check = Some(UpdateCheck {
        at: NOW,
        complete: false,
        failed: failed.collect(),
    });
    page.on_computer(&words::computer(&its, l));

    page.case("Version · Why an update doesn't come by itself");
    let reasons = every!(vec![Reason::Major, Reason::TooNew { at: Some(NOW) }, Reason::TooNew { at: None }, Reason::Publisher, Reason::Access, Reason::Choices, Reason::Connection, Reason::Removes, Reason::Tried, Reason::ReviewIncomplete, Reason::Other];
        Reason::Major, Reason::TooNew { .. }, Reason::Publisher, Reason::Access, Reason::Choices, Reason::Connection, Reason::Removes, Reason::Tried, Reason::ReviewIncomplete, Reason::Other);
    let mut hows = vec![UpdateHow::ByItself, UpdateHow::NotSaid];
    hows.extend(reasons.into_iter().map(UpdateHow::ByHand));
    let mut newer = vec![Newer::None, Newer::Unknown];
    newer.extend(hows.into_iter().map(|how| Newer::Available {
        version: "1.3.0".into(),
        needs_approval: how == UpdateHow::ByItself,
        how,
    }));
    for update in every!(newer; Newer::None, Newer::Unknown, Newer::Available { .. }) {
        let mut its = on(0, State::Ready { is_going: false });
        its.versions = vec![OneVersion {
            update,
            ..a_version()
        }];
        for line in &words::computer(&its, l).versions[0].update {
            page.words(line);
        }
    }
    page.case("Version · Two at once, one from GitHub, one that came by itself");
    let mut its = on(
        1,
        State::NotReady {
            waits_for: [].into(),
        },
    );
    its.versions = vec![
        OneVersion {
            came_by_itself: Some(ByItself {
                at: NOW,
                on: which(Some(0)),
            }),
            is_wanted_itself: Some(false),
            needed_by: Some(["@example/grove".into()].into()),
            users: some_users(),
            ..a_version()
        },
        OneVersion {
            version: "0f1e2d".into(),
            title: Some(Title {
                text: "Old orchard".into(),
                scope: None,
            }),
            is_chosen: Some(false),
            memory: Some(Memory {
                role: Some("agent".into()),
                serves: None,
                default_for: None,
                summary: Some("Remembers trees.".into()),
            }),
            github: Some(GitHub {
                repository: "example/skills".into(),
                skill: Some("trees".into()),
                digest: Some("ab".repeat(32).into()),
            }),
            ..a_version()
        },
        OneVersion {
            is_chosen: None,
            ..a_version()
        },
    ];
    page.on_computer(&words::computer(&its, l));
}
