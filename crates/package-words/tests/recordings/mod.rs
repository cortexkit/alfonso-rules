//! The recorded answers of the registry and of real computers, through the rules and through the words.

use std::{
    fs,
    path::{Path, PathBuf},
};

use package_words::{CheckBy, Device, catalog, install, project};
use phone_install as i;
use phone_project as p;
use serde_json::{Value, json};

use crate::{Page, app, by_id, computer};

// The rules' own little phone. The recordings themselves come from its crate, too.
#[allow(dead_code)]
#[path = "../../../phone-catalog/tests/behaviour/support.rs"]
mod phone;

const HERE: &str = "computer";

fn fixtures(name: &str) -> PathBuf {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    crates.join(name).join("fixtures")
}

/// Every JSON file below a folder, in the same order everywhere.
fn files(folder: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all.extend(files(&path));
        } else if path.extension().is_some_and(|ext| ext == "json") {
            all.push(path);
        }
    }
    all.sort();
    all
}

fn sample(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn text_json(value: &Value) -> Option<Value> {
    // A random digest has a name in its place there. A digest has 64 hex digits.
    let mut text = value.as_str()?.to_owned();
    while let Some(at) = text.find("<review-digest-") {
        let end = at + text[at..].find('>')?;
        let number: u64 = text[at + "<review-digest-".len()..end].parse().ok()?;
        text.replace_range(at..=end, &format!("{:064x}", 0xD16E_5700 + number));
    }
    serde_json::from_str(&text).ok()
}

pub(crate) fn show(page: &mut Page) {
    show_catalog(page);
    show_reviews(page);
    show_projects(page);
}

fn show_catalog(page: &mut Page) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let root = fixtures("phone-catalog");
    let mut lists = 0;
    for path in files(&root) {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let mut answers = Vec::new();
        browsed_or_installed(&sample(&path), &mut answers);
        for (is_public, answer) in answers {
            let mut its = phone::Phone::open(1);
            if is_public {
                its.says(0, &phone::installed(&[]));
                its.fetched(phone::Fetched::Answer(200, phone::bytes(&answer)));
            } else {
                its.lists(&[]);
                its.says(0, &answer);
            }
            lists += 1;
            page.case(&format!("Recorded packages · {name}"));
            let list = its.list();
            let says = catalog::page(&list, &phone::View::default(), &app);
            page.maybe(says.empty.as_ref());
            for one in says
                .public
                .iter()
                .chain(says.notes.iter().map(|its| &its.words))
            {
                page.words(one);
            }
            if let Some(switch) = &says.switch {
                page.maybe(switch.status.as_ref());
            }
            for row in &list.rows {
                page.put("·");
                page.row(&catalog::row(row, catalog::Place::List, page.language));
                let its = its.catalog.package(&row.id).unwrap();
                page.package(&catalog::package(&its, &app));
            }
        }
    }
    assert!(lists > 40, "expected the recorded lists: {lists}");
}

/// Whether it's an answer of the registry, and its body.
fn browsed_or_installed(value: &Value, found: &mut Vec<(bool, Value)>) {
    match value {
        Value::Object(members) => {
            if members.get("status") == Some(&json!(200))
                && let Some(body) = members.get("body").and_then(text_json)
            {
                found.push((true, body));
                return;
            }
            let reply = members.get("reply_bytes").and_then(text_json);
            let reply = reply.or_else(|| members.get("reply").cloned());
            if let Some(reply) = reply
                && reply["result"].get("packages").is_some()
            {
                found.push((false, reply));
                return;
            }
            for value in members.values() {
                browsed_or_installed(value, found);
            }
        }
        Value::Array(values) => {
            for value in values {
                browsed_or_installed(value, found);
            }
        }
        _ => {}
    }
}

// ---- Reviews ----

/// One recorded exchange about a review.
struct Exchange {
    case: String,
    operation: String,
    reply: i::Reply,
    /// The review, if the answer is one.
    review: Option<Value>,
}

fn exchanges(path: &Path) -> Vec<Exchange> {
    let rows = sample(path);
    let rows = rows.as_array().map(Vec::as_slice).unwrap_or_default();
    let read = |row: &Value| {
        let request = text_json(row.get("request_bytes")?)?;
        let mut reply = text_json(row.get("reply_bytes")?)?;
        let operation = request["method"].as_str()?.to_owned();
        let case = row["case"].as_str()?.to_owned();
        let is_answer = row["outcome"] == "response";
        let mut review = None;
        let reply = if is_answer {
            let result = reply["result"].take();
            if result["state"] == "review" {
                review = Some(result.clone());
            }
            i::Reply::Answered(json!({ "result": result }).to_string().into_bytes())
        } else {
            let detail = &reply["detail"];
            i::Reply::Refused {
                code: reply["code"].as_str()?.to_owned(),
                detail: (!detail.is_null()).then(|| detail.to_string().into_bytes()),
            }
        };
        Some(Exchange {
            case,
            operation,
            reply,
            review,
        })
    };
    rows.iter().filter_map(read).collect()
}

/// What a person has to tap for this review.
fn asked_for(review: &Value) -> i::Asked {
    let change = &review["change"];
    let subject = &review["subject"];
    let its_from = (review["packages"].as_array().unwrap().iter())
        .find(|its| its["name"] == subject["name"])
        .and_then(|its| its["from_version"].as_str().map(Into::into));
    let (what, its) = if change["update"].is_object() {
        (i::What::Update { from: its_from }, &change["update"])
    } else if change["approve_here"].is_object() {
        (i::What::ApproveHere, &change["approve_here"])
    } else {
        (i::What::Add, &change["add"])
    };
    let or = |name: &str| its[name].as_str().or(subject[name].as_str());
    i::Asked {
        computer: HERE.to_owned(),
        what,
        kind: i::PackageKind::from_word(subject["kind"].as_str().unwrap()),
        name: or("name").unwrap().to_owned(),
        version: or("version").or(its["commit"].as_str()).unwrap().to_owned(),
        content: its["content_sha256"].as_str().map(Into::into),
        title: subject["title"].as_str().map(Into::into),
    }
}

/// The page of a phone that has asked for this and got this answer.
fn page_of(asked: i::Asked, reply: i::Reply) -> i::Page {
    let now = i::Now {
        steady: 0,
        real: 100,
        lasting: 100,
    };
    let (mut install, _) = i::Install::start(Vec::new(), now);
    install.handle(
        i::Event::Computers(vec![i::ComputerName {
            id: HERE.to_owned(),
            name: "studio".to_owned(),
        }]),
        now,
    );
    install.handle(i::Event::Connected(HERE.to_owned(), true), now);
    let orders = install.handle(i::Event::Open(asked), now);
    let ask = orders.iter().find_map(|order| match order {
        i::Action::Ask { id, .. } => Some(*id),
        _ => None,
    });
    let age = i::Age {
        asked: 0,
        clock_ahead: Some(0),
    };
    install.handle(
        i::Event::Answered(ask.expect("a question"), reply, age),
        now,
    );
    install.page().expect("a sheet")
}

/// The page of one recorded review.
pub(crate) fn opened(file: &str, case: &str) -> i::Page {
    let path = fixtures("phone-install")
        .join("catalog-review-v2.20")
        .join(file);
    let mut all = exchanges(&path).into_iter();
    let one = all.find(|one| one.review.is_some() && (one.case == case || case.is_empty()));
    let one = one.unwrap_or_else(|| panic!("no review {case} in {file}"));
    page_of(asked_for(&one.review.unwrap()), one.reply)
}

/// Every recorded review as a page, with where it's from.
pub(crate) fn reviews() -> Vec<(String, i::Page)> {
    let root = fixtures("phone-install");
    let mut all = Vec::new();
    for path in files(&root) {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        for one in exchanges(&path) {
            if let Some(review) = &one.review {
                let page = page_of(asked_for(review), one.reply);
                all.push((format!("{name} · {}", one.case), page));
            }
        }
    }
    all
}

fn show_reviews(page: &mut Page) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let around = install::Around {
        app: &app,
        computer: &by_id,
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut reviews_shown = 0;
    for (name, its) in reviews() {
        let mut one = Page::new(page.language);
        one.sheet(&install::page(&its, &around));
        if let Some(says) = install::review(&its, &around) {
            reviews_shown += 1;
            one.review(&says);
        }
        // Most reviews were read twice, or by two devices.
        if seen.insert(one.text.clone()) {
            page.case(&format!("Recorded review · {name}"));
            page.text.push_str(&one.text);
        }
    }
    assert!(
        reviews_shown > 60,
        "expected the recorded reviews: {reviews_shown}"
    );

    let root = fixtures("phone-install");
    let asked = |name: &str| i::Asked {
        computer: HERE.to_owned(),
        what: i::What::Add,
        kind: i::PackageKind::Skill,
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        content: None,
        title: None,
    };
    let mut refusals = 0;
    for path in files(&root) {
        for one in exchanges(&path) {
            if one.operation == "catalog.review_prepare" && one.review.is_none() {
                let its = page_of(asked("@example/tapped"), one.reply);
                let mut text = Page::new(page.language);
                text.sheet(&install::page(&its, &around));
                refusals += 1;
                if seen.insert(text.text.clone()) {
                    page.case(&format!("Recorded refusal · {}", one.case));
                    page.text.push_str(&text.text);
                }
            }
        }
    }
    assert!(refusals > 5, "expected recorded refusals: {refusals}");
}

// ---- Projects ----

fn show_projects(page: &mut Page) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let one = computer(0);
    let around = project::Around {
        app: &app,
        computer: Some(&one),
    };
    let root = fixtures("phone-project");
    let mut pages = 0;
    for path in files(&root) {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let sample = sample(&path);
        for record in sample.as_array().unwrap() {
            let request = &record["request"];
            let operation = record.get("op").or(record.get("method"));
            let (operation, params) = match operation.and_then(Value::as_str) {
                Some(operation) => (operation, request),
                None => (
                    request["method"].as_str().unwrap_or_default(),
                    &request["params"],
                ),
            };
            let reply = &record["reply"];
            let ids: Vec<String> = match operation {
                "enumerate" => (reply["result"]["projects"].as_array().unwrap().iter())
                    .map(|its| its["projectId"].as_str().unwrap().to_owned())
                    .collect(),
                "project.kinds" | "catalog.installed" => vec!["p".to_owned()],
                "project.get_domain" | "project.get_pack" => {
                    vec![params["project_id"].as_str().unwrap().to_owned()]
                }
                _ => continue,
            };
            for id in ids {
                let its = after(&id, operation, reply);
                pages += 1;
                page.case(&format!("Recorded project · {name}, {operation}"));
                page.project(&project::page(&its, &around));
                if let Some(kinds) = &its.kinds {
                    page.choices(&project::kinds(kinds, &around));
                }
                if let Some(packs) = &its.packs {
                    page.choices(&project::packs(packs, &around));
                }
            }
        }
    }
    assert!(pages > 30, "expected the recorded projects: {pages}");
}

/// A project of which the computer has said only this one thing.
fn after(id: &str, operation: &str, reply: &Value) -> p::Page {
    let mut its = p::Project::new(id, "studio");
    its.set_members(Some(Vec::new()));
    its.set_offers(p::Offers {
        set_kind: true,
        preview: true,
        set_pack: true,
        clear_pack: true,
    });
    let body = reply.to_string();
    let none = json!({"result": {"project_id": id, "domain": null}}).to_string();
    let mut asks = its.read().asks;
    while let Some(ask) = asks.pop() {
        let came = match reply.get("code").and_then(Value::as_str) {
            Some(code) if ask.operation == operation => p::Came::Refused(code),
            None if ask.operation == operation => p::Came::Answer(body.as_bytes()),
            _ if ask.operation == "project.get_domain" => p::Came::Answer(none.as_bytes()),
            _ => p::Came::NoAnswer,
        };
        asks.extend(its.heard(ask.id, came).asks);
    }
    its.page()
}
