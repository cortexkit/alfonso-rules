//! A file name is a value, not one of the chat's own titles.

use alfonso_chat_facts::Language;
use alfonso_chat_rows::rows::tools::{self, AskTo, Input};
use serde_json::Value;

fn read(path: &str) -> Input {
    Input::from_iter([("path".into(), Value::String(path.into()))])
}

#[test]
fn a_running_read_keeps_the_whole_file_name() {
    let input = read("/code/Read me.txt");
    let row = tools::row("read", &input, &AskTo::Person, &|_| None, Language::English);
    let sum = tools::sum("read", &input);
    assert_eq!(row.title, "Read me.txt");
    assert_eq!(
        tools::doing("read", &row, &sum, Language::English),
        "Reading Read me.txt"
    );
    assert_eq!(
        tools::file_path("read", &input, &[]).as_deref(),
        Some("/code/Read me.txt")
    );
}

#[test]
fn a_file_with_the_tools_name_is_not_an_unnamed_call() {
    let input = read("/code/read");
    let row = tools::row("read", &input, &AskTo::Person, &|_| None, Language::English);
    let sum = tools::sum("read", &input);
    assert!(!tools::only_names(&row, &sum));
    assert_eq!(
        tools::doing("read", &row, &sum, Language::English),
        "Reading read"
    );

    let no_file = Input::new();
    let unnamed = tools::row(
        "read",
        &no_file,
        &AskTo::Person,
        &|_| None,
        Language::English,
    );
    assert!(tools::only_names(&unnamed, &tools::sum("read", &no_file)));
}
