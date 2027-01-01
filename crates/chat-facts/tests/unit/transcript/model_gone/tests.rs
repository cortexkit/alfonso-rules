use serde_json::json;

use super::*;

#[test]
fn each_code_has_its_words_and_names_its_model_only_when_both_ids_came() {
    let detail = json!({"provider": "openai-platform", "model": "gpt-6-luna"});
    let gone = ModelGone::of(Some("provider_not_signed_in"), Some(&detail)).unwrap();
    assert_eq!(gone.end, ModelEnd::NotSignedIn);
    assert!(gone.is_about("openai-platform", "gpt-6-luna"));
    assert!(!gone.is_about("openai", "gpt-6-luna"));

    let gone = ModelGone::of(Some("model_unknown"), Some(&json!({"model": "m"}))).unwrap();
    assert_eq!((gone.end, gone.model), (ModelEnd::Unknown, None));
    assert_eq!(ModelGone::of(Some("account_selection_final"), None), None);
    assert_eq!(ModelGone::of(None, Some(&detail)), None);
    for end in [ModelEnd::NotSignedIn, ModelEnd::Unknown] {
        let words = format!(
            "{}.",
            crate::phrases::capitalized(&end.why(crate::Language::English))
        );
        assert_eq!(end.sentence(crate::Language::English), words);
    }
}

fn gone(end: ModelEnd, provider: &str, model: &str) -> ModelGone {
    let model = Some((provider.to_owned(), model.to_owned()));
    ModelGone { end, model }
}

#[test]
fn an_end_names_the_provider_or_the_model_and_the_computer_that_is_known() {
    let sign_in = gone(ModelEnd::NotSignedIn, "anthropic", "claude-opus-5-6");
    let retired = gone(ModelEnd::Unknown, "anthropic", "claude-opus-5-6");
    for (computer, no_key, no_model) in [
        (
            Some("Studio"),
            "No key or sign-in for Anthropic is left on Studio.",
            "Claude Opus 5.6 isn\u{2019}t available on Studio any more.",
        ),
        (
            Some("this computer"),
            "No key or sign-in for Anthropic is left on this computer.",
            "Claude Opus 5.6 isn\u{2019}t available on this computer any more.",
        ),
        (
            None,
            "No key or sign-in for Anthropic is left.",
            "Claude Opus 5.6 isn\u{2019}t available any more.",
        ),
    ] {
        let naming = Naming {
            whose: Whose::Fonso,
            computer,
            models: None,
        };
        // The names say it all, so it is the same for a quick session.
        for whose in [Whose::Fonso, Whose::Session] {
            assert_eq!(
                sign_in.sentence(whose, naming, crate::Language::English),
                no_key
            );
            assert_eq!(
                retired.sentence(whose, naming, crate::Language::English),
                no_model
            );
        }
    }
    assert_eq!(
        sign_in.why(Whose::Fonso, Naming::default(), crate::Language::English),
        "no key or sign-in for Anthropic is left"
    );
}

/// The runner's reply is read before the names of models may have come, and a
/// name begins the sentence as its owner writes it.
#[test]
fn a_held_name_takes_the_place_of_the_one_made_from_the_id() {
    let retired = gone(ModelEnd::Unknown, "openai", "o9-mini");
    let named = |name: &str| {
        let name = model_names::ModelName {
            name: name.into(),
            provider: None,
            variant: None,
        };
        let names = Names::from([(retired.id().unwrap(), Some(name))]);
        let naming = Naming {
            whose: Whose::Fonso,
            computer: Some("Studio"),
            models: Some(&names),
        };
        retired.sentence(Whose::Fonso, naming, crate::Language::English)
    };
    assert_eq!(retired.id().as_deref(), Some("openai/o9-mini"));
    assert_eq!(
        named("o9-mini"),
        "o9-mini isn\u{2019}t available on Studio any more."
    );
}

/// Without both ids, and for a provider that has no name here, nothing is made up
/// and no id shows. Such an end is told as it was before any names, so without
/// the computer, too.
#[test]
fn an_end_without_names_reads_as_before() {
    let naming = Naming {
        whose: Whose::Fonso,
        computer: Some("Studio"),
        models: None,
    };
    let nameless = |end| ModelGone { end, model: None };
    let gateway = gone(ModelEnd::NotSignedIn, "example-gateway", "resume-drift");
    for (gone, fonso, session) in [
        (
            nameless(ModelEnd::NotSignedIn),
            "No key or sign-in is left for this Fonso\u{2019}s model.",
            "No key or sign-in is left for this session\u{2019}s model.",
        ),
        (
            gateway,
            "No key or sign-in is left for this Fonso\u{2019}s model.",
            "No key or sign-in is left for this session\u{2019}s model.",
        ),
        (
            nameless(ModelEnd::Unknown),
            "This Fonso\u{2019}s model isn\u{2019}t available any more.",
            "This session\u{2019}s model isn\u{2019}t available any more.",
        ),
    ] {
        assert_eq!(
            gone.sentence(Whose::Fonso, naming, crate::Language::English),
            fonso
        );
        assert_eq!(
            gone.sentence(Whose::Session, naming, crate::Language::English),
            session
        );
    }
}

#[test]
fn a_run_that_ended_for_its_model_says_which() {
    let run = |code: &str, detail: Value| -> crate::transcript::LastRun {
        serde_json::from_value(json!({
            "runId": "r1", "state": "error", "reason": "error",
            "error": {"class": "permanent", "providerCode": code, "detail": detail},
        }))
        .unwrap()
    };
    let named = json!({"provider": "anthropic", "model": "claude-opus-5-6"});
    let naming = Naming {
        whose: Whose::Fonso,
        computer: Some("the other computer"),
        models: None,
    };
    let zone = crate::clock::Zone::Utc;
    for (code, detail, words) in [
        (
            "provider_not_signed_in",
            named.clone(),
            "No answer: no key or sign-in for Anthropic is left on the other computer.",
        ),
        (
            "model_unknown",
            named.clone(),
            "No answer: Claude Opus 5.6 isn\u{2019}t available on the other computer any more.",
        ),
        (
            "model_unknown",
            json!({"class": "permanent"}),
            "No answer: this Fonso\u{2019}s model isn\u{2019}t available any more.",
        ),
    ] {
        let ending = run(code, detail).ending_named(
            0,
            zone,
            "The other computer",
            naming,
            crate::Language::English,
        );
        assert_eq!(ending.unwrap().words, words);
    }
    // No Fonso has a quick session.
    let ending = run("model_unknown", json!({"class": "permanent"})).ending_named(
        0,
        zone,
        "The other computer",
        Naming {
            whose: Whose::Session,
            ..naming
        },
        crate::Language::English,
    );
    assert_eq!(
        ending.unwrap().words,
        "No answer: this session\u{2019}s model isn\u{2019}t available any more."
    );
    // Whoever can't say which computer it is leaves it out.
    let ending = run("model_unknown", named)
        .ending(0, zone, crate::Language::English)
        .unwrap();
    assert_eq!(
        ending.words,
        "No answer: Claude Opus 5.6 isn\u{2019}t available any more."
    );
}

/// Model Runner's own replies: a message refused at once, and the end of
/// one that waited behind an answer.
#[test]
fn both_recorded_ends_are_read_with_their_model() {
    let ends = [
        (
            ModelEnd::NotSignedIn,
            "resume-drift",
            fixture!(
                "broca-model-refused-v1-pretag/provider_not_signed_in.session.send.reply.json"
            ),
            fixture!("broca-model-refused-v1-pretag/provider_not_signed_in.run.status.reply.json"),
        ),
        (
            ModelEnd::Unknown,
            "example-missing-model",
            fixture!("broca-model-refused-v1-pretag/model_unknown.session.send.reply.json"),
            fixture!("broca-model-refused-v1-pretag/model_unknown.run.status.reply.json"),
        ),
    ];
    for (end, model, refused, waited) in ends {
        let refused: Value = serde_json::from_str(refused).unwrap();
        let refused = ModelGone::of(refused["code"].as_str(), refused.get("detail")).unwrap();
        assert_eq!(refused.end, end);
        assert!(refused.is_about("example-gateway", model));

        let waited: Value = serde_json::from_str(waited).unwrap();
        let error = &waited["result"]["error"];
        let waited = ModelGone::of(error["provider_code"].as_str(), error.get("detail"));
        assert_eq!(waited, Some(refused));
    }
}
