//! What a model's provider is called.

mod ids;

pub use ids::PROVIDERS;

use crate::phrases::capitalized;

/// A provider's name as the person reads it: "claude-console" is "Claude
/// Console", as `ck quota` and the Usage place name it. A word its owner
/// writes another way keeps the owner's spelling: "openai" is "OpenAI",
/// never "Openai". Any id gets a name, also one that nobody would call that
/// ([`known`]).
pub fn provider_name(provider: &str) -> String {
    provider
        .split('-')
        .map(|word| {
            if let Some((_, owners)) = OWNERS_SPELLING.iter().find(|(id, _)| *id == word) {
                return (*owners).to_string();
            }
            capitalized(word)
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// Words of a provider id that a capital first letter would misspell. Only
/// names whose spelling is not in doubt belong here; any other word is
/// capitalised.
const OWNERS_SPELLING: &[(&str, &str)] = &[
    ("ai", "AI"),
    ("deepseek", "DeepSeek"),
    ("elevenlabs", "ElevenLabs"),
    ("github", "GitHub"),
    ("openai", "OpenAI"),
    ("openrouter", "OpenRouter"),
    ("xai", "xAI"),
];

/// The name of a provider that is one of [`PROVIDERS`], also under the id that its
/// paid keys have, `<id>-platform`. None for every other id, such as that of a
/// company's own gateway: made into a name, it would say nothing to anybody.
pub fn known(id: &str) -> Option<String> {
    let is_listed = |id: &str| PROVIDERS.binary_search(&id).is_ok();
    (is_listed(id) || id.strip_suffix("-platform").is_some_and(is_listed))
        .then(|| provider_name(id))
}

#[cfg(test)]
#[path = "../tests/unit/provider_names/tests.rs"]
mod tests;
