//! The row, the list and the sheet before anything has gone out.

use project_move::{Came, Computer as On, Move, Offers, Order, QUESTIONS};
use sentences::{Language, Of, Piece, text};
use serde_json::json;

use crate::{
    computer::{Change, Computer, GARDEN, HOME, ORCHARD, PROJECT},
    phone::{BOTH, Phone, button, says, studio},
};

#[test]
fn from_the_row_to_the_new_workspace() {
    let mut phone = Phone::new(Computer::new());
    let row = phone.view().row;
    assert_eq!(
        (text(&row.title), phone.place()),
        ("Workspace".into(), "Home".into())
    );
    assert_eq!(text(&row.change.unwrap()), "Change");

    phone.page.changes();
    let list = phone.view().list.unwrap();
    assert_eq!(
        text(&list.says),
        "On studio. Choose where Harbour walk belongs."
    );
    let rows: Vec<_> = (list.rows.iter())
        .map(|row| (text(&row.name), text(&row.detail), row.is_here))
        .collect();
    assert_eq!(
        rows,
        [
            ("Garden".to_owned(), "1 project".to_owned(), false),
            ("Home".to_owned(), "3 projects".to_owned(), true),
            ("Orchard".to_owned(), "2 projects".to_owned(), false),
        ]
    );

    let orders = phone.page.chooses(GARDEN);
    let working: Vec<bool> = (phone.view().list.unwrap().rows.iter())
        .map(|row| row.is_working)
        .collect();
    assert_eq!(working, [true, false, false]);
    assert!(phone.does(orders).is_empty());

    let sheet = phone.sheet();
    assert!(phone.view().list.is_none());
    assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
    assert_eq!(
        says(&sheet),
        [
            "Juniper and Wren come along. Its folders and its own memories stay with it.",
            "Rules and memories that all of Home shares stay there. From now on, those of Garden count.",
            "Juniper reports to Cedar in Home. That ends with the move, and Juniper then reports to you.",
        ]
    );
    let main = sheet.main.as_ref().unwrap();
    assert!(main.asks_check);
    assert_eq!(button(&sheet).unwrap(), "Move");
    assert_eq!(text(&sheet.close), "Cancel");
    assert_eq!(sheet.question, Some(QUESTIONS[1]));
    assert_eq!(phone.view().waits_for, None);

    let sent = phone.moves();
    let digest = phone.computer.preview(PROJECT, GARDEN)["result"]["plan_digest"].clone();
    assert_eq!(
        sent.params,
        json!({"projectId": PROJECT, "workspaceId": GARDEN, "crossingLinks": "end", "planDigest": digest,
            "requestKey": "press-1"})
    );
    assert_eq!(sent.key, "press-1");
    // The sheet stays as it was, and the press can't be done twice.
    let under_way = phone.sheet();
    assert_eq!(under_way.says, sheet.says);
    assert!(under_way.is_working && button(&under_way).is_none());
    assert_eq!(text(&under_way.close), "Close");
    assert_eq!(phone.view().waits_for, Some(QUESTIONS[1]));
    assert!(phone.presses().is_empty());

    phone.goes_well(&sent);
    let view = phone.view();
    assert_eq!(phone.place(), "Garden");
    assert!(view.sheet.is_none() && view.list.is_none() && view.waits_for.is_none());
    assert!(!view.row.is_working);
}

#[test]
fn a_press_on_an_older_sheet_does_nothing() {
    let mut phone = Phone::new(Computer::new());
    let old = phone.asks_for(GARDEN).number;
    phone.page.closes();
    assert_eq!(phone.page.presses(old, "a"), []);
    let new = phone.asks_for(ORCHARD).number;
    assert_ne!(old, new);
    assert_eq!(phone.page.presses(old, "b"), []);
    assert_eq!(
        text(&phone.sheet().title),
        "Move Harbour walk into Orchard?"
    );
    assert!(button(&phone.sheet()).is_some());

    // The second of two quick taps belongs to the sheet that stood there before the first one.
    assert_eq!(phone.page.presses(new, "c").len(), 1);
    assert_eq!(phone.page.presses(new, "d"), []);
}

#[test]
fn the_last_tap_counts_also_when_its_answer_comes_first() {
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let first = phone.page.chooses(GARDEN);
    let second = phone.page.chooses(ORCHARD);
    // The same one once more needs no second answer.
    assert_eq!(phone.page.chooses(ORCHARD), []);
    assert!(phone.does(second).is_empty());
    let sheet = phone.sheet();
    assert_eq!(text(&sheet.title), "Move Harbour walk into Orchard?");
    assert!(phone.does(first).is_empty());
    assert_eq!(phone.sheet(), sheet);
}

#[test]
fn the_earlier_answer_doesnt_open_a_sheet_either() {
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let first = phone.page.chooses(GARDEN);
    let _second = phone.page.chooses(ORCHARD);
    assert!(phone.does(first).is_empty());
    let view = phone.view();
    assert!(view.sheet.is_none());
    assert!(view.list.unwrap().rows[2].is_working);
}

#[test]
fn an_answer_after_the_list_was_closed_opens_nothing() {
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    phone.page.closes();
    assert!(phone.does(orders).is_empty());
    assert!(phone.view().sheet.is_none());
}

#[test]
fn a_tap_on_the_present_workspace_or_on_none_asks_nothing() {
    let mut phone = Phone::new(Computer::new());
    assert_eq!(phone.page.chooses(GARDEN), [], "the list isn't open");
    phone.page.changes();
    assert_eq!(phone.page.chooses(HOME), []);
    assert_eq!(phone.page.chooses("wk-nowhere"), []);
    assert!(phone.view().list.is_some());
}

#[test]
fn change_stands_there_only_when_it_can_be_done() {
    let can = |phone: &Phone| phone.view().row.change.is_some();
    let mut phone = Phone::new(Computer::new());
    assert!(can(&phone));
    for offers in [
        Offers {
            preview: false,
            ..BOTH
        },
        Offers {
            assign: false,
            ..BOTH
        },
    ] {
        phone.page.set_offers(offers);
        assert!(!can(&phone));
        phone.page.changes();
        assert!(phone.view().list.is_none());
    }
    phone.page.set_offers(BOTH);
    assert!(can(&phone));

    // The last reading has brought nothing. The name is still the last word of the computer.
    phone.page.set_places(Came::Nothing);
    assert!(!can(&phone));
    assert_eq!(phone.place(), "Home");
    phone.reads();
    assert!(can(&phone));

    // There's no other workspace.
    phone.computer.projects.retain(|one| one.0 == PROJECT);
    phone.computer.workspaces.retain(|one| one.0 == HOME);
    phone.computer.generation += 1;
    phone.reads();
    assert!(!can(&phone));
    // For a project without one, a single workspace is enough.
    phone.computer.somebody(&Change::Moves(None));
    phone.reads();
    assert_eq!(phone.place(), "No workspace");
    assert!(can(&phone));

    phone.computer.somebody(&Change::Removes);
    phone.reads();
    assert!(!can(&phone));
    assert_eq!(phone.place(), "(nobody knows)");
}

#[test]
fn nothing_can_be_done_before_the_page_is_open() {
    let mut page = Move::new(PROJECT, "Harbour walk", studio(), Language::English);
    page.set_offers(BOTH);
    page.set_places(Came::Said(Computer::new().places().to_string().as_bytes()));
    assert!(page.view().row.change.is_none());
    assert_eq!(page.opens(), [Order::ReadPlaces]);
    assert!(page.view().row.change.is_some());
}

#[test]
fn an_operation_that_goes_takes_along_what_could_only_be_pressed_in_vain() {
    let gone = Offers {
        assign: false,
        ..BOTH
    };
    // In the list, with a preview on its way.
    let mut phone = Phone::new(Computer::new());
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    phone.page.set_offers(gone);
    assert!(phone.view().list.is_none());
    assert!(phone.does(orders).is_empty());
    assert!(phone.view().sheet.is_none());

    // On the sheet.
    phone.page.set_offers(BOTH);
    let number = phone.asks_for(GARDEN).number;
    phone.page.set_offers(gone);
    assert!(phone.view().sheet.is_none());
    assert_eq!(phone.page.presses(number, "a"), []);

    // After the press the answer still counts.
    phone.page.set_offers(BOTH);
    phone.asks_for(GARDEN);
    let sent = phone.moves();
    phone.page.set_offers(Offers::default());
    assert!(phone.sheet().is_working);
    phone.goes_well(&sent);
    assert_eq!(phone.place(), "Garden");
}

#[test]
fn a_key_is_used_for_one_press_only() {
    let mut phone = Phone::new(Computer::new());
    let number = phone.asks_for(GARDEN).number;
    assert_eq!(phone.page.presses(number, " "), []);
    let sent = phone.page.presses(number, "a");
    let sent = phone.does(sent).remove(0);
    phone.goes_well(&sent);
    let number = phone.asks_for(ORCHARD).number;
    // The computer would answer this key as it did the first time, and the project would stay in Garden.
    assert_eq!(phone.page.presses(number, "a"), []);
    assert_eq!(phone.sheet().number, number);
    assert_eq!(phone.page.presses(number, "b").len(), 1);
}

#[test]
fn two_workspaces_with_one_name_say_which_projects_they_have() {
    let mut computer = Computer::new();
    computer.workspaces[2].1 = "Home".into();
    computer.workspaces.push(("wk-empty".into(), "Home".into()));
    computer.projects.push((
        "pj-hidden".into(),
        "\u{200b}".into(),
        Some(ORCHARD.to_owned()),
    ));
    let mut phone = Phone::new(computer);
    phone.page.changes();
    let list = phone.view().list.unwrap();
    let details: Vec<String> = list.rows.iter().map(|row| text(&row.detail)).collect();
    assert_eq!(
        details,
        [
            "1 project",
            "0 projects",
            "3 projects: Bakery, Harbour walk, …",
            // The third one has a name that nobody can see.
            "3 projects: Pears, Plums, …",
        ]
    );
}

#[test]
fn many_fonsos_and_many_links() {
    let mut computer = Computer::new();
    for name in ["Maple", "Hazel", "Linden"] {
        computer.somebody(&Change::TakesName(name, PROJECT));
        computer.somebody(&Change::Links(name, Some("Cedar")));
    }
    let mut phone = Phone::new(computer);
    let said = says(&phone.asks_for(GARDEN));
    assert_eq!(
        said[0],
        "Juniper, Wren, Maple and 2 more come along. Its folders and its own memories stay with it."
    );
    assert_eq!(
        said[2..],
        [
            "Juniper reports to Cedar in Home. That ends with the move, and Juniper then reports to you.",
            "Maple reports to Cedar in Home. That ends with the move, and Maple then reports to you.",
            "2 more Fonsos report to somebody who stays behind. That ends too, and they then report to you.",
        ]
    );
}

#[test]
fn a_project_without_a_workspace_and_without_fonsos() {
    let mut computer = Computer::new().without_workspace();
    computer.fonsos.retain(|one| one.project != PROJECT);
    let mut phone = Phone::new(computer);
    let sheet = phone.asks_for(GARDEN);
    assert_eq!(
        says(&sheet),
        [
            "Its folders and its own memories stay with it.",
            "From now on, the rules and memories that all of Garden shares count.",
        ]
    );
    assert_eq!(sheet.question, Some(QUESTIONS[0]));
    let sent = phone.moves();
    phone.goes_well(&sent);
    assert_eq!(phone.place(), "Garden");
    assert_eq!(phone.computer.questions[0].1, QUESTIONS[0]);
}

#[test]
fn a_name_that_is_taken_has_to_be_changed_first() {
    let mut computer = Computer::new();
    computer.somebody(&Change::TakesName("Wren", "pj-beds"));
    computer.somebody(&Change::TakesName("Juniper", "pj-beds"));
    let mut phone = Phone::new(computer);
    let sheet = phone.asks_for(GARDEN);
    assert_eq!(text(&sheet.title), "Move Harbour walk into Garden?");
    // The advice is the same for both, so it stands there once.
    assert_eq!(
        says(&sheet),
        [
            "The workspace “Garden” already has a Fonso named Juniper, in the project “Beds”.",
            "The workspace “Garden” already has a Fonso named Wren, in the project “Beds”.",
            "A Fonso in the project that you want to move has the same name. Give one of the two another name, then move the project again.",
        ]
    );
    assert!(sheet.main.is_none() && !sheet.says_what);
    assert_eq!(text(&sheet.close), "Close");
    assert!(phone.presses().is_empty());
    phone.page.closes();
    assert!(phone.view().sheet.is_none());
}

#[test]
fn another_device_was_faster_than_the_tap() {
    let mut phone = Phone::new(Computer::new());
    phone.computer.somebody(&Change::Moves(Some(GARDEN)));
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    assert!(phone.does(orders).is_empty());
    assert!(phone.view().sheet.is_none() && phone.view().list.is_none());
    assert_eq!(phone.place(), "Garden");

    // It went to a third one, and the page learns that from the preview.
    phone.computer.somebody(&Change::Moves(Some(ORCHARD)));
    phone.page.changes();
    let orders = phone.page.chooses(HOME);
    assert!(phone.does(orders).is_empty());
    assert!(says(&phone.sheet())[1].starts_with("Rules and memories that all of Orchard shares"));
    assert_eq!(phone.place(), "Orchard");
}

#[test]
fn a_list_that_shows_the_project_there_closes_the_question() {
    let mut phone = Phone::new(Computer::new());
    phone.asks_for(GARDEN);
    phone.computer.somebody(&Change::Moves(Some(ORCHARD)));
    phone.reads();
    assert!(phone.view().sheet.is_some());
    phone.computer.somebody(&Change::Moves(Some(GARDEN)));
    phone.reads();
    assert!(phone.view().sheet.is_none());
}

#[test]
fn an_old_list_that_comes_late_changes_nothing() {
    let mut phone = Phone::new(Computer::new());
    let old = phone.computer.places().to_string();
    phone.asks_for(GARDEN);
    let sent = phone.moves();
    let answer = phone.arrives(&sent).to_string();
    // The list that is asked for now isn't there yet.
    let orders = phone
        .page
        .ended(phone.now, &sent.id, Came::Said(answer.as_bytes()));
    assert_eq!(orders, [Order::ReadPlaces]);
    assert_eq!(phone.place(), "Garden");
    phone.page.changes();
    let list = phone.view().list.unwrap();
    assert!(list.rows[0].is_here);
    assert_eq!(text(&list.rows[0].detail), "2 projects");
    phone.page.set_places(Came::Said(old.as_bytes()));
    assert_eq!(phone.place(), "Garden");
}

#[test]
fn names_are_pieces_of_their_own_and_keep_to_their_direction() {
    let mut computer = Computer::new();
    let hebrew = "גינה";
    computer.workspaces[0].1 = hebrew.into();
    computer.somebody(&Change::Renames("Harbour\n\u{202e}walk"));
    let mut phone = Phone::new(computer);
    let sheet = phone.asks_for(GARDEN);
    let names: Vec<_> = (sheet.title.pieces.iter())
        .filter_map(|piece| match piece {
            Piece::Name { text, of, id } => Some((text.as_str(), *of, id.as_deref())),
            _ => None,
        })
        .collect();
    let isolated = format!("\u{2068}{hebrew}\u{2069}");
    assert_eq!(
        names,
        [
            ("Harbour walk", Of::Project, Some(PROJECT)),
            (isolated.as_str(), Of::Workspace, Some(GARDEN)),
        ]
    );
}

#[test]
fn what_nobody_can_see_is_never_a_name() {
    let mut computer = Computer::new();
    for (_, name) in &mut computer.workspaces {
        "\u{200b}".clone_into(name);
    }
    computer.somebody(&Change::Renames(""));
    for fonso in &mut computer.fonsos {
        if fonso.project == PROJECT {
            "\u{2060}".clone_into(&mut fonso.name);
        }
    }
    let mut phone = Phone::new(computer);
    phone.page = Move::new(PROJECT, "", On::This, Language::English);
    phone.page.set_offers(BOTH);
    let orders = phone.page.opens();
    phone.does(orders);
    assert_eq!(phone.place(), "Unnamed workspace");
    phone.page.changes();
    let list = phone.view().list.unwrap();
    assert_eq!(
        text(&list.says),
        "On this computer. Choose where this project belongs."
    );
    let orders = phone.page.chooses(GARDEN);
    phone.does(orders);
    let sheet = phone.sheet();
    assert_eq!(text(&sheet.title), "Move this project into that workspace?");
    assert_eq!(
        says(&sheet),
        [
            "2 Fonsos come along. Its folders and its own memories stay with it.",
            "Rules and memories that all of the old workspace shares stay there. From now on, those of the new one count.",
            "1 Fonso reports to somebody who stays behind. That ends with the move, and that Fonso then reports to you.",
        ]
    );
}

#[test]
fn a_page_says_no_names_in_a_log() {
    let mut phone = Phone::new(Computer::new());
    phone.asks_for(GARDEN);
    let said = format!("{:?}", phone.page);
    assert_eq!(
        said,
        "Move(pj-harbour on Other(birch): a sheet, pressed: false)"
    );
}
