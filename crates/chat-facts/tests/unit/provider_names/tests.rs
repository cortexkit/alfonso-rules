use super::*;

#[test]
fn only_a_listed_provider_is_known_by_a_name() {
    assert!(PROVIDERS.is_sorted(), "found by a binary search");
    for (id, name) in [
        ("anthropic", "Anthropic"),
        ("anthropic-platform", "Anthropic Platform"),
        ("openai", "OpenAI"),
        ("openai-platform", "OpenAI Platform"),
        ("github-copilot", "GitHub Copilot"),
        ("xai", "xAI"),
    ] {
        assert_eq!(known(id).as_deref(), Some(name));
        assert_eq!(provider_name(id), name);
    }
    for id in [
        "example-gateway",
        "openai-gw-acme",
        "openai-gw-acme-platform",
        "-platform",
        "",
    ] {
        assert_eq!(known(id), None, "{id}");
    }
}
