use super::{label, made_of_id, plain};

#[test]
fn a_name_is_made_of_an_id_only_where_there_are_words_in_it() {
    for (id, name) in [
        ("hide-phones", "Hide phones"),
        ("my_own--filter", "My own filter"),
        ("translate", "Translate"),
        ("\u{e9}cole", "\u{c9}cole"),
        ("--", "--"),
        ("", ""),
    ] {
        assert_eq!(made_of_id(id), name);
    }
}

/// The log's name for the service that runs the modules never reaches a
/// person, who knows it as CortexKit.
#[test]
fn the_service_that_runs_the_modules_is_cortexkit() {
    assert_eq!(label("Subconscious", crate::Language::English), "CortexKit");
}

#[test]
fn fleet_names_match_the_names_recorded_by_setup() {
    for (stream, id) in [
        (
            fixture!("ck-setup-stream-v1/full-install.jsonl"),
            "claustrum",
        ),
        (
            fixture!("ck-setup-stream-v1/dry-run.jsonl"),
            "magic-context",
        ),
    ] {
        let plan = stream
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|event| event["type"] == "plan")
            .unwrap();
        let part = plan["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|part| part["module_id"] == id)
            .unwrap();
        assert_eq!(
            label(id, crate::Language::English),
            part["name"].as_str().unwrap(),
            "{id}"
        );
    }
}

#[test]
fn aliases_share_a_name_and_extensions_keep_their_fallback() {
    assert_eq!(
        label("prefrontal-core", crate::Language::English),
        "Agent Coordination"
    );
    assert_eq!(
        label("prefrontal", crate::Language::English),
        "Agent Coordination"
    );
    assert_eq!(
        label("thalamus-harness", crate::Language::English),
        "Third-Party Harnesses"
    );
    assert_eq!(plain("other-extension", crate::Language::English), None);
    assert_eq!(
        label("other-extension", crate::Language::English),
        "other-extension"
    );
}
