//! The recorded answers, as a text that a person can read through.

use std::{collections::BTreeSet, fmt::Write, fs, path::Path};

use crate::support::*;

/// `pages.txt` has what the page makes of each answer that was recorded. After a change that is meant,
/// `PHONE_PROJECT_PAGES=write` writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let mut operations = BTreeSet::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let list = fs::read_to_string(root.join("SHA256SUMS")).expect("the list of the samples");
    let files: Vec<&str> = list.lines().map(|line| &line[66..]).collect();
    assert_eq!(files.len(), 51);
    for file in files {
        let sample = fs::read(root.join(file)).expect("a sample");
        let sample: Value = serde_json::from_slice(&sample).expect("JSON");
        writeln!(pages, "== {file}").unwrap();
        for record in sample.as_array().expect("a list of records") {
            let (operation, params) = asked(record);
            // The rest of a file is about other pages.
            let Some(shown) = shown(operation, params, &record["reply"]) else {
                continue;
            };
            operations.insert(operation.to_owned());
            let name = record.get("case").or(record.get("phase"));
            let name = name.and_then(Value::as_str).unwrap_or("-");
            writeln!(pages, "-- {name}: {operation} {params}\n{shown}").unwrap();
        }
        pages.push('\n');
    }
    pages.push_str("== End of recorded pages\n");
    assert_eq!(operations.len(), 9, "{operations:?}");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_PROJECT_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// The samples have two shapes.
fn asked(record: &Value) -> (&str, &Value) {
    let request = &record["request"];
    let operation = record.get("op").or(record.get("method"));
    match operation.and_then(Value::as_str) {
        Some(operation) => (operation, request),
        None => (
            request["method"].as_str().unwrap_or_default(),
            &request["params"],
        ),
    }
}

/// A code in place of an answer, or the answer itself as it came.
fn came(reply: &Value) -> (Option<&str>, Vec<u8>) {
    let code = reply.get("code").and_then(Value::as_str);
    (code, reply.to_string().into_bytes())
}

/// `None` for a call that this page never makes.
fn shown(operation: &str, params: &Value, reply: &Value) -> Option<String> {
    Some(match operation {
        "enumerate" => {
            let projects = reply["result"]["projects"].as_array().expect("a list");
            let ids = projects
                .iter()
                .map(|one| one["projectId"].as_str().expect("an id"));
            let mut lines = String::new();
            for id in ids {
                let page = after(id, operation, reply);
                writeln!(lines, "{id} {:?}: {:?}", page.name, page.folders).unwrap();
            }
            let page = after("pj-elsewhere", operation, reply);
            assert!(page.is_gone);
            lines
        }
        "project.kinds" => {
            let page = after("p", operation, reply);
            let choices = page.kinds.unwrap_or_default();
            lines(choices.iter().map(|choice| &choice.subject))
        }
        "catalog.installed" => installed_page(reply),
        "project.get_domain" => {
            let project = params["project_id"].as_str().expect("an id");
            format!("{:?}\n", after(project, operation, reply).kind)
        }
        "project.get_pack" => {
            let project = params["project_id"].as_str().expect("an id");
            format!("{:?}\n", after(project, operation, reply).pack)
        }
        "project.pack_change_preview" => previewed(params, reply),
        "project.set_domain" | "project.set_pack" | "project.clear_pack" => {
            changed(operation, params, reply)
        }
        _ => return None,
    })
}

fn lines<T: std::fmt::Debug>(all: impl Iterator<Item = T>) -> String {
    all.fold(String::new(), |mut lines, one| {
        writeln!(lines, "{one:?}").unwrap();
        lines
    })
}

/// The page of a project without a kind and a pack that has heard this answer.
fn after(project: &str, operation: &str, reply: &Value) -> Page {
    let mut page = Project::new(project, "studio");
    page.set_offers(ALL);
    for ask in page.read().asks {
        let todo = if ask.operation == operation {
            match came(reply) {
                (Some(code), _) => page.heard(ask.id, Came::Refused(code)),
                (None, body) => page.heard(ask.id, Came::Answer(&body)),
            }
        } else {
            match ask.operation {
                "project.get_domain" => hears(
                    &mut page,
                    ask.id,
                    &Ok(json!({"project_id": project, "domain": null})),
                ),
                "project.get_pack" => hears(
                    &mut page,
                    ask.id,
                    &Ok(json!({"project_id": project, "state": "unset"})),
                ),
                _ => continue,
            }
        };
        assert_eq!(todo.unexpected, None);
    }
    page.page()
}

/// For each kind that a pack in the list is made for, what can be chosen for a project of that kind.
fn installed_page(reply: &Value) -> String {
    let rows = reply["result"]["packages"].as_array().expect("a list");
    let served = rows
        .iter()
        .filter_map(|row| row["memory_profile"]["serves"].as_array());
    let mut kinds: BTreeSet<&str> = served.flatten().filter_map(Value::as_str).collect();
    kinds.insert("@example/another");
    let mut text = String::new();
    for kind in kinds {
        let mut page = Project::new(PROJECT, "studio");
        page.set_offers(ALL);
        for ask in page.read().asks {
            let answer = match ask.operation {
                "project.get_domain" => json!({"project_id": PROJECT, "domain": kind}),
                "project.get_pack" => json!({"project_id": PROJECT, "state": "unset"}),
                "catalog.installed" => reply["result"].clone(),
                _ => continue,
            };
            assert_eq!(hears(&mut page, ask.id, &Ok(answer)).unexpected, None);
        }
        let packs = page.page().packs.unwrap_or_default();
        let packs = lines(packs.iter().map(|choice| &choice.subject));
        writeln!(text, "for {kind}:\n{packs}").unwrap();
    }
    text
}

/// A project that stands as the preview says, whose person has just chosen what the preview is about. Gives what they read, and
/// checks that the phone asks as the recorded phone did.
fn previewed(params: &Value, reply: &Value) -> String {
    let mut reply = reply.clone();
    let wish = wished(params, &reply["result"]["target_pack"]["version"]);
    let mut text = String::new();
    if let Some(result) = reply.get_mut("result")
        && !result["current_pack"].is_null()
        && result["current_pack"]["name"] == result["target_pack"]["name"]
    {
        // Nobody can choose the pack that is chosen already, so the project has none here. The rest of the answer counts.
        result["current_pack"] = Value::Null;
        text.push_str("without a pack before: ");
    }
    let (mut page, _) = about_to(&wish, params, &reply["result"]["current_pack"]);
    let todo = page.choose(&wish);
    let Some(ask) = todo.asks.first() else {
        // The project keeps the pack that was chosen for it, and nobody has to be asked.
        return format!("without asking: {:?}\n", page.page().step);
    };
    let mut expected = params.clone();
    if let Wish::Pack(pack) = &wish {
        // The phone always names the version whose meaning the person reads.
        expected["version"] = (*pack.version).into();
    }
    let ours: Value = serde_json::from_str(&ask.params).expect("JSON");
    // One with a kind and a pack together was only recorded for its refusal. The phone never asks like that.
    if reply["code"] != "invalid_params" {
        assert_eq!(ours, expected);
    }
    let todo = match came(&reply) {
        (Some(code), _) => page.heard(ask.id, Came::Refused(code)),
        (None, body) => page.heard(ask.id, Came::Answer(&body)),
    };
    assert_eq!(todo.unexpected, None);
    match page.page().step {
        Some(Step::Ask(question)) => writeln!(text, "{:?}", question.meaning).unwrap(),
        step => writeln!(text, "{step:?}").unwrap(),
    }
    text
}

fn wished(params: &Value, version: &Value) -> Wish {
    let text = |value: &Value| value.as_str().map(str::to_owned);
    if let Some(name) = params.get("name") {
        let version = text(&params["version"]).or(text(version));
        Wish::Pack(pack_id(
            &text(name).expect("a name"),
            &version.unwrap_or("1.0.0".into()),
        ))
    } else if let Some(kind) = params.get("domain") {
        Wish::Kind(kind.as_str().map(Into::into))
    } else {
        Wish::DefaultPack
    }
}

/// A page on which this can be chosen.
fn about_to(wish: &Wish, params: &Value, current: &Value) -> (Project, Value) {
    let project = params["project_id"].as_str().expect("an id");
    let mut page = Project::new(project, "studio");
    page.set_offers(ALL);
    let mut current = current.clone();
    if current.is_null() && *wish == Wish::DefaultPack {
        current = json!({"name": "@example/former", "version": "1.0.0"});
    }
    let pack = match &current {
        Value::Null => json!({"project_id": project, "state": "unset"}),
        pack => json!({"project_id": project, "state": "set", "pack": pack}),
    };
    let now = match wish {
        // To take a kind away there has to be one.
        Wish::Kind(None) => json!("@example/before"),
        Wish::Kind(Some(_)) => Value::Null,
        _ => json!("@example/before"),
    };
    let kinds = match wish {
        Wish::Kind(Some(kind)) => json!([{"domain": **kind}]),
        _ => json!([{"domain": "@example/before"}]),
    };
    let packages = match wish {
        Wish::Pack(pack) => {
            json!([installed(
                &pack.name,
                &pack.version,
                &json!(["@example/before"])
            )])
        }
        _ => json!([]),
    };
    let state = json!({"kind": now, "pack": pack, "kinds": kinds, "packages": packages});
    let todo = page.read();
    for ask in todo.asks {
        answer_from(&mut page, &ask, project, &state);
    }
    (page, state)
}

fn answer_from(page: &mut Project, ask: &Ask, project: &str, state: &Value) -> Option<Call> {
    let answer = match ask.operation {
        "project.get_domain" => json!({"project_id": project, "domain": state["kind"]}),
        "project.get_pack" => state["pack"].clone(),
        "project.kinds" => json!({"kinds": state["kinds"]}),
        "catalog.installed" => json!({"packages": state["packages"]}),
        _ => return None,
    };
    let todo = hears(page, ask.id, &Ok(answer));
    assert_eq!(todo.unexpected, None);
    todo.call
}

/// The person has said yes to what was recorded. Gives how it ends, and checks the request with the key of `phone-changes`.
fn changed(operation: &str, params: &Value, reply: &Value) -> String {
    let wish = wished(params, &reply["result"]["pack"]["version"]);
    let project = params["project_id"].as_str().expect("an id");
    let (mut page, state) = about_to(&wish, params, &Value::Null);
    let todo = page.choose(&wish);
    if let Some(ask) = todo.asks.first() {
        let target = match &wish {
            Wish::Pack(pack) => json!({"name": *pack.name, "version": *pack.version}),
            _ => Value::Null,
        };
        let current = &state["pack"]["pack"];
        let answer = json!({
            "project_id": project, "current_pack": current, "target_pack": target, "affected": 0,
            "default": {"state": "chosen", "selected_by": "bundled_default", "name": BUILT_IN, "version": "1.0.0"},
        });
        assert_eq!(hears(&mut page, ask.id, &Ok(answer)).unexpected, None);
    }
    let Some(Step::Ask(question)) = page.page().step else {
        panic!("a question: {:?}", page.page().step);
    };
    let asks = page.confirm(question.id).asks;
    let calls: Vec<Call> = (asks.iter())
        .filter_map(|ask| answer_from(&mut page, ask, project, &state))
        .collect();
    let [call] = &calls[..] else {
        panic!("one change");
    };
    let key = params["request_key"].as_str().expect("a key");
    let (ours, sent) = request(&call.change, key);
    let mut expected = params.clone();
    if let Wish::Pack(pack) = &wish {
        expected["version"] = (*pack.version).into();
    }
    let mut sent: Value = serde_json::from_str(&sent).expect("JSON");
    sent["project_id"] = project.into();
    assert_eq!((ours, sent), (operation, expected));

    let todo = match came(reply) {
        (Some(code), _) => page.ended(call.id, End::Refused(code)),
        (None, body) => page.ended(call.id, End::Answer(&body)),
    };
    assert_eq!(todo.unexpected, None);
    let page = page.page();
    let Some(Step::Ended { ending, .. }) = page.step else {
        panic!("it has ended: {:?}", page.step);
    };
    format!("{ending:?}\nkind {:?}\npack {:?}\n", page.kind, page.pack)
}
