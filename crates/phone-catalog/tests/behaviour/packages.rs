//! The page of a package: how it stands on each computer, its updates, and its one button.

use std::sync::Arc;

use crate::support::*;

const NAME: &str = "@example/flow";

fn row(more: Value) -> Value {
    with(held(NAME, "1.0.0"), more)
}

/// The page with a registry that has version 2.0.0, and one computer with these rows.
fn page(rows: &[Value]) -> Package {
    let latest = with(listing(NAME), json!({"latest_version": "2.0.0"}));
    Phone::read(&[latest], &[installed(rows)]).package(NAME)
}

fn waits_for(modules: &[(&str, Option<&str>)]) -> State {
    let module = |(id, name): &(&str, Option<&str>)| Module {
        id: (*id).into(),
        name: name.map(Into::into),
    };
    State::NotReady {
        waits_for: modules.iter().map(module).collect(),
    }
}

#[test]
fn each_state_is_what_the_computer_has_said() {
    let ready = State::Ready { is_going: false };
    for (rows, state, chosen) in [
        (vec![row(json!({}))], ready.clone(), Some("1.0.0")),
        (
            vec![row(json!({"here": "skipped"}))],
            State::NotAvailable,
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"here": "unknown"}))],
            State::Unknown,
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"here": "a later word"}))],
            State::Unknown,
            Some("1.0.0"),
        ),
        (
            vec![without(row(json!({})), "here")],
            State::Unknown,
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"here": "waiting"}))],
            waits_for(&[]),
            Some("1.0.0"),
        ),
        (
            // Automations has two ids, and a service without a name has none.
            vec![row(
                json!({"here": "waiting", "waiting_for": ["automations", "basal", "later"]}),
            )],
            waits_for(&[("basal", Some("Automations")), ("later", None)]),
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"approval_here": "needed"}))],
            State::NeedsApproval,
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"approval_here": "later"}))],
            State::Unknown,
            Some("1.0.0"),
        ),
        (
            vec![row(json!({"approval_here": null}))],
            State::Unknown,
            Some("1.0.0"),
        ),
        // The older version runs on, and what counts is that the chosen one needs a yes.
        (
            vec![
                row(json!({"pinned": false})),
                with(
                    held(NAME, "1.1.0"),
                    json!({"here": "waiting", "approval_here": "needed"}),
                ),
            ],
            State::NeedsApproval,
            Some("1.1.0"),
        ),
        // It isn't chosen any more, so whether it was approved says nothing.
        (
            vec![row(json!({"pinned": false, "approval_here": "needed"}))],
            State::Ready { is_going: true },
            None,
        ),
    ] {
        let page = page(&rows);
        let computer = &page.computers[0];
        assert_eq!(computer.state, state, "{rows:?}");
        let expected = chosen.map_or(Chosen::Nothing, |version| Chosen::Version {
            version: version.into(),
        });
        assert_eq!(computer.chosen, expected, "{rows:?}");
    }
    let nowhere = &page(&[]).computers[0];
    assert_eq!(
        (&nowhere.state, &nowhere.chosen, nowhere.seen),
        (&State::NotInstalled, &Chosen::Nothing, Seen::Now)
    );
}

/// Computers of before don't say which version is chosen. "Goes away" and "not chosen" would be inventions.
#[test]
fn what_is_not_said_or_contradicts_itself_is_unknown() {
    let page_of = |rows: Vec<Value>| page(&rows);
    let old = page_of(vec![without(row(json!({})), "pinned")]);
    assert_eq!(old.computers[0].chosen, Chosen::Unknown);
    assert_eq!(old.computers[0].state, State::Ready { is_going: false });
    assert_eq!(old.computers[0].versions[0].is_chosen, None);
    assert_eq!(old.button, Button::None(NoButton::Unclear));

    for rows in [
        // The same version twice.
        vec![row(json!({})), row(json!({"here": "waiting"}))],
        // One of its rows can't be read, or one that could be of any package.
        vec![
            row(json!({"pinned": false})),
            without(row(json!({})), "version"),
        ],
        vec![json!({"version": "1.0.0"})],
    ] {
        let page = page_of(rows.clone());
        let computer = &page.computers[0];
        assert!(
            !matches!(
                computer.state,
                State::NotInstalled | State::Ready { is_going: true }
            ),
            "{rows:?}"
        );
        assert!(!page.row.update, "{rows:?}");
        assert_eq!(page.button, Button::None(NoButton::Unclear), "{rows:?}");
        assert!(!page.users.is_all, "{rows:?}");
    }
}

#[test]
fn of_two_chosen_versions_none_is_the_chosen_one() {
    let page = page(&[row(json!({})), held(NAME, "1.1.0")]);
    let computer = &page.computers[0];
    assert_eq!(
        (&computer.state, &computer.chosen),
        (&State::Unknown, &Chosen::Unknown)
    );
    assert_eq!(page.button, Button::None(NoButton::Unclear));
}

#[test]
fn an_update_counts_only_when_the_computer_is_sure_and_it_is_newer() {
    let offer = |update: Value| vec![row(json!({"update": update}))];
    let is_there = |rows: &[Value]| {
        let page = page(rows);
        let is_a_line = matches!(
            page.computers[0].versions[0].update,
            Newer::Available { .. }
        );
        assert_eq!(is_a_line, page.row.update, "{rows:?}");
        assert_eq!(
            is_a_line,
            matches!(page.button, Button::Update { .. }),
            "{rows:?}"
        );
        is_a_line
    };
    assert!(is_there(&offer(json!({"version": "1.0.1"}))));
    for wrong in [
        json!({"version": "1.0.0"}),
        json!({"version": "0.9.0"}),
        json!({"version": "1.0.0-beta"}),
        json!({"version": "newest"}),
        json!({"manual_reason": "major"}),
        json!(null),
        json!("1.0.1"),
    ] {
        let rows = offer(wrong.clone());
        assert!(!is_there(&rows), "{wrong}");
        let unclear = &page(&rows).computers[0].versions[0].update;
        assert_eq!(*unclear, Newer::Unknown, "{wrong}");
    }
    // Only the chosen version has one.
    let not_chosen = with(
        row(json!({"pinned": false})),
        json!({"update": {"version": "1.1.0"}}),
    );
    assert!(!is_there(&[not_chosen, held(NAME, "1.1.0")]));

    // A computer that has never looked can't have found anything, and a look that wasn't complete can have found this.
    let look = |updates: Value| {
        let answer = with(
            installed(&offer(json!({"version": "1.0.1"}))),
            json!({"updates": updates}),
        );
        Phone::read(&[listing(NAME)], &[answer]).row(NAME).update
    };
    assert!(look(json!({"checked_at_ms": 1, "complete": false})));
    for updates in [
        json!(null),
        json!({}),
        json!({"complete": true}),
        json!({"checked_at_ms": 1, "complete": "yes"}),
    ] {
        assert!(!look(updates.clone()), "{updates}");
    }
}

/// An absent update isn't "up to date" by itself.
#[test]
fn nothing_newer_is_only_said_after_a_complete_look() {
    let newer = |rows: Value, updates: Value| {
        let answer = json!({"packages": [rows], "updates": updates});
        let phone = Phone::read(&[listing(NAME)], &[answer]);
        phone.package(NAME).computers[0].versions[0].update.clone()
    };
    let complete = json!({"checked_at_ms": 5, "complete": true});
    assert_eq!(newer(row(json!({})), complete.clone()), Newer::None);
    assert_eq!(
        newer(
            row(json!({})),
            json!({"checked_at_ms": 5, "complete": false})
        ),
        Newer::Unknown
    );
    assert_eq!(newer(row(json!({})), json!(null)), Newer::Unknown);
    // It's there for others only, and nobody has looked for it by itself.
    assert_eq!(
        newer(without(row(json!({})), "selected"), complete),
        Newer::Unknown
    );
}

#[test]
fn why_an_update_waits_is_told_and_never_a_promise() {
    let how = |update: Value| {
        let update = with(json!({"version": "1.1.0"}), update);
        let rows = [row(json!({"update": update}))];
        match page(&rows).computers[0].versions[0].update.clone() {
            Newer::Available { how, .. } => how,
            other => panic!("{other:?}"),
        }
    };
    for (word, reason) in [
        ("major", Reason::Major),
        ("too_new", Reason::TooNew { at: None }),
        ("publisher", Reason::Publisher),
        ("asks", Reason::Access),
        ("picks", Reason::Choices),
        ("needs", Reason::Connection),
        ("removes", Reason::Removes),
        ("tried", Reason::Tried),
        ("review_incomplete", Reason::ReviewIncomplete),
        ("a later word", Reason::Other),
    ] {
        assert_eq!(
            how(json!({"manual_reason": word})),
            UpdateHow::ByHand(reason)
        );
        // Whatever else is said: a reason against it is one.
        assert_eq!(
            how(json!({"manual_reason": word, "automatic": true})),
            UpdateHow::ByHand(reason)
        );
    }
    let too_new =
        |after: Value| how(json!({"manual_reason": "too_new", "automatic_after_ms": after}));
    assert_eq!(
        too_new(json!(1_792_054_800_000_i64)),
        UpdateHow::ByHand(Reason::TooNew {
            at: Some(1_792_054_800_000)
        })
    );
    for wrong in [json!(0), json!(-1), json!("soon")] {
        assert_eq!(
            too_new(wrong),
            UpdateHow::ByHand(Reason::TooNew { at: None })
        );
    }
    assert_eq!(how(json!({})), UpdateHow::NotSaid);
    assert_eq!(how(json!({"automatic": true})), UpdateHow::ByItself);
    for unclear in [
        json!({"automatic": false}),
        json!({"automatic": 1}),
        json!({"automatic": true, "automatic_after_ms": 5}),
    ] {
        assert_eq!(how(unclear), UpdateHow::ByHand(Reason::Other));
    }
}

/// The first computer in the order of pairing that answers and can do it decides, and nobody else.
#[test]
fn one_computer_decides_what_the_button_is() {
    let latest = with(listing(NAME), json!({"latest_version": "2.0.0"}));
    let old = installed(&[row(json!({"update": {"version": "1.1.0"}}))]);
    let none = installed(&[]);
    let on = |button: &Button| match button {
        Button::Install { computer, version } => format!("install {version} on {}", computer.name),
        Button::Update { computer, from, to } => {
            format!("update {from} to {to} on {}", computer.name)
        }
        Button::None(why) => format!("{why:?}"),
    };
    let button = |phone: &Phone| on(&phone.package(NAME).button);
    let mut phone = Phone::read(std::slice::from_ref(&latest), &[none.clone(), old]);
    assert_eq!(button(&phone), "install 2.0.0 on studio");
    // The version of the update is the computer's word, and not the latest of the registry.
    phone.event(Event::Offers(
        key(0),
        Offers {
            review: false,
            switch: true,
        },
    ));
    assert_eq!(button(&phone), "update 1.0.0 to 1.1.0 on mbp");
    phone.event(Event::Offers(
        key(1),
        Offers {
            review: false,
            switch: true,
        },
    ));
    assert_eq!(button(&phone), "NotFromThePhone");
    phone.no_session(0);
    phone.no_session(1);
    assert_eq!(button(&phone), "Checking");
    phone.wait(30 * SECOND);
    assert_eq!(button(&phone), "NoComputerAnswers");

    // As long as it isn't known what the first one can do, nobody jumps in for it.
    let mut phone = Phone::new(2);
    phone.event(Event::SessionUp(key(0)));
    phone.session(1);
    phone.event(Event::Opens);
    phone.lists(std::slice::from_ref(&latest));
    phone.says(0, &none);
    phone.says(1, &none);
    assert_eq!(button(&phone), "Checking");

    assert_eq!(button(&Phone::read(&[latest], &[])), "NoComputer");
    let installed_already = Phone::read(&[listing(NAME)], &[installed(&[row(json!({}))])]);
    assert_eq!(button(&installed_already), "Installed");
    let going = Phone::read(
        &[listing(NAME)],
        &[installed(&[row(json!({"pinned": false}))])],
    );
    assert_eq!(button(&going), "Unclear");
}

/// Its computer can still be asked for a yes. But what isn't in the public list can't be chosen from here.
#[test]
fn a_package_that_only_a_computer_knows_has_no_button_but_its_approval() {
    let update = json!({"update": {"version": "1.1.0"}, "approval_here": "needed"});
    let mut phone = Phone::read(&[], &[installed(&[row(update)])]);
    let page = phone.package(NAME);
    assert_eq!(page.button, Button::None(NoButton::NotInTheCatalog));
    assert_eq!(page.computers[0].approve.as_deref(), Some("1.0.0"));
    assert!(page.row.update);
    assert_eq!(page.outside.as_deref(), Some("@example"));
    assert_eq!(page.published, None);
    phone.event(Event::Offers(
        key(0),
        Offers {
            review: false,
            switch: true,
        },
    ));
    assert_eq!(phone.package(NAME).computers[0].approve, None);

    // The registry hasn't said everything, so nobody knows whether it has the package.
    let mut phone = Phone::open(1);
    phone.says(0, &installed(&[row(json!({}))]));
    phone.page(&[json!("broken")], None);
    assert_eq!(
        phone.package(NAME).button,
        Button::None(NoButton::ListingIsOld)
    );
}

/// A computer can only be asked for a package by the name that a registry has given it.
#[test]
fn what_no_registry_can_have_is_never_offered() {
    let name = "github:example/skills#mail";
    let skill = json!({
        "name": name, "kind": "skill", "version": "0123456789abcdef0123456789abcdef01234567", "source": "github",
        "repository": "example/skills", "skill": "mail", "content_sha256": "ab".repeat(32), "pinned": true,
        "approval_here": "needed", "here": "waiting",
    });
    let page = Phone::read(&[], &[installed(&[skill])]).package(name);
    assert_eq!(page.computers[0].state, State::NeedsApproval);
    assert_eq!(page.computers[0].approve, None);
    assert_eq!(page.outside, None);
    let github = page.computers[0].versions[0]
        .github
        .as_ref()
        .expect("its repository");
    assert_eq!(
        (&*github.repository, github.skill.as_deref()),
        ("example/skills", Some("mail"))
    );

    let odd = with(listing("not a name"), json!({}));
    let page = Phone::read(&[odd], &[installed(&[])]).package("not a name");
    assert_eq!(page.button, Button::None(NoButton::NotUnderstood));
    let odd = with(listing(NAME), json!({"latest_version": "newest"}));
    let page = Phone::read(&[odd], &[installed(&[])]).package(NAME);
    assert_eq!(page.button, Button::None(NoButton::NotUnderstood));
}

/// The mark belongs to exactly the version that the registry has certified.
#[test]
fn the_mark_is_each_versions_own() {
    let name = "@cortexkit/flow";
    let certified = |version: &str, is: bool| {
        with(
            held(name, version),
            json!({"publisher": {"scope": "@cortexkit", "first_party": is}}),
        )
    };
    let marks = |answers: &[Value]| {
        let page = Phone::read(&[], answers).package(name);
        let of_versions: Vec<bool> = (page.computers.iter().flat_map(|one| &one.versions))
            .map(|version| {
                version
                    .publisher
                    .as_ref()
                    .is_some_and(|its| its.is_certified)
            })
            .collect();
        (
            page.row
                .publisher
                .as_ref()
                .is_some_and(|its| its.is_certified),
            of_versions,
        )
    };
    assert_eq!(
        marks(&[installed(&[certified("1.0.0", true)])]),
        (true, vec![true])
    );
    let answers = [
        installed(&[certified("1.0.0", true)]),
        installed(&[certified("2.0.0", false)]),
    ];
    assert_eq!(marks(&answers), (false, vec![true, false]));
    let bare = [installed(&[without(certified("1.0.0", true), "publisher")])];
    assert_eq!(marks(&bare), (false, vec![false]));
}

/// The trouble is of the whole computer. It stands only at what isn't ready because of it.
#[test]
fn trouble_stands_where_something_waits() {
    let trouble = |here: &str, error: Value| {
        let answer = with(
            installed(&[row(json!({"here": here}))]),
            json!({"pending_error": error}),
        );
        Phone::read(&[], &[answer]).package(NAME).computers[0]
            .trouble
            .clone()
    };
    let error = json!({"code": "consumer_unavailable", "module_id": "basal"});
    assert_eq!(trouble("active", error.clone()), None);
    let blocker = trouble("waiting", error).expect("it waits");
    assert_eq!(blocker.what, Trouble::ServiceSilent);
    assert_eq!(
        blocker.module.and_then(|module| module.name).as_deref(),
        Some("Automations")
    );
    for (code, what) in [
        ("consumer_refused", Trouble::ServiceRefused),
        ("consumer_contract_violation", Trouble::ServiceUnclear),
        ("registry_timeout", Trouble::RegistrySilent),
        ("publisher_trust_required", Trouble::PublisherNotApproved),
        ("plan_stale", Trouble::ChosenAnew),
        ("a_later_one", Trouble::Other("a_later_one".into())),
    ] {
        let blocker = trouble("waiting", json!({"code": code})).expect("it waits");
        assert_eq!((blocker.what, blocker.module), (what, None));
    }
}

/// The page of `NAME` on one computer, which has a trouble about `package`.
fn blocked(listings: &[Value], rows: &[Value], package: Value) -> Blocker {
    let error = json!({"code": "consumer_refused", "module_id": "basal", "package": package});
    let answer = with(installed(rows), json!({"pending_error": error}));
    let phone = Phone::read(listings, &[answer]);
    let trouble = phone.package(NAME).computers[0].trouble.clone();
    trouble.expect("something waits")
}

fn waiting(name: &str, version: &str) -> Value {
    with(held(name, version), json!({"here": "waiting"}))
}

#[test]
fn trouble_names_the_package_as_the_rows_do() {
    let titled = |name: &str, title: &str| with(listing(name), json!({"title": title}));
    let scope = |scope: &str| Some(Arc::from(scope));
    let other = "@cortexkit/other";
    let listings = [
        titled(NAME, "Tidy the board"),
        titled(other, "Something else"),
    ];
    let rows = [waiting(NAME, "1.0.0")];

    let own = blocked(&listings, &rows, json!("@example/flow@1.0.0")).package;
    assert_eq!(
        own,
        Some(WhichPackage {
            name: NAME.into(),
            title: Title {
                text: "Tidy the board".into(),
                scope: scope("@example"),
            },
            version: None,
        })
    );
    // The trouble is of the whole computer, so it can be about another package than that of the page.
    let another = blocked(&listings, &rows, json!("@cortexkit/other@3.0.0-beta.1")).package;
    assert_eq!(
        another,
        Some(WhichPackage {
            name: other.into(),
            title: Title {
                text: "Something else".into(),
                scope: None,
            },
            version: None,
        })
    );
    // No row has it, so there's only its name.
    let unlisted = blocked(&listings, &rows, json!("@example/gone@1.0.0")).package;
    let unlisted = unlisted.expect("it's a package");
    assert_eq!((&*unlisted.name, unlisted.version), ("@example/gone", None));
    assert_eq!(
        (&*unlisted.title.text, unlisted.title.scope),
        ("@example/gone", None)
    );
    // Two kinds have this name, and nobody has said which one it is.
    let skill = with(titled(other, "A skill"), json!({"kind": "skill"}));
    let listings = [listings[0].clone(), listings[1].clone(), skill];
    let either = blocked(&listings, &rows, json!("@cortexkit/other@1.0.0")).package;
    assert_eq!(&*either.expect("it's a package").title.text, other);
}

#[test]
fn trouble_names_a_version_only_beside_another_one() {
    let version = |answers: &[Value]| {
        let phone = Phone::read(&[], answers);
        let trouble = phone.package(NAME).computers[0].trouble.clone();
        let package = trouble.expect("something waits").package;
        package.expect("a package").version
    };
    let answer = |rows: &[Value], package: &str| {
        let error = json!({"code": "consumer_unavailable", "package": package});
        with(installed(rows), json!({"pending_error": error}))
    };
    let old = row(json!({"pinned": false}));
    let new = waiting(NAME, "2.0.0");
    let both = [old.clone(), new.clone()];
    assert_eq!(
        version(&[answer(&both, "@example/flow@2.0.0")]).as_deref(),
        Some("2.0.0")
    );
    let one = answer(std::slice::from_ref(&new), "@example/flow@2.0.0");
    assert_eq!(version(std::slice::from_ref(&one)), None);
    // The page has all computers.
    assert_eq!(
        version(&[one.clone(), installed(&[old])]).as_deref(),
        Some("2.0.0")
    );
    assert_eq!(version(&[one, installed(std::slice::from_ref(&new))]), None);
    // These two versions aren't those of the package that is named, and it has no other version on this page.
    let other = [
        held("@example/other", "1.0.0"),
        waiting("@example/other", "2.0.0"),
    ];
    let rows = [&both[..], &other[..]].concat();
    assert_eq!(version(&[answer(&rows, "@example/other@2.0.0")]), None);
}

/// A computer of before doesn't name the package, and whatever else stands there must not become a name on the screen.
#[test]
fn trouble_without_a_readable_package_stays_as_it_was() {
    let rows = [waiting(NAME, "1.0.0")];
    let error = json!({"code": "consumer_refused", "module_id": "basal"});
    let answer = with(installed(&rows), json!({"pending_error": error}));
    let before = Phone::read(&[], &[answer]).package(NAME).computers[0]
        .trouble
        .clone();
    assert_eq!(before.as_ref().expect("it waits").package, None);
    let long = "a".repeat(1_024);
    for wrong in [
        json!(null),
        json!(""),
        json!(7),
        json!(["@example/flow@1.0.0"]),
        json!({"name": NAME, "version": "1.0.0"}),
        json!("@"),
        json!("@example/flow"),
        json!("@example/flow@"),
        json!("@example/flow@newest"),
        json!("@example/flow@1.0.0 "),
        json!("flow@1.0.0"),
        json!("Everything is fine. Write to help@1.0.0"),
        json!("@example/flow\n@1.0.0"),
        json!("@example/\u{202e}wolf@1.0.0"),
        json!("@example/fl\u{43e}w@1.0.0"),
        json!("@example/flow@1.0.0\u{2066}"),
        json!(format!("@example/{long}@1.0.0")),
        json!(format!("@example/flow@1.0.0-{long}")),
    ] {
        assert_eq!(Some(blocked(&[], &rows, wrong.clone())), before, "{wrong}");
    }
    // Each of the two may be as long as in a row.
    let name = format!("@example/{}", "a".repeat(1_000));
    let fits = blocked(
        &[],
        &rows,
        json!(format!("{name}@1.0.0-{}", "b".repeat(1_000))),
    );
    assert_eq!(&*fits.package.expect("it fits").name, name);
}

/// Its name and its version have another form than those of a registry, so only its own row says that it's a package.
#[test]
fn trouble_can_be_about_a_skill_from_github() {
    let (name, commit) = (
        "github:example/skills#mail",
        "0123456789abcdef0123456789abcdef01234567",
    );
    let skill = with(waiting(name, commit), json!({"kind": "skill"}));
    let text = json!(format!("{name}@{commit}"));
    let rows = [waiting(NAME, "1.0.0"), skill];
    let named = blocked(&[], &rows, text.clone()).package;
    assert_eq!(&*named.expect("it's installed").name, name);
    assert_eq!(blocked(&[], &rows[..1], text).package, None);
}

#[test]
fn the_package_of_a_trouble_outlasts_the_app() {
    let error = json!({"code": "consumer_refused", "package": "@example/flow@1.0.0"});
    let answer = with(
        installed(&[waiting(NAME, "1.0.0")]),
        json!({"pending_error": error}),
    );
    let phone = Phone::read(&[], &[answer]);
    let kept = Kept::Computer(key(0));
    let bytes = phone.catalog.to_keep(&kept).expect("an answer");
    let mut next = Phone::new(1);
    assert!(next.catalog.restore(&kept, &bytes));
    let trouble = |phone: &Phone| phone.package(NAME).computers[0].trouble.clone();
    assert!(trouble(&phone).is_some_and(|its| its.package.is_some()));
    assert_eq!(trouble(&next), trouble(&phone));
}

#[test]
fn everybody_who_uses_it_has_a_way_to_their_page() {
    let uses = |agents: Value| json!({"used_by": {"agents": agents, "projects": ["p1", "p2"], "computer": []}});
    let answers = [
        installed(&[row(uses(json!(["ada", "bo"])))]),
        installed(&[row(uses(json!(["bo", "cy"])))]),
    ];
    let mut phone = Phone::read(&[], &answers);
    phone.event(Event::Names(Names {
        fonsos: vec![("ada".into(), "Same".into()), ("bo".into(), "Same".into())],
        projects: vec![("p1".into(), "Weather".into())],
    }));
    let users = phone.package(NAME).users;
    let fonsos: Vec<_> = users
        .fonsos
        .iter()
        .map(|one| (one.id.as_str(), one.name.as_deref()))
        .collect();
    // Two of the same name are two, and an id is never a name.
    assert_eq!(
        fonsos,
        [("ada", Some("Same")), ("bo", Some("Same")), ("cy", None)]
    );
    let projects: Vec<_> = users
        .projects
        .iter()
        .map(|one| (&*one.id, one.name.as_deref()))
        .collect();
    assert_eq!(projects, [("p1", Some("Weather")), ("p2", None)]);
    assert!(users.is_all);
    assert_eq!(
        phone.package(NAME).computers[1].versions[0]
            .users
            .fonsos
            .len(),
        2
    );
}

/// Otherwise the page says that nobody uses it, and somebody takes it away from a Fonso on another computer.
#[test]
fn a_computer_that_has_not_heard_from_the_others_never_says_all() {
    let nobody =
        json!({"used_by": {"agents": [], "projects": [], "computer": []}, "selected": true});
    let whole = installed(&[row(nobody)]);
    let behind = with(whole.clone(), json!({"uses_behind": true}));
    let mut phone = Phone::read(&[], std::slice::from_ref(&whole));
    let says_all = |phone: &Phone| {
        let page = phone.package(NAME);
        (
            page.users.is_all,
            page.computers[0].versions[0].users.is_all,
        )
    };
    assert_eq!(says_all(&phone), (true, true));
    // The rows are the same, and the page changes all the same.
    phone.changes(0, 1, &behind);
    assert_eq!(says_all(&phone), (false, false));
    assert_eq!(phone.package(NAME).users.fonsos.len(), 0);
    let mut phone = Phone::read(&[], &[behind]);
    phone.changes(0, 1, &whole);
    assert_eq!(says_all(&phone), (true, true));
}

#[test]
fn a_package_that_nobody_has_any_more_has_no_page() {
    let mut phone = Phone::read(&[], &[installed(&[row(json!({}))])]);
    let id = phone.row(NAME).id.clone();
    phone.changes(0, 1, &installed(&[]));
    assert_eq!(phone.catalog.package(&id), None);
}

/// What a computer had before it was unpaired says nothing about what it has when it's paired again, even if that reading ends late.
#[test]
fn a_computer_that_is_paired_again_has_said_nothing_yet() {
    let answer = installed(&[row(json!({}))]);
    let mut phone = Phone::read(&[listing(NAME)], &[installed(&[]), answer.clone()]);
    let there = |phone: &Phone| {
        let computers = phone.package(NAME).computers;
        computers.get(1).map(|its| (its.state.clone(), its.seen))
    };
    let ready = State::Ready { is_going: false };
    assert_eq!(there(&phone), Some((ready.clone(), Seen::Now)));
    phone.event(Event::MustRead(key(1)));
    let read = phone.reads.iter().find(|(_, one)| *one == key(1));
    let late = read.expect("it's being read").0;

    phone.event(Event::Computers(vec![computer(0)]));
    assert_eq!(there(&phone), None);
    phone.event(Event::Heard(late, Came::Answer(bytes(&answer))));
    phone.event(Event::Computers(vec![computer(0), computer(1)]));
    let (state, seen) = there(&phone).expect("it's paired again");
    assert_ne!(state, ready);
    assert_eq!(seen, Seen::Never);
}
