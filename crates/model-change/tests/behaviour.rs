//! Each rule for choosing when to apply a model change, plus mixed sequences of replies, facts and presses.

mod common;
#[path = "behaviour/random.rs"]
mod random;
#[path = "behaviour/wire.rs"]
mod wire;

use common::*;
use model_change::{ButtonId::*, *};
use sentences::{Piece, text};
use serde_json::json;

fn ids(sheet: &Sheet) -> Vec<ButtonId> {
    sheet.buttons.iter().map(|button| button.id).collect()
}

fn sends(model: Selection, from: Option<ModelFrom>, basis: Option<&str>) -> Does {
    Does::Send {
        model,
        model_from: from,
        model_basis: basis.map(str::to_owned),
    }
}

#[test]
fn rule_01_no_turn_is_running() {
    let mut at_rest = facts();
    at_rest.turn = Turn::None;
    let (choice, does) = Choosing::pick(at_rest.clone());
    assert_eq!(
        does,
        // An older computer would refuse a member that it doesn't know.
        sends(at_rest.picked.selection.clone(), None, None)
    );
    assert_eq!(choice.sheet(&HERE), None);
    let (mut choice, id) = pending(facts());
    assert_eq!(
        choice.facts(at_rest),
        Some(sends(facts().picked.selection, None, None))
    );
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("several"))),
        None
    );
    choice.slow();
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn rule_02_a_turn_is_running() {
    let (mut choice, _) = pending(facts());
    assert_eq!(OPENS_AFTER.as_millis(), 700);
    assert_eq!(choice.sheet(&HERE), None);
    assert_eq!(choice.press(AfterTurn), None);
    choice.slow();
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(ids(&sheet), [AfterTurn, Cancel]);
    assert_eq!(sheet.lines[0].kind, LineKind::Reading);
    assert_eq!(
        text(&sheet.lines[0].says),
        "Checking what the change costs…"
    );
    assert_eq!(choice.press(Now), None);
}

#[test]
fn rule_03_the_answer_says_ask_false() {
    for slow in [false, true] {
        let (mut choice, id) = pending(facts());
        if slow {
            choice.slow();
        }
        let basis = "  exact/一  ";
        let reply = response(&facts(), false, Some(basis), json!([]), json!([]));
        assert_eq!(
            answer(&mut choice, id, &reply),
            Some(sends(
                facts().picked.selection,
                Some(ModelFrom::NextStep),
                Some(basis)
            ))
        );
        assert_eq!(choice.sheet(&HERE), None);
    }
}

#[test]
fn bare_ask_false_sends_before_slow() {
    let (mut choice, id) = pending(facts());
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("no-mid-turn-change"))),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextRun),
            None
        ))
    );
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn bare_ask_false_sends_and_closes_after_slow() {
    let (mut choice, id) = pending(facts());
    choice.slow();
    assert!(choice.sheet(&HERE).is_some());
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("no-mid-turn-change"))),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextRun),
            None
        ))
    );
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn expired_press_keeps_the_exact_choice_until_a_fresh_press() {
    for slow in [true, false] {
        for (offered, basis, from) in [
            (false, None, None),
            (true, None, Some(ModelFrom::NextRun)),
            (true, Some(" exact/一 "), Some(ModelFrom::NextStep)),
        ] {
            let (mut choice, id) = pending(facts());
            if slow {
                choice.slow();
            }
            choice.expire_press();
            let reply = response(&facts(), false, basis, json!([]), json!([]));
            let action = if offered {
                answer(&mut choice, id, &reply)
            } else {
                choice.costs(id, CostsAnswer::NotOffered)
            };
            assert_eq!(action, None);
            choice.expire_press();
            assert_eq!(choice.facts(facts()), None);
            assert_eq!(choice.costs(id, CostsAnswer::Lost), None);
            let page = choice.sheet(&HERE).unwrap();
            assert_eq!(ids(&page), [Change, Cancel]);
            assert!(page.buttons[0].filled);
            assert!(page.lines.is_empty());
            assert_eq!(choice.press(Now), None);
            assert_eq!(
                choice.press(Change),
                Some(sends(facts().picked.selection, from, basis))
            );
            assert_eq!(choice.press(Change), None);
            assert_eq!(choice.sheet(&HERE), None);
        }
    }
}

#[test]
fn expired_press_never_carries_the_basis_to_another_turn() {
    let (mut choice, id) = pending(facts());
    choice.expire_press();
    let reply = response(&facts(), false, Some("old"), json!([]), json!([]));
    assert_eq!(answer(&mut choice, id, &reply), None);
    let mut next = facts();
    next.turn = running("another");
    let second = read(choice.facts(next.clone()).unwrap());
    assert_eq!(choice.press(Change), None);
    assert_eq!(answer(&mut choice, id, &reply), None);
    let reply = response(&next, false, Some("new"), json!([]), json!([]));
    assert_eq!(answer(&mut choice, second, &reply), None);
    assert_eq!(
        choice.press(Change),
        Some(sends(
            next.picked.selection,
            Some(ModelFrom::NextStep),
            Some("new")
        ))
    );
}

#[test]
fn expired_press_when_the_turn_ends_never_sends_by_itself() {
    for answered in [true, false] {
        let (mut choice, id) = pending(facts());
        choice.expire_press();
        if answered {
            let reply = response(&facts(), false, Some("old"), json!([]), json!([]));
            assert_eq!(answer(&mut choice, id, &reply), None);
        }
        let mut idle = facts();
        idle.turn = Turn::None;
        assert_eq!(choice.facts(idle), None);
        assert_eq!(ids(&choice.sheet(&HERE).unwrap()), [Change, Cancel]);
        assert_eq!(choice.costs(id, CostsAnswer::NotOffered), None);
        if answered {
            assert_eq!(
                choice.press(Change),
                Some(sends(
                    facts().picked.selection,
                    Some(ModelFrom::NextRun),
                    None
                ))
            );
        } else {
            assert_eq!(choice.press(Cancel), Some(Does::Close));
            assert_eq!(choice.press(Change), None);
        }
    }
}

#[test]
fn rule_04_ask_true_shows_the_lines_and_buttons() {
    let (mut choice, id) = pending(facts());
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("several"))),
        None
    );
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(ids(&sheet), [Now, AfterTurn, Cancel]);
    assert_eq!(sheet.lines.len(), 1);
    assert_eq!(sheet.lines[0].kind, LineKind::Cost);
    assert!(text(&sheet.lines[0].says).ends_with("What it said and did stays."));
    assert!(
        sheet.buttons[0]
            .below
            .iter()
            .any(|line| text(line).contains("up to 654,000 tokens"))
    );
    assert!(
        sheet.buttons[0]
            .below
            .iter()
            .any(|line| text(line).contains("work in hand"))
    );
    assert!(
        sheet.buttons[1]
            .below
            .iter()
            .any(|line| text(line).contains("up to 26,000 tokens"))
    );
    assert!(
        !sheet.buttons[1]
            .below
            .iter()
            .any(|line| text(line).contains("work in hand"))
    );
    assert!(sheet.buttons[1].filled);
    assert!(!sheet.buttons[0].filled);
    assert_eq!(
        choice.press(AfterTurn),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextRun),
            None
        ))
    );
}

#[test]
fn ask_true_without_basis_keeps_the_sheet_and_its_costs() {
    let (mut choice, id) = pending(facts());
    let mut reply: serde_json::Value = serde_json::from_slice(example!("reasoning_lost")).unwrap();
    reply.as_object_mut().unwrap().remove("basis");
    reply.as_object_mut().unwrap().remove("run_id");
    assert_eq!(answer(&mut choice, id, &reply), None);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(ids(&sheet), [AfterTurn, Cancel]);
    assert!(text(&sheet.lines[0].says).contains("thoughts so far"));
    assert_eq!(choice.press(Now), None);
    reply["current"] = json!(17);
    let (mut choice, id) = pending(facts());
    assert_eq!(answer(&mut choice, id, &reply), None);
    assert_eq!(
        ids(&choice.sheet(&HERE).unwrap()),
        [TryAgain, AfterTurn, Cancel]
    );
}

#[test]
fn rule_05_the_answer_is_missing_unreadable_or_not_offered() {
    for (lost, moment) in [
        (CostsAnswer::Lost, None),
        (CostsAnswer::Answer(b"not JSON"), Some(ModelFrom::NextRun)),
    ] {
        let (mut choice, id) = pending(facts());
        assert_eq!(choice.costs(id, lost), None);
        let sheet = choice.sheet(&HERE).unwrap();
        assert_eq!(sheet.lines[0].kind, LineKind::Problem);
        assert_eq!(
            text(&sheet.lines[0].says),
            "What the change costs isn’t known."
        );
        assert_eq!(ids(&sheet), [TryAgain, AfterTurn, Cancel]);
        let retry = read(choice.press(TryAgain).unwrap());
        assert_ne!(id, retry);
        assert_eq!(choice.costs(id, CostsAnswer::NotOffered), None);
        assert_eq!(choice.press(Now), None);
        assert_eq!(
            choice.press(AfterTurn),
            Some(sends(facts().picked.selection, moment, None))
        );
    }
    let (mut choice, id) = pending(facts());
    choice.slow();
    assert_eq!(
        choice.costs(id, CostsAnswer::NotOffered),
        Some(sends(facts().picked.selection, None, None))
    );
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn rule_06_the_turn_ends_while_the_sheet_is_open() {
    let (mut choice, id) = pending(facts());
    choice.costs(id, CostsAnswer::Answer(example!("several")));
    let mut ended = facts();
    ended.turn = Turn::None;
    assert_eq!(choice.facts(ended), None);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(ids(&sheet), [Change, Cancel]);
    assert!(sheet.buttons[0].filled);
    assert!(
        sheet
            .lines
            .iter()
            .any(|line| text(&line.says).contains("26,000"))
    );
    assert!(
        !sheet
            .lines
            .iter()
            .any(|line| text(&line.says).contains("654,000"))
    );
    assert_eq!(choice.press(Now), None);
    assert_eq!(
        choice.press(Change),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextRun),
            None
        ))
    );
}

#[test]
fn rule_07_another_turn_or_running_model_requires_a_new_read() {
    let (mut choice, old) = pending(facts());
    choice.costs(old, CostsAnswer::Answer(example!("several")));
    let mut new = facts();
    new.turn = running("run_new");
    let fresh = read(choice.facts(new.clone()).unwrap());
    assert_ne!(old, fresh);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines[0].kind, LineKind::Reading);
    assert_eq!(
        text(&sheet.lines[0].says),
        "A new turn has begun. Checking what the change costs…"
    );
    assert_eq!(
        choice.costs(old, CostsAnswer::Answer(example!("several"))),
        None
    );
    assert_eq!(choice.press(Now), None);
    answer(
        &mut choice,
        fresh,
        &response(&new, true, Some("fresh"), json!([]), json!([])),
    );
    new.current.selection.variant = Some("high".into());
    assert!(matches!(choice.facts(new), Some(Does::Read(_))));
    assert_eq!(
        text(&choice.sheet(&HERE).unwrap().lines[0].says),
        "Checking what the change costs…"
    );
}

#[test]
fn newest_answers_are_authoritative_and_facts_may_catch_up() {
    let (mut choice, id) = pending(facts());
    let mut caught_up = facts();
    caught_up.turn = running("run_new");
    caught_up.current.selection.variant = Some("new".into());
    let reply = response(
        &caught_up,
        true,
        Some("new scope"),
        json!([{ "code": "turn_reasoning_lost" }]),
        json!([]),
    );
    assert_eq!(answer(&mut choice, id, &reply), None);
    assert!(ids(&choice.sheet(&HERE).unwrap()).contains(&Now));
    assert_eq!(choice.facts(caught_up), None);
    assert_eq!(
        choice.press(Now),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextStep),
            Some("new scope")
        ))
    );
}

#[test]
fn rule_08_a_change_that_waits_can_be_moved_or_kept() {
    let mut change = failed();
    change.failed = None;
    let (mut choice, order) = Choosing::waiting(change.clone(), facts());
    let id = read(order.unwrap());
    assert_eq!(
        text(&choice.sheet(&HERE).unwrap().title),
        "GPT-5.6 at the end of the turn"
    );
    assert_eq!(ids(&choice.sheet(&HERE).unwrap()), [Keep, Close]);
    let reply = response(&facts(), false, Some("ready at once"), json!([]), json!([]));
    assert_eq!(answer(&mut choice, id, &reply), None);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(ids(&sheet), [Now, Keep, Close]);
    assert!(sheet.lines.is_empty());
    assert!(sheet.buttons.iter().all(|button| !button.filled));
    let mut ended = facts();
    ended.turn = Turn::None;
    assert_eq!(choice.facts(ended), Some(Does::Close));
    assert_eq!(choice.sheet(&HERE), None);
    change.from = ModelFrom::NextStep;
    let (mut choice, none) = Choosing::waiting(change, facts());
    assert_eq!(none, None);
    assert_eq!(ids(&choice.sheet(&HERE).unwrap()), [AfterTurn, Keep, Close]);
    assert_eq!(
        choice.facts(Facts {
            turn: running("run_next"),
            ..facts()
        }),
        Some(Does::Close)
    );
}

#[test]
fn waiting_can_stay_open_without_a_basis_and_read_again_after_current_changes() {
    let mut change = failed();
    change.failed = None;
    let (mut choice, order) = Choosing::waiting(change, facts());
    let id = read(order.unwrap());
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("no-mid-turn-change"))),
        None
    );
    assert_eq!(ids(&choice.sheet(&HERE).unwrap()), [Keep, Close]);
    assert_eq!(
        choice.facts(Facts {
            pays: Pays::Plan(None),
            ..facts()
        }),
        None
    );
    let mut new = facts();
    new.current.selection.variant = Some("high".into());
    assert!(matches!(choice.facts(new), Some(Does::Read(_))));
}

#[test]
fn rule_09_a_change_that_did_not_happen_needs_a_fresh_basis_to_retry_now() {
    let (mut choice, order) = Choosing::waiting(failed(), facts());
    let id = read(order.unwrap());
    assert_eq!(choice.press(Now), None);
    assert_eq!(choice.costs(id, CostsAnswer::Lost), None);
    assert_eq!(ids(&choice.sheet(&HERE).unwrap()), [TryAgain, Keep, Close]);
    let id = read(choice.press(TryAgain).unwrap());
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(example!("several"))),
        None
    );
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(text(&sheet.title), "Not changed to GPT-5.6");
    assert_eq!(sheet.lines[0].kind, LineKind::Problem);
    assert!(text(&sheet.lines[0].says).contains("sign-in"));
    assert_eq!(ids(&sheet), [Now, Keep, Close]);
    assert_eq!(text(&sheet.buttons[0].title), "Try again now");
    assert_eq!(
        text(&sheet.buttons[0].below[0]),
        "The step that’s running now finishes first."
    );
    assert_eq!(
        text(&sheet.buttons[2].below[0]),
        "The next turn tries it again."
    );
    assert_eq!(
        choice.press(Now),
        Some(sends(
            facts().picked.selection,
            Some(ModelFrom::NextStep),
            Some("  opaque/Ω:example  ")
        ))
    );
    let row = row(Some(&failed()), &facts(), &HERE).unwrap();
    assert!(row.problem);
    assert_eq!(text(&row.keep), "Keep Claude Opus 5.6");
    assert!(text(&row.text).ends_with("The next turn tries it again."));
}

#[test]
fn rule_10_keep_sends_the_running_selection() {
    let (mut choice, _) = Choosing::waiting(failed(), facts());
    assert_eq!(
        choice.press(Keep),
        Some(sends(
            facts().current.selection,
            Some(ModelFrom::NextRun),
            None
        ))
    );
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn rule_11_one_press_one_send() {
    let (mut choice, id) = pending(facts());
    choice.costs(id, CostsAnswer::Answer(example!("several")));
    assert!(matches!(choice.press(Now), Some(Does::Send { .. })));
    for button in [Now, AfterTurn, Change, Keep, TryAgain, Cancel, Close] {
        assert_eq!(choice.press(button), None);
    }
    assert_eq!(choice.costs(id, CostsAnswer::NotOffered), None);
    assert_eq!(
        choice.facts(Facts {
            turn: running("run_next"),
            ..facts()
        }),
        None
    );
    choice.slow();
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn held_turn_promotes_now_but_unavailable_only_offers_after_turn() {
    let mut held = facts();
    held.turn = Turn::WaitingForLimit {
        run_id: Some("run_example".into()),
        resets_at_ms: Some(1_800_000_000_000),
    };
    let (mut choice, id) = pending(held.clone());
    choice.costs(id, CostsAnswer::Answer(example!("turn_reasoning_lost")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(
        sheet.lines.len(),
        1,
        "a cost below a button counts as known"
    );
    assert_eq!(sheet.lines[0].kind, LineKind::Holds);
    assert!(
        sheet.lines[0]
            .says
            .pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Time { .. }))
    );
    assert!(sheet.buttons[0].filled);
    let (mut choice, id) = pending(held);
    choice.costs(id, CostsAnswer::Answer(example!("unavailable")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines[1].kind, LineKind::Problem);
    assert_eq!(ids(&sheet), [AfterTurn, Cancel]);
    assert!(sheet.buttons[0].filled);
    assert_eq!(
        text(&sheet.buttons[0].below[0]),
        "The next turn tries GPT-5.6."
    );
}

#[test]
fn effort_and_speed_distinguish_selections_but_not_cost_sentences() {
    let facts = same_model_facts(facts());
    let (mut choice, id) = pending(facts.clone());
    let example: serde_json::Value = serde_json::from_slice(example!("effort_replaced")).unwrap();
    let reply = response(
        &facts,
        true,
        Some("basis"),
        example["next_step"].clone(),
        example["next_run"].clone(),
    );
    answer(&mut choice, id, &reply);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(text(&sheet.title), "Change Fern to GPT-5.6 · xhigh?");
    assert_eq!(
        text(&sheet.lines[0].says),
        "GPT-5.6 has no “xhigh”. It works with “high” instead."
    );
    assert_eq!(
        text(&sheet.buttons[1].below[0]),
        "GPT-5.6 · high finishes what it’s doing."
    );
}

#[test]
fn regression_reasons_use_the_apps_computer_and_names() {
    struct AppNames;
    impl Names for AppNames {
        fn name(&self, of: Of, id: &str) -> Option<String> {
            (of == Of::Provider && id == "openai").then(|| "Studio account".into())
        }
    }
    let remote = Around {
        on: Where::On(Filling::name("studio", Of::Computer, None).unwrap()),
        names: &AppNames,
    };
    let mut record: serde_json::Value = serde_json::from_slice(example!("runner-change")).unwrap();
    record["failed"]["causes"] = json!([
        {"module": "synapse", "group": "update", "code": "engine_part_missing"}
    ]);
    let change = ModelChange::read(&serde_json::to_vec(&record).unwrap()).unwrap();
    let facts = facts();
    let (choice, _) = Choosing::waiting(change.clone(), facts.clone());
    for (around, computer) in [(&remote, "on studio"), (&HERE, "on this computer")] {
        let sheet = choice.sheet(around).unwrap();
        assert_eq!(sheet.lines[0].kind, LineKind::Problem);
        let reason = format!(
            "A part of Local AI Engine is missing {computer}, so some or all models can’t run."
        );
        assert_eq!(text(&sheet.lines[0].says), reason);
        assert!(text(&row(Some(&change), &facts, around).unwrap().text).contains(&reason));
    }
    let (mut choice, id) = pending(facts.clone());
    choice.costs(id, CostsAnswer::Answer(example!("unavailable")));
    assert!(
        text(&choice.sheet(&remote).unwrap().lines[0].says)
            .contains("The sign-in for Studio account has ended.")
    );
    assert!(
        text(&row(Some(&failed()), &facts, &remote).unwrap().text)
            .contains("The sign-in for Studio account has ended.")
    );
}

#[test]
fn regression_unavailable_stays_in_the_list_and_prefers_next_step() {
    let fixture: serde_json::Value = serde_json::from_slice(example!("unavailable")).unwrap();
    let now = fixture["next_step"].clone();
    let later = json!([{"code": "unavailable", "values": {}}]);
    for (step, end, why, has_now) in [
        (
            now.clone(),
            json!([]),
            "The sign-in for OpenAI has ended.",
            false,
        ),
        (
            now,
            later.clone(),
            "The sign-in for OpenAI has ended.",
            false,
        ),
        (json!([]), later, "GPT-5.6 can’t work at the moment.", true),
    ] {
        let facts = facts();
        let (mut choice, id) = pending(facts.clone());
        answer(
            &mut choice,
            id,
            &response(&facts, true, Some("basis"), step, end),
        );
        let sheet = choice.sheet(&HERE).unwrap();
        assert_eq!(sheet.lines.len(), 1);
        assert_eq!(sheet.lines[0].kind, LineKind::Problem);
        assert!(text(&sheet.lines[0].says).ends_with(why));
        assert_eq!(ids(&sheet).contains(&Now), has_now);
        let after = sheet
            .buttons
            .iter()
            .find(|button| button.id == AfterTurn)
            .unwrap();
        assert_eq!(
            after.below.iter().map(text).collect::<Vec<_>>(),
            ["The next turn tries GPT-5.6."]
        );
    }
}

#[test]
fn regression_spanish_and_french_join_reasons_as_separate_sentences() {
    for (language, unavailable, failed_title) in [
        (
            Language::Spanish,
            "GPT-5.6 no puede trabajar por ahora. La sesión",
            "No se cambió a GPT-5.6 · xhigh. La sesión",
        ),
        (
            Language::French,
            "GPT-5.6 ne peut pas travailler pour le moment. La session",
            "Le passage à GPT-5.6 · xhigh n’a pas eu lieu. La session",
        ),
    ] {
        let facts = Facts {
            language,
            ..facts()
        };
        let (mut choice, id) = pending(facts.clone());
        choice.costs(id, CostsAnswer::Answer(example!("unavailable")));
        assert!(text(&choice.sheet(&HERE).unwrap().lines[0].says).starts_with(unavailable));
        assert!(text(&row(Some(&failed()), &facts, &HERE).unwrap().text).starts_with(failed_title));
    }
}

#[test]
fn regression_apply_now_explains_which_step_finishes_even_when_thoughts_are_lost() {
    let (mut choice, id) = pending(facts());
    choice.costs(id, CostsAnswer::Answer(example!("turn_reasoning_lost")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.buttons[0].id, Now);
    assert_eq!(
        sheet.buttons[0].below.iter().map(text).collect::<Vec<_>>(),
        [
            "The step that’s running now finishes first.",
            "The thoughts about the work in hand are lost, too.",
        ]
    );
}

#[test]
fn regression_apply_now_at_a_limit_promises_only_an_attempt() {
    let facts = Facts {
        turn: Turn::WaitingForLimit {
            run_id: Some("run_example".into()),
            resets_at_ms: None,
        },
        ..facts()
    };
    let (mut choice, id) = pending(facts);
    choice.costs(id, CostsAnswer::Answer(example!("turn_reasoning_lost")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(
        text(&sheet.buttons[0].below[0]),
        "The turn tries GPT-5.6 now instead of waiting."
    );
}

#[test]
fn regression_check_the_costs_again_reads_without_sending() {
    let (mut choice, id) = pending(facts());
    choice.costs(id, CostsAnswer::Lost);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.buttons[0].id, TryAgain);
    assert_eq!(text(&sheet.buttons[0].title), "Check the costs again");
    assert_ne!(id, read(choice.press(TryAgain).unwrap()));
}
