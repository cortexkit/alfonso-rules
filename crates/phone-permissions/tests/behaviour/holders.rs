//! The first level: who has something, and in which order.

use crate::support::*;

#[test]
fn the_holders_stand_in_the_order_of_the_design() {
    let both = json!({"kind": "agent", "agent_id": "ada", "workers": true});
    let any = with(
        held_by("r", json!({"kind": "any"})),
        json!({"module": "plexus", "scope": "action_rule"}),
    );
    let rows = [
        held_by("a", json!({"kind": "tomorrow"})),
        held_by("b", json!({"kind": "operator"})),
        held_by("c", json!({"kind": "flow", "flow_id": "f"})),
        held_by("d", json!({"kind": "enrolled", "name": "opencode"})),
        held_by(
            "e",
            json!({"kind": "module", "module_id": "broca", "label": "Model Runner"}),
        ),
        held_by(
            "f",
            json!({"kind": "project", "project_root": "/work/zebra"}),
        ),
        held_by(
            "g",
            json!({"kind": "project", "project_root": "/work/x", "label": "Apple tree"}),
        ),
        with(
            row("h"),
            json!({"agent_id": "nobody-knows", "holder": {"kind": "agent"}}),
        ),
        with(
            row("i"),
            json!({"agent_id": "bo", "holder": {"kind": "agent", "agent_id": "bo"}}),
        ),
        with(row("j"), json!({"holder": both})),
        row("k"),
    ];
    let mut all = paired(1);
    hears(
        &mut all,
        0,
        &answer("v", &[module("plexus", &[any]), module("vault", &rows)]),
        NOW,
    );
    let holders = all.page().holders;
    let order: Vec<(HolderKey, Option<&str>)> = holders
        .iter()
        .map(|one| (one.key.clone(), one.name.as_deref()))
        .collect();
    assert_eq!(
        order,
        [
            (HolderKey::Fonso("ada".into()), Some("Ada")),
            (HolderKey::FonsoAndWorkers("ada".into()), Some("Ada")),
            (HolderKey::Fonso("bo".into()), Some("Bo")),
            // An id is never a name.
            (HolderKey::Fonso("nobody-knows".into()), None),
            (HolderKey::AnyFonso, None),
            (HolderKey::Project("/work/x".into()), Some("Apple tree")),
            (HolderKey::Project("/work/zebra".into()), Some("zebra")),
            (HolderKey::Modules, None),
            (HolderKey::Programs, None),
            (HolderKey::Flows, None),
            (HolderKey::Yours, None),
            (HolderKey::Others, None),
        ]
    );
    assert!(holders.iter().all(|holder| holder.count == 1));
    let held_by = |key: HolderKey| all.holder(&key, NOW).rows[0].held_by.clone().unwrap();
    assert_eq!(held_by(HolderKey::Modules).as_str(), "Model Runner");
    assert_eq!(held_by(HolderKey::Programs).as_str(), "opencode");
}

#[test]
fn only_the_operator_is_the_person() {
    for kind in ["any", "Operator", "paired", "federated", "operator "] {
        let all = one_with(&[held_by("a", json!({"kind": kind}))]);
        assert_eq!(only(&all).holder, HolderKey::Others, "{kind}");
    }
    for broken in [
        json!({"kind": "module"}),
        json!({"kind": "enrolled", "name": ""}),
        json!({"kind": "project", "project_root": "work"}),
        json!({"kind": "agent"}),
        json!({"kind": "worker"}),
    ] {
        assert_eq!(
            only(&one_with(&[held_by("a", broken.clone())])).holder,
            HolderKey::Others,
            "{broken}"
        );
    }
    let of_two = with(row("a"), json!({"agent_id": "bo"}));
    assert_eq!(only(&one_with(&[of_two])).holder, HolderKey::Others);
}

#[test]
fn a_worker_stands_under_its_fonso_with_a_mark() {
    let worker = with(
        row("b"),
        json!({"holder": {"kind": "worker", "agent_id": "ada", "scope_ref": "s"}}),
    );
    let all = one_with(&[row("a"), worker]);
    let page = all.page();
    assert_eq!((page.holders.len(), page.holders[0].count), (1, 2));
    let rows = all.holder(&page.holders[0].key, NOW).rows;
    assert_eq!(
        rows.iter()
            .map(|row| row.through_worker)
            .collect::<Vec<_>>(),
        [false, true]
    );
}

#[test]
fn a_name_from_the_phone_goes_before_that_of_the_computer() {
    let named = |label: &str| {
        let holder = json!({"kind": "agent", "agent_id": "ada", "label": label});
        with(row("a"), json!({"holder": holder}))
    };
    let mut all = one_with(&[named("Ada of old")]);
    assert_eq!(all.page().holders[0].name.as_deref(), Some("Ada"));
    all.set_fonsos(Vec::new());
    assert_eq!(all.page().holders[0].name.as_deref(), Some("Ada of old"));
    // It's there for a Fonso without any permission, too: the page of an approval leads there.
    all.set_fonsos(vec![fonso("bo", "Bo", 0)]);
    let bo = all.holder(&HolderKey::Fonso("bo".into()), NOW);
    assert_eq!(
        (bo.holder.name.as_deref(), bo.holder.count, bo.rows.len()),
        (Some("Bo"), 0, 0)
    );
}

#[test]
fn the_broad_ones_come_first_and_then_the_names_without_capitals_and_accents() {
    let named = |id: &str, name: &str| with(row(id), json!({"subject_label": name}));
    let broad = with(named("4", "Whole computer"), json!({"group": "danger"}));
    let all = one_with(&[
        named("1", "zoo"),
        named("2", "Érable"),
        named("3", "elm"),
        broad,
        named("5", "Fir"),
    ]);
    assert_eq!(
        subjects(&all),
        ["Whole computer", "elm", "Érable", "Fir", "zoo"]
    );
}

#[test]
fn what_only_waits_for_other_computers_does_not_count() {
    let kept = with(
        shared("a", &["applied", "queued"]),
        json!({"revoke": {"scope": "this_computer"}}),
    );
    let all = one_with(&[kept, row("b"), with(row("c"), json!({"effect": "deny"}))]);
    let page = all.page();
    assert_eq!(page.holders[0].count, 2);
    assert_eq!(all.holder(&page.holders[0].key, NOW).rows.len(), 3);
}

#[test]
fn one_project_folder_on_two_computers_is_one_holder() {
    let project = held_by("a", json!({"kind": "project", "project_root": "/work/app"}));
    let mut all = paired(2);
    hears(
        &mut all,
        0,
        &vault("v", std::slice::from_ref(&project)),
        NOW,
    );
    hears(&mut all, 1, &vault("v", &[project]), NOW);
    let page = all.page();
    assert_eq!((page.holders.len(), page.holders[0].count), (1, 2));
    let rows = all.holder(&page.holders[0].key, NOW).rows;
    let on: Vec<&str> = rows
        .iter()
        .map(|row| &*row.places[0].computer.name)
        .collect();
    assert_eq!(on, ["mbp", "studio"]);
}

#[test]
fn what_a_fonso_has_left_behind_says_where_it_is_now() {
    let mut all = paired(2);
    hears(
        &mut all,
        0,
        &vault("v", &[row("a"), shared("b", &["applied"])]),
        NOW,
    );
    all.set_fonsos(vec![fonso("ada", "Ada", 1)]);
    let now_on: Vec<Option<String>> = all_rows(&all)
        .iter()
        .map(|row| {
            row.fonso_is_on
                .as_ref()
                .map(|computer| computer.name.to_string())
        })
        .collect();
    assert_eq!(
        now_on,
        [Some("mbp".to_owned()), None],
        "a shared one isn't left behind anywhere"
    );
    all.set_fonsos(vec![Fonso {
        on: None,
        ..fonso("ada", "Ada", 0)
    }]);
    assert_eq!(all_rows(&all)[0].fonso_is_on, None);
}

#[test]
fn two_computers_of_one_name_get_a_mark() {
    let mut all = Permissions::new();
    let named = |key: &str, name: &str| Computer {
        key: key.into(),
        name: name.into(),
        ..computer(0)
    };
    all.set_computers(vec![
        named("abcd1x", "mac"),
        named("abcd2x", "mac"),
        named("ffff", "other"),
    ]);
    let notes = all.page().notes;
    let marks: Vec<Option<&str>> = notes
        .iter()
        .map(|note| match note {
            Note::NotYetRead { computer, .. } => computer.mark.as_deref(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(marks, [Some("abcd1"), Some("abcd2"), None]);
}

fn installed(id: &str, name: &str) -> Value {
    let holder = json!({"kind": "installed_module", "module_id": id, "label": name});
    held_by(&format!("{id} {name}"), holder)
}

#[test]
fn a_module_that_the_person_has_installed_is_a_holder_of_its_own() {
    let own = held_by(
        "b",
        json!({"kind": "module", "module_id": "zebra", "label": "Zebra"}),
    );
    let program = held_by("c", json!({"kind": "enrolled", "name": "opencode"}));
    let nameless = held_by(
        "d",
        json!({"kind": "installed_module", "module_id": "key-guard"}),
    );
    let all = one_with(&[
        program,
        installed("zebra", "Zebra"),
        nameless,
        installed("key-guard", "Key Guard"),
        // This one only repeats its id.
        installed("mint", "mint"),
        own,
    ]);
    let page = all.page();
    let shown: Vec<_> = (page.holders.iter())
        .map(|one| (one.key.clone(), one.name.as_deref(), one.count))
        .collect();
    let module = |id: &str| HolderKey::Installed(id.into());
    assert_eq!(
        shown,
        [
            (HolderKey::Modules, None, 1),
            (module("key-guard"), Some("Key Guard"), 2),
            (module("mint"), None, 1),
            (module("zebra"), Some("Zebra"), 1),
            (HolderKey::Programs, None, 1),
        ]
    );
    let row = all.holder(&module("key-guard"), NOW).rows.remove(0);
    assert_eq!((row.held_by, row.offer), (None, Offer::Revoke));
    // Its id is all that is left of it.
    let gone = all.holder(&module("was-here"), NOW).holder;
    assert_eq!((gone.name, gone.count), (None, 0));
}

/// The name is only what the module says about itself. When it doesn't always say the same, the page has none.
#[test]
fn one_module_with_two_names_has_none() {
    let key_of = HolderKey::Installed("key-guard".into());
    let mut all = paired(2);
    hears(
        &mut all,
        0,
        &vault("v", &[installed("key-guard", "Key Guard")]),
        NOW,
    );
    hears(
        &mut all,
        1,
        &vault("v", &[installed("key-guard", "Key Guard")]),
        NOW,
    );
    let only_holder = |all: &Permissions| {
        let mut holders = all.page().holders;
        assert_eq!((holders.len(), &holders[0].key), (1, &key_of));
        holders.remove(0).name
    };
    assert_eq!(only_holder(&all).as_deref(), Some("Key Guard"));
    hears(
        &mut all,
        1,
        &vault("v2", &[installed("key-guard", "Credential Vault")]),
        NOW,
    );
    assert_eq!(only_holder(&all), None);
    let rows = [
        installed("key-guard", "A"),
        installed("key-guard", "B"),
        installed("key-guard", "A"),
    ];
    let mut rows = rows.to_vec();
    rows[2]["id"] = "third".into();
    assert_eq!(
        only_holder(&one_with(&rows)),
        None,
        "the first name doesn't win"
    );
}

#[test]
fn an_installed_module_whose_id_cannot_stand_there_is_nobody_in_particular() {
    for (id, shown) in [
        (json!("key\u{202e}guard"), Some("key guard")),
        (json!(" key-guard"), Some("key-guard")),
        (json!(""), None),
        (json!(null), None),
        (json!(5), None),
    ] {
        let holder =
            json!({"kind": "installed_module", "module_id": id, "label": "Credential Vault"});
        let row = only(&one_with(&[held_by("a", holder)]));
        assert_eq!(row.holder, HolderKey::Others, "{id}");
        // Never the name that it claims.
        assert_eq!(row.held_by.as_ref().map(TheirWords::as_str), shown, "{id}");
    }
}

/// The folder is compared and shown as its computer writes it, and its last part is the name of the project.
#[test]
fn a_project_has_its_folder_and_its_name_on_every_computer() {
    for (root, name) in [
        ("/work/app/", "app"),
        (r"/work/a\b", r"a\b"),
        (r"C:\Users\zoe\app", "app"),
        ("c:/work/app", "app"),
        (r"C:\", r"C:\"),
        // The phone opens nothing on a server, but what may be done there without asking has to be readable.
        (r"\\server\share\folder\app", "app"),
        (r"\\server\share", r"\\server\share"),
    ] {
        let row = held_by("a", json!({"kind": "project", "project_root": root}));
        let page = one_with(&[row]).page();
        assert_eq!(page.holders[0].key, HolderKey::Project(root.into()));
        assert_eq!(page.holders[0].name.as_deref(), Some(name), "{root}");
    }
    for root in ["C:relative", r"work\app", r"\work\app", r"\\server"] {
        let row = held_by("a", json!({"kind": "project", "project_root": root}));
        let page = one_with(&[row]).page();
        assert_eq!(page.holders[0].key, HolderKey::Others, "{root}");
    }
}

/// Whether the id stands beside each name of the page, in its order.
fn unclear(all: &Permissions) -> Vec<(Option<String>, bool)> {
    let holders = all.page().holders;
    (holders.iter())
        .map(|one| (one.name.as_deref().map(str::to_owned), one.needs_id))
        .collect()
}

/// A computer that somebody has taken over can call a Fonso of its own like one of the person's.
#[test]
fn a_name_that_does_not_say_who_it_is_needs_its_id() {
    let of = |id: &str, agent: &str, label: &str| {
        let holder = json!({"kind": "agent", "agent_id": agent, "label": label});
        with(row(id), json!({"agent_id": agent, "holder": holder}))
    };
    let named = |name: &str, needs_id| (Some(name.to_owned()), needs_id);
    let rows = [
        of("1", "ada", "Bo"),
        of("2", "strange", "Ada"),
        of("3", "bo", "Bo"),
        with(
            of("4", "nameless", ""),
            json!({"holder": {"kind": "agent"}}),
        ),
        held_by("5", json!({"kind": "every_agent"})),
    ];
    let mut all = one_with(&rows);
    // The phone's own name goes before that of the computer, and the strange one is only as good as its id.
    assert_eq!(
        unclear(&all),
        [
            named("Ada", false),
            named("Ada", true),
            named("Bo", false),
            (None, true),
            (None, false),
        ]
    );
    // The question before a removal says it, too.
    let page = all.page();
    for (holder, needs_id) in [(0, false), (1, true)] {
        let key = all.holder(&page.holders[holder].key, NOW).rows[0]
            .key
            .clone();
        for ask in all.press(&key) {
            let _ = all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
        }
        assert_eq!(question(&all).needs_id, needs_id);
    }
    // Two that the phone knows by one name. Capitals and spaces don't make a name another one.
    all.set_fonsos(vec![fonso("ada", "Ada", 0), fonso("bo", "a da", 0)]);
    let known: Vec<bool> = unclear(&all)
        .iter()
        .map(|(_, needs_id)| *needs_id)
        .collect();
    assert_eq!(known, [true, true, true, true, false]);
    // The page of a Fonso without any permission can be opened, too.
    let needs_id = |id: &str| {
        all.holder(&HolderKey::Fonso(id.into()), NOW)
            .holder
            .needs_id
    };
    assert!(needs_id("nobody-knows"));
    all.set_fonsos(vec![fonso("cy", "Cy", 0)]);
    assert!(
        !all.holder(&HolderKey::Fonso("cy".into()), NOW)
            .holder
            .needs_id
    );
}

#[test]
fn a_project_shows_its_folder_when_its_name_is_there_twice() {
    let project =
        |id: &str, root: &str| held_by(id, json!({"kind": "project", "project_root": root}));
    let rows = [
        project("1", "/work/app"),
        project("2", "/home/App"),
        project("3", "/work/notes"),
        installed("mint", "app"),
    ];
    let shown = unclear(&one_with(&rows));
    let needs_id: Vec<bool> = shown.iter().map(|(_, needs_id)| *needs_id).collect();
    assert_eq!(needs_id, [true, true, false, true], "{shown:?}");
}
