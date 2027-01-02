//! Answers that no computer should send. Nothing of them may move a project.

use project_move::{Came, Order};
use sentences::text;
use serde_json::{Value, json};

use crate::{
    computer::{Computer, GARDEN, HOME, ORCHARD, PROJECT},
    phone::{Phone, Sent, button, says},
};

const UNREAD: &str = "It can’t be read right now what the move would change.";

/// What stands there after this answer to a preview.
fn after(answer: &str) -> Phone {
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    let [Order::Preview { id, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    let orders = phone.page.previewed(id, Came::Said(answer.as_bytes()));
    assert!(phone.does(orders).is_empty());
    phone
}

fn good() -> Value {
    Computer::new().preview(PROJECT, GARDEN)["result"].clone()
}

fn with(member: &str, value: Value) -> Value {
    let mut preview = good();
    preview[member] = value;
    preview
}

#[test]
fn a_preview_that_cant_be_read_says_so() {
    let mut broken = vec![
        "".to_owned(),
        "{".to_owned(),
        "[]".to_owned(),
        "null".to_owned(),
        "{\"result\": 7}".to_owned(),
        "[".repeat(100_000),
        format!("{{\"result\": {}, \"error\": {{}}}}", good()),
        // Nobody can say which of the two counts.
        good()
            .to_string()
            .replacen('{', "{\"plan_digest\": \"another\", ", 1),
        good()
            .to_string()
            .replacen('{', "{\"blocked_by\": null, ", 1),
        // Far too long.
        with("more", json!("x".repeat(300_000))).to_string(),
    ];
    for member in [
        "project",
        "to",
        "fonsos",
        "fonsos_total",
        "crossing_links",
        "crossing_links_total",
        "blocked_by",
        "plan_digest",
    ] {
        let mut preview = good();
        preview.as_object_mut().unwrap().shift_remove(member);
        broken.push(preview.to_string());
        broken.push(with(member, json!(-7)).to_string());
        broken.push(with(member, json!([7])).to_string().replace("[7]", "{}"));
    }
    let someone = json!({"id": "agent_1", "name": "Juniper"});
    for (member, value) in [
        ("from", json!("Home")),
        ("from", json!({"name": "Home"})),
        ("from", json!({"id": HOME, "name": 7})),
        ("fonsos", json!([7])),
        ("fonsos", json!([["agent_1", "Juniper"]])),
        ("fonsos", json!([{"id": "agent_1", "name": 7}])),
        ("fonsos", json!(vec![someone; 21])),
        // Fewer than are named there.
        ("fonsos_total", json!(1)),
        ("crossing_links", json!(["Juniper"])),
        (
            "crossing_links",
            json!([{"fonso": "Juniper", "supervisor": {}}]),
        ),
        ("crossing_links_total", json!(0)),
        ("plan_digest", json!(" ")),
        ("plan_digest", json!("x".repeat(2_000))),
        ("blocked_by", json!({"code": "name_taken_in_workspace"})),
        ("blocked_by", json!(vec![json!({"code": "odd"}); 11])),
        // About something else than what was asked.
        ("project", json!({"id": "pj-beds", "name": "Harbour walk"})),
        ("to", json!({"id": ORCHARD, "name": "Garden"})),
    ] {
        broken.push(with(member, value).to_string());
    }
    for answer in broken {
        let mut phone = after(&answer);
        let what = || answer.chars().take(300).collect::<String>();
        let sheet = phone.sheet();
        assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
        assert_eq!(says(&sheet), [UNREAD], "{}", what());
        assert_eq!(sheet.question, None);
        // “Try again” asks once more and moves nothing.
        assert_eq!(button(&sheet).unwrap(), "Try again");
        assert!(!sheet.main.unwrap().asks_check);
        assert!(phone.presses().is_empty(), "{}", what());
        assert_eq!(button(&phone.sheet()).unwrap(), "Move");
    }
}

#[test]
fn a_preview_that_doesnt_come() {
    for came in [Came::Nothing, Came::NotSent] {
        let mut phone = Phone::new(Computer::new());
        phone.page.changes();
        let orders = phone.page.chooses(GARDEN);
        let [Order::Preview { id, .. }] = &orders[..] else {
            panic!("{orders:?}")
        };
        assert!(phone.page.previewed(id, came).is_empty());
        assert_eq!(says(&phone.sheet()), [UNREAD]);
    }
}

#[test]
fn members_that_nobody_knows_are_ignored() {
    let mut preview = with("new", json!({"from": "next year"}));
    preview["fonsos"][0]["mood"] = json!("good");
    preview["to"]["colour"] = json!(7);
    preview["crossing_links"][0]["since"] = json!(null);
    let phone = after(&json!({"result": preview, "more": []}).to_string());
    assert_eq!(
        says(&phone.sheet()),
        says(&after(&good().to_string()).sheet())
    );
    assert_eq!(button(&phone.sheet()).unwrap(), "Move");
    // Also without the envelope, and with a `null` for what isn't there.
    let phone = after(&with("from", Value::Null).to_string());
    assert!(says(&phone.sheet())[1].starts_with("From now on, the rules"));
}

#[test]
fn a_cause_that_nobody_knows_blocks() {
    let general = "Fonsos and Projects has a problem with a setting.";
    let cant = "It couldn’t be moved.";
    let own = "Harbour walk is being restored.";
    for (cause, said) in [
        (
            json!({"module": "entorhinal", "code": "from_next_year", "group": "settings", "message": own}),
            own,
        ),
        (
            json!({"module": "entorhinal", "code": "from_next_year", "group": "settings"}),
            general,
        ),
        (
            json!({"code": "from_next_year", "group": "settings", "message": " "}),
            general,
        ),
        // One without a value that its sentence needs is unknown, too.
        (
            json!({"code": "name_taken_in_workspace", "group": "settings", "values": {"name": "Wren"}, "message": own}),
            own,
        ),
        // Not a cause at all.
        (json!({"message": own}), own),
        (json!({"code": 7, "group": []}), cant),
        (json!(null), cant),
        (json!("name_taken_in_workspace"), cant),
    ] {
        let mut phone = after(&with("blocked_by", json!([cause])).to_string());
        let sheet = phone.sheet();
        assert_eq!(says(&sheet), [said], "{cause}");
        assert!(sheet.main.is_none());
        assert_eq!(text(&sheet.close), "Close");
        assert!(phone.presses().is_empty());
    }
    // A known one keeps its words in the person's language, whatever the computer says beside it.
    let known = json!({"code": "name_taken_in_workspace", "group": "settings", "message": own,
        "values": {"name": "Wren", "workspace": "Garden"}});
    let phone = after(&with("blocked_by", json!([known, known])).to_string());
    assert_eq!(says(&phone.sheet()).len(), 2);
    // The reasons are worth showing without a digest.
    let mut preview = with("blocked_by", json!([known]));
    preview["plan_digest"] = Value::Null;
    assert!(
        after(&preview.to_string())
            .sheet()
            .main
            .is_none_or(|main| !main.can_press)
    );
}

#[test]
fn a_list_that_cant_be_read_whole_offers_no_change() {
    let whole = Computer::new().places();
    let broken = |change: &dyn Fn(&mut Value)| {
        let mut list = whole["result"].clone();
        change(&mut list);
        list.to_string()
    };
    let lists = [
        ("Home", broken(&|list| list["workspaces"][0] = json!(7))),
        (
            "Home",
            broken(&|list| list["workspaces"][0]["workspaceId"] = json!("")),
        ),
        (
            "Home",
            broken(&|list| list["workspaces"][0]["name"] = json!(7)),
        ),
        // A workspace is missing there.
        (
            "Home",
            broken(&|list| {
                list["workspaces"].as_array_mut().unwrap().remove(0);
            }),
        ),
        ("Home", broken(&|list| list["projects"][1] = json!(null))),
        (
            "Home",
            broken(&|list| list["projects"][1]["workspaceId"] = json!(7)),
        ),
        ("Home", broken(&|list| list["generation"] = json!("7"))),
        ("Home", broken(&|list| list["incarnation"] = json!(null))),
        (
            "(nobody knows)",
            broken(&|list| list["projects"][0]["workspaceId"] = json!([])),
        ),
        // The project is there twice.
        (
            "(nobody knows)",
            broken(&|list| list["projects"][1]["projectId"] = json!(PROJECT)),
        ),
        // These are no lists, so the last one still stands there.
        ("Home", broken(&|list| list["workspaces"] = json!(null))),
        ("Home", "{".to_owned()),
        ("Home", "{\"code\": \"odd\", \"message\": \"x\"}".to_owned()),
        ("Home", " ".repeat(9_000_000)),
    ];
    for (place, list) in lists {
        let mut phone = Phone::new(Computer::new());
        phone.page.changes();
        phone.page.set_places(Came::Said(list.as_bytes()));
        let what = || list.chars().take(600).collect::<String>();
        assert!(phone.view().row.change.is_none(), "{}", what());
        assert!(phone.view().list.is_none());
        assert_eq!(phone.place(), place, "{}", what());
        phone.reads();
        assert!(phone.view().row.change.is_some());
    }
}

#[test]
fn an_answer_to_a_move_that_cant_be_read_says_nothing() {
    let under_way = || -> (Phone, Sent) {
        let mut phone = Phone::new(Computer::new());
        phone.asks_for(GARDEN);
        let sent = phone.moves();
        (phone, sent)
    };
    for answer in [
        "",
        "{}",
        "[]",
        "{\"result\": null}",
        "{\"error\": {\"message\": \"Something.\"}}",
        "{\"result\": {\"projectId\": \"pj-harbour\"}}",
        // Another project, and another workspace.
        "{\"result\": {\"projectId\": \"pj-beds\", \"workspaceId\": \"wk-garden\"}}",
        "{\"result\": {\"projectId\": \"pj-harbour\", \"workspaceId\": \"wk-orchard\"}}",
    ] {
        let (mut phone, sent) = under_way();
        phone.ends(&sent, Came::Said(answer.as_bytes()));
        assert_eq!(phone.place(), "Home", "{answer}");
        assert!(phone.sheet().is_working, "{answer}");
        phone.passes(30);
        assert_eq!(
            says(&phone.sheet()),
            ["It isn’t known yet whether it was moved."],
            "{answer}"
        );
    }
    // Without its number it's still the computer's word.
    let (mut phone, sent) = under_way();
    let answer = json!({"projectId": PROJECT, "workspaceId": GARDEN, "new": 1}).to_string();
    let orders = phone.page.ended(1, &sent.id, Came::Said(answer.as_bytes()));
    assert_eq!(orders, [Order::ReadPlaces]);
    assert_eq!(phone.place(), "Garden");
}
