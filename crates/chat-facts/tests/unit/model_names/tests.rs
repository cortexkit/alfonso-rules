use super::*;

#[test]
fn a_model_is_shown_by_its_catalog_name_or_the_words_of_its_id_never_by_the_id() {
    let mut names = opus_names();
    for (model, provider, words) in [
        ("claude-opus-4-8", None, "Claude Opus 4.8"),
        ("claude-opus-4-5", Some("anthropic"), "Claude Opus 4.5"),
        ("openai/gpt-6.1-sol", Some("openai"), "GPT-6.1 Sol"),
    ] {
        assert_eq!(shown(model, provider, &names), words);
    }
    // The catalog answers for a provider's model, not for a bare id.
    names.insert(
        "openai/gpt-6.1-sol".into(),
        Some(ModelName {
            name: "GPT-6.1 Sol (preview)".into(),
            provider: None,
            variant: None,
        }),
    );
    assert_eq!(
        shown("gpt-6.1-sol", Some("openai"), &names),
        "GPT-6.1 Sol (preview)"
    );
}

fn opus_names() -> Names {
    Names::from([
        (
            "claude-opus-4-8".into(),
            Some(ModelName {
                name: "Claude Opus 4.8".into(),
                provider: Some("Anthropic".into()),
                variant: None,
            }),
        ),
        (
            "claude-opus-5-5".into(),
            Some(ModelName {
                name: "Claude Opus 5.5".into(),
                provider: Some("Anthropic".into()),
                variant: None,
            }),
        ),
    ])
}

#[test]
fn fallback_note_names_both_models_and_why_in_one_sentence() {
    let page = crate::transcript::page_messages(include_bytes!(
        "../../../fixtures/phone-reader-fallback-reason-v2/01-newest-page.json"
    ));
    let fallbacks: Vec<ModelFallback> = page
        .iter()
        .map(|row| row.model_fallback.clone().unwrap())
        .collect();
    let names = opus_names();
    let said: Vec<String> = fallbacks
        .iter()
        .map(|fallback| fallback_note(fallback, &names, crate::Language::English))
        .collect();
    assert_eq!(
        said,
        [
            "Claude Opus 4.8 answered after Claude Opus 5.5 refused this request on cybersecurity grounds.",
            "Claude Opus 4.8 answered after Claude Opus 5.5 refused an earlier request on cybersecurity grounds.",
            "Answered by Claude Opus 4.8 instead of Claude Opus 5.5.",
            "Claude Opus 4.8 answered after Claude Opus 5.5 refused this request.",
        ]
    );
    // With no held catalog answer each model is its stored id.
    assert_eq!(
        fallback_note(&fallbacks[1], &Names::new(), crate::Language::English),
        "claude-opus-4-8 answered after claude-opus-5-5 refused an earlier request on cybersecurity grounds."
    );
    // An explicit no-name answer is not a name either.
    let unnamed = Names::from([("claude-opus-5-5".into(), None)]);
    assert_eq!(
        fallback_note(&fallbacks[3], &unnamed, crate::Language::English),
        "claude-opus-4-8 answered after claude-opus-5-5 refused this request."
    );

    // A category this app has no words for leaves the cause alone, and a
    // cause it has no words for leaves the plain sentence.
    let mut round = fallbacks[1].clone();
    round.reason.as_mut().unwrap().category = Some("future_category".into());
    assert_eq!(
        fallback_note(&round, &names, crate::Language::English),
        "Claude Opus 4.8 answered after Claude Opus 5.5 refused an earlier request."
    );
    let mut unknown = fallbacks[0].clone();
    unknown.reason.as_mut().unwrap().cause = ModelFallbackCause::Other("future_cause".into());
    assert_eq!(
        fallback_note(&unknown, &names, crate::Language::English),
        "Answered by Claude Opus 4.8 instead of Claude Opus 5.5."
    );

    // A catalog variant is part of the name, as everywhere a model is named.
    let mut variant = names.clone();
    variant.insert(
        "claude-opus-5-5".into(),
        Some(ModelName {
            name: "Claude Opus 5.5".into(),
            provider: None,
            variant: Some("xhigh".into()),
        }),
    );
    assert_eq!(
        fallback_note(&fallbacks[3], &variant, crate::Language::English),
        "Claude Opus 4.8 answered after Claude Opus 5.5 (xhigh) refused this request."
    );
}
