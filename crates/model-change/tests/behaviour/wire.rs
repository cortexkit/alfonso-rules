use crate::common::*;
use model_change::{
    ButtonId, Choosing, Cost, Costs, CostsAnswer, Does, Facts, LineKind, ModelChange, ModelFrom,
    Selection,
};
use sentences::text;
use serde_json::{Value, json};

#[test]
fn each_cost_code_has_a_wire_example() {
    let rows: &[(&[u8], Cost)] = &[
        (example!("reasoning_lost"), Cost::ReasoningLost),
        (example!("turn_reasoning_lost"), Cost::TurnReasoningLost),
        (
            example!("cache_lost"),
            Cost::CacheLost {
                tokens_at_most: Some(653201),
            },
        ),
        (
            example!("too_long"),
            Cost::TooLong {
                tokens: 653201,
                limit_tokens: 400000,
            },
        ),
        (
            example!("attachments_unreadable"),
            Cost::AttachmentsUnreadable {
                pictures: 3,
                documents: 2,
            },
        ),
        (
            example!("effort_replaced"),
            Cost::EffortReplaced {
                from: "xhigh".into(),
                to: "high".into(),
            },
        ),
        (example!("future_cost"), Cost::Unknown),
    ];
    for (bytes, cost) in rows {
        let costs = Costs::read(bytes).unwrap();
        assert_eq!(costs.next_step.as_slice(), std::slice::from_ref(cost));
        assert_eq!(costs.basis.as_deref(), Some("  opaque/Ω:example  "));
    }
    let costs = Costs::read(example!("unavailable")).unwrap();
    assert!(matches!(&costs.next_step[..], [Cost::Unavailable(causes)] if causes.len() == 1));
}

#[test]
fn both_spellings_of_model_change_read_the_same() {
    let runner = ModelChange::read(example!("runner-change")).unwrap();
    let chat = ModelChange::read(example!("chat-change")).unwrap();
    assert_eq!(runner, chat);
    assert_eq!(chat.running.service_tier.as_deref(), Some("standard"));
    let failed = chat.failed.unwrap();
    assert_eq!(failed.at_ms, 1_800_000_001_000);
    assert_eq!(failed.causes.len(), 1);
}

#[test]
fn unusable_values_and_future_members_do_not_erase_readable_costs() {
    let mut reply: Value = serde_json::from_slice(example!("cache_lost")).unwrap();
    reply["new_member"] = json!(["ignored"]);
    reply["next_step"].as_array_mut().unwrap().extend([
        json!({"code": "too_long", "values": {"tokens": "many"}}),
        json!({"code": "attachments_unreadable", "values": {"pictures": 0, "documents": 0}}),
        json!({"code": "future", "values": {"other": true}}),
    ]);
    let costs = Costs::read(&serde_json::to_vec(&reply).unwrap()).unwrap();
    assert_eq!(
        costs.next_step,
        [
            Cost::CacheLost {
                tokens_at_most: Some(653201)
            },
            Cost::Unknown,
            Cost::Unknown,
            Cost::Unknown
        ]
    );
    let (mut choice, id) = pending(facts());
    answer(&mut choice, id, &reply);
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines.len(), 1);
    assert_eq!(
        text(&sheet.lines[0].says),
        "The conversation is read again once: up to 654,000 tokens."
    );
    let (mut choice, id) = pending(facts());
    choice.costs(id, CostsAnswer::Answer(example!("future_cost")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines[0].kind, LineKind::Problem);
    assert_eq!(
        text(&sheet.lines[0].says),
        "What the change costs isn’t known."
    );
}

#[test]
fn basis_is_opaque_and_its_limit_counts_characters() {
    for (basis, usable) in [
        ("".to_owned(), false),
        ("λ".repeat(200), true),
        ("λ".repeat(201), false),
        (" \n ".to_owned(), true),
    ] {
        let reply = response(&facts(), true, Some(&basis), json!([]), json!([]));
        let costs = Costs::read(&serde_json::to_vec(&reply).unwrap()).unwrap();
        assert_eq!(costs.basis, usable.then_some(basis));
    }
}

#[test]
fn a_no_ask_reply_may_omit_or_skip_unreadable_selections() {
    let costs = Costs::read(example!("no-mid-turn-change")).unwrap();
    assert!(!costs.ask);
    assert_eq!(costs.current, None);
    assert_eq!(costs.model, None);
    assert!(Costs::read(br#"{"ask": false, "current": [], "model": 4}"#).is_some());
    for reply in [
        br#"{"ask": true}"#.as_slice(),
        br#"{"ask": "false"}"#,
        br#"{}"#,
    ] {
        assert!(Costs::read(reply).is_none());
    }
}

/// The part `at` of an exchange with Agent Coordination.
fn recorded(file: &[u8], at: &str) -> Value {
    let exchange: Value = serde_json::from_slice(file).unwrap();
    exchange.pointer(at).unwrap().clone()
}

macro_rules! exchange {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/agent-coordination/",
            $name,
            ".json"
        ))
    };
}

/// The pick that the recorded exchanges are about.
fn recorded_pick() -> (Choosing, u64) {
    let selection = |of: Value| serde_json::from_value::<Selection>(of).unwrap();
    let mut facts: Facts = facts();
    facts.turn = running("run-1");
    facts.picked.selection = selection(recorded(exchange!("costs"), "/request/params/model"));
    facts.current.selection = selection(recorded(exchange!("costs"), "/reply/current"));
    pending(facts)
}

#[test]
fn now_sends_what_agent_coordination_was_recorded_with() {
    let (mut choice, id) = recorded_pick();
    assert_eq!(
        answer(&mut choice, id, &recorded(exchange!("costs"), "/reply")),
        None
    );
    let Some(Does::Send {
        model,
        model_from: Some(ModelFrom::NextStep),
        model_basis: Some(basis),
    }) = choice.press(ButtonId::Now)
    else {
        panic!("the change must go out for the next step, with its basis");
    };
    let sent = recorded(exchange!("next-step"), "/request/params");
    assert_eq!(sent["model"], json!(model));
    assert_eq!(sent["model_basis"], json!(basis));
    assert_eq!(sent["model_from"], json!("next_step"));
}

#[test]
fn at_the_end_of_the_turn_sends_what_agent_coordination_was_recorded_with() {
    let (mut choice, id) = recorded_pick();
    answer(&mut choice, id, &recorded(exchange!("costs"), "/reply"));
    let Some(Does::Send {
        model,
        model_from: Some(ModelFrom::NextRun),
        model_basis: None,
    }) = choice.press(ButtonId::AfterTurn)
    else {
        panic!("the change must go out for the next turn, without a basis");
    };
    let sent = recorded(exchange!("next-run"), "/request/params");
    assert_eq!(sent["model"], json!(model));
    assert_eq!(sent["model_from"], json!("next_run"));
    assert_eq!(sent.get("model_basis"), None);
}

#[test]
fn a_runner_without_the_choice_changes_at_the_end_of_the_turn_without_a_sheet() {
    let (mut choice, id) = recorded_pick();
    let reply = recorded(exchange!("costs-unsupported"), "/reply");
    let does = answer(&mut choice, id, &reply);
    assert!(matches!(
        does,
        Some(Does::Send {
            model_from: Some(ModelFrom::NextRun),
            model_basis: None,
            ..
        })
    ));
    assert_eq!(choice.sheet(&HERE), None);
}

#[test]
fn a_lost_cache_without_a_size_is_said_without_a_number() {
    for values in [
        json!({}),
        json!({"tokens_at_most": 0}),
        json!({"tokens_at_most": -1}),
    ] {
        let cost = json!([{"code": "cache_lost", "values": values}]);
        let (mut choice, id) = pending(facts());
        let reply = response(&facts(), true, Some("basis"), cost.clone(), cost);
        answer(&mut choice, id, &reply);
        let sheet = choice.sheet(&HERE).unwrap();
        assert_eq!(sheet.lines.len(), 1);
        assert_eq!(sheet.lines[0].kind, LineKind::Cost);
        assert_eq!(
            text(&sheet.lines[0].says),
            "The conversation is read again once."
        );
    }
}

macro_rules! harness {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/thalamus-model-change-costs-v1/",
            $name,
            ".reply.json"
        ))
    };
}

/// The pick that the answers of the harnesses are about.
fn harness_pick() -> (Choosing, u64) {
    let reply: Value = serde_json::from_slice(harness!("another-model")).unwrap();
    let selection = |of: &Value| serde_json::from_value::<Selection>(of.clone()).unwrap();
    let mut facts = facts();
    facts.turn = running(reply["run_id"].as_str().unwrap());
    facts.picked.selection = selection(&reply["model"]);
    facts.current.selection = selection(&reply["current"]);
    pending(facts)
}

#[test]
fn recorded_answers_that_ask_nothing_send_at_once() {
    for (reply, moment) in [
        (harness!("same-model").as_slice(), ModelFrom::NextStep),
        (harness!("effort-costs-nothing"), ModelFrom::NextStep),
        // Both name costs all the same.
        (harness!("no-turn-runs"), ModelFrom::NextRun),
        (harness!("turn-with-its-own-model"), ModelFrom::NextRun),
    ] {
        let (mut choice, id) = harness_pick();
        let Some(Does::Send {
            model_from: Some(from),
            model_basis,
            ..
        }) = choice.costs(id, CostsAnswer::Answer(reply))
        else {
            panic!("a change that needs no choice must go out");
        };
        assert_eq!(from, moment);
        assert_eq!(model_basis.is_some(), moment == ModelFrom::NextStep);
        assert_eq!(choice.sheet(&HERE), None);
    }
}

#[test]
fn recorded_costs_stand_in_one_order_whichever_the_runner_lists_first() {
    let thoughts = "Fern’s thoughts so far are lost, because GPT-5.6 can’t read them. What it said and did stays.";
    let again = "The conversation is read again once: up to 1,000 tokens.";
    for (reply, lines) in [
        (harness!("effort-costs-the-cache").as_slice(), vec![again]),
        (
            harness!("a-cost-without-a-number"),
            vec!["The conversation is read again once."],
        ),
        (harness!("another-model"), vec![thoughts, again]),
        (
            harness!("a-smaller-model"),
            vec![
                thoughts,
                again,
                "The chat is shortened first, because GPT-5.6 can’t read all of it at once.",
                "GPT-5.6 can’t read 1 picture in this chat.",
                "GPT-5.6 has no “max”. It works with “high” instead.",
            ],
        ),
    ] {
        let (mut choice, id) = harness_pick();
        assert_eq!(choice.costs(id, CostsAnswer::Answer(reply)), None);
        let sheet = choice.sheet(&HERE).unwrap();
        let said: Vec<_> = sheet.lines.iter().map(|line| text(&line.says)).collect();
        assert_eq!(said, lines);
        assert_eq!(sheet.buttons[0].id, ButtonId::Now);
    }
    let (mut choice, id) = harness_pick();
    choice.costs(id, CostsAnswer::Answer(harness!("not-offered")));
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines[0].kind, LineKind::Problem);
    assert_eq!(sheet.buttons[0].id, ButtonId::AfterTurn);
}

#[test]
fn a_recorded_answer_that_asks_without_costs_says_that_they_are_unknown() {
    let (mut choice, id) = harness_pick();
    assert_eq!(
        choice.costs(id, CostsAnswer::Answer(harness!("costs-unknown"))),
        None
    );
    let sheet = choice.sheet(&HERE).unwrap();
    assert_eq!(sheet.lines[0].kind, LineKind::Problem);
    assert_eq!(
        text(&sheet.lines[0].says),
        "What the change costs isn’t known."
    );
    // The answer has a basis, so the change can still be made now.
    assert_eq!(sheet.buttons[0].id, ButtonId::Now);
}
