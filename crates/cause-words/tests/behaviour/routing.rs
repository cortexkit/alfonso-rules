//! What AI Model Routing answers when no account can be used, as its own tests have recorded it.

use std::{fs, path::Path};

use cause_words::{Asked, Causes, Reader, Step, Told, Where, tell};
use sentences::{Language, text};
use serde_json::{Value, json};

fn told_by(module: &str, causes: &Causes, language: Language) -> Vec<Told> {
    let asked = Asked {
        module,
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    let reader = Reader {
        language,
        names: &(),
    };
    tell(causes, &asked, &reader)
}

/// The one cause of a module, with a model because some of them can't do without.
fn told_one(module: &str, code: &str) -> Told {
    let values = json!({"model": {"id": "opus-5", "name": "Claude Opus 5"}});
    let causes = json!({"causes": [{"code": code, "group": "other", "values": values}]});
    let causes = Causes::from_object(&causes).unwrap();
    let told = told_by(module, &causes, Language::English).remove(0);
    assert!(told.is_known, "{module}/{code}");
    told
}

fn detail(answer: &Value) -> &Value {
    let result = &answer["result"];
    if result.is_null() {
        &answer["detail"]
    } else {
        &result["detail"]
    }
}

#[test]
fn every_recorded_answer_says_why_no_account_could_be_used() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/route-account-causes-v1/pairs.json");
    let recorded: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let pairs = recorded["pairs"].as_array().unwrap();
    let limit = "An account for Synthetic has reached its usage limit.";
    let hidden = "AI Model Routing isn’t allowed to see which keys";
    let says: [&[&str]; 7] = [
        &["What’s left of your plan is kept free for other work, so it wasn’t used for this."],
        &[limit],
        // Only one family of models is used up here, and a lot of the plan is left.
        &[limit],
        &[hidden, hidden],
        &["The account for this is paused for a short time."],
        &["An account has reached its usage limit."],
        &[],
    ];
    assert_eq!(pairs.len(), says.len());
    for (pair, says) in pairs.iter().zip(says) {
        let scenario = &pair["scenario"];
        assert!(
            Causes::from_detail(detail(&pair["before"])).is_none(),
            "{scenario}"
        );
        let causes = Causes::from_detail(detail(&pair["after"]));
        assert_eq!(causes.is_none(), says.is_empty(), "{scenario}");
        let Some(causes) = causes else { continue };
        for language in Language::ALL {
            let told = told_by("striatum", &causes, language);
            assert_eq!(told.len(), says.len(), "{scenario}");
            for (told, says) in told.iter().zip(says) {
                assert!(told.is_known, "{scenario}");
                assert_eq!(told.says.language, language, "{scenario}");
                if language == Language::English {
                    let said = text(&told.says);
                    assert!(said.starts_with(says), "{scenario}: {said}");
                }
            }
        }
    }
}

#[test]
fn another_try_is_offered_only_where_it_can_end_differently() {
    for (module, code, again) in [
        ("striatum", "account_check_pending", true),
        ("striatum", "account_choice_changed", true),
        ("striatum", "account_lists_differ", true),
        ("striatum", "account_paused", true),
        ("striatum", "account_unavailable", true),
        ("striatum", "admission_conflict", false),
        ("striatum", "caller_not_allowed", false),
        ("striatum", "credit_exhausted", true),
        ("striatum", "current_speed_unavailable", true),
        ("striatum", "login_needed", true),
        ("striatum", "model_not_in_plan", true),
        ("striatum", "quota_unknown", true),
        ("striatum", "requested_speed_unavailable", false),
        ("llm-runner", "effort_not_available", false),
        ("llm-runner", "model_retired", false),
        ("prefrontal", "switch_summary_spend_limit", false),
    ] {
        let told = told_one(module, code);
        assert_eq!(told.can_try_again, again, "{module}/{code}");
    }
}

#[test]
fn the_buttons_lead_to_what_helps() {
    for (code, step) in [
        ("account_lists_differ", Some(Step::OpenSettings)),
        ("account_unavailable", Some(Step::ChooseModel)),
        ("credit_exhausted", Some(Step::ChooseModel)),
        ("login_needed", Some(Step::OpenSignIns)),
        ("model_not_in_plan", Some(Step::ChooseModel)),
    ] {
        assert_eq!(told_one("striatum", code).step, step, "{code}");
    }
}
