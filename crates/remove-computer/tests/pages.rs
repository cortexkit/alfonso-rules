//! Every page in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use remove_computer::{
    Came, Card, Do, KeyList, Keyed, Lock, Offer, Page, Removal, Reply, Say, Signed, Why, offer,
};
use sentences::{Language, Sentence, text};
use serde_json::json;

const LAPTOP: &str = "7b0d47d93427f8311160781c7c733fd89f88970aef490d8aa0ee19a4cb8a1b14";

fn write(name: &str, page: &Page) -> String {
    let mut out = format!("{name}\n");
    let mut line = |mark: &str, sentence: &Sentence| {
        writeln!(out, "  {mark} {}", text(sentence)).unwrap();
    };
    line("title ", &page.title);
    page.text.iter().for_each(|text| line("text  ", text));
    for card in &page.cards {
        match card {
            Card::List { title, points } => {
                line("card  ", title);
                points.iter().for_each(|point| line("    - ", point));
            }
            Card::Lost(title) => line("amber ", title),
            Card::Others {
                title,
                text,
                remove,
            } => [title, text, remove]
                .into_iter()
                .for_each(|sentence| line("others", sentence)),
            Card::Keys {
                title,
                text,
                names,
                open,
            } => {
                line("keys  ", title);
                line("keys  ", text);
                if let Some(names) = names {
                    for row in &names.rows {
                        line(&format!("    - {}:", row.name), row.kind.as_ref().unwrap());
                    }
                    names.more.iter().for_each(|more| line("    + ", more));
                    line("    ? ", &names.incomplete);
                }
                line("keys  ", names.as_ref().map_or(open, |names| &names.open));
            }
        }
    }
    page.lines.iter().for_each(|text| line("line  ", text));
    if let Some(button) = &page.button {
        line(
            if button.works { "button" } else { "busy  " },
            &button.label,
        );
    }
    line("close ", &page.close);
    out
}

fn write_list(list: &KeyList, language: Language) -> String {
    let page = list.page(language);
    let mut out = String::from("the list\n");
    let mut line = |mark: &str, sentence: &str| writeln!(out, "  {mark} {sentence}").unwrap();
    line("title ", &text(&page.title));
    line("text  ", &text(&page.text));
    for row in &page.rows {
        line(if row.changed { "    x " } else { "    - " }, &row.name);
        row.kind.iter().for_each(|kind| line("      ", &text(kind)));
        line("      ", &text(&row.state));
    }
    line("text  ", &text(&page.incomplete));
    line("button", &text(&page.delete));
    if let Some(left) = list.left(language) {
        line("card  ", &text(&left.title));
        line("      ", &text(&left.text));
    }
    out.push('\n');
    out
}

fn keys(count: usize) -> KeyList {
    let all = [
        json!({"domain": "credential", "id": "apikey:openai:build", "kind": "api_key", "name": "OpenAI"}),
        json!({"domain": "credential", "id": "oauth:google", "kind": "account", "name": "Google"}),
        json!({"domain": "secret", "kind": "local_program", "name": "sudo", "computer": "Studio"}),
        json!({"domain": "secret", "kind": "agent_api_key", "name": "build-key"}),
        json!({"domain": "secret", "kind": "site_login", "name": "shop.example.com"}),
        json!({"domain": "secret", "kind": "local_program", "name": "ssh"}),
        json!({"domain": "secret", "kind": "something_new", "name": "deploy-key"}),
    ];
    KeyList::new("Laptop", &json!({"items": all[..count], "more": false})).unwrap()
}

fn answer(removal: &mut Removal, status: u16, body: &str, scope: Option<&str>) {
    let (Do::Ask { number, .. } | Do::Send { number, .. }) = removal.next_step().unwrap() else {
        panic!("not a request")
    };
    let entries = format!("rendezvous:{LAPTOP}");
    let came = Came::Reply(Reply {
        status,
        body: body.as_bytes(),
        scope,
        entries: Some(&entries),
        last_approver: Some("true"),
    });
    removal.came(number, came, 0);
}

fn asked() -> Removal {
    question("account")
}

fn recorded(name: &str) -> serde_json::Value {
    let all: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/phone.json")).unwrap();
    let case = all["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == name)
        .unwrap();
    serde_json::from_str(case["reply"].as_str().unwrap()).unwrap()
}

fn question(scope: &str) -> Removal {
    let mut removal = Removal::new(LAPTOP, 0).unwrap();
    let body = recorded("phone (off): challenge");
    answer(&mut removal, 200, &body.to_string(), Some(scope));
    removal
}

fn sending(scope: &str) -> Removal {
    let mut removal = question(scope);
    removal.press(0);
    let Some(Do::Sign { number, .. }) = removal.next_step() else {
        panic!()
    };
    removal.signed(number, Signed::Body("proof".into()), 0);
    removal
}

fn ended(status: u16, body: &str, scope: &str) -> Removal {
    let mut removal = sending(scope);
    answer(&mut removal, status, body, None);
    removal
}

fn stored(state: &str, scope: &str) -> Removal {
    let mut body = recorded("phone (off): decide");
    body["removal"]["state"] = json!(state);
    body["scope"] = json!(scope);
    body["entries"].as_array_mut().unwrap().truncate(1);
    ended(200, &body.to_string(), scope)
}

fn refusal(status: u16, code: &str) -> Removal {
    ended(status, &json!({ "error": code }).to_string(), "account")
}

fn without_key(lock: Lock) -> Removal {
    let mut removal = Removal::without_key(LAPTOP, 0).unwrap();
    removal.press(0);
    let Some(Do::MakeKey { number }) = removal.next_step() else {
        panic!()
    };
    removal.key_made(number, Keyed::NoLock(lock), 0);
    removal
}

fn pages(language: Language) -> String {
    let mut out = String::new();
    let unreached = {
        let mut removal = Removal::new(LAPTOP, 0).unwrap();
        let Some(Do::Ask { number, .. }) = removal.next_step() else {
            panic!()
        };
        removal.came(number, Came::Lost, 0);
        removal
    };
    let unknown = {
        let mut removal = sending("account");
        for _ in 0..2 {
            answer(&mut removal, 503, "", None);
        }
        removal
    };
    let mut show = |name: &str, removal: &Removal, fonsos: &[&str], keys: Option<&KeyList>| {
        let page = removal.page(&Say {
            language,
            name: "Laptop",
            why: Why::Gone,
            fonsos,
            loses: fonsos.len() == 1,
            keys,
        });
        out.push_str(&write(name, &page));
        out.push('\n');
    };
    let names = ["Cedar", "Mae", "Juniper", "Maple", "Rowan", "Hazel"];
    for (name, removal) in [
        (
            "before the service answered",
            Removal::new(LAPTOP, 0).unwrap(),
        ),
        ("the service didn’t answer", unreached),
        ("no passcode, on an iPhone", without_key(Lock::Passcode)),
        ("no screen lock, on Android", without_key(Lock::ScreenLock)),
        ("the question", asked()),
        ("something changed", refusal(409, "removal_changed")),
        ("too late", refusal(409, "challenge_expired")),
        ("unknown", unknown),
        ("removed", stored("removed", "account")),
        (
            "removed, some devices don’t know it yet",
            stored("retiring", "account"),
        ),
        ("one entry", stored("removed", "entry")),
        ("gone", refusal(404, "target_not_found")),
        ("a phone", refusal(403, "target_not_allowed")),
        ("too many", refusal(429, "rate_limited")),
        ("no key", refusal(403, "action_key_required")),
        ("this phone was removed", refusal(401, "approver_removed")),
        ("refused", refusal(400, "invalid_request")),
    ] {
        show(name, &removal, &[], None);
    }
    for count in [1, 2, 3, 6] {
        show(&format!("{count} Fonsos"), &asked(), &names[..count], None);
    }
    let removed = stored("removed", "account");
    for (name, count) in [("four keys", 4), ("seven keys", 7)] {
        show(name, &removed, &[], Some(&keys(count)));
    }
    for (name, by) in [
        ("it wasn’t me", Some("Juniper’s iPhone")),
        ("it wasn’t me, and the other device has no name", None),
    ] {
        let page = asked().page(&Say {
            language,
            name: "Test Mac",
            why: Why::NotMine { by },
            fonsos: &[],
            loses: false,
            keys: None,
        });
        out.push_str(&write(name, &page));
        out.push('\n');
    }
    let mut list = keys(7);
    for changed in [0, 1] {
        out.push_str(&write_list(&list, language));
        list.press(changed);
    }
    (2..6).for_each(|row| list.press(row));
    out.push_str(&write_list(&list, language));
    list.press(6);
    assert!(list.is_done() && list.left(language).is_none());
    for sentence in [
        Offer::Text,
        Offer::Button,
        Offer::Unpaired,
        Offer::UnpairedLink,
    ] {
        writeln!(out, "{sentence:?}: {}", text(&offer(sentence, language))).unwrap();
    }
    out
}

/// To write the files anew after a change: `WRITE_REMOVAL_PAGES=1 cargo test -p remove-computer --test pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_REMOVAL_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}
