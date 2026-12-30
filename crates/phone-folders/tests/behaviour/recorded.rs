//! Everything that `entorhinal` has recorded and that a phone hears.

use std::{fs, path::Path};

use phone_folders::*;
use serde_json::{Value, json};

use crate::support::*;

const FILES: [&str; 11] = [
    "approve-confirmed",
    "create-workspace",
    "folder-writes",
    "list",
    "paired-approval-prompts",
    "paired-folder-approval",
    "plain-folder-approval",
    "project-writes",
    "rootless-projects",
    "shared-folder-removal",
    "shared-repositories",
];

fn cases(file: &str) -> Vec<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/projects-place-v1.16");
    let bytes = fs::read(folder.join(format!("{file}.json"))).expect("there is such a file");
    serde_json::from_slice(&bytes).expect("a list of cases")
}

/// One line for each row: what it is, its name, its path and its state.
fn shown(page: &Page) -> Vec<String> {
    let line = |what: &str, row: &Row| {
        let (name, path) = (words(&row.name), path(&row.path));
        format!("{what} {name}: {path} {:?}", row.state)
    };
    let workspaces = (page.workspaces.iter()).map(|row| line("workspace", row));
    let projects = (page.projects.iter()).map(|row| line("project", row));
    workspaces.chain(projects).collect()
}

#[test]
fn every_recorded_list() {
    let mut read = Vec::new();
    for file in FILES {
        for case in cases(file) {
            if case["request"]["method"] != "enumerate" {
                continue;
            }
            assert_eq!(case["request"]["params"], json!({}));
            let page = Phone::with(&case["reply"]).page();
            assert_eq!((page.trouble, page.unreadable), (None, 0));
            read.push(format!("# {}", case["case"].as_str().unwrap()));
            assert_eq!(page.nothing, shown(&page).is_empty());
            read.extend(shown(&page));
        }
    }
    let expected = [
        "# enumerate-created-workspace",
        "project Planting Plan: /fixture/planting Approved",
        "# enumerate-existing-workspace",
        "project Planting Plan: /fixture/planting Approved",
        "# before-add",
        "project Atlas: /fixture/m-atlas Approved",
        "project Atlas: /fixture/z-atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# after-add",
        "project Atlas: /fixture/a-atlas Approved",
        "project Atlas: /fixture/m-atlas Approved",
        "project Atlas: /fixture/z-atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# after-remove-second",
        "project Atlas: /fixture/a-atlas Approved",
        "project Atlas: /fixture/z-atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# after-remove-first",
        "project Atlas: /fixture/z-atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# after-remove-last-refusal",
        "project Atlas: /fixture/z-atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# list",
        "workspace Studio: /fixture/studio Approved",
        "project Atlas: /fixture/atlas Approved",
        "project Field Notes: /fixture/notes ToApprove",
        "# desktop-check-lost-approval",
        "workspace Studio: /fixture/studio Approved",
        "project Atlas: /fixture/project Approved",
        "project Batch: /fixture/batch Approved",
        "project Single: /fixture/single Approved",
        "# enumerate",
        "project Personal: /fixture/personal-checkout ToApprove",
        "# before-remove-last-local",
        "project Atlas: /fixture/atlas Approved",
        "# after-remove-last-local",
        "# peer-checkouts",
        "project Atlas: /fixture/atlas ToApprove",
        "project Field Notes: /fixture/field-notes ToApprove",
        "# after-peer-removes-atlas-docs",
        "project Atlas: /fixture/atlas ToApprove",
        "project Field Notes: /fixture/field-notes ToApprove",
    ];
    assert_eq!(read, expected);
}

/// A list in which exactly the folder of this request waits for its approval.
fn list_for(method: &str, params: &Value) -> Value {
    let text = |name: &str| params[name].as_str().expect("a text").to_owned();
    if method == "approve_workspace_root_confirmed" {
        let (id, file) = (text("workspaceId"), text("expected_file_id"));
        let path = match (params["expected_root"].as_str(), file.as_str()) {
            (Some(path), _) => path,
            (None, "unix:1:100") => "/fixture/single",
            (None, _) => "/fixture/studio",
        };
        return list(
            vec![workspace(&id, "Studio", path, &file, "unapproved")],
            vec![],
        );
    }
    let mut record = record(&text("root"), 0, "unapproved");
    // Requests of the older operation name no registration.
    if let Some(number) = params.get("expected_registration_epoch") {
        record["registrationEpoch"] = number.clone();
    }
    list(vec![], vec![project("pj", "Atlas", vec![record])])
}

/// From a tap on the row, each recorded request is what goes out, and each recorded answer means what it says.
#[test]
fn every_recorded_approval_with_a_number() {
    let mut seen = 0;
    for case in cases("approve-confirmed")
        .into_iter()
        .chain(cases("paired-approval-prompts"))
    {
        // The prompts have their request at the top.
        let request = case.get("request").unwrap_or(&case);
        let method = request["method"].as_str().unwrap();
        let is_strict = case["reply"]["code"] == "invalid_params";
        if !method.ends_with("_confirmed") || is_strict {
            // Another member is refused, and the page never sends one.
            continue;
        }
        seen += 1;
        let list = list_for(method, &request["params"]);
        let mut phone = Phone::with(&list);
        let mut call = phone.approves(&list);
        assert_eq!(call.operation(), method);
        let is_older = request["params"].get("expected_root").is_none();
        if method == "approve_workspace_root_confirmed" && is_older {
            // What an older computer gets, after it has refused the path.
            phone.ends(&call, End::Refused("invalid_params", None));
            call = phone.calls.pop().expect("it goes out again");
        }
        let params: Value = serde_json::from_str(&call.params).unwrap();
        assert_eq!(params, request["params"]);
        let Some(reply) = case.get("reply") else {
            continue;
        };
        if let Some(code) = reply["code"].as_str() {
            assert_eq!(code, "operator_approval_stale");
            phone.ends(&call, End::Refused(code, None));
            phone.hears(&list);
            assert_eq!(phone.row().why, Some(Why::Changed));
            continue;
        }
        phone.ends(&call, End::Answer(reply.to_string().as_bytes()));
        assert_eq!(
            phone.row().state,
            State::Reading,
            "the answer alone is nothing"
        );
        phone.hears(&list);
        // The computer has said yes to exactly this folder. So nothing is in doubt, whatever has happened since.
        assert_eq!(
            (phone.row().state, phone.row().why),
            (State::ToApprove, None)
        );
    }
    assert_eq!(seen, 20);
}

#[test]
fn every_recorded_refusal() {
    let mut seen = Vec::new();
    for file in FILES {
        for case in cases(file) {
            let method = case["request"]["method"].as_str().unwrap_or_default();
            let Some(code) = case["reply"]["code"].as_str() else {
                continue;
            };
            if !method.starts_with("approve_") || method == "approve_workspace_root" {
                continue;
            }
            let list = garden(1, "unapproved");
            let mut phone = Phone::with(&list);
            let call = phone.approves(&list);
            phone.ends(&call, End::Refused(code, None));
            phone.hears(&list);
            assert_eq!(phone.row().state, State::ToApprove);
            seen.push(format!("{code}: {:?}", phone.row().why.unwrap()));
        }
    }
    seen.sort();
    seen.dedup();
    let expected = [
        "invalid_params: Refused",
        "operator_approval_stale: Changed",
        "root_not_bound: Refused",
        "root_replaced: Changed",
        "write_not_permitted: Refused",
    ];
    assert_eq!(seen, expected);
}
