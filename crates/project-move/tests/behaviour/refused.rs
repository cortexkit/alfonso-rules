//! What stands there after a no.

use project_move::{Came, Order, QUESTIONS};
use sentences::{Piece, text};
use serde_json::json;

use crate::{
    computer::{Change, Computer, GARDEN, Person},
    phone::{Phone, button, says},
};

fn under_way() -> (Phone, crate::phone::Sent) {
    let mut phone = Phone::new(Computer::new());
    phone.asks_for(GARDEN);
    let sent = phone.moves();
    (phone, sent)
}

#[test]
fn each_row_of_the_table() {
    let agree =
        "Your computers can’t agree on it right now. Nothing was moved. Try again in a moment.";
    for (code, message, said, can_try_again) in [
        ("hub_unavailable", "x", agree, true),
        ("identity_log_enabling", "x", agree, true),
        ("identity_log_contended", "x", agree, true),
        ("epoch_key_unavailable", "x", agree, true),
        (
            "not_found",
            "pj-harbour",
            "This project isn’t there any more.",
            false,
        ),
        (
            "unknown_workspace",
            "workspace must already exist",
            "This workspace isn’t there any more. Pick another one.",
            false,
        ),
        (
            "write_not_permitted",
            "x",
            "This device may not move projects on studio.",
            false,
        ),
        (
            "fleet_not_ready",
            "Update attic first.",
            "Update attic first.",
            false,
        ),
        (
            "fleet_not_ready",
            "\u{200b}",
            "It couldn’t be moved.",
            false,
        ),
    ] {
        let (mut phone, sent) = under_way();
        phone.hears(&sent, &json!({"code": code, "message": message}));
        let sheet = phone.sheet();
        assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
        assert_eq!(says(&sheet), [said], "{code}");
        assert_eq!(button(&sheet).is_some(), can_try_again, "{code}");
        assert_eq!(text(&sheet.close), "Close");
        assert!(!phone.view().row.is_working && phone.view().waits_for.is_none());

        // The preview can be refused with the same codes, and then it says the same.
        let mut phone = Phone::new(Computer::new());
        phone.page.changes();
        let orders = phone.page.chooses(GARDEN);
        let [Order::Preview { id, .. }] = &orders[..] else {
            panic!("{orders:?}")
        };
        let answer = json!({"error": {"code": code, "message": message}}).to_string();
        let orders = phone.page.previewed(id, Came::Said(answer.as_bytes()));
        assert_eq!(orders, [Order::ReadPlaces]);
        assert_eq!(says(&phone.sheet()), [said], "{code}");
    }
}

/// The computer isn't ready, and nothing was sent yet that could move anything.
#[test]
fn a_preview_from_a_computer_that_isnt_ready() {
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    let [Order::Preview { id, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    let answer = br#"{"code": "hub_not_ready", "message": "x"}"#;
    let orders = phone.page.previewed(id, Came::Said(answer));
    assert_eq!(orders, [Order::ReadPlaces]);
    assert!(says(&phone.sheet())[0].starts_with("Your computers can’t agree"));

    // “Try again” reads a new preview and moves nothing.
    assert!(phone.presses().is_empty());
    assert_eq!(button(&phone.sheet()).unwrap(), "Move");
}

/// A quote is marked as the words of the computer and not of the app.
#[test]
fn the_computers_own_sentence_is_a_quote() {
    let (mut phone, sent) = under_way();
    phone.hears(
        &sent,
        &json!({"code": "odd", "message": "Update\nattic “first”."}),
    );
    assert_eq!(
        phone.sheet().says[0].pieces,
        [Piece::Quote {
            text: "Update attic “first”.".into(),
            from: Some("studio".into())
        }]
    );
}

#[test]
fn something_has_changed_and_the_new_preview_stands_there() {
    let (mut phone, sent) = under_way();
    phone
        .computer
        .somebody(&Change::TakesName("Hazel", "pj-harbour"));
    phone.goes_well(&sent);
    let sheet = phone.sheet();
    let changed = "Something has changed in the meantime. Look at it again.";
    assert_eq!(text(sheet.note.as_ref().unwrap()), changed);
    assert!(says(&sheet)[0].starts_with("Juniper, Wren and Hazel come along."));
    assert_eq!(phone.computer.questions, [], "nobody was asked");

    // The next press is another one, for what stands there now.
    let second = phone.moves();
    assert_ne!(second.key, sent.key);
    assert_ne!(second.params["planDigest"], sent.params["planDigest"]);
    assert!(phone.sheet().note.is_none());
    phone.goes_well(&second);
    assert_eq!(phone.place(), "Garden");
    assert_eq!(phone.computer.moves.len(), 1);
}

#[test]
fn a_link_that_goes_while_the_person_is_asked() {
    let (mut phone, sent) = under_way();
    phone.computer.changes_while_asking = Some(Change::Links("Juniper", None));
    phone.goes_well(&sent);
    assert!(phone.computer.moves.is_empty());
    let sheet = phone.sheet();
    assert!(sheet.note.is_some());
    assert_eq!(says(&sheet).len(), 2);
    // Without the link it's another question.
    assert_eq!(sheet.question, Some(QUESTIONS[0]));
    let second = phone.moves();
    phone.goes_well(&second);
    let codes: Vec<_> = (phone.computer.questions.iter())
        .map(|one| one.1.as_str())
        .collect();
    assert_eq!(codes, [QUESTIONS[1], QUESTIONS[0]]);
}

#[test]
fn a_name_that_is_taken_while_the_person_reads() {
    let (mut phone, sent) = under_way();
    phone
        .computer
        .somebody(&Change::TakesName("Wren", "pj-beds"));
    phone.goes_well(&sent);
    let sheet = phone.sheet();
    assert!(sheet.note.is_some() && sheet.main.is_none());
    let taken = "The workspace “Garden” already has a Fonso named Wren, in the project “Beds”.";
    assert_eq!(says(&sheet)[0], taken);

    // A computer that says it with causes of its own.
    for code in ["name_conflict", "invalid_supervisor"] {
        let (mut phone, sent) = under_way();
        let causes = json!([
            {"module": "entorhinal", "code": "name_taken_in_workspace", "group": "settings",
                "values": {"name": "Wren", "workspace": "Garden", "project": "Beds"}},
            {"module": "entorhinal", "code": "reports_across_workspaces", "group": "settings",
                "values": {"fonso": "Juniper", "supervisor": "Cedar", "workspace": "Home"}},
        ]);
        let detail = json!({"causes": causes, "links": ["agent_juniper"]});
        phone.hears(
            &sent,
            &json!({"code": code, "message": "x", "detail": detail}),
        );
        let sheet = phone.sheet();
        assert_eq!(
            says(&sheet)[..2],
            [
                taken,
                "Juniper reports to Cedar, who stays in the workspace “Home”."
            ]
        );
        assert_eq!(says(&sheet).len(), 4);
        assert!(sheet.main.is_none() && sheet.note.is_none());
    }
}

/// An older computer sends no causes with it.
#[test]
fn a_conflict_without_causes_says_what_the_computer_says() {
    let (mut phone, sent) = under_way();
    let detail = json!({"agent_id": "agent_0000000000000001"});
    let says_it = "name 'Wren' is claimed in workspace/wk-garden";
    phone.hears(
        &sent,
        &json!({"code": "name_conflict", "message": says_it, "detail": detail}),
    );
    assert_eq!(says(&phone.sheet()), [says_it]);
}

#[test]
fn a_no_of_the_person_leads_back_to_the_sheet() {
    for person in [Person::Declines, Person::CantBeAsked] {
        let mut phone = Phone::new(Computer::new());
        let before = phone.asks_for(GARDEN);
        let sent = phone.moves();
        phone.computer.person = person;
        let answer = phone.arrives(&sent).to_string();
        let orders = phone.page.ended(1, &sent.id, Came::Said(answer.as_bytes()));
        assert!(matches!(
            orders[..],
            [Order::ReadPlaces, Order::Preview { .. }]
        ));
        // Until the new preview is there, the old one stands there and can't be pressed.
        let waits = phone.sheet();
        assert_eq!(waits.says, before.says);
        assert!(waits.is_working && button(&waits).is_none());
        assert!(phone.does(orders).is_empty());

        let sheet = phone.sheet();
        assert_eq!((&sheet.says, &sheet.main), (&before.says, &before.main));
        assert!(sheet.note.is_none() && !sheet.is_working);
        phone.computer.person = Person::Agrees;
        let second = phone.moves();
        assert_ne!(second.key, sent.key);
        phone.goes_well(&second);
        assert_eq!(phone.place(), "Garden");
    }
}

#[test]
fn a_press_that_never_left_the_phone() {
    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::NotSent);
    assert_eq!(says(&phone.sheet()), ["It couldn’t be moved."]);
    assert_eq!(button(&phone.sheet()).unwrap(), "Try again");
    assert!(phone.presses().is_empty());
    let second = phone.moves();
    assert_ne!(second.key, sent.key);
}

#[test]
fn a_project_that_was_removed() {
    let (mut phone, sent) = under_way();
    phone.computer.somebody(&Change::Removes);
    phone.goes_well(&sent);
    assert_eq!(says(&phone.sheet()), ["This project isn’t there any more."]);
    assert!(phone.view().row.change.is_none());
    assert_eq!(phone.place(), "(nobody knows)");
}
