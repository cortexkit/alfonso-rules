//! The lists to choose from: what stands in them, in which order, and what is marked.

use crate::support::*;

/// A page whose computer has these kinds and packages.
fn page(kind: Option<&str>, chosen: Option<&str>, kinds: &Value, packages: &Value) -> Page {
    let mut page = Project::new(PROJECT, "studio");
    page.set_offers(ALL);
    let pack = match chosen {
        None => json!({"project_id": PROJECT, "state": "unset"}),
        Some(name) => {
            json!({"project_id": PROJECT, "state": "set", "pack": {"name": name, "version": "1"}})
        }
    };
    for ask in page.read().asks {
        let answer = match ask.operation {
            "enumerate" => continue,
            "project.kinds" => json!({ "kinds": kinds }),
            "catalog.installed" => json!({ "packages": packages }),
            "project.get_domain" => json!({"project_id": PROJECT, "domain": kind}),
            _ => pack.clone(),
        };
        assert_eq!(hears(&mut page, ask.id, &Ok(answer)).unexpected, None);
    }
    page.page()
}

fn lines(choices: Option<Vec<Choice>>) -> Vec<String> {
    let line = |choice: Choice| {
        let mark = if choice.is_current { "* " } else { "" };
        let text = match choice.subject {
            Subject::Kind(None) => "no kind".into(),
            Subject::Kind(Some(kind)) => kind.title.unwrap_or(kind.id).to_string(),
            Subject::DefaultPack => "the default".into(),
            Subject::Pack(pack) => format!("{} {}", pack.id.name, pack.id.version),
        };
        format!("{mark}{text}")
    };
    choices.unwrap_or_default().into_iter().map(line).collect()
}

fn serving(name: &str, kinds: &[&str]) -> Value {
    installed(name, "1", &json!(kinds))
}

#[test]
fn the_kinds_stand_as_the_computer_orders_them_with_no_kind_at_the_end() {
    let kinds = json!([
        {"domain": SKY}, {"domain": MAPS, "title": "Maps"}, {"domain": SKY, "title": "The sky"}, {"title": "nothing"},
    ]);
    let list = |kind| lines(page(kind, None, &kinds, &json!([])).kinds);
    assert_eq!(list(Some(MAPS)), ["The sky", "* Maps", "no kind"]);
    assert_eq!(list(None), ["The sky", "Maps", "* no kind"]);
    // A kind that isn't in the list any more is on the page, and nothing in the list is marked for it.
    assert_eq!(list(Some(SEA)), ["The sky", "Maps", "no kind"]);
    let none = page(Some(SEA), None, &json!([]), &json!([]));
    assert_eq!(none.kinds, None);
}

#[test]
fn the_packs_begin_with_the_one_in_use_and_go_on_by_name() {
    let kinds = json!([{"domain": MAPS, "default_pack": {"name": "@example/m"}}]);
    let packages = json!([
        serving("@example/z", &[MAPS, SEA]),
        serving("@example/m", &[]),
        serving("@example/a", &[MAPS]),
        serving("@example/other", &[SEA]),
        serving("@example/Z", &[MAPS]),
    ]);
    let list = |kind, chosen| lines(page(kind, chosen, &kinds, &packages).packs);
    assert_eq!(
        list(Some(MAPS), None),
        [
            "* the default",
            "@example/Z 1",
            "@example/a 1",
            "@example/m 1",
            "@example/z 1"
        ]
    );
    assert_eq!(
        list(Some(MAPS), Some("@example/a")),
        [
            "* @example/a 1",
            "the default",
            "@example/Z 1",
            "@example/m 1",
            "@example/z 1"
        ]
    );
    // Without a kind nobody knows which pack fits. The way back to the default stays.
    assert_eq!(
        list(None, Some("@example/a")),
        ["* @example/a 1", "the default"]
    );
    assert_eq!(list(None, None), [""; 0]);
}

/// Everything that makes a pack no choice, one at a time.
#[test]
fn only_a_pack_that_surely_fits_is_offered() {
    let good = serving("@example/good", &[MAPS]);
    let fits = |change: &dyn Fn(&mut Value)| {
        let mut row = good.clone();
        change(&mut row);
        let packages = json!([row]);
        let list = lines(page(Some(MAPS), None, &json!([]), &packages).packs);
        list.iter().any(|line| line == "@example/good 1")
    };
    assert!(fits(&|_| {}));
    assert!(!fits(&|row| row["kind"] = "persona".into()));
    assert!(!fits(&|row| row["pinned"] = false.into()));
    assert!(!fits(&|row| row["pinned"] = 1.into()));
    assert!(!fits(&|row| row["memory_profile"] = Value::Null));
    assert!(!fits(&|row| row["memory_profile"]["role"] = "agent".into()));
    assert!(!fits(&|row| row["memory_profile"]["role"] = "base".into()));
    assert!(!fits(
        &|row| row["memory_profile"]["serves"] = json!([MAPS, false])
    ));
    assert!(!fits(
        &|row| row["memory_profile"]["serves"] = json!([MAPS, " "])
    ));
    assert!(!fits(
        &|row| row["memory_profile"]["serves"] = json!(["@example/map"])
    ));

    // Of two pinned versions nobody knows which one would be used.
    let two = |other: Value| {
        let packages = json!([good, other]);
        lines(page(Some(MAPS), None, &json!([]), &packages).packs)
    };
    let mut newer = installed("@example/good", "2", &json!([MAPS]));
    assert!(two(newer.clone()).is_empty());
    newer["pinned"] = false.into();
    assert_eq!(two(newer), ["* the default", "@example/good 1"]);
}

/// A row that can't be read may be another version of a pack in the list. So none is offered then.
#[test]
fn a_list_with_holes_in_it_offers_no_pack() {
    let good = serving("@example/good", &[MAPS]);
    let twice = json!({"kind": "persona", "name": "@example/p", "version": "1"});
    for holes in [
        json!([good, {"kind": "persona", "name": "@example/p"}]),
        json!([good, twice, twice]),
        json!([good, 7]),
        json!([good, good]),
    ] {
        let page = page(Some(MAPS), Some("@example/own"), &json!([]), &holes);
        assert_eq!(
            lines(page.packs),
            ["* @example/own 1", "the default"],
            "{holes}"
        );
    }
}

/// Two rows about the same kind name two defaults, perhaps, and then neither counts.
#[test]
fn only_the_one_row_of_a_kind_names_its_default() {
    let row = json!({"domain": MAPS, "default_pack": {"name": "@example/good"}});
    let packages = json!([serving("@example/good", &[])]);
    let list = |kinds: Value| lines(page(Some(MAPS), None, &kinds, &packages).packs);
    assert_eq!(list(json!([row])), ["* the default", "@example/good 1"]);
    assert!(list(json!([row, row])).is_empty());
    assert!(list(json!([{"domain": MAPS, "default_pack": {"name": 7}}])).is_empty());
    assert!(list(json!([{"domain": SEA, "default_pack": {"name": "@example/good"}}])).is_empty());
}

/// Anybody can call a package anything. So a title never stands alone, unless it's our own.
#[test]
fn a_title_and_a_mark_belong_to_exactly_one_version() {
    let mut own = installed("@cortexkit/memory-swe", "2", &json!([MAPS]));
    own["title"] = "Software engineering".into();
    own["publisher"]["first_party"] = true.into();
    let mut theirs = installed("@example/swe", "1", &json!([MAPS]));
    theirs["title"] = "Software\u{202e} engineering".into();
    let packages = json!([own, theirs]);
    let page = page(
        Some(MAPS),
        Some("@cortexkit/memory-swe"),
        &json!([]),
        &packages,
    );
    // Version 1 is chosen, and only version 2 is in the list.
    let Fact::Is {
        value: PackNow::Chosen { pack, .. },
    } = &page.pack
    else {
        panic!("it's chosen");
    };
    assert_eq!(
        (&pack.title, &pack.publisher, pack.mark),
        (&None, &None, Mark::NotKnown)
    );
    let packs = page.packs.expect("there's another one");
    let Subject::Pack(theirs) = &packs[2].subject else {
        panic!("the other pack");
    };
    assert_eq!(theirs.title.as_deref(), Some("Software  engineering"));
    assert_eq!(theirs.publisher.as_deref(), Some("@example"));
    assert_eq!(theirs.mark, Mark::NotCertified);
}
