//! Every state of the page in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use project_move::{Came, Computer as On, Move, Order, View};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::{
    computer::{Change, Computer, GARDEN, HOME, ORCHARD, PROJECT, Person},
    phone::{BOTH, Phone, studio},
};

fn draw(out: &mut String, title: &str, view: &View) {
    writeln!(out, "\n{title}").unwrap();
    let Some(sheet) = &view.sheet else {
        let row = &view.row;
        let name = row.name.as_ref().map_or_else(|| "–".into(), text);
        let change = row.change.as_ref().map(text).unwrap_or_default();
        writeln!(out, "  {}: {name} [{change}]", text(&row.title)).unwrap();
        if let Some(list) = &view.list {
            writeln!(out, "  {}\n  {}", text(&list.title), text(&list.says)).unwrap();
            for row in &list.rows {
                let mark = match (row.is_here, row.is_working) {
                    (true, _) => "(x)",
                    (false, true) => "(~)",
                    _ => "( )",
                };
                let (name, detail) = (text(&row.name), text(&row.detail));
                writeln!(out, "    {mark} {name} | {detail}").unwrap();
            }
        }
        return;
    };
    writeln!(out, "  {}", text(&sheet.title)).unwrap();
    for line in sheet.note.iter().chain(&sheet.says) {
        writeln!(out, "    {}", text(line)).unwrap();
    }
    if sheet.is_working {
        writeln!(out, "    (working)").unwrap();
    }
    if let Some(main) = &sheet.main {
        let check = if main.asks_check { " (check)" } else { "" };
        let off = if main.can_press { "" } else { " (off)" };
        write!(out, "  [{}{check}{off}]", text(&main.says)).unwrap();
    }
    writeln!(out, "  [{}]", text(&sheet.close)).unwrap();
}

fn crew(computer: &mut Computer, names: &[&'static str], links: usize) {
    computer.fonsos.retain(|one| one.project != PROJECT);
    for (at, name) in names.iter().enumerate() {
        computer.somebody(&Change::TakesName(name, PROJECT));
        if at < links {
            computer.somebody(&Change::Links(name, Some("Cedar")));
        }
    }
}

fn with(change: impl FnOnce(&mut Computer)) -> Computer {
    let mut computer = Computer::new();
    change(&mut computer);
    computer
}

fn sheet(out: &mut String, title: &str, l: Language, computer: Computer) -> Phone {
    let mut phone = Phone::of(computer, l);
    phone.asks_for(GARDEN);
    draw(out, title, &phone.view());
    phone
}

/// The sheet after this answer to a preview.
fn preview(out: &mut String, title: &str, l: Language, answer: &Value) {
    let mut phone = Phone::of(Computer::new(), l);
    phone.page.changes();
    let orders = phone.page.chooses(GARDEN);
    let [Order::Preview { id, .. }] = &orders[..] else {
        panic!("{orders:?}")
    };
    let answer = answer.to_string();
    let _orders = phone.page.previewed(id, Came::Said(answer.as_bytes()));
    draw(out, title, &phone.view());
}

fn pages(l: Language) -> String {
    let mut out = String::new();
    the_row_and_the_list(&mut out, l);
    the_question(&mut out, l);
    what_is_in_the_way(&mut out, l);
    after_the_press(&mut out, l);
    out.trim_start().to_owned()
}

fn the_row_and_the_list(out: &mut String, l: Language) {
    let empty = Move::new(PROJECT, "Harbour walk", studio(), l);
    draw(out, "The row before anything was read", &empty.view());
    let phone = Phone::of(Computer::new(), l);
    draw(out, "The row", &phone.view());
    let phone = Phone::of(Computer::new().without_workspace(), l);
    draw(
        out,
        "The row of a project without a workspace",
        &phone.view(),
    );

    let twins = || {
        with(|computer| {
            computer.workspaces[2].1 = "Home".into();
            computer.workspaces.push(("wk-hidden".into(), " ".into()));
        })
    };
    let unnamed = || On::Other {
        id: "birch".into(),
        name: String::new(),
    };
    for (title, on, name) in [
        ("The list", studio(), "Harbour walk"),
        ("The list on the app's own computer", On::This, ""),
        (
            "The list on a computer without a name",
            unnamed(),
            "Harbour walk",
        ),
    ] {
        let mut phone = Phone::of(twins(), l);
        phone.page = Move::new(PROJECT, name, on, l);
        phone.page.set_offers(BOTH);
        phone
            .computer
            .somebody(&Change::Renames(if name.is_empty() {
                ""
            } else {
                "Harbour walk"
            }));
        let orders = phone.page.opens();
        phone.does(orders);
        phone.page.changes();
        let _waits = phone.page.chooses(GARDEN);
        draw(out, title, &phone.view());
    }
}

fn the_question(out: &mut String, l: Language) {
    let names = ["Juniper", "Wren", "Maple", "Hazel", "Linden"];
    for (title, count, links) in [
        ("No Fonso", 0, 0),
        ("One Fonso", 1, 0),
        ("Two Fonsos, one link", 2, 1),
        ("Three Fonsos, two links", 3, 2),
        ("Four Fonsos, three links", 4, 3),
        ("Five Fonsos, five links", 5, 5),
    ] {
        let computer = with(|computer| crew(computer, &names[..count], links));
        sheet(out, title, l, computer);
    }
    let first = Computer::new().without_workspace();
    sheet(out, "From no workspace", l, first);
    // The supervisor belongs to no workspace.
    let nowhere = with(|computer| computer.projects[1].2 = None);
    sheet(out, "A link to nowhere", l, nowhere);
    for (title, hidden) in [
        ("No name can be seen", &[HOME, GARDEN][..]),
        ("The old workspace has no name", &[HOME]),
        ("The new workspace has no name", &[GARDEN]),
    ] {
        let hides = |computer: &mut Computer| {
            for space in &mut computer.workspaces {
                if hidden.contains(&space.0.as_str()) {
                    space.1.clear();
                }
            }
            if hidden.len() == 2 {
                computer.somebody(&Change::Renames(""));
                crew(computer, &["\u{200b}", "\u{200b}\u{200b}"], 1);
            }
        };
        sheet(out, title, l, with(hides));
    }
    let hides = |computer: &mut Computer| {
        crew(computer, &["\u{200b}"], 1);
        computer.workspaces[0].1.clear();
    };
    let computer = with(hides).without_workspace();
    sheet(
        out,
        "One Fonso without a name, from no workspace",
        l,
        computer,
    );
    let directions = |computer: &mut Computer| {
        computer.workspaces[0].1 = "花园".into();
        crew(computer, &["小明", "Wren"], 1);
    };
    sheet(out, "Names in Chinese", l, with(directions));
}

fn what_is_in_the_way(out: &mut String, l: Language) {
    let taken = with(|computer| {
        computer.somebody(&Change::TakesName("Wren", "pj-beds"));
        computer.somebody(&Change::TakesName("Juniper", "pj-beds"));
    });
    sheet(out, "Two names are taken", l, taken);
    let mut blocked = Computer::new().preview(PROJECT, GARDEN)["result"].clone();
    blocked["blocked_by"] = json!([{"code": "reports_across_workspaces", "group": "settings",
        "values": {"fonso": "Juniper", "supervisor": "Cedar", "workspace": "Home"}}]);
    preview(out, "An older rule about links", l, &blocked);
    blocked["blocked_by"] = json!([{"code": "odd", "group": "settings",
        "message": "Harbour walk is being restored."}]);
    preview(
        out,
        "An unknown cause with the computer's sentence",
        l,
        &blocked,
    );
    blocked["blocked_by"] = json!([{"code": "odd", "group": "wait"}]);
    preview(out, "An unknown cause", l, &blocked);
    blocked["blocked_by"] = json!([7]);
    preview(out, "Something that is no cause", l, &blocked);
    preview(out, "A preview that can't be read", l, &json!({}));
}

fn after_the_press(out: &mut String, l: Language) {
    let under_way = || {
        let mut phone = Phone::of(Computer::new(), l);
        phone.asks_for(GARDEN);
        let sent = phone.moves();
        (phone, sent)
    };
    let (mut phone, sent) = under_way();
    draw(out, "On its way", &phone.view());
    phone.goes_well(&sent);
    draw(out, "Moved", &phone.view());

    let (mut phone, sent) = under_way();
    phone.computer.somebody(&Change::Links("Juniper", None));
    phone.goes_well(&sent);
    draw(out, "Something has changed", &phone.view());

    let (mut phone, sent) = under_way();
    phone.computer.person = Person::Declines;
    let answer = phone.arrives(&sent).to_string();
    let _orders = phone.page.ended(1, &sent.id, Came::Said(answer.as_bytes()));
    draw(out, "Declined", &phone.view());

    for (code, message) in [
        ("hub_unavailable", "x"),
        ("not_found", "x"),
        ("unknown_workspace", "x"),
        ("write_not_permitted", "x"),
        ("odd", "The computer's own sentence."),
        ("odd", "\u{200b}"),
    ] {
        let (mut phone, sent) = under_way();
        phone.hears(&sent, &json!({"code": code, "message": message}));
        draw(out, &format!("Refused: {code}"), &phone.view());
    }
    for (title, on) in [
        ("Refused here: write_not_permitted", On::This),
        (
            "Refused on a computer without a name: write_not_permitted",
            On::Other {
                id: "birch".into(),
                name: String::new(),
            },
        ),
    ] {
        let (mut phone, _) = under_way();
        phone.page = Move::new(PROJECT, "Harbour walk", on, l);
        phone.page.set_offers(BOTH);
        let orders = phone.page.opens();
        phone.does(orders);
        phone.asks_for(GARDEN);
        phone.computer.refuses = Some(("write_not_permitted", Some("x")));
        let sent = phone.moves();
        phone.goes_well(&sent);
        draw(out, title, &phone.view());
    }

    let (mut phone, sent) = under_way();
    phone.ends(&sent, Came::Nothing);
    phone.passes(3);
    draw(out, "The answer got lost", &phone.view());
    phone.passes(30);
    draw(out, "Nobody knows", &phone.view());
    phone.computer.somebody(&Change::Moves(Some(ORCHARD)));
    phone.reads();
    phone.page.closes();
    draw(out, "Somebody has moved it since", &phone.view());
}

/// To write the files anew after a change: `UPDATE=1 cargo test -p project-move pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &now).unwrap();
        }
        let kept = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            kept == now,
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}
