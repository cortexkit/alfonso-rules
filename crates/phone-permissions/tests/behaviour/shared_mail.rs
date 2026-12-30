use crate::support::*;

const PROVIDERS: [(&str, &str); 2] = [("plexus", "gmail"), ("cerebellum", "apple_mail")];
const ACCOUNT: &str = "account@example.test";
const SENDER: &str = "alias@example.test";
const ID: &str = "mail-rule";

fn mail_row((provider, method): (&str, &str), reply: bool) -> Value {
    let mut terms = json!({
        "method": method, "computer": MACHINES[0],
        "from": [if reply { SENDER } else { ACCOUNT }],
        "recipients": if reply { json!({"kind": "replies"}) } else { json!({"kind": "domain", "value": "team.example"}) },
    });
    terms["account"] = if provider == "plexus" {
        terms["connection_id"] = json!("work");
        json!({"address": ACCOUNT, "credential_id": "credential", "account_id": "account"})
    } else {
        json!({"address": ACCOUNT, "mail_account_id": "account"})
    };
    with(
        row(ID),
        json!({
            "module": provider, "scope": if reply { "email_reply" } else { "email_send" },
            "subject_label": method, "scope_label": "Provider caption", "email_scope": terms,
        }),
    )
}

fn mail_inventory(version: &str, provider: &str, row: Value) -> Vec<u8> {
    answer(version, &[module(provider, &[row])])
}

fn read(body: &[u8]) -> Permissions {
    let mut all = paired(1);
    hears(&mut all, 0, body, NOW);
    all
}

fn review(all: &mut Permissions, provider: &str, body: &[u8]) -> Question {
    let asks = all.press_id(&key(0), provider, ID);
    let [ask] = asks.as_slice() else {
        panic!("one read of the selected computer: {asks:?}")
    };
    assert_eq!(all.asking(), Some(&Asking::Reading));
    assert_eq!(ask.computer, key(0));
    let _ = all.heard(ask.id, Came::Answer(body), NOW);
    question(all)
}

fn has_mail_features(ask: &Ask) {
    let params: Value = serde_json::from_str(&ask.params).unwrap();
    let features = params["clientFeatures"]
        .as_array()
        .expect("features on the wire");
    for wanted in ["email-scope", "email-scope-replies"] {
        assert!(features.contains(&json!(wanted)), "{wanted}: {params}");
    }
}

#[test]
fn mail_details_cannot_cross_provider_or_scope() {
    for ((provider, method), (_, other_method)) in
        [(PROVIDERS[0], PROVIDERS[1]), (PROVIDERS[1], PROVIDERS[0])]
    {
        for reply in [false, true] {
            let valid = mail_row((provider, method), reply);
            assert!(matches!(
                only(&read(&mail_inventory("valid", provider, valid.clone()))).mail,
                Some(Mail::Rule(_))
            ));

            let mut wrong_provider = valid.clone();
            wrong_provider["email_scope"]["method"] = json!(other_method);
            let wrong_scope = with(
                valid.clone(),
                json!({"scope": if reply { "email_send" } else { "email_reply" }}),
            );
            for input in [wrong_provider, wrong_scope] {
                let shown = only(&read(&mail_inventory("bad", provider, input)));
                assert_eq!(shown.mail, Some(Mail::Unreadable { id: text(ID) }));
                assert_eq!(shown.subject.as_str(), method);
            }
            let ordinary = with(valid, json!({"scope": "action_rule"}));
            assert_eq!(
                only(&read(&mail_inventory("ordinary", provider, ordinary))).mail,
                None
            );
        }
    }
}

#[test]
fn colliding_raw_mail_keys_do_not_supply_terms() {
    for pair @ (provider, method) in PROVIDERS {
        let valid = mail_inventory("v", provider, mail_row(pair, true));
        let valid = String::from_utf8(valid).unwrap();
        for input in [
            valid.replace(r#""email_scope":"#, r#""emailScope":"#),
            valid.replace(r#""email_scope":"#, r#""email_scope":null,"email_scope":"#),
            valid.replace(r#""method":"#, r#""method":"unknown","m\u0065thod":"#),
        ] {
            assert_ne!(input, valid);
            let shown = only(&read(input.as_bytes()));
            assert_eq!(shown.subject.as_str(), method);
            assert_eq!(
                shown.sentence.as_ref().map(TheirWords::as_str),
                Some("Provider caption")
            );
            assert_eq!(shown.mail, Some(Mail::Unreadable { id: text(ID) }));
        }
    }
}

#[test]
fn reply_only_mail_rules_keep_the_exact_sender_terms() {
    let mut all = paired(1);
    let ask = all.ask(&key(0)).expect("list request");
    has_mail_features(&ask);
    let modules = PROVIDERS.map(|pair @ (provider, _)| {
        let reply = mail_row(pair, true);
        let send = with(mail_row(pair, false), json!({"id": "send-rule"}));
        module(provider, &[reply, send])
    });
    let _ = all.heard(ask.id, Came::Answer(&answer("v", &modules)), NOW);
    let rows = all_rows(&all);
    assert_eq!(rows.len(), 4);
    for (provider, _) in PROVIDERS {
        let terms: Vec<_> = rows
            .iter()
            .filter(|row| &*row.module.id == provider)
            .map(|row| {
                let Some(Mail::Rule(terms)) = &row.mail else {
                    panic!("structured {provider} terms")
                };
                terms
            })
            .collect();
        let reply = terms
            .iter()
            .find(|terms| matches!(terms.to, MailTo::RepliesTo(_)))
            .expect("reply rule");
        assert_eq!(
            (&*reply.account, &*reply.from, &reply.to),
            (ACCOUNT, &[][..], &MailTo::RepliesTo(text(SENDER)))
        );
        assert_eq!(
            reply.connection,
            if provider == "plexus" {
                Some(text("work"))
            } else {
                None
            }
        );
        let send = terms
            .iter()
            .find(|terms| matches!(terms.to, MailTo::AnyoneAt(_)))
            .expect("send rule");
        assert_eq!(
            (&*send.account, &*send.from, &send.to),
            (ACCOUNT, &[][..], &MailTo::AnyoneAt(text("team.example")))
        );
    }
}

#[test]
fn reply_without_structured_terms_keeps_its_caption() {
    for pair @ (provider, method) in PROVIDERS {
        let input = without(mail_row(pair, true), "email_scope");
        let shown = only(&read(&mail_inventory("reply", provider, input)));
        assert_eq!(shown.subject.as_str(), method);
        assert_eq!(
            shown.sentence.as_ref().map(TheirWords::as_str),
            Some("Provider caption")
        );
        assert_eq!(shown.mail, Some(Mail::Unreadable { id: text(ID) }));
    }
}

#[test]
fn malformed_reply_terms_do_not_discard_the_row_or_invent_scope() {
    for pair @ (provider, method) in PROVIDERS {
        for (field, value) in [
            ("from", json!([])),
            ("from", json!([ACCOUNT, SENDER])),
            ("from", json!(["not-an-address"])),
            ("account", json!({"address": ACCOUNT})),
            ("recipients", json!({"kind": "anyone"})),
            ("recipients", json!({"kind": "replies", "value": SENDER})),
            ("recipients", json!({"kind": "future"})),
        ] {
            let mut input = mail_row(pair, true);
            input["email_scope"][field] = value.clone();
            let shown = only(&read(&mail_inventory("reply", provider, input)));
            assert_eq!(shown.subject.as_str(), method, "{field}: {value}");
            assert_eq!(
                shown.sentence.as_ref().map(TheirWords::as_str),
                Some("Provider caption")
            );
            assert!(!shown.broad, "{field}: {value}");
            assert_eq!(
                shown.mail,
                Some(Mail::Unreadable { id: text(ID) }),
                "{field}: {value}"
            );
        }
    }
}

#[test]
fn reply_only_mail_revoke_is_rechecked_and_locked_while_pending() {
    for pair @ (provider, _) in PROVIDERS {
        let row = mail_row(pair, true);
        let original = mail_inventory("before", provider, row.clone());
        let mut all = read(&original);
        let asks = all.press_id(&key(0), provider, ID);
        assert_eq!(all.asking(), Some(&Asking::Reading));
        let [ask] = asks.as_slice() else {
            panic!("fresh read: {asks:?}")
        };
        has_mail_features(ask);
        let _ = all.heard(ask.id, Came::Answer(&original), NOW);
        let ready = question(&all);
        assert!(
            matches!(&ready.mail, Some(Mail::Rule(terms)) if terms.to == MailTo::RepliesTo(text(SENDER)))
        );
        let calls = all.confirm(ready.id, &ready.choices[0]);
        let [call] = calls.as_slice() else {
            panic!("one revoke: {calls:?}")
        };
        assert_eq!(call.computer, key(0));
        assert_eq!(
            serde_json::from_str::<Value>(&call.params).unwrap(),
            json!({"module": provider, "id": ID})
        );
        assert!(all.press_id(&key(0), provider, ID).is_empty());
        let ask = all
            .ended(call.id, End::Answer(br#"{"outcome":"pending"}"#))
            .ask
            .expect("read after pending");
        has_mail_features(&ask);
        let pending = with(row, json!({"revoke_pending": {"requested_at_ms": 1}}));
        let _ = all.heard(
            ask.id,
            Came::Answer(&mail_inventory("pending", provider, pending)),
            NOW,
        );
        assert!(matches!(
            states(&only(&all)).as_slice(),
            [PlaceState::Pending { since: Some(1), .. }]
        ));
        let asks = all.press_id(&key(0), provider, ID);
        for ask in asks {
            let _ = all.heard(ask.id, Came::Answer(&unchanged("pending")), NOW);
        }
        assert_eq!(all.asking(), None);
        assert!(all.confirm(ready.id, &ready.choices[0]).is_empty());
    }
}

#[test]
fn same_id_in_another_provider_has_its_own_tap() {
    let modules = PROVIDERS.map(|pair @ (provider, _)| module(provider, &[mail_row(pair, false)]));
    let body = answer("both", &modules);
    let mut all = read(&body);
    let mut calls = Vec::new();
    for (provider, _) in PROVIDERS {
        let asked = review(&mut all, provider, &body);
        let sent = all.confirm(asked.id, &asked.choices[0]);
        assert_eq!(sent.len(), 1);
        let call = &sent[0];
        assert_eq!(call.computer, key(0));
        assert_eq!(
            serde_json::from_str::<Value>(&call.params).unwrap(),
            json!({"module": provider, "id": ID})
        );
        assert!(all.press_id(&key(0), provider, ID).is_empty());
        calls.push(call.id);
    }
    assert_ne!(calls[0], calls[1]);
    let _ = all.ended(calls[0], End::NotSent);
    assert!(all.press_id(&key(0), PROVIDERS[1].0, ID).is_empty());
    assert_eq!(all.press_id(&key(0), PROVIDERS[0].0, ID).len(), 1);
}

#[test]
fn a_partial_or_ambiguous_mail_inventory_invalidates_the_reviewed_yes() {
    for pair @ (provider, _) in PROVIDERS {
        let first = mail_row(pair, false);
        let original = mail_inventory("first", provider, first.clone());
        let conflict = with(
            first.clone(),
            json!({"scope_label":"Different rule with that id"}),
        );
        for listing in [
            module(provider, &[first.clone(), conflict]),
            with(module(provider, &[first]), json!({"incomplete":true})),
        ] {
            let mut all = read(&original);
            let old = review(&mut all, provider, &original);
            hears(&mut all, 0, &answer("partial", &[listing]), NOW);
            assert!(
                all.confirm(old.id, &old.choices[0]).is_empty(),
                "{provider}"
            );
        }
    }
}

#[test]
fn changed_mail_terms_in_either_provider_invalidate_the_reviewed_yes() {
    for pair @ (provider, _) in PROVIDERS {
        let row = mail_row(pair, false);
        let original = mail_inventory("first", provider, row.clone());
        let mut other_account = row.clone();
        other_account["email_scope"]["account"]["address"] = json!(SENDER);
        other_account["email_scope"]["from"] = json!([SENDER]);
        for (name, change) in [
            ("account", other_account),
            ("effect", with(row.clone(), json!({"effect": "deny"}))),
            ("scope", without(row.clone(), "scope")),
            ("terms", without(row.clone(), "email_scope")),
            ("pending", with(row.clone(), json!({"revoke_pending": {}}))),
            (
                "provider",
                with(row.clone(), json!({"module": "other-provider"})),
            ),
        ] {
            let mut all = read(&original);
            let old = review(&mut all, provider, &original);
            hears(
                &mut all,
                0,
                &mail_inventory("second", provider, change),
                NOW,
            );
            assert!(
                all.confirm(old.id, &old.choices[0]).is_empty(),
                "{provider}: {name}"
            );
        }
    }
}

#[test]
fn malformed_incomplete_markers_warn_and_never_prove_a_complete_mail_list() {
    let rows = [mail_row(PROVIDERS[0], false)];
    let module = module("plexus", &rows);
    for (marker, whole) in [
        (None, true),
        (Some(json!(false)), true),
        (Some(json!(true)), false),
        (Some(json!("true")), false),
        (Some(json!(1)), false),
        (Some(Value::Null), false),
    ] {
        let mut input = module.clone();
        if let Some(value) = &marker {
            input["incomplete"] = value.clone();
        }
        let body = answer("v", &[input]);
        let listed = listed_mail_rules(&body, "plexus").expect("readable module");
        assert_eq!(listed.rules.len(), 1);
        assert_eq!(listed.is_whole, whole, "incomplete: {marker:?}");
        let all = read(&body);
        assert_eq!(
            all.page().notes.iter().any(|note| matches!(note,
                Note::ModuleIncomplete { computer, module } if computer.key == key(0) && &*module.id == "plexus")),
            !whole,
            "incomplete: {marker:?}",
        );
    }
}

#[test]
fn canonical_lookalikes_are_distinct_mail_terms() {
    let composed = "café@example.test";
    let decomposed = "cafe\u{301}@example.test";
    assert_ne!(composed.as_bytes(), decomposed.as_bytes());
    for pair @ (provider, _) in PROVIDERS {
        let mut send = mail_row(pair, false);
        send["email_scope"]["account"]["address"] = json!(composed);
        send["email_scope"]["from"] = json!([decomposed]);
        let mismatched = read(&mail_inventory("mismatch", provider, send.clone()));
        assert!(matches!(
            only(&mismatched).mail,
            Some(Mail::Unreadable { .. })
        ));
        send["email_scope"]["from"] = json!([composed, decomposed]);
        let shown = only(&read(&mail_inventory("both", provider, send)));
        let Some(Mail::Rule(terms)) = shown.mail else {
            panic!("both byte-distinct senders must fit")
        };
        assert_eq!(&*terms.from, [text(composed), text(decomposed)]);

        let mut reply = mail_row(pair, true);
        reply["email_scope"]["from"] = json!([composed]);
        let original = mail_inventory("original", provider, reply.clone());
        let mut all = read(&original);
        let old = review(&mut all, provider, &original);
        reply["email_scope"]["from"] = json!([decomposed]);
        hears(
            &mut all,
            0,
            &mail_inventory("updated", provider, reply),
            NOW,
        );
        assert!(all.confirm(old.id, &old.choices[0]).is_empty());
        let current = question(&all);
        assert_ne!(current.id, old.id);
        let Some(Mail::Rule(terms)) = current.mail else {
            panic!("new reply terms")
        };
        assert_eq!(terms.to, MailTo::RepliesTo(text(decomposed)));
    }

    let mut row = mail_row(PROVIDERS[0], true);
    row["email_scope"]["connection_id"] = json!("café");
    let original = mail_inventory("original", "plexus", row.clone());
    let mut all = read(&original);
    let old = review(&mut all, "plexus", &original);
    row["email_scope"]["connection_id"] = json!("cafe\u{301}");
    hears(&mut all, 0, &mail_inventory("updated", "plexus", row), NOW);
    assert!(all.confirm(old.id, &old.choices[0]).is_empty());
    let Some(Mail::Rule(terms)) = question(&all).mail else {
        panic!("new connection")
    };
    assert_eq!(terms.connection, Some(text("cafe\u{301}")));
}
