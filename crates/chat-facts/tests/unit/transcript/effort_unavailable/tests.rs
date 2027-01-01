use serde_json::json;

use super::*;
use crate::clock::Zone;
use crate::model_names::{ModelName, Names as ModelNames};
use crate::transcript::{Ending, Tone, recorded_run};

const NOW: i64 = 1_000_000;

fn detail() -> Value {
    json!({
        "effort": "xhigh",
        "model": "claude-opus-5-6",
        "program": "opencode2",
        "provider": "anthropic-platform",
    })
}

/// The same ended run as Chat Views tells it while the chat is open and as it
/// gives it when the chat is opened again.
fn both_reads(error: &Value) -> [LastRun; 2] {
    let run = json!({"lastRun": {
        "awaits": {"party": "nobody", "sinceMs": NOW},
        "error": error,
        "runId": "run_1",
        "state": "error",
    }});
    let recorded = json!({"live": run, "reopened": run});
    ["live", "reopened"].map(|read| recorded_run(recorded[read].to_string().as_bytes()))
}

fn confirmed(detail: &Value) -> Value {
    json!({"cause": "effort_unavailable", "class": "permanent", "detail": detail})
}

fn ending(run: &LastRun, naming: Naming<'_>, language: Language) -> Ending {
    run.ending_named(NOW, Zone::Utc, "Studio", naming, language)
        .expect("the run failed")
}

fn failed(words: &str) -> Ending {
    Ending {
        cancelled: false,
        tone: Tone::Failed,
        words: words.to_owned(),
        said: None,
    }
}

#[test]
fn both_reads_say_what_could_not_be_used_in_every_language() {
    let expected = [
        (
            Language::English,
            "OpenCode 2 could not use xhigh with Claude Opus 5.6 on Anthropic Platform. Choose another effort.",
        ),
        (
            Language::German,
            "OpenCode 2 konnte xhigh mit Claude Opus 5.6 bei Anthropic Platform nicht verwenden. Wähle einen anderen Denkaufwand.",
        ),
        (
            Language::Spanish,
            "OpenCode 2 no pudo usar xhigh con Claude Opus 5.6 en Anthropic Platform. Elige otro nivel de razonamiento.",
        ),
        (
            Language::French,
            "OpenCode 2 n’a pas pu utiliser xhigh avec Claude Opus 5.6 chez Anthropic Platform. Choisissez un autre niveau de réflexion.",
        ),
        (
            Language::Turkish,
            "OpenCode 2, Anthropic Platform üzerinde Claude Opus 5.6 ile xhigh düzeyini kullanamadı. Başka bir düşünme düzeyi seçin.",
        ),
        (
            Language::SimplifiedChinese,
            "OpenCode 2 无法在 Anthropic Platform 上为 Claude Opus 5.6 使用 xhigh。请选择另一个思考强度。",
        ),
    ];
    for run in both_reads(&confirmed(&detail())) {
        for (language, words) in expected {
            assert_eq!(
                ending(&run, Naming::default(), language),
                failed(words),
                "{language:?}"
            );
        }
    }
}

/// Without all four ids nothing is made up from those that came.
#[test]
fn a_missing_or_malformed_fact_leaves_the_general_failure() {
    let mut errors = vec![
        json!({"class": "permanent"}),
        json!({"class": "permanent", "detail": detail()}),
        json!({"class": "permanent", "cause": "effort_unavailable"}),
        json!({"class": "permanent", "cause": "effort_unavailable_soon", "detail": detail()}),
        // Neither another member nor the class says it.
        json!({"class": "effort_unavailable", "detail": detail()}),
        json!({"class": "permanent", "providerCode": "effort_unavailable", "detail": detail()}),
        json!({"class": "permanent", "message": "effort_unavailable", "detail": detail()}),
        confirmed(&json!(null)),
        confirmed(&json!("xhigh")),
        confirmed(&json!([detail()])),
    ];
    for member in ["program", "effort", "model", "provider"] {
        let mut without = detail();
        without.as_object_mut().unwrap().remove(member);
        errors.push(confirmed(&without));
        for value in [
            json!(null),
            json!(5),
            json!(true),
            json!({"id": "xhigh"}),
            json!(["xhigh"]),
            json!(""),
            json!(" \t"),
            json!(" xhigh"),
            json!("x\nhigh"),
            json!("\u{200b}"),
            json!("x".repeat(401)),
        ] {
            let mut malformed = detail();
            malformed[member] = value;
            errors.push(confirmed(&malformed));
        }
    }
    let languages = [
        Language::English,
        Language::German,
        Language::Spanish,
        Language::French,
        Language::Turkish,
        Language::SimplifiedChinese,
    ];
    for error in errors {
        for run in both_reads(&error) {
            for language in languages {
                let general = text(&chat_words::facts::run_plain_failure(language));
                assert_eq!(
                    ending(&run, Naming::default(), language),
                    failed(&general),
                    "{language:?}: {error}"
                );
            }
        }
    }
}

/// Several providers serve a model under one id, and only the name held for the
/// run's own provider is about the model that ran.
#[test]
fn a_model_is_named_by_its_provider_and_id_together() {
    let held = |id: &str, name: &str| {
        let name = ModelName {
            name: name.to_owned(),
            provider: None,
            variant: None,
        };
        (id.to_owned(), Some(name))
    };
    let elsewhere = held("anthropic/claude-opus-5-6", "Another Opus");
    let own = held("anthropic-platform/claude-opus-5-6", "Opus Five");
    for run in both_reads(&confirmed(&detail())) {
        let refused = run.error.as_ref().unwrap().effort_unavailable().unwrap();
        assert_eq!(refused.id(), "anthropic-platform/claude-opus-5-6");
        for (names, shown) in [
            (ModelNames::from([elsewhere.clone()]), "Claude Opus 5.6"),
            (
                ModelNames::from([elsewhere.clone(), own.clone()]),
                "Opus Five",
            ),
        ] {
            let naming = Naming {
                whose: crate::transcript::Whose::Fonso,
                computer: None,
                models: Some(&names),
            };
            assert_eq!(
                ending(&run, naming, Language::English),
                failed(&format!(
                    "OpenCode 2 could not use xhigh with {shown} on Anthropic Platform. Choose another effort."
                ))
            );
        }
    }
}

/// The same effort is refused again, so nothing says that the message is sent
/// once more, whatever else came with the run.
#[test]
fn the_line_never_promises_another_try() {
    let [mut run, _] = both_reads(&confirmed(&detail()));
    let words = ending(&run, Naming::default(), Language::English).words;
    for party in ["caller", "runner", "person", "somebody"] {
        for next in [None, Some(NOW + 60_000)] {
            let awaits = run.awaits.as_mut().unwrap();
            awaits.party = party.to_owned();
            awaits.next_ms = next;
            awaits.reason = Some("provider_retry".to_owned());
            assert!(run.retry_wait().is_none());
            assert_eq!(
                ending(&run, Naming::default(), Language::English),
                failed(&words),
                "{party}, {next:?}"
            );
        }
    }
}

/// A completed run never reports an effort refusal.
#[test]
fn a_run_that_did_not_fail_says_nothing_of_the_effort() {
    let [mut run, _] = both_reads(&confirmed(&detail()));
    run.state = "completed".to_owned();
    assert_eq!(
        run.ending(NOW, Zone::Utc, Language::English),
        None,
        "a finished run"
    );
}
