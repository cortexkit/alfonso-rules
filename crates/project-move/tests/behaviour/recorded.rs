//! The recorded answers of the service, each played through the page.

use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

use project_move::{
    ASSIGN, Came, Move, Order, PLACES, PREVIEW, PreviewId, QUESTIONS, SERVICE, SendId, View,
};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::phone::{BOTH, button, says, studio};

const MOVES: &str = include_str!("../../fixtures/project-move-v1-pretag/project-move.json");
const ASKED: &str = include_str!("../../fixtures/project-move-v1-pretag/phone-questions.json");
/// The lists belong to another crate that reads them, too.
const LISTS: [&str; 4] = [
    include_str!("../../../phone-project/fixtures/projects-place-v1/list.json"),
    include_str!("../../../phone-project/fixtures/projects-place-v1/create-workspace.json"),
    include_str!("../../../phone-project/fixtures/projects-place-v1/rootless-projects.json"),
    include_str!("../../../phone-project/fixtures/projects-place-v1/shared-repositories.json"),
];

fn cases(file: &str) -> Vec<Value> {
    serde_json::from_str(file).unwrap()
}

fn case(name: &str) -> Value {
    let mut all = cases(MOVES).into_iter();
    all.find(|one| one["case"] == name).unwrap()
}

/// The page of this project, with a list in which everything stands that the recordings ask about.
fn open(project: &str) -> Move {
    let mut page = Move::new(project, "", studio(), Language::English);
    page.set_offers(BOTH);
    assert_eq!(page.opens(), [Order::ReadPlaces]);
    let space = |id: &str, name: &str| json!({"workspaceId": id, "name": name});
    let list = json!({"result": {
        "generation": 12,
        "incarnation": "0123456789abcdef",
        "projects": [
            {"projectId": "pj-atlas", "name": "Juniper's project", "workspaceId": "wk-studio"},
            {"projectId": "pj-notes", "name": "Notes"},
            {"projectId": "missing", "name": "Missing", "workspaceId": "wk-studio"},
        ],
        "workspaces": [space("wk-studio", "Home"), space("wk-annex", "Workshop"), space("missing", "Missing")],
    }});
    page.set_places(Came::Said(list.to_string().as_bytes()));
    page
}

/// Taps the workspace of a recorded request, and compares what goes out with that request.
fn taps(page: &mut Move, request: &Value) -> PreviewId {
    page.changes();
    let workspace = request["params"]["workspace_id"].as_str().unwrap();
    let mut orders = page.chooses(workspace);
    let Some(Order::Preview { id, params }) = orders.pop() else {
        panic!("no preview of {request}")
    };
    assert_eq!(request, &json!({"method": PREVIEW, "params": params}));
    id
}

fn previews(name: &str) -> (Move, Vec<Order>) {
    let case = case(name);
    let request = &case["request"];
    let mut page = open(request["params"]["project_id"].as_str().unwrap());
    // The project is there already, and the list doesn't know it yet.
    if name == "preview-already-there" {
        let list = json!({"generation": 13, "incarnation": "0123456789abcdef",
            "projects": [{"projectId": "pj-atlas", "name": "Juniper's project", "workspaceId": "wk-annex"}],
            "workspaces": [{"workspaceId": "wk-studio", "name": "Home"}, {"workspaceId": "wk-annex", "name": "Workshop"}]});
        page.set_places(Came::Said(list.to_string().as_bytes()));
    }
    let id = taps(&mut page, request);
    let reply = case["reply"].to_string();
    let orders = page.previewed(&id, Came::Said(reply.as_bytes()));
    (page, orders)
}

/// The page after a press on the recorded preview with this digest.
fn presses(name: &str, key: &str) -> (Move, SendId, Value) {
    let (mut page, _) = previews(name);
    let number = page.view().sheet.unwrap().number;
    let mut orders = page.presses(number, key);
    let Some(Order::Send { id, params, .. }) = orders.pop() else {
        panic!("{name} can't be pressed")
    };
    (page, id, params)
}

fn draw(out: &mut String, view: &View) {
    if let Some(name) = &view.row.name {
        writeln!(out, "  (row) {}", text(name)).unwrap();
    }
    if view.row.is_working {
        writeln!(out, "  (working)").unwrap();
    }
    let Some(sheet) = &view.sheet else {
        return;
    };
    writeln!(out, "  {}", text(&sheet.title)).unwrap();
    for line in sheet.note.iter().map(text).chain(says(sheet)) {
        writeln!(out, "    {line}").unwrap();
    }
    let button = button(sheet).map_or_else(String::new, |button| format!("[{button}] "));
    writeln!(out, "  {button}[{}]", text(&sheet.close)).unwrap();
}

/// To write the file anew after a change: `UPDATE=1 cargo test -p project-move recorded`.
#[test]
fn each_recorded_case_is_drawn_as_it_was_last() {
    let mut out = String::new();
    let mut played = 0;
    for case in cases(MOVES) {
        let name = case["case"].as_str().unwrap();
        writeln!(out, "{name}").unwrap();
        played += 1;
        if let Some(question) = case.get("question") {
            // All of these end a link, and the preview with one says so before the press.
            let (page, _, _) = presses("preview-link", "a");
            let words = &question["words"];
            assert_eq!(
                (&words["module"], &words["code"]),
                (&json!(SERVICE), &json!(QUESTIONS[1]))
            );
            assert_eq!(page.view().waits_for, Some(QUESTIONS[1]));
            writeln!(out, "  (question) {}", words["code"].as_str().unwrap()).unwrap();
            continue;
        }
        let request = &case["request"];
        let view = if request["method"] == PREVIEW {
            previews(name).0.view()
        } else {
            assert_eq!(request["method"], ASSIGN);
            let digest = &request["params"]["planDigest"];
            let all = cases(MOVES);
            let seen = all.iter().find(|one| {
                let preview = &one["reply"]["result"];
                !digest.is_null()
                    && preview["plan_digest"] == *digest
                    && preview["blocked_by"] == json!([])
            });
            // What no app of this crate sends is played as the answer to an ordinary press.
            let seen = seen.map_or("preview-link", |one| one["case"].as_str().unwrap());
            let key = request["params"]["requestKey"].as_str().unwrap();
            let (mut page, id, params) = presses(seen, key);
            let is_ours = [
                "digest-stale-before-question",
                "digest-stale-during-question",
                "move-ending-link",
                "repeat-known-key",
                "move-without-links",
            ]
            .contains(&name);
            assert_eq!(params == request["params"], is_ours, "{name}");
            let reply = case["reply"].to_string();
            let _orders = page.ended(1, &id, Came::Said(reply.as_bytes()));
            page.view()
        };
        draw(&mut out, &view);
    }
    assert_eq!(played, 24);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/recorded.txt");
    if std::env::var_os("UPDATE").is_some() {
        fs::write(&path, &out).unwrap();
    }
    assert_eq!(out, fs::read_to_string(&path).unwrap_or_default());
}

#[test]
fn a_recorded_repeat_answers_the_second_sending() {
    let (mut page, id, _) = presses("preview-link", "confirmed-end");
    assert_eq!(page.ended(0, &id, Came::Nothing), []);
    assert_eq!(page.time(40_000), [Order::ReadPlaces]);
    page.set_places(Came::Nothing);
    let number = page.view().sheet.unwrap().number;
    let again = page.presses(number, "another");
    let [Order::Send { id, params, .. }] = &again[..] else {
        panic!("{again:?}")
    };
    let case = case("repeat-known-key");
    assert_eq!(*params, case["request"]["params"]);
    let reply = case["reply"].to_string();
    assert_eq!(
        page.ended(40_001, id, Came::Said(reply.as_bytes())),
        [Order::ReadPlaces]
    );
    let view = page.view();
    assert_eq!(text(&view.row.name.unwrap()), "Workshop");
    assert!(view.sheet.is_none());
}

/// The refusal names the reporting lines that leave the workspace. This move ends them, so they aren't in its way and the page doesn't show them.
#[test]
fn a_recorded_stale_answer_leads_to_a_new_preview_and_not_to_its_causes() {
    let (mut page, id, _) = presses("preview-clear", "old-digest");
    let reply = case("digest-stale-before-question")["reply"].to_string();
    let orders = page.ended(1, &id, Came::Said(reply.as_bytes()));
    let [Order::ReadPlaces, Order::Preview { id, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    let preview = case("preview-link")["reply"].to_string();
    assert_eq!(page.previewed(id, Came::Said(preview.as_bytes())), []);
    let sheet = page.view().sheet.unwrap();
    assert!(sheet.note.is_some());
    assert_eq!(button(&sheet).unwrap(), "Move");
    assert_eq!(
        says(&sheet)[2],
        "Juniper reports to Cedar in Home. That ends with the move, and Juniper then reports to you."
    );
}

#[test]
fn the_question_without_a_link_is_one_that_the_service_asks() {
    let codes: BTreeSet<String> = (cases(ASKED).iter())
        .map(|one| {
            assert_eq!(one["words"]["module"], SERVICE);
            one["words"]["code"].as_str().unwrap().to_owned()
        })
        .collect();
    let (page, _, _) = presses("preview-clear", "a");
    let waits_for = page.view().waits_for.unwrap();
    assert_eq!(waits_for, QUESTIONS[0]);
    assert!(codes.contains(waits_for));
}

#[test]
fn every_recorded_list_is_read_whole() {
    let mut rows = Vec::new();
    for case in LISTS.iter().flat_map(|file| cases(file)) {
        if case["request"]["method"] != PLACES {
            continue;
        }
        let reply = case["reply"].to_string();
        for project in case["reply"]["result"]["projects"].as_array().unwrap() {
            let id = project["projectId"].as_str().unwrap();
            let mut page = Move::new(id, "", studio(), Language::English);
            page.set_offers(BOTH);
            let _reads = page.opens();
            page.set_places(Came::Said(reply.as_bytes()));
            let row = page.view().row;
            page.changes();
            let list = page.view().list.map(|list| {
                let rows = (list.rows.iter())
                    .map(|row| format!("{} ({})", text(&row.name), text(&row.detail)));
                rows.collect::<Vec<_>>().join(", ")
            });
            let name = text(&row.name.unwrap());
            rows.push(format!("{id} in {name} | {}", list.unwrap_or_default()));
        }
    }
    rows.sort_unstable();
    rows.dedup();
    // Without a list behind it, there's no other workspace to choose.
    assert_eq!(
        rows,
        [
            "pj-atlas in No workspace | ",
            "pj-atlas in Studio | ",
            "pj-atlas in Studio | Garden (1 project), Studio (2 projects)",
            "pj-c75aac5ccd74adfb in Studio | Garden (1 project), Studio (2 projects)",
            "pj-cd1f13e8cf6f8d47 in Garden | Garden (1 project), Studio (2 projects)",
            "pj-notes in No workspace | ",
            "pj-notes in No workspace | Studio (1 project)",
            "pj-planting in Garden | ",
            "pj-plexus in No workspace | ",
            "pj-seeds in Garden | ",
        ]
    );
}
