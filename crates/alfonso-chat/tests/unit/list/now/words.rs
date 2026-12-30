//! What the line at the chat's end says for each of our own tools, with what it was
//! given and before that is there.

use super::*;
use crate::Language;
use crate::list::making::tests::{App, setting};
use crate::rows::tools::AskTo;

/// The line, as an app words it.
pub(super) fn line_in(desk: &Desk, setting: &Setting, app: &App) -> String {
    let doing = desk.now.doing(setting, app);
    doing.unwrap_or_else(|| {
        let facts = desk.now.call_facts(&NoFacts);
        moving_words(desk.now.newest_step(), &facts, setting.language)
    })
}

/// The chat works, and names this call as running.
fn works(call: &Value) -> Value {
    with(state("working"), "running", call.clone())
}

/// The line for a running call of `tool`, with this input or none.
fn line_of(tool: &str, input: Option<Value>, setting: &Setting, app: &App) -> String {
    let mut call = json!({"id": "e1", "callKey": "ck1", "tool": tool});
    if let Some(input) = input {
        call["input"] = input;
    }
    let desk = Desk::of(&works(&call));
    line_in(&desk, setting, app)
}

#[test]
fn a_message_to_another_fonso_names_whom_it_goes_to() {
    let mut app = App::default();
    app.names
        .insert("agent_a1a1a1a1a1a1a1a1".into(), "WREN".into());
    let says = |input| line_of("peer_send", input, &setting(), &app);
    let nobody = "Writing to another Fonso";
    assert_eq!(says(None), nobody);
    for (input, words) in [
        (json!({}), nobody),
        (json!({"agent": "TERN"}), "Writing to TERN"),
        (json!({"agent": " "}), nobody),
        (
            json!({"agent_id": "agent_a1a1a1a1a1a1a1a1"}),
            "Writing to WREN",
        ),
        (json!({"agent_id": "agent_b2b2b2b2b2b2b2b2"}), nobody),
        // An id can stand where the name belongs.
        (
            json!({"agent": "agent_a1a1a1a1a1a1a1a1"}),
            "Writing to WREN",
        ),
        (json!({"agent": "agent_b2b2b2b2b2b2b2b2"}), nobody),
        (json!({"reply_to_pmid": "pm_1"}), nobody),
        (
            json!({"external": {"session_id": "ses_1"}}),
            "Writing in another chat",
        ),
    ] {
        let mut whole = input.clone();
        whole["message"] = json!("The secret words");
        assert_eq!(says(Some(whole)), words, "{input}");
    }
}

#[test]
fn a_question_names_whom_it_went_to_once_that_is_known() {
    let mut app = App::default();
    app.names
        .insert("agent_a1a1a1a1a1a1a1a1".into(), "WREN".into());
    let says = |record: Option<Value>, setting: &Setting| {
        let mut call = json!({
            "id": "e1", "callKey": "ck1", "tool": "ask", "input": {"question": "Ship it?"},
        });
        if let Some(record) = record {
            call["record"] = record;
        }
        let desk = Desk::of(&works(&call));
        line_in(&desk, setting, &app)
    };
    let own = setting();
    assert_eq!(line_of("ask", None, &own, &app), "Asking a question");
    assert_eq!(says(None, &own), "Asking a question");
    let filed = json!({"action": "create", "askId": "ask_1"});
    assert_eq!(says(Some(filed.clone()), &own), "Asking you");
    for (agent, words) in [
        ("agent_a1a1a1a1a1a1a1a1", "Asking WREN"),
        ("agent_b2b2b2b2b2b2b2b2", "Asking another Fonso"),
    ] {
        let to = with(filed.clone(), "recipientAgent", json!(agent));
        assert_eq!(says(Some(to), &own), words);
    }
    // A worker asks the Fonso it works for.
    let mut worker = setting();
    worker.ask_to = AskTo::Fonso("TERN".into());
    assert_eq!(says(None, &worker), "Asking TERN");
}

#[test]
fn our_own_tools_say_what_they_do_with_and_without_their_input() {
    for (tool, input, with_input, without) in [
        (
            "say",
            json!({"text": "The secret words"}),
            "Writing to you",
            "Writing to you",
        ),
        (
            "bash",
            json!({"command": "ls", "description": "Look around"}),
            "Look around",
            "Running a command",
        ),
        (
            "powershell",
            json!({"command": "ls", "description": "Look around"}),
            "Look around",
            "Running a command",
        ),
        (
            "bash_write",
            json!({"taskId": "bash-0123456789abcdef", "input": "y"}),
            "Writing to a running program",
            "Writing to a running program",
        ),
        (
            "read",
            json!({"path": "src/fold.rs"}),
            "Reading fold.rs",
            "Reading a file",
        ),
        (
            "mcp__aft__read",
            json!({"path": "src/fold.rs"}),
            "Reading fold.rs",
            "Reading a file",
        ),
        (
            "outline",
            json!({"target": "src/fold.rs"}),
            "Reading fold.rs",
            "Reading a file",
        ),
        (
            "edit",
            json!({"path": "src/fold.rs"}),
            "Editing fold.rs",
            "Editing a file",
        ),
        (
            "aft_import",
            json!({"op": "organize", "path": "src/fold.rs"}),
            "Organizing imports in fold.rs",
            "Editing a file",
        ),
        (
            "write",
            json!({"path": "src/fold.rs"}),
            "Writing fold.rs",
            "Writing a file",
        ),
        (
            "grep",
            json!({"pattern": "fold"}),
            "Searching fold",
            "Searching in files",
        ),
        (
            "search",
            json!({"query": "fold"}),
            "Searching fold",
            "Searching in files",
        ),
        (
            "ast_search",
            json!({"pattern": "fold($A)", "lang": "rust"}),
            "Searching fold($A)",
            "Searching in files",
        ),
        (
            "glob",
            json!({"pattern": "*.rs"}),
            "Searching *.rs",
            "Looking for files",
        ),
        (
            "callgraph",
            json!({"op": "callers", "path": "src/fold.rs", "symbol": "fold"}),
            "Tracing fold",
            "Tracing connections in the code",
        ),
        (
            "ast_replace",
            json!({"pattern": "$A", "rewrite": "$B", "lang": "rust"}),
            "Replacing a pattern in code",
            "Replacing code",
        ),
        (
            "delete",
            json!({"files": ["src/fold.rs"]}),
            "Deleting fold.rs",
            "Deleting files",
        ),
        (
            "move",
            json!({"path": "src/fold.rs", "destination": "src/list.rs"}),
            "Moving fold.rs",
            "Moving a file",
        ),
        (
            "safety",
            json!({"op": "undo"}),
            "Undoing an edit",
            "Managing saved versions of files",
        ),
        (
            "ctx_search",
            json!({"query": "fold"}),
            "Searching fold",
            "Searching older history",
        ),
        (
            "ctx_expand",
            json!({"start": 1, "end": 2}),
            "Reading older history",
            "Reading older history",
        ),
        (
            "ctx_keep",
            json!({"tags": "3", "note": "The secret words"}),
            "Choosing what to keep in mind",
            "Choosing what to keep in mind",
        ),
        (
            "peer_inbox",
            json!({"action": "list"}),
            "Reading messages",
            "Reading messages",
        ),
        (
            "hire",
            json!({"action": "propose", "name": "TERN"}),
            "Proposing to hire TERN",
            "Managing the team of Fonsos",
        ),
        (
            "meeting",
            json!({"action": "create"}),
            "Managing a meeting",
            "Managing a meeting",
        ),
        (
            "meeting_wait",
            json!({"room_id": "rm_1"}),
            "Following a meeting",
            "Following a meeting",
        ),
        (
            "web_search",
            json!({"query": "fold"}),
            "Searching the web",
            "Searching the web",
        ),
        (
            "github_code_search",
            json!({"query": "fold"}),
            "Searching fold",
            "Searching public code",
        ),
        (
            "github_read",
            json!({"number": 7}),
            "Reading on GitHub",
            "Reading on GitHub",
        ),
        (
            "github",
            json!({"body": "The secret words"}),
            "Working on GitHub",
            "Working on GitHub",
        ),
        (
            "computer_use",
            json!({"action": "keys"}),
            "Using the computer",
            "Using the computer",
        ),
        (
            "browser_use",
            json!({"action": "click"}),
            "Pressing a button",
            "Using the browser",
        ),
    ] {
        let says = |input| line_of(tool, input, &setting(), &App::default());
        assert_eq!(says(Some(input)), with_input, "{tool}");
        assert_eq!(says(None), without, "{tool} without its input");
        assert_eq!(says(Some(json!({}))), without, "{tool} with an empty input");
    }
}

/// Each tool that the rows know, in every language: none shows its own name.
#[test]
fn no_tool_that_the_rows_know_shows_by_its_name() {
    let kinds = crate::test_support::fixtures().join("chat-levels-v1/tool-kinds.json");
    let kinds: Value = serde_json::from_slice(&std::fs::read(kinds).unwrap()).unwrap();
    let rules = kinds["rules"].as_array().unwrap();
    let mut tools: BTreeSet<&str> = rules
        .iter()
        .map(|rule| rule["tool"].as_str().unwrap())
        .collect();
    tools.extend(["say", "peer_send", "room", "notify", "codemode", "flow"]);
    assert!(tools.len() > 50);
    for language in Language::ALL {
        let mut setting = setting();
        setting.language = language;
        for tool in &tools {
            let name = chat_words::name(tool, chat_words::Of::Other);
            let by_name = chat_words::text(&chat_words::steps::unseen_tool_now(language, name));
            for input in [None, Some(json!({}))] {
                let words = line_of(tool, input, &setting, &App::default());
                assert_ne!(words, by_name, "{tool} in {language:?}");
            }
        }
    }
}

#[test]
fn a_tool_of_somebody_else_is_named() {
    for tool in ["lookup", "Bash", "todowrite", "mcp_station_echo"] {
        for input in [None, Some(json!({"text": "The secret words"}))] {
            let words = line_of(tool, input, &setting(), &App::default());
            assert_eq!(words, format!("Using {tool}"));
        }
    }
}

/// A summary that has nothing for this call yet names the tool. We know better.
#[test]
fn a_summary_that_fits_nothing_leaves_our_own_words() {
    struct Seen(Value);
    impl CallFacts for Seen {
        fn summary(&self, _: &str) -> Option<&Value> {
            Some(&self.0)
        }
        fn record(&self, _: &str) -> Option<&Value> {
            None
        }
        fn start(&self, _: &str) -> Option<&Value> {
            None
        }
    }
    let seen = Seen(json!([{"when": {"field": "phase", "is": "done"}, "now": "Reading"}]));
    for (tool, words) in [("read", "Reading a file"), ("lookup", "Using lookup")] {
        let call = json!({"callKey": "ck1", "tool": tool, "schemaPin": "tp1:a:b:1"});
        let desk = Desk::of(&works(&call));
        let facts = desk.now.call_facts(&seen);
        let said = moving_words(desk.now.newest_step(), &facts, Language::English);
        assert_eq!(said, words);
    }
}
