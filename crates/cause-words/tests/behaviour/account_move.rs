//! A computer that moved to another account: the recorded answers when the person confirms it, and the state until then.

use std::collections::BTreeSet;

use cause_words::{Asked, Causes, Reader, Told, Where, device_to_pair_again, on_computer, tell};
use sentences::{Language, text};
use serde_json::{Value, json};

fn told(language: Language, cause: &Value, on: Where) -> Told {
    let causes = Causes::from_object(&json!({"causes": [cause]})).unwrap();
    let asked = Asked {
        module: "callosum",
        changes: true,
        same_again: false,
        on,
    };
    let reader = Reader {
        language,
        names: &(),
    };
    tell(&causes, &asked, &reader).remove(0)
}

/// The refusals of these answers have no causes. The question is asked by the CortexKit service, which has a sentence for each of the two
/// reasons. A reason that nobody knows yet gets the general sentence.
fn cause_of(reason: &str) -> Value {
    match reason {
        "declined" => json!({"module": "subc", "code": "verify_declined", "group": "permission"}),
        "unavailable" => json!({"module": "subc", "code": "verify_failed", "group": "defect"}),
        _ => json!({"code": reason, "group": "other"}),
    }
}

#[test]
fn every_text_of_the_recorded_answers_is_said_in_each_language() {
    let recorded = include_str!("../../fixtures/shared-permissions-use-v1-pretag/cases.json");
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let cases = recorded["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    let mut unnamed = BTreeSet::new();
    let mut refused = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut reasons = BTreeSet::new();
    for language in Language::ALL {
        for case in cases {
            if let Some(error) = case.get("error") {
                assert_eq!(error["code"], "fed_operator_confirmation_refused");
                let reason = error["detail"]["reason"].as_str().unwrap();
                let told = told(language, &cause_of(reason), Where::Here);
                assert!(told.is_known && told.says.language == language, "{reason}");
                reasons.insert(reason);
                refused.insert(text(&told.says));
                continue;
            }
            let again = case["reply"].get("pair_again").and_then(Value::as_array);
            for name in again.into_iter().flatten() {
                let name = name.as_str().unwrap();
                names.insert(name);
                let shown = device_to_pair_again(name, language);
                if name == "Unnamed device" {
                    assert_eq!(shown, device_to_pair_again(" ", language));
                    unnamed.insert(shown);
                } else {
                    assert_eq!(shown, name);
                }
            }
        }
        let newer = told(language, &cause_of("from_next_year"), Where::Here);
        assert!(!newer.is_known && newer.says.language == language);
    }
    assert_eq!(names, BTreeSet::from(["Pocket", "Unnamed device"]));
    assert_eq!(reasons, BTreeSet::from(["declined", "unavailable"]));
    // Each language has words of its own.
    assert_eq!((unnamed.len(), refused.len()), (6, 12));
}

#[test]
fn until_the_person_confirms_the_move_the_command_belongs_to_that_computer() {
    let cause = json!({"code": "work_not_confirmed", "group": "permission"});
    for language in Language::ALL {
        let studio = on_computer("Studio", Some("c1"), language);
        for (on, is_named) in [
            (Where::Here, false),
            (studio, true),
            (on_computer("", None, language), false),
        ] {
            let told = told(language, &cause, on.clone());
            assert!(told.is_known && told.says.language == language);
            assert_eq!(text(&told.says).contains("Studio"), is_named);
            assert_eq!(text(&told.help.unwrap()).contains("Studio"), is_named);
            assert_eq!(
                told.command.as_deref(),
                Some("ck callosum use-shared-permissions")
            );
            assert_eq!(told.command_on, on);
        }
    }
}
