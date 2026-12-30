use std::{collections::HashMap, fs, path::Path};

use crate::support::*;

fn recording(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/permissions-linked-rows-v1")
        .join(format!("{name}.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn read_reply(reply: &Value) -> Permissions {
    let mut all = paired(1);
    let taken = hears(&mut all, 0, reply.to_string().as_bytes(), NOW);
    assert!(taken.list_changed && taken.unexpected.is_none());
    all
}

fn sentence(rows: &[Row], words: &str) -> RowKey {
    rows.iter()
        .find(|row| {
            row.sentence
                .as_ref()
                .is_some_and(|text| text.as_str() == words)
        })
        .unwrap()
        .key
        .clone()
}

fn named(all: &Permissions, id: &str) -> RowKey {
    let label = format!("key {id}");
    all_rows(all)
        .into_iter()
        .find(|row| row.subject.as_str() == label)
        .unwrap()
        .key
}

/// Everything about the rows except which one ends with which, and the order that follows from that.
fn apart_from_links(mut rows: Vec<Row>) -> Vec<Row> {
    for row in &mut rows {
        row.parent = None;
    }
    rows.sort_by(|one, other| one.key.cmp(&other.key));
    rows
}

pub fn linked(id: &str, parent: &str) -> Value {
    with(row(id), json!({"ends_with_row": parent}))
}

fn dependent() -> Value {
    with(row("child"), json!({"ends_with_row":"parent"}))
}

#[test]
fn recorded_links_only_add_the_parent_and_the_order_to_live_and_last_read_rows() {
    for (name, field) in [("list-live", "grants"), ("list-last-read", "last_read")] {
        let reply = recording(name)["reply"].clone();
        let all = read_reply(&reply);
        let rows = all_rows(&all);
        assert_eq!(rows.len(), 5, "{name}");
        let parent = sentence(&rows, "Use the Wren bot");
        for words in ["Read Alder", "Open issues in Birch", "Write to Cedar"] {
            assert_eq!(
                all.parent_row(&sentence(&rows, words)),
                Some(parent.clone()),
                "{name}: {words}"
            );
        }
        for words in ["Use the Wren bot", "Read branches in the Orchard project"] {
            assert_eq!(
                all.parent_row(&sentence(&rows, words)),
                None,
                "{name}: {words}"
            );
        }
        let below: Vec<_> = rows.iter().filter(|row| row.parent.is_some()).collect();
        assert_eq!(below.len(), 3, "{name}");
        assert!(below.iter().all(|row| row.parent == Some(parent.clone())));
        let mut stripped = reply;
        for part in stripped["modules"].as_array_mut().unwrap() {
            let grants = if field == "grants" {
                &mut part[field]
            } else {
                &mut part[field]["grants"]
            };
            for grant in grants.as_array_mut().unwrap() {
                grant.as_object_mut().unwrap().remove("ends_with_row");
            }
        }
        let other = read_reply(&stripped);
        assert_eq!(all.page(), other.page(), "{name}");
        let unlinked = all_rows(&other);
        assert!(unlinked.iter().all(|row| row.parent.is_none()));
        assert_eq!(apart_from_links(rows), apart_from_links(unlinked), "{name}");
        // The disk has the same rows and no link. Without a version, the next start asks for the links again.
        let kept = |all: &Permissions| -> Value {
            serde_json::from_slice(&all.to_keep(&key(0)).unwrap()).unwrap()
        };
        let (linked, unlinked) = (kept(&all), kept(&other));
        assert!(!linked.to_string().contains("ends_with_row"));
        assert_eq!(linked["version"], Value::Null, "{name}");
        assert!(unlinked["version"].is_string(), "{name}");
        assert_eq!(linked, with(unlinked, json!({"version": null})), "{name}");
    }
}

#[test]
fn recorded_broken_links_stay_absent_in_served_and_raw_provider_rows() {
    for (case, shown) in [
        ("agent-filtered", 1),
        ("chain", 2),
        ("denial", 2),
        ("dependent-denial", 2),
        ("duplicate-id", 2),
        ("itself", 2),
        ("missing", 1),
        ("not-a-string", 2),
        ("other-holder", 2),
    ] {
        let sample = recording(&format!("link-{case}"));
        let reply = &sample["reply"];
        let served_grants = reply["modules"][0]["grants"].as_array().unwrap();
        assert!(
            served_grants
                .iter()
                .all(|row| row.get("ends_with_row").is_none()),
            "{case}"
        );
        let served = read_reply(reply);
        let served_rows = all_rows(&served);
        assert_eq!(served_rows.len(), shown, "{case}");

        let filter = sample["request"]["agent_id"].as_str();
        let provider: Vec<_> = sample["provider_rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| filter.is_none_or(|agent| row["agent_id"].as_str() == Some(agent)))
            .cloned()
            .collect();
        assert!(
            provider
                .iter()
                .any(|row| row.get("ends_with_row").is_some()),
            "{case}"
        );
        let raw = read_reply(&json!({"modules":[module("ridge-vault", &provider)]}));
        let raw_rows = all_rows(&raw);
        assert_eq!(raw_rows, served_rows, "{case}");
        for row in served_rows {
            assert_eq!(
                served.parent_row(&row.key),
                None,
                "served {case}: {:?}",
                row.key
            );
            assert_eq!(
                raw.parent_row(&row.key),
                None,
                "provider {case}: {:?}",
                row.key
            );
        }
    }
}

#[test]
fn malformed_rows_with_duplicate_ids_still_make_a_link_ambiguous() {
    let parent = row("parent");
    let child = dependent();
    for (id, row) in [("parent", &parent), ("child", &child)] {
        let bad = json!({"id":id});
        for grants in [
            [bad.clone(), parent.clone(), child.clone()],
            [parent.clone(), child.clone(), bad],
            [row.clone(), parent.clone(), child.clone()],
        ] {
            let all = one_with(&grants);
            assert_eq!(all_rows(&all).len(), 2);
            assert_eq!(all.parent_row(&named(&all, "child")), None, "{id}");
        }
    }
    let body = vault("v1", &[parent, child, json!({"id":"replacement"})]);
    let body = String::from_utf8(body).unwrap().replace(
        r#""id":"replacement""#,
        r#""id":"parent","id":"unreadable""#,
    );
    let mut all = paired(1);
    hears(&mut all, 0, body.as_bytes(), NOW);
    assert_eq!(all_rows(&all).len(), 2);
    assert_eq!(all.parent_row(&named(&all, "child")), None);
}

#[test]
fn links_use_exact_ids_and_the_whole_holder_object() {
    let holder = json!({"kind":"agent","agent_id":"ada","metadata":{"a":1,"b":[2]}});
    let parent = with(row("parent"), json!({"holder":holder}));
    let child = with(dependent(), json!({"holder":holder}));
    let mut all = one_with(&[parent.clone(), child.clone()]);
    let child_key = named(&all, "child");
    assert_eq!(all.parent_row(&child_key), Some(named(&all, "parent")));

    let permuted = String::from_utf8(vault("v1", &[parent.clone(), child.clone()]))
        .unwrap()
        .replacen(r#""a":1,"b":[2]"#, r#""b":[2],"a":1"#, 1)
        .replace("ends_with_row", "ends_with_\\u0072ow");
    hears(&mut all, 0, permuted.as_bytes(), NOW);
    assert_eq!(all.parent_row(&child_key), Some(named(&all, "parent")));

    for grants in [
        [
            parent.clone(),
            with(child.clone(), json!({"ends_with_row":" parent "})),
        ],
        [
            parent.clone(),
            with(
                child.clone(),
                json!({"holder":{"kind":"agent","agent_id":"ada"}}),
            ),
        ],
        [
            with(parent.clone(), json!({"ends_with_row":null})),
            child.clone(),
        ],
        [with(parent.clone(), json!({"effect":null})), child.clone()],
        [parent.clone(), with(child.clone(), json!({"effect":null}))],
        [without(parent.clone(), "scope"), child],
    ] {
        hears(&mut all, 0, &vault("v1", &grants), NOW);
        assert_eq!(all.parent_row(&child_key), None, "{grants:?}");
    }
}

#[test]
fn links_expire_on_error_and_refresh_only_from_the_same_list_or_a_new_full_list() {
    let rows = [row("parent"), dependent()];
    let list = vault("v1", &rows);
    let mut all = one_with(&rows);
    let child = named(&all, "child");
    let parent = named(&all, "parent");
    assert_eq!(all.parent_row(&child), Some(parent.clone()));
    is_silent(&mut all, 0);
    assert_eq!(all_rows(&all).len(), 2);
    assert_eq!(all.parent_row(&child), None);
    hears(&mut all, 0, &unchanged("v1"), NOW);
    assert_eq!(all.parent_row(&child), Some(parent.clone()));

    let replacement = all.ask(&key(0)).unwrap();
    let failed = all.ask(&key(0)).unwrap();
    let previous_generation = all.ask(&key(0)).unwrap();
    all.heard(replacement.id, Came::Answer(&list), NOW);
    all.heard(failed.id, Came::NoAnswer, NOW);
    let taken = all.heard(previous_generation.id, Came::Answer(&unchanged("v1")), NOW);
    assert!(
        taken.unexpected.is_none(),
        "the version still matches at the list level"
    );
    assert_eq!(all.parent_row(&child), None);
    hears(&mut all, 0, &list, NOW);
    assert_eq!(all.parent_row(&child), Some(parent.clone()));

    let older = all.ask(&key(0)).unwrap();
    let taken = hears(
        &mut all,
        0,
        &vault("v1", &[row("parent"), row("child")]),
        NOW,
    );
    assert!(taken.list_changed, "a link is shown");
    assert_eq!(all.parent_row(&child), None);
    assert!(all_rows(&all).iter().all(|row| row.parent.is_none()));
    all.heard(older.id, Came::Answer(&list), NOW);
    assert_eq!(all.parent_row(&child), None);
    assert!(hears(&mut all, 0, &list, NOW).list_changed);
    assert_eq!(all.parent_row(&child), Some(parent.clone()));
    let below = all_rows(&all).into_iter().find(|row| row.key == child);
    assert_eq!(below.unwrap().parent, Some(parent));
    assert!(!hears(&mut all, 0, &list, NOW).list_changed);
}

#[test]
fn a_restored_list_has_no_links_and_asks_for_the_whole_list_to_get_them() {
    let rows = [row("parent"), dependent()];
    let kept = one_with(&rows).to_keep(&key(0)).unwrap();
    // One from before links were shown has a version, and an unchanged list would keep the links away.
    let mut older: Value = serde_json::from_slice(&kept).unwrap();
    older["reader"] = 5.into();
    older["version"] = "v1".into();
    for kept in [kept, older.to_string().into_bytes()] {
        let mut restored = paired(1);
        assert!(restored.restore(&key(0), &kept));
        let child = named(&restored, "child");
        let parent = named(&restored, "parent");
        assert_eq!(restored.parent_row(&child), None);
        let ask = restored.ask(&key(0)).unwrap();
        assert!(!ask.params.contains("since_version"));
        let taken = restored.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
        assert!(taken.unexpected.is_some(), "nobody asked about a version");
        assert_eq!(restored.parent_row(&child), None);
        assert!(hears(&mut restored, 0, &vault("v1", &rows), NOW).list_changed);
        assert_eq!(restored.parent_row(&child), Some(parent));
        let ask = restored.ask(&key(0)).unwrap();
        assert!(ask.params.contains(r#""since_version":"v1""#));
    }
    // A list without links still only asks for what has changed.
    let mut restored = paired(1);
    let kept = one_with(&[row("parent")]).to_keep(&key(0)).unwrap();
    assert!(restored.restore(&key(0), &kept));
    let ask = restored.ask(&key(0)).unwrap();
    assert!(ask.params.contains(r#""since_version":"v1""#));
}

#[test]
fn a_required_whole_refresh_suspends_links_until_the_new_list() {
    let rows = [row("parent"), dependent(), row("unrelated")];
    let mut all = one_with(&rows);
    let child = named(&all, "child");
    let parent = named(&all, "parent");
    let unrelated = named(&all, "unrelated");
    for ask in all.press(&unrelated) {
        all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    let question = question(&all);
    let calls = all.confirm(question.id, &question.choices[0]);
    assert_eq!(calls.len(), 1);
    let before_end = all.ask(&key(0)).unwrap();
    let refresh = all.ended(calls[0].id, End::NotKnown).ask.unwrap();
    assert!(!refresh.params.contains("since_version"));
    assert_eq!(all.parent_row(&child), None);
    assert!(
        all.heard(before_end.id, Came::Answer(&unchanged("v1")), NOW)
            .unexpected
            .is_none()
    );
    assert_eq!(all.parent_row(&child), None);
    all.heard(refresh.id, Came::Answer(&vault("v1", &rows[..2])), NOW);
    assert_eq!(all.parent_row(&child), Some(parent));
}

#[test]
fn a_link_never_combines_live_last_read_or_carried_grants() {
    let parent = row("parent");
    let child = dependent();
    for (current, older) in [
        (parent.clone(), child.clone()),
        (child.clone(), parent.clone()),
    ] {
        let mut all = one_with(&[parent.clone(), child.clone()]);
        let child = named(&all, "child");
        assert_eq!(all.parent_row(&child), Some(named(&all, "parent")));
        for status in ["ok", "unreachable"] {
            let part = json!({
                "status":status, "module":"vault", "incomplete":true, "grants":[current],
                "last_read":{"read_at_ms":NOW - 1,"incomplete":true,"grants":[older]},
            });
            hears(&mut all, 0, &answer("v2", &[part]), NOW);
            assert_eq!(all_rows(&all).len(), 2, "{status}");
            assert_eq!(all.parent_row(&child), None, "{status}");
        }
    }
}

#[test]
fn every_computer_must_link_to_the_same_displayed_parent_group() {
    let mut all = paired(2);
    let parent = shared("parent", &["applied", "applied"]);
    let child = with(
        shared("child", &["applied", "applied"]),
        json!({"ends_with_row":"parent"}),
    );
    hears(
        &mut all,
        0,
        &vault("v1", &[parent.clone(), child.clone()]),
        NOW,
    );
    let child_key = named(&all, "child");
    let parent_key = named(&all, "parent");
    assert_eq!(all.parent_row(&child_key), Some(parent_key.clone()));

    let other_parent = with(parent, json!({"id":"other-parent"}));
    let other_child = with(child.clone(), json!({"ends_with_row":"other-parent"}));
    let list = vault("v1", &[other_parent.clone(), other_child.clone()]);
    hears(&mut all, 1, &list, NOW);
    assert_eq!(all_rows(&all).len(), 2);
    assert_eq!(all.parent_row(&child_key), Some(parent_key.clone()));
    is_silent(&mut all, 1);
    assert_eq!(all.parent_row(&child_key), None);
    hears(&mut all, 1, &unchanged("v1"), NOW);
    assert_eq!(all.parent_row(&child_key), Some(parent_key));

    // Both local links are valid, but the second parent now reads differently and doesn't join.
    let split = with(
        other_parent.clone(),
        json!({"scope_label":"different words"}),
    );
    hears(&mut all, 1, &vault("v2", &[split, other_child]), NOW);
    assert_eq!(all_rows(&all).len(), 3);
    assert_eq!(all.parent_row(&child_key), None);
    // The target id on the first lane cannot repair the second lane's missing target.
    hears(&mut all, 1, &vault("v3", &[other_parent, child]), NOW);
    assert_eq!(all_rows(&all).len(), 2);
    assert_eq!(all.parent_row(&child_key), None);
}

#[test]
fn linked_rows_stand_below_their_parent_and_all_others_keep_their_order() {
    let list = [
        linked("a", "m"),
        row("b"),
        with(linked("c", "z"), json!({"group": "danger"})),
        linked("d", "m"),
        row("m"),
        row("n"),
        linked("x", "m"),
        row("z"),
    ];
    let all = one_with(&list);
    assert_eq!(
        subjects(&all),
        [
            "key b", "key m", "key a", "key d", "key x", "key n", "key z", "key c"
        ]
    );
    let rows = all_rows(&all);
    let parent = named(&all, "m");
    for row in &rows {
        let expected = match row.subject.as_str() {
            "key a" | "key d" | "key x" => Some(parent.clone()),
            "key c" => Some(named(&all, "z")),
            _ => None,
        };
        assert_eq!(row.parent, expected, "{:?}", row.key);
        assert_eq!(row.offer, Offer::Revoke, "each can still go by itself");
    }
    let stripped: Vec<Value> = (list.into_iter())
        .map(|row| without(row, "ends_with_row"))
        .collect();
    let other = one_with(&stripped);
    assert_eq!(
        subjects(&other),
        [
            "key c", "key a", "key b", "key d", "key m", "key n", "key x", "key z"
        ]
    );
    assert_eq!(all.page(), other.page());
    assert_eq!(apart_from_links(rows), apart_from_links(all_rows(&other)));
}

#[test]
fn a_search_finds_only_what_fits_and_groups_only_what_it_finds() {
    let all = one_with(&[
        with(linked("a", "m"), json!({"scope_label": "cedar extra"})),
        with(row("m"), json!({"scope_label": "cedar access"})),
        with(row("b"), json!({"scope_label": "cedar other"})),
        with(linked("c", "m"), json!({"scope_label": "birch"})),
    ]);
    let shown = |found: Vec<Found>| -> Vec<(String, bool)> {
        (found.iter().flat_map(|one| &one.rows))
            .map(|row| (row.subject.as_str().to_owned(), row.parent.is_some()))
            .collect()
    };
    let expect = |rows: &[(&str, bool)]| -> Vec<(String, bool)> {
        rows.iter()
            .map(|(name, is)| ((*name).to_owned(), *is))
            .collect()
    };
    assert_eq!(
        shown(all.search("cedar", NOW)),
        expect(&[("key b", false), ("key m", false), ("key a", true)])
    );
    assert_eq!(
        shown(all.search("access", NOW)),
        expect(&[("key m", false)])
    );
    assert_eq!(
        shown(all.search("extra", NOW)),
        expect(&[("key a", false)]),
        "the parent isn't there to stand below"
    );
    let words = |row: &Row| {
        assert_eq!(row.parent, None);
        match row.subject.as_str() {
            "key c" | "key m" => "shown together".to_owned(),
            "key a" => "alone".to_owned(),
            _ => String::new(),
        }
    };
    assert_eq!(
        shown(all.search_also("together", NOW, &words)),
        expect(&[("key m", false), ("key c", true)])
    );
    assert_eq!(
        shown(all.search_also("alone", NOW, &words)),
        expect(&[("key a", false)])
    );
}

/// On the first computer the middle one has no parent, and on the second it has.
#[test]
fn a_parent_that_is_a_child_on_another_computer_has_nothing_below_it() {
    let both = ["applied", "applied"];
    let middle = shared("middle", &both);
    let child = with(shared("child", &both), json!({"ends_with_row": "middle"}));
    let top = row("top");
    let mut all = paired(2);
    let first = vault("v1", &[top.clone(), middle.clone(), child.clone()]);
    hears(&mut all, 0, &first, NOW);
    let keys = [named(&all, "child"), named(&all, "middle")];
    assert_eq!(all.parent_row(&keys[0]), Some(keys[1].clone()));
    let below = with(middle.clone(), json!({"ends_with_row": "top"}));
    hears(&mut all, 1, &vault("v1", &[top.clone(), below]), NOW);
    let rows = all_rows(&all);
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row.parent.is_none()));
    assert!(keys.iter().all(|key| all.parent_row(key).is_none()));
    hears(&mut all, 1, &vault("v2", &[top, middle]), NOW);
    assert_eq!(all.parent_row(&keys[0]), Some(keys[1].clone()));
}

#[test]
fn whatever_the_links_are_no_row_is_lost_and_only_children_move() {
    let mut grouped = 0;
    cases(300, |random| {
        const NAMES: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
        let mut linked = paired(2);
        let mut flat = paired(2);
        for computer in 0..2 {
            let mut rows = Vec::new();
            for id in NAMES {
                if random.once_in(5) {
                    continue;
                }
                let mut one = if random.once_in(3) {
                    row(id)
                } else {
                    shared(id, &["applied", "applied"])
                };
                if random.once_in(2) {
                    one["ends_with_row"] = (*random.one_of(&["a", "b", "f", "gone"])).into();
                }
                rows.push(one);
            }
            hears(&mut linked, computer, &vault("v", &rows), NOW);
            let rows: Vec<_> = (rows.into_iter())
                .map(|mut row| {
                    row.as_object_mut().unwrap().remove("ends_with_row");
                    row
                })
                .collect();
            hears(&mut flat, computer, &vault("v", &rows), NOW);
        }
        let (rows, before) = (all_rows(&linked), all_rows(&flat));
        assert_eq!(linked.page(), flat.page());
        assert_eq!(
            apart_from_links(rows.clone()),
            apart_from_links(before.clone())
        );
        let places: HashMap<&RowKey, usize> = (before.iter().enumerate())
            .map(|(at, row)| (&row.key, at))
            .collect();
        let is_ordered = |rows: &[&Row]| rows.is_sorted_by_key(|row| places[&row.key]);
        assert!(is_ordered(
            &rows
                .iter()
                .filter(|row| row.parent.is_none())
                .collect::<Vec<_>>()
        ));
        let mut top = None;
        for row in &rows {
            assert_eq!(row.parent, linked.parent_row(&row.key));
            match &row.parent {
                None => top = Some(&row.key),
                Some(parent) => assert_eq!(top, Some(parent), "directly below its own parent"),
            }
        }
        for parent in rows.iter().filter(|row| row.parent.is_none()) {
            let below: Vec<_> = (rows.iter())
                .filter(|row| row.parent.as_ref() == Some(&parent.key))
                .collect();
            grouped += below.len();
            assert!(is_ordered(&below));
        }
    });
    assert!(grouped > 100, "{grouped}");
}

/// One case of the vault's own recording.
pub fn github(case: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/permissions-github-links-v1/cases.json");
    let samples: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut samples = samples.as_array().unwrap().iter();
    let sample = samples.find(|one| one["case"] == case);
    sample.unwrap().clone()
}

/// The vault's reply in a case, in the list that Approvals makes of it.
pub fn github_list(case: &str) -> Vec<u8> {
    let sample = github(case);
    let grants = sample["reply"]["result"]["grants"].as_array().unwrap();
    answer(case, &[module("claustrum", grants)])
}

pub fn sentences(rows: &[Row]) -> Vec<&str> {
    (rows.iter())
        .map(|row| row.sentence.as_ref().unwrap().as_str())
        .collect()
}

pub const ACCESS: &str = "Read, Change, Send, Cancel and repeat test runs";
pub const EXTRAS: [&str; 3] = [
    "Delete harmful comments from strangers",
    "Set labels on other people's issues",
    "Start test runs and releases",
];

#[test]
fn the_recorded_github_extras_stand_below_the_access_that_they_end_with() {
    let mut all = paired(1);
    hears(&mut all, 0, &github_list("before-main"), NOW);
    let rows = all_rows(&all);
    let labels = [ACCESS, EXTRAS[0], EXTRAS[1], EXTRAS[2]];
    assert_eq!(sentences(&rows), labels);
    assert_eq!(rows[0].parent, None);
    assert!(
        rows[1..]
            .iter()
            .all(|row| row.parent.as_ref() == Some(&rows[0].key))
    );
    assert!(rows.iter().all(|row| row.offer == Offer::Revoke));
    hears(&mut all, 0, &github_list("after-main"), NOW);
    assert!(all_rows(&all).is_empty());

    let mut all = paired(1);
    hears(&mut all, 0, &github_list("before-extra"), NOW);
    hears(&mut all, 0, &github_list("after-extra"), NOW);
    let rows = all_rows(&all);
    assert_eq!(sentences(&rows), [ACCESS, EXTRAS[1], EXTRAS[2]]);
    assert!(
        rows[1..]
            .iter()
            .all(|row| row.parent.as_ref() == Some(&rows[0].key))
    );
}
