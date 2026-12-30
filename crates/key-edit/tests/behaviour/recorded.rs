use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use key_edit::{Blocked, DEPOSIT_PLAINTEXT_TAG, Kind, Material, Said, Seal};

use super::*;

fn sample(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap()
}

fn recorded_id(text: &str) -> IdInput {
    let alphabet = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let n = text.bytes().fold(0u128, |n, b| {
        (n << 5) | alphabet.iter().position(|other| *other == b).unwrap() as u128
    });
    IdInput {
        unix_ms: (n >> 80) as u64,
        random: n.to_be_bytes()[6..].try_into().unwrap(),
    }
}

fn as_row(params: &Value) -> Value {
    let mut raw = row(1);
    raw.as_object_mut()
        .unwrap()
        .extend(params.as_object().unwrap().clone());
    raw["incarnation"] = params["replaces"]["incarnation"].clone();
    raw["revision"] = params["replaces"]["revision"].clone();
    if let Some(items) = params["replaces"].get("items") {
        raw["sync"] = json!({"items":items});
    }
    raw
}

#[test]
fn phone_website_request_and_success_match_the_recording() {
    let saved = sample(include_str!("../../fixtures/phone-scope.json"));
    let mut raw = row(1);
    raw["name"] = saved["params"]["name"].clone();
    raw["host"] = json!("x.test");
    let mut edit = opened(&raw, MEMBER, true);
    change(&mut edit, "https://x.test/reports");
    let sent = edit.apply(Event::Press(
        Part::Websites,
        recorded_id(saved["params"]["edit_id"].as_str().unwrap()),
    ));
    let [Action::Websites { method, body, .. }] = sent.as_slice() else {
        panic!("expected website save")
    };
    assert_eq!(json!(method), saved["method"]);
    assert_eq!(body, &saved["params"]);
    let actions = ended(&mut edit, &sent, Answer::Answered(&saved["result"]));
    assert!(has(&actions, &Action::ReadAgain));
    assert_eq!(edit.page(EN).save_websites.last_try, Said::Done);
}

#[test]
fn phone_deposit_request_and_exact_repeat_match_the_recording() {
    let saved = sample(include_str!("../../fixtures/phone-value.json"));
    let params = &saved["params"];
    let raw = as_row(params);
    let mut edit = opened(&raw, params["member_id"].as_str().unwrap(), true);
    key(&mut edit);
    let sent = edit.apply(Event::Press(
        Part::Key,
        recorded_id(params["deposit_id"].as_str().unwrap()),
    ));
    let [
        Action::Key {
            method,
            fields,
            replaces,
            seal: Seal::Anew,
            material: Material::ApiKeyTrimAscii,
            ..
        },
    ] = sent.as_slice()
    else {
        panic!("expected new seal")
    };
    let mut assembled = fields.clone();
    assembled["replaces"] = replaces.clone();
    assembled["enc_b64url"] = json!("<opaque>");
    assembled["ciphertext_b64url"] = json!("<opaque>");
    assert_eq!(&assembled, params);
    assert_eq!(json!(method), saved["method"]);

    let actions = ended(&mut edit, &sent, Answer::Lost);
    assert!(has(&actions, &Action::ReadAgain));
    let repeated = press(&mut edit, Part::Key);
    let [
        Action::Key {
            fields: again,
            replaces: same,
            seal: Seal::TheSameBytes,
            ..
        },
    ] = repeated.as_slice()
    else {
        panic!("expected exact repeat")
    };
    assert_eq!((again, same), (fields, replaces));
    let actions = ended(
        &mut edit,
        &repeated,
        Answer::Answered(&saved["repeat"]["result"]),
    );
    assert!(has(&actions, &Action::ForgetKey));
    assert!(has(&actions, &Action::ForgetSealed));
    assert!(has(&actions, &Action::ReadAgain));
    assert_eq!(edit.page(EN).replace_key.last_try, Said::Done);
    assert!(!edit.page(EN).replace_open);
}

#[test]
fn replacement_aad_and_sorted_review_items_match_the_recordings() {
    let vectors = sample(include_str!("../../fixtures/deposit-aad.json"));
    for vector in vectors.as_array().unwrap() {
        let params = &vector["params"];
        let raw = as_row(params);
        let mut edit = opened(&raw, params["member_id"].as_str().unwrap(), false);
        key(&mut edit);
        let sent = edit.apply(Event::Press(
            Part::Key,
            recorded_id(params["deposit_id"].as_str().unwrap()),
        ));
        let [
            Action::Key {
                fields,
                replaces,
                aad,
                ..
            },
        ] = sent.as_slice()
        else {
            panic!("expected deposit")
        };
        assert_eq!(
            URL_SAFE_NO_PAD.encode(aad),
            vector["aad_b64url"].as_str().unwrap()
        );
        let mut expected = params.clone();
        if let Some(items) = expected["replaces"]
            .get_mut("items")
            .and_then(Value::as_array_mut)
        {
            items.sort_by(|a, b| a["item_id"].as_str().cmp(&b["item_id"].as_str()));
        }
        let mut whole = fields.clone();
        whole["replaces"] = replaces.clone();
        assert_eq!(whole, expected);
    }
}

#[test]
fn port_and_every_path_use_the_closed_wire_shape_in_both_requests() {
    let mut raw = row(1);
    raw["port"] = json!(8443);
    raw["path_prefix"] = json!("");
    raw["sync"] = json!({"items": [{"item_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","version":7},
        {"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":2,"ignored":true}]});
    let mut edit = opened(&raw, MEMBER, true);
    key(&mut edit);
    let sent = press(&mut edit, Part::Key);
    let [
        Action::Key {
            fields,
            replaces,
            aad,
            ..
        },
    ] = sent.as_slice()
    else {
        panic!("expected deposit")
    };
    assert_eq!(
        fields["rules"],
        json!([{"host":"private.example","port":8443}])
    );
    assert_eq!(
        replaces["items"],
        json!([{"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":2},
        {"item_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","version":7}])
    );
    assert!(!fields.as_object().unwrap().contains_key("host"));
    let id = fields["deposit_id"].as_str().unwrap();
    let expected: Vec<_> = [
        "claustrum/secret-deposit-replace/v1",
        "ck-secret-deposit-aad/v2",
        id,
        MEMBER,
        NAME,
        "agent_api_key",
        "1",
        "private.example",
        "",
        "8443",
        "authorization_bearer",
        INC,
        "1",
        "2",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "2",
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "7",
    ]
    .into_iter()
    .flat_map(|f| (f.len() as u64).to_le_bytes().into_iter().chain(f.bytes()))
    .collect();
    assert_eq!(aad, &expected);

    let mut edit = opened(&raw, MEMBER, true);
    change(&mut edit, "api.example:8443");
    let sent = press(&mut edit, Part::Websites);
    let [Action::Websites { body, .. }] = sent.as_slice() else {
        panic!("expected scope edit")
    };
    assert_eq!(
        body["scope"],
        json!({"rules":[{"host":"api.example","port":8443}]})
    );
    assert_eq!(body["items"], replaces["items"]);
}

#[test]
fn login_deposit_leaves_the_other_two_fields_empty() {
    let vector = sample(include_str!("../../fixtures/desktop-login-value.json"));
    let params = &vector["params"];
    let password = b"second-fixture-password";
    let mut raw = row(1);
    raw["name"] = params["name"].clone();
    raw["incarnation"] = params["incarnation"].clone();
    raw["revision"] = params["revision"].clone();
    raw["kind"] = json!("site_login");
    raw["origin"] = json!("https://accounts.example:443");
    let mut edit = opened(&raw, MEMBER, true);
    assert_eq!(edit.page(EN).kind, Some(Kind::Login));
    edit.apply(Event::OpenReplace);
    assert!(press(&mut edit, Part::Key).is_empty());
    edit.apply(Event::KeyChanged(key_edit::look(password, Kind::Login)));
    let id = params["edit_id"].as_str().unwrap();
    let sent = edit.apply(Event::Press(Part::Key, recorded_id(id)));
    let [
        Action::Key {
            fields,
            replaces,
            material,
            ..
        },
    ] = sent.as_slice()
    else {
        panic!("expected deposit")
    };
    let Material::Login {
        username,
        codes_address,
    } = material
    else {
        panic!("expected a login seal")
    };
    let framed = |password: &[u8]| {
        [
            DEPOSIT_PLAINTEXT_TAG,
            username.as_bytes(),
            password,
            codes_address.as_bytes(),
        ]
        .into_iter()
        .flat_map(|f| {
            (f.len() as u64)
                .to_le_bytes()
                .into_iter()
                .chain(f.iter().copied())
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(
        URL_SAFE_NO_PAD.encode(framed(password)),
        params["material_b64url"].as_str().unwrap()
    );
    assert_eq!(
        URL_SAFE_NO_PAD.encode(framed(b"")),
        vector["every_field_empty"]["params"]["material_b64url"]
            .as_str()
            .unwrap()
    );
    assert_eq!(
        vector["every_field_empty"]["result"]["error"]["code"],
        "invalid_params"
    );
    assert_eq!(
        fields,
        &json!({"deposit_id":id, "member_id":MEMBER,
        "name":params["name"],"kind":"site_login","origin":"https://accounts.example:443"})
    );
    assert_eq!(
        replaces,
        &json!({"incarnation":params["incarnation"],"revision":params["revision"]})
    );
    ended(&mut edit, &sent, Answer::Answered(&vector["result"]));
    assert_eq!(edit.page(EN).replace_key.last_try, Said::Done);
}

#[test]
fn reordering_the_recorded_no_change_is_not_sent() {
    let v = sample(include_str!("../../fixtures/no-change.json"));
    let mut raw = row(1);
    raw["name"] = v["params"]["name"].clone();
    raw["rules"] = v["params"]["scope"]["rules"].clone();
    let mut edit = opened(&raw, MEMBER, true);
    edit.apply(Event::WebsiteChanged(0, "https://x.test/one".into()));
    edit.apply(Event::WebsiteChanged(1, "x.test/two".into()));
    assert_eq!(
        edit.page(EN).save_websites.blocked,
        Some(Blocked::NothingChanged)
    );
    assert!(press(&mut edit, Part::Websites).is_empty());
}

fn with_base(partial: &Value) -> Value {
    let mut raw = row(1);
    raw.as_object_mut()
        .unwrap()
        .extend(partial.as_object().unwrap().clone());
    raw
}

#[test]
fn waiting_and_behind_come_from_the_recorded_list_rows() {
    let wait = sample(include_str!("../../fixtures/list-awaits.json"));
    let mut edit = opened(&with_base(&wait["before"]), MEMBER, true);
    assert!(edit.page(EN).offer_edit);
    got(&mut edit, Some(&with_base(&wait["waiting"])), true);
    let page = edit.page(EN);
    assert!(!page.offer_edit && !page.offer_replace);
    assert_eq!(
        page.save_websites.blocked,
        Some(Blocked::WaitsForAnotherComputer)
    );
    assert_eq!(
        shown(page.awaits.as_ref().unwrap()),
        "Changing… Waiting for Travel vault."
    );
    got(&mut edit, Some(&with_base(&wait["after"])), true);
    assert!(edit.page(EN).offer_replace);

    let behind = sample(include_str!("../../fixtures/list-behind.json"));
    let mut edit = opened(&with_base(&behind["before"]), MEMBER, true);
    assert!(edit.page(EN).offer_edit);
    assert_eq!(
        shown(edit.page(EN).behind.as_ref().unwrap()),
        "Another computer still has the old one."
    );
    got(&mut edit, Some(&with_base(&behind["after"])), true);
    assert!(edit.page(EN).behind.is_none());
}

#[test]
fn listed_coverage_shrinks_as_recorded_without_using_unconfirmed_websites() {
    let v = sample(include_str!("../../fixtures/flow-coverage.json"));
    let before = &v["list"]["before"];
    let mut edit = opened(before, MEMBER, true);
    let page = edit.page(EN);
    assert_eq!(
        shown(&page.coverage[0].line(EN).unwrap()),
        "Only on x.test/reports"
    );
    assert_eq!(
        shown(page.replacement_keeps.as_ref().unwrap()),
        "1 automation stays and uses the new key."
    );
    let mut after = v["list"]["after"].clone();
    got(&mut edit, Some(&after), true);
    let page = edit.page(EN);
    assert_eq!(
        shown(&page.coverage[0].line(EN).unwrap()),
        "On no website any more"
    );
    assert!(page.replacement_keeps.is_none());
    after["fleet_grants"][0]["covers"]["unconfirmed"] =
        json!({"rules":[{"host":"not-seen.example"}]});
    got(&mut edit, Some(&after), true);
    assert!(edit.page(EN).coverage.is_empty());
}

#[test]
fn recorded_refusals_are_not_mistaken_for_success_and_keep_the_draft() {
    let v = sample(include_str!("../../fixtures/refusals.json"));
    for (name, body) in v.as_object().unwrap() {
        if matches!(
            name.as_str(),
            "waiting_admin_set_this_computer_only" | "waiting_manage_set_this_computer_only"
        ) {
            continue;
        }
        let mut edit = fresh();
        change(&mut edit, "draft.example");
        let sent = press(&mut edit, Part::Websites);
        let actions = ended(&mut edit, &sent, Answer::Answered(body));
        if name == "unknown_or_corrupt_row" {
            assert!(edit.page(EN).save_websites.under_way);
            assert!(has(&actions, &Action::ReadAgain));
            got(&mut edit, Some(&row(1)), true);
        }
        let page = edit.page(EN);
        assert_eq!(page.websites[0].text, "draft.example", "{name}");
        let expected = match name.as_str() {
            "declined" => Said::Declined,
            "confirmation_unavailable" => Said::NotAnswered,
            "store_failure" | "route_lost" => Said::Unclear,
            _ => Said::Refused,
        };
        assert_eq!(page.save_websites.last_try, expected, "{name}");
        match name.as_str() {
            "cannot_show_every_added_rule" => assert_eq!(
                shown(&page.save_websites.lines[0]),
                "Add fewer websites at once."
            ),
            "unreadable_sync_item" => assert!(
                page.save_websites
                    .lines
                    .iter()
                    .any(|line| shown(line).contains("Update CortexKit"))
            ),
            "declined" => assert!(page.save_websites.lines.is_empty()),
            "waiting_edit" => assert_eq!(
                page.save_websites.blocked,
                Some(Blocked::WaitsForAnotherComputer)
            ),
            "conflicting_live_values" => {
                assert_eq!(page.save_websites.blocked, Some(Blocked::DifferentVersions))
            }
            _ => {}
        }
    }
}
