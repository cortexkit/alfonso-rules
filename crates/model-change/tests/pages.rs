//! Read the sheets and rows as a person would, using invented replies instead of a connected app.

mod common;

use std::{fmt::Write as _, fs, path::Path};

use common::*;
use model_change::{
    About, Choosing, CostsAnswer, Facts, Language, ModelFrom, Pays, Price, Row, Sheet, Shown, Turn,
    row,
};
use sentences::Piece;
use serde_json::{Value, json};

#[test]
fn pages_in_every_language() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages");
    let update = std::env::var_os("UPDATE").is_some_and(|value| value == "1");
    if update {
        fs::create_dir_all(&pages).unwrap();
    }
    for language in Language::ALL {
        let path = pages.join(format!("{}.txt", language.tag()));
        let page = page(language);
        if update {
            fs::write(&path, &page).unwrap();
        }
        let before = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}; write with UPDATE=1", path.display()));
        let changed_at = before
            .lines()
            .zip(page.lines())
            .position(|(one, two)| one != two)
            .unwrap_or_else(|| before.lines().count().min(page.lines().count()));
        assert!(
            before == page,
            "{} differs at line {}; write it with UPDATE=1 and read the diff",
            path.display(),
            changed_at + 1
        );
    }
}

fn page(lang: Language) -> String {
    let mut out = String::new();
    let mut facts = facts();
    facts.language = lang;
    facts.picked.full = name("GPT-5.6 · xhigh", lang);
    facts.current.full = name("Claude Opus 5.6 · medium", lang);
    let (mut choice, _) = pending(facts.clone());
    choice.slow();
    sheet(&mut out, "Reading", &choice.sheet(&HERE).unwrap());

    let another_effort = same_model_facts(facts.clone());
    let (mut effort_choice, effort_id) = pending(another_effort.clone());
    let effort_reply = serde_json::from_slice::<Value>(example!("effort_replaced")).unwrap();
    let reply = response(
        &another_effort,
        true,
        Some("sample"),
        effort_reply["next_step"].clone(),
        effort_reply["next_run"].clone(),
    );
    answer(&mut effort_choice, effort_id, &reply);
    sheet(
        &mut out,
        "Changing the effort of the same model",
        &effort_choice.sheet(&HERE).unwrap(),
    );
    let mut restarted = facts.clone();
    restarted.turn = running("run_next");
    choice.facts(restarted);
    sheet(
        &mut out,
        "Reading again after a new turn",
        &choice.sheet(&HERE).unwrap(),
    );

    let (mut choice, id) = pending(facts.clone());
    choice.costs(id, CostsAnswer::Lost);
    sheet(&mut out, "Reading failed", &choice.sheet(&HERE).unwrap());
    let (mut choice, id) = pending(facts.clone());
    choice.costs(id, CostsAnswer::Answer(example!("future_cost")));
    sheet(
        &mut out,
        "The answer has only an unknown cost",
        &choice.sheet(&HERE).unwrap(),
    );

    let mut quick = facts.clone();
    quick.about = About::ThisChat;
    let (mut choice, id) = pending(quick);
    choice.costs(id, CostsAnswer::Answer(example!("reasoning_lost")));
    sheet(
        &mut out,
        "Changing a chat without a named Fonso",
        &choice.sheet(&HERE).unwrap(),
    );

    let (mut choice, id) = pending(facts.clone());
    choice.costs(id, CostsAnswer::Answer(example!("several")));
    sheet(
        &mut out,
        "Common and moment-specific costs",
        &choice.sheet(&HERE).unwrap(),
    );
    choice.facts(Facts {
        turn: Turn::None,
        ..facts.clone()
    });
    sheet(
        &mut out,
        "Turn ended while the sheet was open",
        &choice.sheet(&HERE).unwrap(),
    );

    for (label, pay) in [
        ("Cost with a named plan", Pays::Plan(Some("ChatGPT".into()))),
        ("Cost with an unnamed plan", Pays::Plan(None)),
        (
            "Cost with a price",
            Pays::ByUse(Some(Price {
                nanos_per_million: 4_890_000_000,
                currency: "USD".into(),
            })),
        ),
        ("Cost paid by use with no price", Pays::ByUse(None)),
    ] {
        let paying = Facts {
            pays: pay,
            ..facts.clone()
        };
        let (mut choice, id) = pending(paying.clone());
        choice.costs(id, CostsAnswer::Answer(example!("cache_lost")));
        sheet(&mut out, label, &choice.sheet(&HERE).unwrap());
        let (mut choice, id) = pending(paying.clone());
        let no_size = json!([{"code": "cache_lost"}]);
        let reply = response(&paying, true, Some("sample"), no_size.clone(), no_size);
        answer(&mut choice, id, &reply);
        let label = format!("{label}, of unknown size");
        sheet(&mut out, &label, &choice.sheet(&HERE).unwrap());
    }
    let (mut choice, id) = pending(facts.clone());
    let mut example: Value = serde_json::from_slice(example!("attachments_unreadable")).unwrap();
    example["next_step"][0]["values"] = json!({"pictures": 0, "documents": 2});
    example["next_run"][0]["values"] = json!({"pictures": 0, "documents": 2});
    answer(&mut choice, id, &example);
    sheet(
        &mut out,
        "Unreadable files without pictures",
        &choice.sheet(&HERE).unwrap(),
    );

    for (label, resets_at_ms) in [
        ("Held by a limit with a reset time", Some(1_800_000_000_000)),
        ("Held by a limit without a reset time", None),
    ] {
        let (mut choice, id) = pending(Facts {
            turn: Turn::WaitingForLimit {
                run_id: Some("run_example".into()),
                resets_at_ms,
            },
            ..facts.clone()
        });
        choice.costs(id, CostsAnswer::Answer(example!("turn_reasoning_lost")));
        sheet(&mut out, label, &choice.sheet(&HERE).unwrap());
    }

    let (mut choice, id) = pending(facts.clone());
    choice.costs(id, CostsAnswer::Answer(example!("unavailable")));
    sheet(
        &mut out,
        "Unavailable at both moments",
        &choice.sheet(&HERE).unwrap(),
    );

    let (mut choice, id) = pending(facts.clone());
    let mut reply: Value = serde_json::from_slice(example!("unavailable")).unwrap();
    reply["next_run"] = json!([]);
    answer(&mut choice, id, &reply);
    sheet(
        &mut out,
        "Unavailable at the next step only",
        &choice.sheet(&HERE).unwrap(),
    );

    let (mut choice, id) = pending(facts.clone());
    let why = json!([{"code": "unavailable", "values": {}}]);
    let reply = response(&facts, true, None, json!([]), why);
    answer(&mut choice, id, &reply);
    sheet(
        &mut out,
        "Unavailable without a readable reason or a basis",
        &choice.sheet(&HERE).unwrap(),
    );

    let change = failed();
    show_row(
        &mut out,
        "Failed row",
        &row(Some(&change), &facts, &HERE).unwrap(),
    );
    let (mut choice, order) = Choosing::waiting(change.clone(), facts.clone());
    choice.costs(
        read(order.unwrap()),
        CostsAnswer::Answer(example!("several")),
    );
    sheet(
        &mut out,
        "Failed change with a fresh reading",
        &choice.sheet(&HERE).unwrap(),
    );

    let mut without_reason = change.clone();
    without_reason.failed.as_mut().unwrap().causes.clear();
    let (mut choice, order) = Choosing::waiting(without_reason, facts.clone());
    choice.costs(read(order.unwrap()), CostsAnswer::Lost);
    sheet(
        &mut out,
        "Failed change without a reason or a reading",
        &choice.sheet(&HERE).unwrap(),
    );

    let mut waiting = change;
    waiting.failed = None;
    show_row(
        &mut out,
        "Waiting for the end of the turn row",
        &row(Some(&waiting), &facts, &HERE).unwrap(),
    );
    let (mut choice, order) = Choosing::waiting(waiting.clone(), facts.clone());
    sheet(
        &mut out,
        "Waiting for the end of the turn and reading the costs",
        &choice.sheet(&HERE).unwrap(),
    );
    answer(
        &mut choice,
        read(order.unwrap()),
        &response(&facts, false, Some("sample"), json!([]), json!([])),
    );
    sheet(
        &mut out,
        "Waiting for the end of the turn, can apply at the next step",
        &choice.sheet(&HERE).unwrap(),
    );
    waiting.from = ModelFrom::NextStep;
    show_row(
        &mut out,
        "Waiting for the next step row",
        &row(Some(&waiting), &facts, &HERE).unwrap(),
    );
    let (choice, _) = Choosing::waiting(waiting, facts.clone());
    sheet(
        &mut out,
        "Waiting for the next step",
        &choice.sheet(&HERE).unwrap(),
    );
    assert_eq!(row(None, &facts, &HERE), None);
    let _ = out.pop();
    out
}

fn sheet(out: &mut String, label: &str, sheet: &Sheet) {
    writeln!(out, "[{label}]\n{}", render(&sheet.title)).unwrap();
    for line in &sheet.lines {
        writeln!(out, "  ({:?}) {}", line.kind, render(&line.says)).unwrap();
    }
    for button in &sheet.buttons {
        let filled = if button.filled { " (filled)" } else { "" };
        writeln!(
            out,
            "  [{}]{filled} {}",
            button.id.as_str(),
            render(&button.title)
        )
        .unwrap();
        for line in &button.below {
            writeln!(out, "    {}", render(line)).unwrap();
        }
    }
    writeln!(out).unwrap();
}

fn show_row(out: &mut String, label: &str, row: &Row) {
    writeln!(
        out,
        "[{label}]\n{}\n  [keep] {}\n",
        render(&row.text),
        render(&row.keep)
    )
    .unwrap();
}

fn render(sentence: &Shown) -> String {
    let lang = sentence.language;
    sentence
        .pieces
        .iter()
        .map(|one| match one {
            Piece::Words(words)
            | Piece::Name { text: words, .. }
            | Piece::Quote { text: words, .. } => words.clone(),
            Piece::Count(n) => lang.grouped(&n.to_string()),
            Piece::Money { nanos, currency } => {
                assert_eq!(currency, "USD");
                format!(
                    "${}{}{:02}",
                    nanos / 1_000_000_000,
                    lang.decimal_mark(),
                    nanos / 10_000_000 % 100
                )
            }
            Piece::Time { .. } => "18:00".into(),
            other => panic!("add a sample rendering for {other:?}"),
        })
        .collect()
}
