use super::*;
use crate::list::sample::Sample;
use crate::rows::items::Line;

fn step(id: &str, model: Option<&str>, parts: Value) -> Value {
    let mut row =
        json!({"messageId": id, "role": "assistant", "replyMethod": "text", "parts": parts});
    if let Some(model) = model {
        row["model"] = json!({"provider": "test", "model": model});
    }
    row
}

fn text_reply(id: &str, model: Option<&str>) -> Value {
    step(id, model, json!([{"type": "text", "text": "A reply."}]))
}

fn sample(messages: Vec<Value>) -> Sample {
    Sample::checked(&json!({"messages": messages}))
}

fn open(answer: &Answer, view: View) -> Bench {
    let mut bench = Bench::new();
    bench.view = view;
    assert_eq!(bench.held.opened(answer), Taken::Done);
    bench.draw();
    bench
}

pub(super) fn divider(thing: &Thing) -> Option<&Line> {
    let Thing::Item(item) = thing else {
        return None;
    };
    match &**item {
        Item::Line(line) if line.tone == LineTone::Model && line.models.is_none() => Some(line),
        _ => None,
    }
}

fn dividers(bench: &Bench) -> Vec<(&str, &str, Option<&str>)> {
    let mut parts = bench.making.parts().iter().peekable();
    let mut lines = Vec::new();
    while let Some(part) = parts.next() {
        if let Some(line) = divider(&part.what) {
            lines.push((
                line.id.as_str(),
                line.text.as_str(),
                parts.peek().and_then(|next| next.entry.as_deref()),
            ));
        }
    }
    lines
}

#[test]
fn a_changed_step_gets_one_line_before_its_thinking_across_turns() {
    let page = sample(vec![
        text_reply("old", Some("claude-opus-5")),
        json!({"messageId": "question", "role": "user", "parts": [{"type": "text", "text": "And now?"}]}),
        step(
            "new",
            Some("gpt-5.6"),
            json!([
                {"type": "reasoning", "text": "Thinking first."},
                {"type": "tool", "tool": "read", "callId": "read", "arguments": "{}"},
                {"type": "text", "text": "Answering last."}
            ]),
        ),
        text_reply("same", Some("gpt-5.6")),
    ]);
    let bench = open(&page.opening(), View::Full);
    let parts: Vec<_> = bench.making.parts().iter().collect();
    let at = parts
        .iter()
        .position(|part| divider(&part.what).is_some())
        .unwrap();
    assert_eq!(
        dividers(&bench),
        [("model-change:new", "Now GPT-5.6", Some("new#k0"))]
    );
    assert_eq!(parts[at - 1].entry.as_deref(), Some("question"));
    assert_eq!(parts[at + 2].entry.as_deref(), Some("new#cread"));
    assert_eq!(parts[at + 3].entry.as_deref(), Some("new#k2"));
    assert!(parts[at].origin.is_none() && parts[at].entry.is_none());
    for target in [
        Target::Entry("new#k0".into()),
        Target::Message("new".into()),
    ] {
        assert_eq!(bench.making.part_of(&target), Some("new#k0:thinking"));
    }

    let simple = open(&page.opening(), View::Simple);
    assert_eq!(
        dividers(&simple),
        [("model-change:new", "Now GPT-5.6", Some("new#k2"))]
    );
}

#[test]
fn an_unknown_visible_reply_breaks_comparison_but_an_invisible_step_does_not() {
    let page = sample(vec![
        text_reply("first", Some("alpha")),
        text_reply("unknown", None),
        text_reply("after-unknown", Some("beta")),
        step(
            "closing",
            Some("gamma"),
            json!([{"type": "text", "text": "", "closingRemoved": true}]),
        ),
        step(
            "think",
            Some("delta"),
            json!([{"type": "reasoning", "text": "Only thinking."}]),
        ),
        text_reply("after-thought", Some("beta")),
    ]);
    let full = open(&page.opening(), View::Full);
    assert_eq!(
        dividers(&full),
        [
            ("model-change:think", "Now Delta", Some("think#k0")),
            (
                "model-change:after-thought",
                "Now Beta",
                Some("after-thought#k0")
            ),
        ]
    );
    assert!(dividers(&open(&page.opening(), View::Simple)).is_empty());
}

#[test]
fn an_empty_attempt_never_claims_that_a_new_model_answered() {
    for (last, expected) in [
        ("alpha", None),
        ("beta", Some("Now Beta")),
        ("gamma", Some("Now Gamma")),
    ] {
        let page = sample(vec![
            text_reply("first", Some("alpha")),
            step("empty", Some("beta"), json!([])),
            text_reply("last", Some(last)),
        ]);
        for view in [View::Full, View::Simple] {
            let bench = open(&page.opening(), view);
            let lines = expected.map(|label| ("model-change:last", label, Some("last#k0")));
            assert_eq!(dividers(&bench), lines.as_slice());
        }
    }
}

#[test]
fn an_unreadable_reply_counts_but_an_unreadable_entry_of_unknown_kind_does_not() {
    let unreadable = |id, step| {
        json!({
            "messageId": id, "role": "assistant", "unreadable": true, "step": step,
        })
    };
    let page = sample(vec![
        text_reply("first", Some("alpha")),
        json!({"messageId": "other", "role": "unknown", "unreadable": true}),
        unreadable(
            "known",
            json!({"model": {"provider": "test", "model": "beta"}}),
        ),
        unreadable("unknown", json!({})),
        text_reply("last", Some("gamma")),
    ]);
    let bench = open(&page.opening(), View::Full);
    assert_eq!(
        dividers(&bench),
        [("model-change:known", "Now Beta", Some("known"))]
    );
}

#[test]
fn a_fallback_counts_as_the_requested_model_and_keeps_its_note() {
    let mut fallback = text_reply("fallback", Some("beta"));
    fallback["modelFallback"] = json!({"requested": "test/alpha", "answered": "test/beta"});
    let page = sample(vec![
        text_reply("first", Some("alpha")),
        fallback,
        text_reply("last", Some("alpha")),
    ]);
    let bench = open(&page.opening(), View::Full);
    assert!(dividers(&bench).is_empty());
    assert!(
        matches!(bench.item("fallback#k0:passage:fallback"), Item::Line(line) if line.models.is_some())
    );
}

#[test]
fn changing_only_effort_speed_or_provider_with_the_same_display_name_gives_no_line() {
    let mut variant = text_reply("variant", Some("alpha"));
    variant["model"]["variant"] = json!("high");
    variant["model"]["serviceTier"] = json!("fast");
    let mut provider = text_reply("provider", Some("alpha"));
    provider["model"]["provider"] = json!("another");
    let page = sample(vec![text_reply("first", Some("alpha")), variant, provider]);
    assert!(dividers(&open(&page.opening(), View::Full)).is_empty());
}

#[test]
fn a_divider_is_its_own_row_and_splits_a_fold_without_counting_as_work() {
    let read = |id, model| {
        step(
            id,
            Some(model),
            json!([
                {"type": "tool", "tool": "read", "callId": id, "arguments": "{\"filePath\":\"a.rs\"}"}
            ]),
        )
    };
    let page = sample(vec![
        read("first", "alpha"),
        read("second", "beta"),
        text_reply("last", Some("beta")),
    ]);
    let mut bench = open(&page.opening(), View::Full);
    let activity = &bench.lists[1];
    let at = activity
        .iter()
        .position(|row| &*row.key == "model-change:second")
        .unwrap();
    let divider = &activity[at];
    assert!(matches!(&divider.what, steps::What::Item(item) if matches!(&**item, Item::Line(_))));
    assert!(divider.stretch.is_none());
    for row in [&activity[at - 1], &activity[at + 1]] {
        let steps::What::Line { summary, .. } = &row.what else {
            panic!("a collapsed stretch, got {:?}", row.what);
        };
        assert_eq!(summary.phrases.len(), 1);
    }
    let view = &bench.levels[1];
    let parts = bench.making.parts();
    for (call, row) in [
        ("first#cfirst:call", &activity[at - 1]),
        ("second#csecond:call", &activity[at + 1]),
    ] {
        assert_eq!(view.row_of(parts, call).unwrap().key, row.key);
    }

    // Equal catalog names remove the divider and reunite the two stretches.
    bench
        .app
        .models
        .insert("test/beta".into(), held_name("Alpha"));
    assert_eq!(bench.heard(About::Model, &["test/beta"]).messages, 0);
    let view = &bench.levels[1];
    let parts = bench.making.parts();
    assert_eq!(
        view.row_of(parts, "first#cfirst:call"),
        view.row_of(parts, "second#csecond:call")
    );
}

fn held_name(name: &str) -> model_names::ModelName {
    model_names::ModelName {
        name: name.into(),
        provider: None,
        variant: None,
    }
}

#[test]
fn catalog_answers_reword_hide_and_restore_a_divider_without_remaking_entries() {
    let page = sample(vec![
        text_reply("first", Some("alpha")),
        text_reply("second", Some("beta")),
    ]);
    let mut bench = open(&page.opening(), View::Full);
    let line = ("model-change:second", "Now Beta", Some("second#k0"));
    assert_eq!(dividers(&bench), [line]);

    bench
        .app
        .models
        .insert("test/beta".into(), held_name("Catalog Beta"));
    let touched = bench.heard(About::Model, &["test/beta"]);
    assert_eq!((touched.messages, touched.parts()), (0, 1));
    assert_eq!(dividers(&bench), [(line.0, "Now Catalog Beta", line.2)]);

    bench
        .app
        .models
        .insert("test/alpha".into(), held_name("Catalog Beta "));
    assert_eq!(bench.ask_again(&[About::Model]).messages, 0);
    assert!(dividers(&bench).is_empty());

    bench.app.models.remove("test/alpha");
    assert_eq!(bench.heard(About::Model, &["test/alpha"]).messages, 0);
    assert_eq!(dividers(&bench), [(line.0, "Now Catalog Beta", line.2)]);
}

#[test]
fn rewording_in_each_language_keeps_the_same_id() {
    let page = sample(vec![
        text_reply("first", Some("alpha")),
        text_reply("second", Some("gpt-5.6")),
    ]);
    let mut bench = open(&page.opening(), View::Full);
    for (language, text) in [
        (Language::English, "Now GPT-5.6"),
        (Language::Turkish, "Şimdi GPT-5.6"),
        (Language::German, "Jetzt GPT-5.6"),
        (Language::Spanish, "Ahora: GPT-5.6"),
        (Language::French, "Désormais\u{a0}: GPT-5.6"),
        (Language::SimplifiedChinese, "现在由 GPT-5.6 回复"),
    ] {
        bench.setting.language = language;
        bench.set();
        assert_eq!(
            dividers(&bench),
            [("model-change:second", text, Some("second#k0"))]
        );
    }
}

#[test]
fn an_unstored_reply_gets_no_line_until_its_model_is_recorded() {
    let mut page = sample(vec![text_reply("first", Some("alpha"))]);
    let mut bench = open(&page.opening(), View::Full);
    let new = text_reply("second", Some("beta"));
    assert_eq!(bench.held.noticed(&page.writes(&new)), Taken::Done);
    bench.draw();
    assert!(dividers(&bench).is_empty());
    assert_eq!(bench.held.noticed(&page.stores(&[new])), Taken::Done);
    bench.draw();
    assert_eq!(
        dividers(&bench),
        [("model-change:second", "Now Beta", Some("second#k0"))]
    );
}

#[test]
fn one_more_live_word_remakes_only_its_block_in_a_long_chat_with_model_changes() {
    let rows = (1..=3_000)
        .map(|at| {
            text_reply(
                &format!("step-{at}"),
                Some(if at % 2 == 0 { "alpha" } else { "beta" }),
            )
        })
        .collect();
    let mut page = sample(rows);
    let mut bench = open(&page.opening(), View::Full);
    assert_eq!(dividers(&bench).len(), 2_999);
    bench.checks = false;
    let live = |text| step("live", None, json!([{"type": "text", "text": text}]));
    assert_eq!(bench.held.noticed(&page.writes(&live("One"))), Taken::Done);
    bench.draw();
    let growth = page.writes(&live("One more"));
    assert_eq!(growth.growth.len(), 1);
    assert_eq!(bench.held.noticed(&growth), Taken::Done);
    let touched = bench.draw();
    assert_eq!((touched.messages, touched.parts()), (1, 1));
    assert_eq!(dividers(&bench).len(), 2_999);
}

#[test]
fn the_recorded_model_preview_marks_only_known_changes_in_both_views() {
    let answer: Answer =
        serde_json::from_str(fixture!("chat-list-model-preview/open.json")).unwrap();
    for view in [View::Full, View::Simple] {
        let bench = open(&answer, view);
        let parts: Vec<_> = bench.making.parts().iter().collect();
        let changes: Vec<_> = parts
            .windows(2)
            .filter_map(|pair| {
                let line = divider(&pair[0].what)?;
                let Thing::Item(item) = &pair[1].what else {
                    panic!("the reply after the divider")
                };
                let Item::Said(said) = &**item else {
                    panic!("the spoken reply after the divider")
                };
                Some((line.text.as_str(), said.markdown.as_str()))
            })
            .collect();
        assert_eq!(
            changes,
            [
                ("Now GPT-5.6", "An answer after the change."),
                ("Now Claude Fable 5.1", "The fallback's answer."),
            ]
        );
        let at = parts
            .iter()
            .position(|part| divider(&part.what).is_some_and(|line| line.text.contains("Fable")))
            .unwrap();
        assert!(
            matches!(&parts[at + 2].what, Thing::Item(item) if matches!(&**item,
            Item::Line(line) if line.models.as_ref().is_some_and(|models| models.answered == "anthropic/claude-opus-4-8")))
        );
    }
}
