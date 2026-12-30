use crate::support::*;

const NAME: &str = "@example/mail";

#[test]
fn malformed_optional_public_metadata_keeps_the_exact_package() {
    let rows = [
        json!({"kind": "flow", "name": NAME, "latest_version": "2.0.0"}),
        json!({"kind": "plugin", "name": NAME, "latest_version": "4.0.0", "icon": {"sha256": "not a digest"},
            "title": ["not a title"], "summary": false, "published_at": 1,
            "plugin": {"reads": "many", "writes": 2, "future": {"whatever": true}}}),
        json!({"kind": "plugin", "name": "@example/Mail", "latest_version": "1.0.0", "title": "Other mail",
            "icon": {"sha256": "ab".repeat(32)}, "plugin": {"reads": 3}}),
    ];
    let phone = Phone::read(&rows, &[]);
    let list = phone.list();
    assert_eq!(list.rows.len(), 3);
    for (kind, name, version) in [
        ("flow", NAME, "2.0.0"),
        ("plugin", NAME, "4.0.0"),
        ("plugin", "@example/Mail", "1.0.0"),
    ] {
        let package = id(kind, name);
        let page = phone.catalog.package(&package).expect("exact row survives");
        assert_eq!(page.row.id, package);
        assert_eq!(page.published.unwrap().version.as_ref(), version);
    }
    let bad = phone.catalog.package(&id("plugin", NAME)).unwrap();
    assert_eq!(bad.row.title.text.as_ref(), NAME);
    assert_eq!(bad.row.picture, None);
    assert_eq!(bad.row.summary, None);
    let published = bad.published.unwrap();
    assert_eq!(
        (published.at, published.reads, published.changes),
        (None, None, Some(2))
    );
    let other = phone
        .catalog
        .package(&id("plugin", "@example/Mail"))
        .unwrap();
    assert_eq!(other.row.title.text.as_ref(), "Other mail");
    assert_eq!(other.row.picture.as_deref(), Some("ab".repeat(32).as_str()));
}

#[test]
fn installed_memory_titles_and_manifests_do_not_cross_versions_or_computers() {
    let base = |version| with(held(NAME, version), json!({"kind": "memory-profile"}));
    let old = with(
        base("1.0.0"),
        json!({"title": "Old mail", "pinned": false, "selected": false,
        "memory_profile": {"role": "project", "serves": ["mail"], "summary": "Old notes"}}),
    );
    let latest = with(
        base("2.0.0"),
        json!({"title": "New mail", "here": "waiting",
        "memory_profile": {"role": "project", "serves": [2]}}),
    );
    let other = with(base("2.0.0"), json!({"title": false}));
    let phone = Phone::read(&[], &[installed(&[old, latest]), installed(&[other])]);
    let page = phone.catalog.package(&id("memory-profile", NAME)).unwrap();
    assert_eq!(page.row.title.text.as_ref(), NAME);
    let at = |version: &str| {
        page.computers[0]
            .versions
            .iter()
            .find(|row| row.version.as_ref() == version)
            .unwrap()
    };
    let old = at("1.0.0");
    assert_eq!(old.title.as_ref().unwrap().text.as_ref(), "Old mail");
    let manifest = old.memory.as_ref().unwrap();
    assert_eq!(manifest.role.as_deref(), Some("project"));
    assert_eq!(manifest.serves.as_deref(), Some(["mail".into()].as_slice()));
    assert_eq!(manifest.summary.as_deref(), Some("Old notes"));
    assert_eq!(old.is_chosen, Some(false));
    assert!(matches!(old.state, State::Ready { .. }));
    let latest = at("2.0.0");
    assert_eq!(latest.title.as_ref().unwrap().text.as_ref(), "New mail");
    assert_eq!(latest.memory.as_ref().unwrap().serves, None);
    assert_eq!(latest.is_chosen, Some(true));
    assert!(matches!(latest.state, State::NotReady { .. }));
    let other = &page.computers[1].versions[0];
    assert_eq!(other.version.as_ref(), "2.0.0");
    assert_eq!(other.title, None);
    assert_eq!(other.memory, None);
    assert_eq!(other.state, State::Ready { is_going: false });
}
