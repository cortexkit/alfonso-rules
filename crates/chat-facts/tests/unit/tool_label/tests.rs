use super::*;

#[test]
fn a_tool_label_is_one_line_and_skips_a_prompts_front_matter() {
    let arguments = r#"{"action":"spec","prompt":"---\nrounds: 0\n---\nCitation ruling for section intent\nmore"}"#;
    assert_eq!(
        tool_label("work", Some(arguments)),
        "work \u{b7} Citation ruling for section intent"
    );
    assert_eq!(
        tool_label(
            "bash",
            Some(r#"{"command":"\n  cargo test\n  cargo clippy"}"#)
        ),
        "bash \u{b7} cargo test"
    );
}

#[test]
fn a_tool_call_is_labelled_by_its_most_telling_argument() {
    let bash = r#"{"command":"date -u +%Y","description":"Print the current UTC year"}"#;
    assert_eq!(
        tool_label("bash", Some(bash)),
        "bash \u{b7} Print the current UTC year"
    );
    assert_eq!(
        tool_label("read", Some(r#"{"filePath":"/src/main.rs","limit":40}"#)),
        "read \u{b7} /src/main.rs"
    );
    // Cut short by the reader, so not JSON: the first quoted value.
    assert_eq!(
        tool_label(
            "bash",
            Some(r#"{"command":"cargo test --locked && cargo cl"#)
        ),
        "bash \u{b7} cargo test --locked && cargo cl"
    );
    assert_eq!(tool_label("submit_result", Some("{}")), "submit_result");
    assert_eq!(tool_label("todo", None), "todo");
}
