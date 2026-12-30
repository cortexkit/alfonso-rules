//! One row of an answer: what is read of it, and what isn't understood.

use crate::support::*;

#[test]
fn vault_next_scope_labels_distinguish_signing_in_from_filling() {
    let vectors: Value = serde_json::from_str(include_str!(
        "../../fixtures/secret-sign-in-release-v1/samples.json"
    ))
    .unwrap();
    for case in vectors.as_array().unwrap() {
        let listed = case["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|step| step["step"] == "listed")
            .unwrap();
        let rows = listed["rows_of_permissions_list"].as_array().unwrap();
        let now = listed["at_ms"].as_i64().unwrap();
        let mut all = paired(1);
        all.set_fonsos(vec![fonso("review-agent", "Review", 0)]);
        hears(
            &mut all,
            0,
            &answer("v1", &[module("claustrum", rows)]),
            now,
        );
        let holders = all.page().holders;
        let [holder] = &holders[..] else {
            panic!("{holders:?}");
        };
        let page = all.holder(&holder.key, now);
        let [shown] = &page.rows[..] else {
            panic!("{page:?}");
        };
        let expected = if case["case"] == "older_permission_for_the_use_alone" {
            "fill review-login on https://x.test"
        } else {
            "sign in to https://x.test with review-login"
        };
        assert_eq!(shown.sentence.as_ref().unwrap().as_str(), expected);
    }
}

#[test]
fn a_row_has_what_a_person_reads() {
    let row = only(&one_with(&[with(
        row("a"),
        json!({"group": "danger", "methods": ["GET", "HEAD"]}),
    )]));
    assert_eq!(row.subject.as_str(), "key a");
    assert_eq!(row.sentence.unwrap().as_str(), "use a for the weather");
    assert_eq!(*row.module.name, *"Credential Vault");
    assert_eq!(row.methods.join(" "), "GET HEAD");
    assert!(row.broad);
    assert_eq!((row.effect, row.offer), (Effect::Allowed, Offer::Revoke));
    assert_eq!(row.places[0].computer.name, text("studio"));
    assert_eq!(row.places[0].seen, Seen::WithTheList);
    assert_eq!(
        row.ends,
        Ends {
            at: None,
            over: false,
            with: None
        }
    );
}

#[test]
fn a_sentence_that_says_the_same_as_the_subject_is_left_out() {
    let same = only(&one_with(&[with(
        row("a"),
        json!({"scope_label": "key a"}),
    )]));
    assert_eq!(same.sentence, None);
    let nameless = only(&one_with(&[with(row("a"), json!({"subject_label": " "}))]));
    assert_eq!(nameless.subject.as_str(), "use a for the weather");
}

#[test]
fn characters_that_mislead_are_spaces() {
    let row = only(&one_with(&[with(
        row("a"),
        json!({"subject_label": "read\u{202e}\nall \u{1f469}\u{200d}\u{1f680}"}),
    )]));
    assert_eq!(row.subject.as_str(), "read  all \u{1f469}\u{200d}\u{1f680}");
}

#[test]
fn what_is_unknown_keeps_its_row() {
    for (what, effect) in [
        (json!({"scope": "a_scope_of_tomorrow"}), Effect::Allowed),
        (
            json!({"group": "new", "source": 7, "granted_at_bound": []}),
            Effect::Allowed,
        ),
        (json!({"methods": "GET"}), Effect::Allowed),
        (json!({"effect": "deny"}), Effect::Refused),
        (json!({"effect": "hold_for_review"}), Effect::Unknown),
        (json!({"effect": null}), Effect::Unknown),
        (json!({"effect": ["deny"]}), Effect::Unknown),
        (
            json!({"fleet": {"grant_id": "short", "row_key": "r"}}),
            Effect::Allowed,
        ),
        (json!({"revoke_pending": 5}), Effect::Allowed),
    ] {
        let row = only(&one_with(&[with(row("a"), what.clone())]));
        assert_eq!(row.effect, effect, "{what}");
        let offer = match effect {
            Effect::Allowed => Offer::Revoke,
            Effect::Refused => Offer::AllowAgain,
            Effect::Unknown => Offer::OnComputer,
        };
        assert_eq!(row.offer, offer, "{what}");
    }
    let new = one_with(&[held_by(
        "a",
        json!({"kind": "schedule", "label": "Every morning"}),
    )]);
    let row = only(&new);
    assert_eq!(row.holder, HolderKey::Others);
    assert_eq!(row.held_by.unwrap().as_str(), "Every morning");
    assert_eq!(row.offer, Offer::Revoke);
}

#[test]
fn a_refusal_is_never_broad() {
    let row = only(&one_with(&[with(
        row("a"),
        json!({"effect": "deny", "group": "danger"}),
    )]));
    assert!(!row.broad);
}

/// "Ada alone" would be a claim about who has it.
#[test]
fn workers_is_a_yes_or_no_or_the_row_cannot_be_read() {
    let of = |workers: Value| {
        let holder = json!({"kind": "agent", "agent_id": "ada", "workers": workers});
        one_with(&[with(row("a"), json!({"holder": holder}))])
    };
    for no in [json!(null), json!(false)] {
        assert_eq!(only(&of(no)).holder, HolderKey::Fonso("ada".into()));
    }
    assert_eq!(
        only(&one_with(&[row("a")])).holder,
        HolderKey::Fonso("ada".into())
    );
    assert_eq!(
        only(&of(json!(true))).holder,
        HolderKey::FonsoAndWorkers("ada".into())
    );
    for unclear in [json!(1), json!("true"), json!([]), json!({})] {
        let all = of(unclear);
        assert!(all_rows(&all).is_empty());
        assert!(matches!(
            all.page().notes[..],
            [Note::RowsUnreadable { count: 1, .. }]
        ));
    }
}

#[test]
fn a_row_that_cannot_be_read_is_counted_and_costs_no_other() {
    let long = "x".repeat(2_000);
    let rows = [
        row("a"),
        json!(7),
        without(row("b"), "id"),
        with(row("c"), json!({"id": long})),
        with(row("d"), json!({"module": "another"})),
        with(row("e"), json!({"holder": null})),
        with(row("f"), json!({"holder": {"kind": ""}})),
        without(row("g"), "scope"),
        with(row("h"), json!({"subject_label": 1})),
        with(row("i"), json!({"subject_label": "", "scope_label": ""})),
        // Nobody could say which of the two a revoke would end.
        with(row("a"), json!({"subject_label": "something else"})),
        row("z"),
    ];
    let all = one_with(&rows);
    assert_eq!(subjects(&all), ["key a", "key z"]);
    let page = all.page();
    let [
        Note::RowsUnreadable {
            computer,
            module,
            count: 10,
        },
    ] = &page.notes[..]
    else {
        panic!("{:?}", page.notes);
    };
    assert_eq!((&*computer.name, &*module.id), ("studio", "vault"));
}

#[test]
fn a_member_that_is_there_twice_counts_as_unclear() {
    let twice = row("a")
        .to_string()
        .replacen('{', r#"{"effect":"deny","effect":"allow","#, 1);
    let body = format!(
        r#"{{"version":"v","modules":[{{"module":"vault","status":"ok","grants":[{twice}]}}]}}"#
    );
    let mut all = paired(1);
    hears(&mut all, 0, body.as_bytes(), NOW);
    assert_eq!(only(&all).effect, Effect::Unknown);
}

#[test]
fn a_row_that_is_unclear_about_the_workers_is_counted_and_not_guessed() {
    let page = |workers: &str| {
        let row = held_by("a", json!({"kind": "agent", "agent_id": "ada"}))
            .to_string()
            .replacen(
                r#""kind":"agent""#,
                &format!(r#""kind":"agent"{workers}"#),
                1,
            );
        let body = format!(
            r#"{{"version":"v","modules":[{{"module":"vault","status":"ok","grants":[{row}]}}]}}"#
        );
        let mut all = paired(1);
        hears(&mut all, 0, body.as_bytes(), NOW);
        all.page()
    };
    let holder = |workers: &str| page(workers).holders[0].key.clone();
    assert_eq!(holder(""), HolderKey::Fonso("ada".into()));
    let both = HolderKey::FonsoAndWorkers("ada".into());
    assert_eq!(holder(r#","workers":true"#), both);
    // "Ada" alone would be a guess, and nobody would see that her workers have it, too.
    for unclear in [r#","workers":false,"workers":true"#, r#","workers":"yes""#] {
        let page = page(unclear);
        assert!(page.holders.is_empty(), "{unclear}");
        let [Note::RowsUnreadable { count: 1, .. }] = &page.notes[..] else {
            panic!("{unclear}: {:?}", page.notes);
        };
    }
}

#[test]
fn rules_for_apps_and_websites_are_removed_like_all_others() {
    let rule = |module: &str, effect: Value| {
        let row = with(row("a"), json!({"module": module, "scope": "action_rule"}));
        let row = with(row, effect);
        let mut all = paired(1);
        hears(
            &mut all,
            0,
            &answer("v", &[self::module(module, &[row])]),
            NOW,
        );
        only(&all).offer
    };
    for module in ["plexus", "cerebellum"] {
        assert_eq!(rule(module, json!({})), Offer::Revoke);
        assert_eq!(rule(module, json!({"effect": "deny"})), Offer::AllowAgain);
        let unknown = json!({"effect": "hold_for_review"});
        assert_eq!(rule(module, unknown), Offer::OnComputer);
    }
}

#[test]
fn an_end_that_has_passed_is_said_and_the_row_stays() {
    let mut all = one_with(&[with(row("a"), json!({"expires_at_ms": NOW + HOUR}))]);
    let ada = HolderKey::Fonso("ada".into());
    let page = all.holder(&ada, NOW);
    assert_eq!(
        page.rows[0].ends,
        Ends {
            at: Some(NOW + HOUR),
            over: false,
            with: None
        }
    );
    assert_eq!(page.changes_at, Some(NOW + HOUR));
    is_silent(&mut all, 0);
    let page = all.holder(&ada, NOW + HOUR);
    assert!(page.rows[0].ends.over);
    assert_eq!(page.rows[0].offer, Offer::Revoke);
    assert_eq!(page.changes_at, None);
}

#[test]
fn a_permission_can_end_with_its_holder() {
    let ends = |row: Value| only(&one_with(&[row])).ends.with;
    let with_holder = json!({"ends_with_holder": true});
    let worker = with(
        row("a"),
        json!({"holder": {"kind": "worker", "agent_id": "ada", "scope_ref": "s"}}),
    );
    assert_eq!(
        ends(with(worker.clone(), with_holder.clone())),
        Some(EndsWith::Worker)
    );
    assert_eq!(ends(worker), None);
    assert_eq!(ends(with(row("a"), with_holder)), Some(EndsWith::Itself));
    let flow = held_by(
        "a",
        json!({"kind": "flow", "flow_id": "f", "flow_version": 3}),
    );
    assert_eq!(ends(flow.clone()), Some(EndsWith::FlowVersion));
    assert_eq!(ends(with(flow, json!({"expires_at_ms": NOW}))), None);
}

fn mail_row(scope: Value) -> Value {
    let row = with(
        row("m"),
        json!({"module": "cerebellum", "scope": "email_send"}),
    );
    with(row, json!({"email_scope": scope}))
}

fn apple(recipients: Value) -> Value {
    json!({
        "method": "apple_mail", "computer": MACHINES[0], "account": {"address": "ada@post.test", "mail_account_id": "m1"},
        "from": ["ada@post.test"], "recipients": recipients,
    })
}

fn mail(row: Value) -> Mail {
    let mut all = paired(1);
    hears(
        &mut all,
        0,
        &answer("v", &[module("cerebellum", &[row])]),
        NOW,
    );
    let row = only(&all);
    assert_eq!(
        row.offer,
        Offer::Revoke,
        "an unreadable rule can still be ended"
    );
    row.mail.expect("a rule about mail")
}

#[test]
fn a_mail_rule_says_who_writes_to_whom() {
    let Mail::Rule(rule) = mail(mail_row(apple(
        json!({"kind": "domain", "value": "x.test"}),
    ))) else {
        panic!("it can be read");
    };
    assert_eq!(*rule.account, *"ada@post.test");
    assert!(rule.from.is_empty(), "one sender is the account");
    assert_eq!(rule.to, MailTo::AnyoneAt("x.test".into()));
    assert_eq!((rule.connection, rule.sent_from), (None, None));

    let two = with(
        apple(json!({"kind": "anyone"})),
        json!({"from": ["ada@post.test", "a@post.test"], "computer": MACHINES[1]}),
    );
    let Mail::Rule(rule) = mail(mail_row(two)) else {
        panic!("it can be read");
    };
    assert_eq!(rule.from.len(), 2);
    assert_eq!(rule.to, MailTo::Anyone);
    assert_eq!(
        *rule.sent_from.expect("another computer").short_id,
        *"00000000"
    );
}

#[test]
fn a_mail_rule_with_anything_unknown_in_it_cannot_be_read() {
    let anyone = json!({"kind": "anyone"});
    for scope in [
        json!(null),
        json!("anyone"),
        with(apple(anyone.clone()), json!({"only_on_mondays": true})),
        with(apple(anyone.clone()), json!({"method": "gmail"})),
        with(apple(anyone.clone()), json!({"computer": "studio"})),
        with(apple(anyone.clone()), json!({"from": []})),
        with(apple(anyone.clone()), json!({"from": ["bo@post.test"]})),
        with(
            apple(anyone.clone()),
            json!({"from": ["ada@post.test", "ada@post.test"]}),
        ),
        with(
            apple(anyone.clone()),
            json!({"account": {"address": "ada@post.test"}}),
        ),
        apple(json!({"kind": "anyone", "value": null})),
        apple(json!({"kind": "contacts"})),
        apple(json!({"kind": "exact", "value": "a@b@c"})),
        apple(json!({"kind": "exact", "value": "a\u{202e}@b.test"})),
        apple(json!({"kind": "domain", "value": "X.test"})),
        apple(json!({"kind": "replies"})),
    ] {
        let row = mail_row(scope.clone());
        assert_eq!(mail(row), Mail::Unreadable { id: "m".into() }, "{scope}");
    }
    assert_eq!(
        mail(without(mail_row(json!(1)), "email_scope")),
        Mail::Unreadable { id: "m".into() }
    );
}

/// Each computer has its own programs, so one of two can have a module that doesn't work. It's still one permission, and still in force.
#[test]
fn what_keeps_it_from_working_stands_at_its_own_computer() {
    let why = "The module runs, but it isn't in your chats.";
    let broken = json!({"problem": {"reason": "answer_unusable", "text": why}});
    let both = ["applied"; 2];
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v", &[shared("a", &both)]), NOW);
    let sick = vault("v", &[with(shared("a", &both), broken)]);
    hears(&mut all, 1, &sick, NOW);
    let problems = |all: &Permissions| -> Vec<Option<String>> {
        let row = only(all);
        assert!(row.counts);
        assert_eq!(row.offer, Offer::Revoke);
        let says = |place: &Place| Some(place.problem.as_ref()?.as_str().to_owned());
        row.places.iter().map(says).collect()
    };
    assert_eq!(problems(&all), [None, Some(why.to_owned())]);
    assert_eq!(all.search("isn't in your chats", NOW).len(), 1);

    hears(&mut all, 1, &vault("v2", &[shared("a", &both)]), NOW);
    assert_eq!(problems(&all), [None, None]);
}

/// The reason is a word for tests, and the vocabulary is open.
#[test]
fn a_problem_without_a_text_says_nothing() {
    for none in [
        json!({"problem": {"reason": "not_answering"}}),
        json!({"problem": {"reason": "not_answering", "text": " "}}),
        json!({"problem": {"reason": "not_answering", "text": 5}}),
        json!({"problem": "not_answering"}),
        json!({"problem": null}),
    ] {
        let all = one_with(&[with(row("a"), none.clone())]);
        assert_eq!(only(&all).places[0].problem, None, "{none}");
    }
}
