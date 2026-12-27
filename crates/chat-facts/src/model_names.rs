//! How a model is named to the person: by Occipital's catalog name for it
//! where one is held, and by its id otherwise. The reads that bring the
//! names are `alfonso-wire`'s, which passes this module on under its own.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::transcript::{ModelFallback, ModelFallbackCause};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ModelName {
    pub name: String,
    pub provider: Option<String>,
    pub variant: Option<String>,
}

/// `None` is an answered lookup with no catalog name, not a failed lookup.
pub type Names = BTreeMap<String, Option<ModelName>>;

/// The catalog takes the routing provider and model together, unless the
/// model already carries that provider. Bare ids have no prefix to add.
pub fn id(model: &str, provider: Option<&str>) -> String {
    match provider {
        Some(provider)
            if model
                .strip_prefix(provider)
                .is_none_or(|rest| !rest.starts_with('/')) =>
        {
            format!("{provider}/{model}")
        }
        _ => model.to_owned(),
    }
}

/// A model as the held catalog answer for its exact id names it, with its
/// variant, or the id itself when no held answer names it. Provider labels
/// are not part of a model's name.
fn named(id: &str, names: &Names) -> String {
    match names.get(id).and_then(Option::as_ref) {
        Some(name) => match name
            .variant
            .as_deref()
            .filter(|variant| !variant.is_empty())
        {
            Some(variant) => format!("{} ({variant})", name.name),
            None => name.name.clone(),
        },
        None => id.to_string(),
    }
}

/// A model as a person reads it: by the catalog's name for it where one is
/// held, else by the app's own reading of its id.
pub fn shown(model: &str, provider: Option<&str>, names: &Names) -> String {
    match names.get(&id(model, provider)).and_then(Option::as_ref) {
        Some(held) => held.name.clone(),
        None => made_of_id(model),
    }
}

/// The app's own reading of an id the catalog doesn't name: "Claude Opus
/// 4.5" for `anthropic/claude-opus-4-5`. A provider precedes the model when
/// present, and some providers put a path before the model's own name
/// (`@cf/meta/llama-3.1-8b`, `accounts/fireworks/models/…`), so the model is
/// the id's last part.
pub fn made_of_id(id: &str) -> String {
    let model = id.split('/').rfind(|part| !part.is_empty()).unwrap_or(id);
    let mut words: Vec<String> = Vec::new();
    let mut last_was_number = false;
    for token in model.split('-').filter(|token| !token.is_empty()) {
        let is_number = token.chars().all(|c| c.is_numeric() || c == '.');
        if is_number && last_was_number {
            if let Some(last) = words.last_mut() {
                last.push('.');
                last.push_str(token);
            }
        } else if is_number && let Some(gpt) = words.last_mut().filter(|word| *word == "GPT") {
            gpt.push('-');
            gpt.push_str(token);
        } else if token.eq_ignore_ascii_case("gpt") {
            words.push("GPT".into());
        } else {
            let mut chars = token.chars();
            words.push(
                chars
                    .next()
                    .into_iter()
                    .flat_map(char::to_uppercase)
                    .chain(chars)
                    .collect(),
            );
        }
        last_was_number = is_number;
    }
    words.join(" ")
}

/// Uses only held catalog answers; provider labels are not part of a model's name.
pub fn fallback_words(requested: &str, answered: &str, names: &Names) -> String {
    format!(
        "Answered by {} instead of {}",
        named(answered, names),
        named(requested, names)
    )
}

/// The one sentence under a reply that another model wrote: which model
/// answered, which one was asked for, and, when the host recorded it, that
/// the first refused this request or an earlier one in the same run, on
/// cybersecurity grounds when the provider named that category. A cause this
/// app has no words for, or no recorded reason, says only which model
/// answered instead of which. Each model is named by the catalog answers held
/// now, and by its stored id where none names it.
pub fn fallback_note(fallback: &ModelFallback, names: &Names) -> String {
    let refused = match fallback.reason.as_ref().map(|reason| &reason.cause) {
        Some(ModelFallbackCause::RefusedHere) => "this request",
        Some(ModelFallbackCause::Round) => "an earlier request",
        Some(ModelFallbackCause::Other(_)) | None => {
            return format!(
                "{}.",
                fallback_words(&fallback.requested, &fallback.answered, names)
            );
        }
    };
    let grounds = match fallback
        .reason
        .as_ref()
        .and_then(|reason| reason.category.as_deref())
    {
        Some("cyber") => " on cybersecurity grounds",
        _ => "",
    };
    format!(
        "{} answered after {} refused {refused}{grounds}.",
        named(&fallback.answered, names),
        named(&fallback.requested, names)
    )
}

#[cfg(test)]
#[path = "../tests/unit/model_names/tests.rs"]
mod tests;
