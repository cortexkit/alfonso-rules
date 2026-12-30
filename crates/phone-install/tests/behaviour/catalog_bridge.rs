use phone_catalog::{
    Body, Came, Catalog, Computer, ComputerKey, Event as Read, Fetched, Now, Offers, Order,
    Package, PackageId,
};
use phone_install::catalog::{approvals_of, installed_on, review_of};
use phone_install::{Asked, Event, Here, InstalledPackage, PackageKind, What};

use crate::support::*;

const NAME: &str = "@example/mail";
const TITLE: &str = "Mail from the registry";
const NOW: Now = Now {
    steady: 0,
    real: 1_800_000_000_000,
};

fn key(name: &str) -> ComputerKey {
    ComputerKey::from(name.to_owned())
}

fn body(value: Value) -> Body {
    Body(value.to_string().into_bytes())
}

fn flow(version: &str, pinned: bool) -> Value {
    json!({"kind": "flow", "name": NAME, "version": version, "pinned": pinned, "selected": pinned, "here": "active"})
}

fn catalog(readings: &[(&str, Option<Vec<Value>>)]) -> Catalog {
    let mut catalog = Catalog::default();
    catalog.handle(
        Read::Computers(
            readings
                .iter()
                .map(|(name, _)| Computer {
                    key: key(name),
                    name: "same display name".into(),
                    machine: None,
                    modules: Default::default(),
                })
                .collect(),
        ),
        NOW,
    );
    for (name, _) in readings {
        catalog.handle(Read::SessionUp(key(name)), NOW);
        catalog.handle(
            Read::Offers(
                key(name),
                Offers {
                    review: true,
                    switch: false,
                },
            ),
            NOW,
        );
    }
    let orders = catalog.handle(Read::Opens, NOW);
    for order in orders {
        match order {
            Order::Fetch { fetch, .. } => {
                catalog.handle(Read::Fetched(fetch, Fetched::Answer(200, body(json!({
                    "schema": "ck-catalog-browse/v1",
                    "packages": [
                        {"kind": "flow", "name": NAME, "title": TITLE, "latest_version": "9.0.0"},
                        {"kind": "skill", "name": NAME, "title": "Same name, different kind", "latest_version": "5.0.0"}
                    ]
                })))), NOW);
            }
            Order::Read { ask, computer, .. } => {
                let (_, rows) = readings
                    .iter()
                    .find(|(name, _)| computer.as_str() == *name)
                    .unwrap();
                if let Some(rows) = rows {
                    let installed = body(
                        json!({"packages": rows, "updates": {"complete": true, "checked_at_ms": 1}}),
                    );
                    catalog.handle(Read::Heard(ask, Came::Answer(installed)), NOW);
                }
            }
            _ => {}
        }
    }
    catalog
}

fn package(catalog: &Catalog) -> Package {
    catalog
        .package(&PackageId {
            kind: "flow".into(),
            name: NAME.into(),
        })
        .expect("registry flow")
}

fn expected(computer: &str, what: What, version: &str) -> Asked {
    Asked {
        computer: computer.to_owned(),
        what,
        kind: PackageKind::Flow,
        name: NAME.to_owned(),
        version: version.to_owned(),
        content: None,
        title: Some(TITLE.to_owned()),
    }
}

#[test]
fn installed_versions_and_their_selected_states_are_from_the_exact_pair_and_kind() {
    let old = flow("1.0.0", false);
    let mut new = flow("2.0.0", true);
    new["here"] = json!("waiting");
    new["waiting_for"] = json!(["basal", "plexus"]);
    let mut namesake = flow("5.0.0", true);
    namesake["kind"] = json!("skill");
    let mut catalog = catalog(&[
        (STUDIO, Some(vec![old, namesake.clone(), new])),
        (ATTIC, Some(vec![namesake])),
        ("third-pair", None),
    ]);
    let page = package(&catalog);
    let mut versions = installed_on(&page, &key(STUDIO)).expect("the current studio read");
    versions.sort_by(|left, right| left.version.cmp(&right.version));
    assert_eq!(
        versions,
        [
            InstalledPackage {
                kind: PackageKind::Flow,
                name: NAME.to_owned(),
                version: "1.0.0".to_owned(),
                is_selected: false,
                state: Here::Ready
            },
            InstalledPackage {
                kind: PackageKind::Flow,
                name: NAME.to_owned(),
                version: "2.0.0".to_owned(),
                is_selected: true,
                state: Here::Waiting {
                    modules: vec!["basal".to_owned(), "plexus".to_owned()]
                }
            },
        ]
    );
    assert_eq!(
        installed_on(&page, &key(ATTIC)),
        Some(vec![]),
        "current answer with only a different kind"
    );
    assert_eq!(
        installed_on(&page, &key("third-pair")),
        None,
        "no answer yet"
    );
    assert_eq!(installed_on(&page, &key("unpaired")), None);
    catalog.handle(Read::SessionDown(key(STUDIO)), NOW);
    let page = package(&catalog);
    assert_eq!(
        installed_on(&page, &key(STUDIO)),
        None,
        "old versions are not current evidence"
    );
    assert_eq!(installed_on(&page, &key(ATTIC)), Some(vec![]));
}

#[test]
fn catalog_add_and_update_keep_the_offered_pair_and_release_in_the_install_request() {
    let current = catalog(&[(STUDIO, Some(vec![])), (ATTIC, Some(vec![]))]);
    assert_eq!(
        review_of(&package(&current)),
        Some(expected(STUDIO, What::Add, "9.0.0"))
    );

    let mut old = flow("1.2.0", true);
    old["update"] = json!({"version": "1.2.1"});
    let mut other = flow("2.0.0", true);
    other["update"] = json!({"version": "2.0.1"});
    let mut current = catalog(&[(STUDIO, Some(vec![old])), (ATTIC, Some(vec![other]))]);
    let captured = review_of(&package(&current)).expect("the first update offer");
    assert_eq!(
        captured,
        expected(
            STUDIO,
            What::Update {
                from: Some("1.2.0".to_owned())
            },
            "1.2.1"
        )
    );
    current.handle(Read::SessionDown(key(STUDIO)), NOW);
    let replacement = review_of(&package(&current)).expect("the other pairing's independent offer");
    assert_eq!(
        replacement,
        expected(
            ATTIC,
            What::Update {
                from: Some("2.0.0".to_owned())
            },
            "2.0.1"
        )
    );

    let mut install = Phone::new();
    install.event(Event::Open(captured.clone()));
    assert_eq!(install.page().asked, captured);
    let (_, args) = install.ask("catalog.review_prepare");
    assert_eq!(install.asks()[0].1.computer, STUDIO);
    assert_eq!(
        args["change"],
        json!({"update": {"name": NAME, "version": "1.2.1"}})
    );
    assert!(install.is_quiet());
}

#[test]
fn local_approvals_keep_each_waiting_pair_and_only_its_selected_release() {
    let marked = |version, pinned| {
        let mut row = flow(version, pinned);
        row["here"] = json!("waiting");
        row["approval_here"] = json!("needed");
        row
    };
    let mut namesake = marked("5.0.0", true);
    namesake["kind"] = json!("skill");
    let mut catalog = catalog(&[
        (
            STUDIO,
            Some(vec![marked("1.0.0", false), marked("2.0.0", true)]),
        ),
        (ATTIC, Some(vec![marked("3.0.0", true)])),
        ("third-pair", Some(vec![namesake, flow("4.0.0", true)])),
    ]);
    let page = package(&catalog);
    assert_eq!(review_of(&page), None);
    let approvals = approvals_of(&page);
    assert_eq!(
        approvals,
        [
            (key(STUDIO), expected(STUDIO, What::ApproveHere, "2.0.0")),
            (key(ATTIC), expected(ATTIC, What::ApproveHere, "3.0.0"))
        ]
    );
    let selected = installed_on(&page, &key(STUDIO))
        .unwrap()
        .into_iter()
        .find(|one| one.is_selected)
        .unwrap();
    assert_eq!(
        (selected.version.as_str(), selected.state),
        ("2.0.0", Here::NeedsApproval)
    );
    catalog.handle(Read::SessionDown(key(STUDIO)), NOW);
    assert_eq!(
        approvals_of(&package(&catalog)),
        [(key(ATTIC), expected(ATTIC, What::ApproveHere, "3.0.0"))]
    );

    let mut install = Phone::new();
    install.event(Event::Open(approvals[0].1.clone()));
    let (_, args) = install.ask("catalog.review_prepare");
    assert_eq!(install.asks()[0].1.computer, STUDIO);
    assert_eq!(
        args["change"],
        json!({"approve_here": {"name": NAME, "version": "2.0.0"}})
    );
}

#[test]
fn an_unreadable_current_package_row_is_not_evidence_of_absence() {
    let mut unreadable = flow("2.0.0", true);
    unreadable["version"] = json!(false);
    let current = catalog(&[(STUDIO, Some(vec![unreadable])), (ATTIC, Some(vec![]))]);
    let page = package(&current);
    assert_eq!(page.computers[0].computer.key, key(STUDIO));
    assert_eq!(page.computers[0].state, phone_catalog::State::Unknown);
    assert_eq!(page.computers[1].computer.key, key(ATTIC));
    assert_eq!(page.computers[1].state, phone_catalog::State::NotInstalled);
    assert_eq!(installed_on(&page, &key(ATTIC)), Some(vec![]));
    assert_eq!(
        installed_on(&page, &key(STUDIO)),
        None,
        "an unreadable flow is not a known-empty list"
    );
}
