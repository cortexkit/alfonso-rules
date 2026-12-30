//! A search looks through everything.

use crate::support::*;

fn found(all: &Permissions, text: &str) -> Vec<String> {
    let found = all.search(text, NOW);
    assert!(found.iter().all(|one| !one.rows.is_empty()));
    found
        .iter()
        .flat_map(|one| &one.rows)
        .map(|row| row.subject.as_str().to_owned())
        .collect()
}

#[test]
fn it_finds_words_on_the_row_and_around_it() {
    let mut all = paired(2);
    let zoe = with(
        row("c"),
        json!({"agent_id": "zoe", "holder": {"kind": "agent", "agent_id": "zoe"}}),
    );
    let service = held_by(
        "d",
        json!({"kind": "module", "module_id": "broca", "label": "Model Runner"}),
    );
    let rows = [
        with(
            row("a"),
            json!({"subject_label": "Github", "methods": ["GET"]}),
        ),
        row("b"),
        zoe,
        service,
    ];
    hears(&mut all, 0, &vault("v", &rows), NOW);
    hears(&mut all, 1, &vault("v", &[row("e")]), NOW);
    all.set_fonsos(vec![fonso("ada", "Ada", 0), fonso("zoe", "Zoë", 0)]);
    for (text, subjects) in [
        ("GITHUB", &["Github"][..]),
        ("hub  weather", &["Github"]),
        ("weather hub", &["Github"]),
        ("zoe", &["key c"]),
        ("ZOË key", &["key c"]),
        ("ada", &["Github", "key b", "key e"]),
        ("ada github", &["Github"]),
        ("zoe github", &[]),
        ("runner", &["key d"]),
        ("get", &["Github"]),
        ("mbp", &["key e"]),
        ("credential zoe", &["key c"]),
        ("nothing", &[]),
        ("  ", &[]),
        ("", &[]),
    ] {
        assert_eq!(found(&all, text), subjects, "{text:?}");
    }
    let ada = &all.search("github", NOW)[0];
    assert_eq!(ada.holder.count, 3, "the number is that of the holder");
}

#[test]
fn it_finds_an_address_of_a_mail_rule() {
    let scope = json!({
        "method": "apple_mail", "computer": MACHINES[0], "account": {"address": "ada@post.test", "mail_account_id": "m"},
        "from": ["ada@post.test"], "recipients": {"kind": "domain", "value": "x.test"},
    });
    let rule = with(
        row("m"),
        json!({"module": "cerebellum", "scope": "email_send", "email_scope": scope}),
    );
    let mut all = paired(1);
    hears(
        &mut all,
        0,
        &answer("v", &[module("cerebellum", &[rule])]),
        NOW,
    );
    assert_eq!(found(&all, "x.test"), ["key m"]);
    assert_eq!(found(&all, "ada@post"), ["key m"]);
}

#[test]
fn it_finds_an_installed_module_by_its_id_and_a_refusal_by_its_words() {
    let holder = json!({"kind": "installed_module", "module_id": "key-guard", "label": "Mint"});
    let refusal = json!({"effect": "deny", "scope_label": "Mint may not work in your chats"});
    let all = one_with(&[with(held_by("a", holder), refusal), row("b")]);
    for text in ["key-guard", "mint", "not work", "mint guard chats"] {
        assert_eq!(found(&all, text), ["key a"], "{text}");
    }
}

/// The label of a refusal of all computers leaves out with what, and the whole sentence doesn't. An older computer has only the label, and
/// it's one row all the same.
#[test]
fn it_finds_a_refusal_by_its_whole_sentence() {
    let machines = json!(
        MACHINES[..2]
            .iter()
            .map(|id| json!({"machine_id": id, "state": "applied"}))
            .collect::<Vec<_>>()
    );
    let fleet = json!({"deny_id": "d".repeat(32), "record_digest": "e".repeat(64), "row_key": "k", "computers": "fleet", "states": machines});
    let refusal = with(
        row("a"),
        json!({"effect": "deny", "scope_label": "Never to press@post.test", "fleet": fleet}),
    );
    let line = "No Fonso may send email with Gmail to press@post.test.";
    let mut all = paired(2);
    hears(
        &mut all,
        0,
        &vault("v", std::slice::from_ref(&refusal)),
        NOW,
    );
    let said = with(refusal.clone(), json!({"line": line}));
    hears(&mut all, 1, &vault("v", &[said]), NOW);
    assert_eq!(found(&all, "gmail press"), ["key a"]);
    let row = &all.search("gmail", NOW)[0].rows[0];
    assert_eq!(row.places.len(), 2);
    assert_eq!(row.line.as_ref().map(TheirWords::as_str), Some(line));

    // Like the label it's cut, and one on a permission or of another kind says nothing.
    let of = |members: Value| {
        let all = one_with(&[with(refusal.clone(), members)]);
        only(&all).line.map(|line| line.as_str().chars().count())
    };
    let long = of(json!({"line": "x".repeat(5_000)})).expect("a line");
    assert!(long < 5_000, "{long}");
    for none in [
        json!({"line": 5}),
        json!({"line": "  "}),
        json!({"line": line, "effect": "allow"}),
    ] {
        assert_eq!(of(none.clone()), None, "{none}");
    }
}

#[test]
fn a_text_without_end_is_cut() {
    let all = one_with(&[row("a")]);
    assert!(found(&all, &"key ".repeat(100_000)).len() == 1);
}
