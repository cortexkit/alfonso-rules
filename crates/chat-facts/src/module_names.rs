//! Names shown to the person, separate from the ids used on the wire and in logs.

/// A fleet module name as a literal, for messages built with `concat!`.
#[macro_export]
macro_rules! module_name {
    (PREFRONTAL) => {
        "Agent Coordination"
    };
    (BROCA) => {
        "Model Runner"
    };
    (THALAMUS) => {
        "Third-Party Harnesses"
    };
    (INSULA) => {
        "Usage Limits"
    };
    (CLAUSTRUM) => {
        "Credential Vault"
    };
    (CALLOSUM) => {
        "Connected Devices"
    };
    (ENTORHINAL) => {
        "Fonsos and Projects"
    };
    (ASTROCYTE) => {
        "Spending Tracker"
    };
    (BASAL) => {
        "Automations"
    };
    (OCCIPITAL) => {
        "Chat Views"
    };
    (COLLICULUS) => {
        "Voice and Media"
    };
    (ENGRAM) => {
        "Backup and Restore"
    };
    (PLEXUS) => {
        "Service Connections"
    };
    (CINGULATE) => {
        "Approvals"
    };
    (FUSIFORM) => {
        "Model Catalog"
    };
    (STRIATUM) => {
        "AI Model Routing"
    };
    (MAGIC_CONTEXT) => {
        "Context and Memory Manager"
    };
    (CEREBELLUM) => {
        "Browser and Computer Use"
    };
    (SYNAPSE) => {
        "Local AI Engine"
    };
    (AFT) => {
        "Agent Foundational Toolkit"
    };
    (DAEMON) => {
        "CortexKit"
    };
}

macro_rules! fleet_names {
    ($($name:ident => $($id:literal)|+),+ $(,)?) => {
        $(pub const $name: &str = module_name!($name);)+

        /// A known fleet module's name. Other modules can supply their own name.
        pub fn plain(module_id: &str) -> Option<&'static str> {
            match module_id {
                $($($id)|+ => Some($name),)+
                _ => None,
            }
        }
    };
}

fleet_names! {
    PREFRONTAL => "prefrontal" | "prefrontal-core",
    BROCA => "broca",
    THALAMUS => "thalamus" | "thalamus-harness",
    INSULA => "insula",
    CLAUSTRUM => "claustrum",
    CALLOSUM => "callosum",
    ENTORHINAL => "entorhinal",
    ASTROCYTE => "astrocyte",
    BASAL => "basal",
    OCCIPITAL => "occipital",
    COLLICULUS => "colliculus",
    ENGRAM => "engram",
    PLEXUS => "plexus",
    CINGULATE => "cingulate",
    FUSIFORM => "fusiform",
    STRIATUM => "striatum",
    MAGIC_CONTEXT => "magic-context" | "mc",
    SYNAPSE => "synapse",
    AFT => "aft",
    CEREBELLUM => "cerebellum",
    // The service that runs the modules, by the name the log gives it. A
    // person knows it as CortexKit.
    DAEMON => "Subconscious",
}

/// A module's name where no name has been supplied by the catalog.
pub fn label(module_id: &str) -> &str {
    plain(module_id).unwrap_or(module_id)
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
