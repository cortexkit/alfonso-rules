use crate::support::*;

const PLEXUS: &str = "plexus";
const VAULT: &str = "claustrum";
const MAIL: &str = "@example/plugin-mail";

fn plugin(id: &str) -> PermissionIdentity {
    PermissionIdentity::Plugin { id: id.into() }
}

fn plugin_member(id: &str, name: &str) -> Value {
    json!({"plugin": {"id": id, "name": name}})
}

fn list(provider: &str, rows: &[Value]) -> Vec<u8> {
    answer("v1", &[module(provider, rows)])
}

fn read_list(provider: &str, rows: &[Value]) -> Permissions {
    let mut all = paired(1);
    let taken = hears(&mut all, 0, &list(provider, rows), NOW);
    assert!(taken.list_changed && taken.unexpected.is_none());
    all
}

fn permission(provider: &str, fields: Value) -> Value {
    with(
        with(
            row("github:@example/plugin-mail"),
            json!({"module": provider}),
        ),
        fields,
    )
}

fn present(all: &Permissions) -> Vec<PermissionIdentity> {
    all_rows(all)
        .into_iter()
        .filter_map(|row| row.identity)
        .collect()
}

// For these direct provider recordings, Approvals contributes only the containing module list.
fn recorded(provider: &str, grants: &[Value]) -> Permissions {
    let all = read_list(provider, grants);
    let mut rows = all_rows(&all);
    assert_eq!(rows.len(), grants.len());
    for row in &mut rows {
        row.identity = None;
    }
    let stripped: Vec<_> = grants
        .iter()
        .cloned()
        .map(|row| without(without(row, "service"), "plugin"))
        .collect();
    let other = read_list(provider, &stripped);
    assert_eq!(all.page(), other.page());
    assert_eq!(rows, all_rows(&other));
    all
}

#[test]
fn recorded_vault_github_rows_everywhere_the_vault_names_the_service() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../fixtures/permissions-github-links-v1/cases.json"
    ))
    .unwrap();
    for (name, count) in [
        ("before-main", 4),
        ("after-main", 0),
        ("before-extra", 4),
        ("after-extra", 3),
    ] {
        let case = cases.iter().find(|case| case["case"] == name).unwrap();
        let all = recorded(VAULT, case["reply"]["result"]["grants"].as_array().unwrap());
        assert_eq!(
            present(&all),
            vec![PermissionIdentity::GitHub; count],
            "{name}"
        );
    }
}

#[test]
fn recorded_connections_github_catalog_and_words_without_identity() {
    let reply: Value = serde_json::from_str(include_str!(
        "../../fixtures/permission-identity-plexus-0.1.14/permission-words-v1.2/list.json"
    ))
    .unwrap();
    let all = recorded(PLEXUS, reply["result"]["grants"].as_array().unwrap());
    let rows = all_rows(&all);
    assert_eq!(rows.len(), 95);
    let github = &PermissionIdentity::GitHub;
    let files = &plugin("@example/plugin-files");
    for row in rows {
        let id = row.key.as_str().rsplit('\n').next().unwrap();
        let expected = if row.sentence.as_ref().map(TheirWords::as_str) == Some("Can use Files.") {
            Some(files)
        } else if let Some(sample) = id.strip_prefix("plx_sample_") {
            match sample.parse::<u32>().unwrap() {
                64 | 68..=78 => Some(github),
                _ => None,
            }
        } else {
            None
        };
        assert_eq!(row.identity.as_ref(), expected, "{:?}", row.key);
    }
    let identities = present(&all);
    assert_eq!(identities.iter().filter(|id| *id == github).count(), 12);
    assert_eq!(identities.iter().filter(|id| *id == files).count(), 3);
}

#[test]
fn recorded_shared_allowances_and_refusals_show_the_catalog_plugin() {
    for (source, count) in [
        (
            include_str!(
                "../../fixtures/permission-identity-plexus-0.1.14/shared-always-allow-v1/permissions-list.json"
            ),
            2,
        ),
        (
            include_str!(
                "../../fixtures/permission-identity-plexus-0.1.14/shared-dont-allow-v1/permissions-list.json"
            ),
            4,
        ),
    ] {
        let sample: Value = serde_json::from_str(source).unwrap();
        let all = recorded(
            PLEXUS,
            sample["reply"]["result"]["grants"].as_array().unwrap(),
        );
        assert_eq!(present(&all), vec![plugin(MAIL); count]);
    }
}

#[test]
fn identity_requires_unambiguous_top_level_evidence_from_the_right_module() {
    let github = json!({"service":"github"});
    let catalog = plugin_member(MAIL, "Mail");
    for (provider, fields, expected) in [
        (VAULT, github.clone(), Some(PermissionIdentity::GitHub)),
        (PLEXUS, github.clone(), Some(PermissionIdentity::GitHub)),
        (PLEXUS, catalog.clone(), Some(plugin(MAIL))),
        (VAULT, catalog.clone(), None),
        ("vault", github.clone(), None),
        ("vault", catalog.clone(), None),
        (PLEXUS, with(github.clone(), catalog), None),
        (PLEXUS, with(github.clone(), json!({"plugin":null})), None),
        (VAULT, with(github, json!({"plugin":false})), None),
        (
            PLEXUS,
            with(plugin_member(MAIL, "Mail"), json!({"service":null})),
            None,
        ),
        (
            PLEXUS,
            with(plugin_member(MAIL, "Mail"), json!({"service":"other"})),
            None,
        ),
        (PLEXUS, json!({"service":"GitHub"}), None),
        (PLEXUS, json!({"service":"github "}), None),
        (PLEXUS, json!({"service":["github"]}), None),
        (PLEXUS, json!({"plugin":MAIL}), None),
        (PLEXUS, json!({"plugin":{"name":MAIL}}), None),
        (PLEXUS, json!({"plugin":{"id":MAIL}}), None),
        (PLEXUS, json!({"plugin":{"id":MAIL,"name":false}}), None),
        (PLEXUS, plugin_member(MAIL, ""), None),
        (PLEXUS, plugin_member(MAIL, " \t"), None),
        (
            PLEXUS,
            json!({"subject_label":"GitHub", "scope_label":MAIL}),
            None,
        ),
    ] {
        let all = read_list(provider, &[permission(provider, fields.clone())]);
        assert_eq!(only(&all).identity, expected, "{provider}: {fields}");
    }
}

#[test]
fn duplicate_members_do_not_supply_identity_even_when_the_values_match() {
    for fields in [
        r#""service":"github","serv\u0069ce":"github""#,
        r#""plugin":{"id":"@example/plugin-mail","name":"Mail"},"plugin":null"#,
        r#""plugin":{"id":"@example/plugin-mail","id":"@example/plugin-mail","name":"Mail"}"#,
        r#""plugin":{"id":"@example/plugin-mail","name":"Mail","name":"Mail"}"#,
    ] {
        let mut row = permission(PLEXUS, json!({})).to_string();
        assert_eq!(row.pop(), Some('}'));
        let body = format!(
            r#"{{"version":"v1","modules":[{{"module":"plexus","status":"ok","grants":[{row},{fields}}}]}}]}}"#
        );
        let mut all = paired(1);
        let taken = hears(&mut all, 0, body.as_bytes(), NOW);
        assert!(taken.unexpected.is_none(), "{body}");
        assert_eq!(only(&all).identity, None, "{fields}");
    }
}

#[test]
fn catalog_ids_must_be_canonical_with_both_segment_lengths_in_bounds() {
    let longest = format!("@{}/{}", "s".repeat(39), "n".repeat(64));
    for id in ["@0/9", "@with-2-parts/plugin-mail", longest.as_str()] {
        let all = read_list(PLEXUS, &[permission(PLEXUS, plugin_member(id, "Mail"))]);
        assert_eq!(only(&all).identity, Some(plugin(id)), "{id}");
    }
    let over_scope = format!("@{}/n", "s".repeat(40));
    let over_name = format!("@s/{}", "n".repeat(65));
    for id in [
        "Mail",
        "example/plugin-mail",
        "@scope",
        "@/name",
        "@scope/",
        "@scope/name/more",
        "@@scope/name",
        "@Scope/name",
        "@scope/Name",
        "@scope/na_me",
        "@scope/na.me",
        "@scope/na%6de",
        "@scope/namé",
        "@scope/na--me",
        "@-scope/name",
        "@scope-/name",
        "@scope/-name",
        "@scope/name-",
        " @scope/name",
        "@scope/name ",
        "@scope/name\n",
        "@scope/name\0",
        &over_scope,
        &over_name,
    ] {
        // Even a well-formed `name` cannot stand in for the actual `id`.
        let all = read_list(PLEXUS, &[permission(PLEXUS, plugin_member(id, MAIL))]);
        assert_eq!(only(&all).identity, None, "{id:?}");
    }
}

#[test]
fn the_display_never_chooses_identity_between_rows_with_a_duplicate_id() {
    let with_id = permission(PLEXUS, plugin_member(MAIL, "Mail"));
    let absent = without(with_id.clone(), "plugin");
    for duplicate in [
        with_id.clone(),
        absent,
        without(with_id.clone(), "scope_label"),
    ] {
        for rows in [
            [with_id.clone(), duplicate.clone()],
            [duplicate, with_id.clone()],
        ] {
            let all = read_list(PLEXUS, &rows);
            assert_eq!(only(&all).identity, None);
        }
    }
}

#[test]
fn one_merged_row_needs_agreement_from_every_copy() {
    let plain = with(
        shared("shared", &["applied", "applied"]),
        json!({"module": PLEXUS}),
    );
    let mail = with(plain.clone(), plugin_member(MAIL, "Mail"));
    let same_id = with(plain.clone(), plugin_member(MAIL, "Renamed Mail"));
    let other_id = with(plain.clone(), plugin_member("@elsewhere/mail", "Mail"));
    let github = with(plain.clone(), json!({"service":"github"}));
    let invalid = with(plain.clone(), plugin_member(MAIL, ""));
    let mut baseline = read_list(PLEXUS, std::slice::from_ref(&plain));
    let mut both = paired(2);
    for lane in 0..2 {
        hears(
            &mut both,
            lane,
            &list(PLEXUS, std::slice::from_ref(&plain)),
            NOW,
        );
    }
    let expected_row = only(&both);
    assert_eq!(expected_row.places.len(), 2);
    for (second, expected) in [
        (same_id, Some(plugin(MAIL))),
        (other_id, None),
        (github, None),
        (invalid, None),
        (plain.clone(), None),
    ] {
        for copies in [[&mail, &second], [&second, &mail]] {
            let mut all = paired(2);
            for (lane, copy) in copies.into_iter().enumerate() {
                hears(
                    &mut all,
                    lane,
                    &list(PLEXUS, std::slice::from_ref(copy)),
                    NOW,
                );
            }
            let mut row = only(&all);
            assert_eq!(row.identity.take(), expected);
            assert_eq!(row, expected_row);
            assert_eq!(all.page(), both.page());
        }
    }
    assert_eq!(only(&baseline).identity, None);
    let taken = hears(&mut baseline, 0, &list(PLEXUS, &[mail]), NOW);
    assert!(taken.list_changed && taken.unexpected.is_none());
    assert_eq!(only(&baseline).identity, Some(plugin(MAIL)));
}

#[test]
fn an_identity_only_refresh_updates_the_row_without_replacing_the_revoke_question() {
    let plain = permission(PLEXUS, json!({}));
    let identified = with(plain.clone(), plugin_member(MAIL, "Mail"));
    let mut all = read_list(PLEXUS, std::slice::from_ref(&plain));
    for ask in all.press(&only(&all).key) {
        all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    let opened = question(&all);
    let taken = hears(&mut all, 0, &list(PLEXUS, &[identified]), NOW);
    assert!(taken.list_changed && taken.unexpected.is_none());
    assert_eq!(only(&all).identity, Some(plugin(MAIL)));
    assert_eq!(question(&all), opened);

    let calls = all.confirm(opened.id, &opened.choices[0]);
    assert_eq!(calls.len(), 1);
    assert_eq!(
        serde_json::from_str::<Value>(&calls[0].params).unwrap(),
        json!({"module": PLEXUS, "id": plain["id"]})
    );
}

#[test]
fn only_the_current_snapshot_can_supply_identity() {
    let github = permission(PLEXUS, json!({"service":"github"}));
    let live = list(PLEXUS, std::slice::from_ref(&github));
    let mut all = read_list(PLEXUS, std::slice::from_ref(&github));
    assert_eq!(only(&all).identity, Some(PermissionIdentity::GitHub));

    is_silent(&mut all, 0);
    assert_eq!(only(&all).identity, None);
    let taken = hears(&mut all, 0, &unchanged("v1"), NOW);
    assert!(taken.unexpected.is_none());
    assert_eq!(only(&all).identity, Some(PermissionIdentity::GitHub));

    let last_read = json!({
        "module":PLEXUS, "status":"unreachable",
        "last_read":{"read_at_ms":NOW - 1,"grants":[github]},
    });
    hears(&mut all, 0, &answer("v2", &[last_read]), NOW);
    assert_eq!(only(&all).identity, Some(PermissionIdentity::GitHub));
    assert_eq!(only(&all).places[0].seen, Seen::NotSince(Some(NOW - 1)));

    let late = all.ask(&key(0)).unwrap();
    let incomplete = with(module(PLEXUS, &[]), json!({"incomplete":true}));
    hears(&mut all, 0, &answer("v3", &[incomplete]), NOW);
    assert_eq!(only(&all).identity, None, "carried rows have no evidence");
    all.heard(late.id, Came::Answer(&live), NOW);
    assert_eq!(
        only(&all).identity,
        None,
        "an older reply cannot restore evidence"
    );

    hears(&mut all, 0, &live, NOW);
    assert_eq!(only(&all).identity, Some(PermissionIdentity::GitHub));
    let plain = without(github, "service");
    assert!(hears(&mut all, 0, &list(PLEXUS, &[plain]), NOW).list_changed);
    assert_eq!(
        only(&all).identity,
        None,
        "a new copy does not inherit evidence"
    );
}

#[test]
fn identity_is_suspended_when_a_revoke_requires_a_full_refresh() {
    let identified = permission(PLEXUS, json!({"service":"github"}));
    let full = list(PLEXUS, std::slice::from_ref(&identified));
    let mut all = read_list(PLEXUS, std::slice::from_ref(&identified));
    for ask in all.press(&only(&all).key) {
        all.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    }
    let question = question(&all);
    let calls = all.confirm(question.id, &question.choices[0]);
    let earlier = all.ask(&key(0)).unwrap();
    let after = all.ended(calls[0].id, End::NotKnown).ask.unwrap();
    assert_eq!(only(&all).identity, None);
    assert!(
        all.heard(earlier.id, Came::Answer(&unchanged("v1")), NOW)
            .unexpected
            .is_none()
    );
    assert_eq!(only(&all).identity, None);
    all.heard(after.id, Came::Answer(&full), NOW);
    assert_eq!(only(&all).identity, Some(PermissionIdentity::GitHub));
}

#[test]
fn a_restart_keeps_no_identity_or_raw_evidence_and_needs_a_full_read() {
    let id = "@catalog/identity-only";
    let plain = permission(PLEXUS, json!({}));
    let identified = with(plain.clone(), plugin_member(id, "Identity Name Only"));
    let full = list(PLEXUS, std::slice::from_ref(&identified));
    let all = read_list(PLEXUS, &[identified]);
    let disk = all.to_keep(&key(0)).unwrap();
    let baseline = read_list(PLEXUS, &[plain]);
    let mut kept_without_identity: Value =
        serde_json::from_slice(&baseline.to_keep(&key(0)).unwrap()).unwrap();
    assert_eq!(kept_without_identity["version"], "v1");
    assert_eq!(kept_without_identity["reader"], 6);
    kept_without_identity["version"] = Value::Null;
    assert_eq!(
        serde_json::from_slice::<Value>(&disk).unwrap(),
        kept_without_identity
    );

    let mut restored = paired(1);
    assert!(restored.restore(&key(0), &disk));
    assert_eq!(only(&restored).identity, None);
    let ask = restored.ask(&key(0)).unwrap();
    assert!(!ask.params.contains("since_version"));
    let taken = restored.heard(ask.id, Came::Answer(&unchanged("v1")), NOW);
    assert!(taken.unexpected.is_some());
    assert_eq!(only(&restored).identity, None);
    assert!(hears(&mut restored, 0, &full, NOW).list_changed);
    assert_eq!(only(&restored).identity, Some(plugin(id)));
    assert!(
        restored
            .ask(&key(0))
            .unwrap()
            .params
            .contains(r#""since_version":"v1""#)
    );
}
