//! Names shown to the person, separate from the ids used on the wire and in logs.

use chat_words::{Language, Module, facts, text};

/// A known module's name. Other services can supply their own name.
pub fn plain(module_id: &str, language: Language) -> Option<String> {
    let module = match module_id {
        "prefrontal" | "prefrontal-core" => Module::Prefrontal,
        "broca" => Module::Broca,
        "thalamus" | "thalamus-harness" => Module::Thalamus,
        "insula" => Module::Insula,
        "claustrum" => Module::Claustrum,
        "callosum" => Module::Callosum,
        "entorhinal" => Module::Entorhinal,
        "astrocyte" => Module::Astrocyte,
        "basal" => Module::Basal,
        "occipital" => Module::Occipital,
        "colliculus" => Module::Colliculus,
        "engram" => Module::Engram,
        "plexus" => Module::Plexus,
        "cingulate" => Module::Cingulate,
        "fusiform" => Module::Fusiform,
        "striatum" => Module::Striatum,
        "magic-context" | "mc" => Module::MagicContext,
        "synapse" => Module::Synapse,
        "aft" => Module::Aft,
        "cerebellum" => Module::Cerebellum,
        // The daemon logs this ID, though the person knows it as CortexKit.
        "Subconscious" => Module::Core,
        _ => return None,
    };
    Some(text(&facts::module_name(language, module)))
}

/// A module's name where no name has been supplied by the catalog.
pub fn label(module_id: &str, language: Language) -> String {
    plain(module_id, language).unwrap_or_else(|| module_id.to_owned())
}

/// Words made of a module's id, where nobody supplied a name and a person
/// reads it in a sentence: `hide-phones` becomes "Hide phones". The iPhone
/// and Android apps do the same.
pub fn made_of_id(module_id: &str) -> String {
    let words = module_id.replace(['-', '_'], " ");
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut letters = words.chars();
    letters.next().map_or_else(
        || module_id.to_owned(),
        |first| first.to_uppercase().chain(letters).collect(),
    )
}

#[cfg(test)]
#[path = "../tests/unit/module_names/tests.rs"]
mod tests;
