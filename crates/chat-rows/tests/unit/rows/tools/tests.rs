use super::*;

fn input(json: &str) -> Input {
    serde_json::from_str(json).unwrap()
}

/// A call's row where no Fonso's name is known.
fn row(tool: &str, input: &Input, ask_to: &AskTo) -> Row {
    super::row(tool, input, ask_to, &|_| None, crate::Language::English)
}

#[test]
fn renamed_calls_keep_their_rows_and_detail_settings() {
    let args = input(r#"{"target":"src/weather.rs","query":"wind","repo":"coast/station"}"#);
    for (old, new) in [
        ("aft_search", "search"),
        ("aft_outline", "outline"),
        ("aft_zoom", "zoom"),
        ("code_search", "github_code_search"),
    ] {
        let a = row(old, &args, &AskTo::Person);
        let b = row(new, &args, &AskTo::Person);
        assert!(!a.title.is_empty() && a.title != old);
        assert_eq!(a.title, b.title, "{new}");
        assert_eq!(a.subtitle, b.subtitle, "{new}");
        assert_eq!(sum(old, &args), sum(new, &args), "{new}");
    }
    for new in [
        "inspect",
        "callgraph",
        "conflicts",
        "search",
        "zoom",
        "outline",
        "ast_search",
        "github_code_search",
    ] {
        assert_eq!(kind(new, &args), Kind::Reads, "{new}");
    }
    for new in ["move", "delete", "ast_replace"] {
        assert_eq!(kind(new, &args), Kind::Edits, "{new}");
    }
    assert_eq!(kind("safety", &input(r#"{"op":"restore"}"#)), Kind::Edits);
    assert_eq!(
        kind("safety", &input(r#"{"op":"list"}"#)),
        Kind::Housekeeping
    );
    assert_eq!(kind("import", &args), Kind::Other);
    assert_eq!(
        row("ast_replace", &args, &AskTo::Person).title,
        "ast_replace"
    );
}

#[test]
fn a_file_tools_row_is_the_files_name_then_its_folder() {
    let given =
        input(r#"{"path": "/Users/ada/Work/app/src/layout.rs", "startLine": 40, "endLine": 90}"#);
    let row = row("read", &given, &AskTo::Person);
    assert_eq!(row.title, "layout.rs");
    assert_eq!(row.subtitle, "~/Work/app/src");
    assert!(row.cut_middle);
    assert_eq!(
        row.trailing,
        Some(Trailing::Text(Note::new("lines 40\u{2013}90", Tone::Muted)))
    );
    assert_eq!(kind("read", &given), Kind::Reads);
    let sum = sum("read", &given);
    assert_eq!(sum.key, "read");
    assert_eq!(
        sum.thing.as_deref(),
        Some("/Users/ada/Work/app/src/layout.rs")
    );
    assert_eq!(
        doing("read", &row, &sum, crate::Language::English),
        "Reading layout.rs"
    );
}

/// A Fonso on Windows names its files as Windows does, and its chat may be
/// read on any other computer.
#[test]
fn a_file_from_windows_is_named_as_one_from_a_mac_is() {
    for (path, name, folder) in [
        (
            r"C:\Users\ada\Work\app\src\layout.rs",
            "layout.rs",
            r"~\Work\app\src",
        ),
        ("C:/Users/ada/Work/app/layout.rs", "layout.rs", "~/Work/app"),
        (r"C:\Users\ada\notes.md", "notes.md", "~"),
        (r"D:\Work\app\layout.rs", "layout.rs", r"D:\Work\app"),
        (r"\\office\plans\q3\a.md", "a.md", r"\\office\plans\q3"),
        (r"src\main.rs", "main.rs", "src"),
        ("/Users/ada/notes.md", "notes.md", "~"),
        (r"/Users/ada/odd/na\me", r"na\me", "~/odd"),
        ("/etc/hosts", "hosts", "/etc"),
        ("README.md", "README.md", ""),
    ] {
        let mut given = Input::new();
        given.insert("path".into(), path.into());
        let row = row("read", &given, &AskTo::Person);
        assert_eq!((row.title.as_str(), row.subtitle.as_str()), (name, folder));
        let doing = doing("read", &row, &sum("read", &given), crate::Language::English);
        assert_eq!(doing, format!("Reading {name}"));
    }
    let several = |paths: &[&str]| {
        let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
        patch(&paths, crate::Language::English).subtitle
    };
    assert_eq!(
        several(&[
            r"C:\Users\ada\Work\app\src\a.rs",
            r"C:\Users\ada\Work\app\tests\b.rs",
        ]),
        r"~\Work\app"
    );
    assert_eq!(
        several(&["/Users/ada/Work/src/a.rs", "/Users/ada/Work/tests/b.rs"]),
        "~/Work"
    );
}

#[test]
fn a_row_that_already_names_its_verb_reads_in_the_present_once() {
    let asking = input(r#"{"question": "Which name?"}"#);
    let row = self::row("ask", &asking, &AskTo::Person);
    assert_eq!(row.title, "Asked you");
    assert_eq!(
        doing("ask", &row, &sum("ask", &asking), crate::Language::English),
        "Asking you"
    );
    let closing = input(r#"{"action": "dismiss", "id": "ask_1"}"#);
    let row = self::row("ask", &closing, &AskTo::Person);
    assert_eq!(
        doing("ask", &row, &sum("ask", &closing), crate::Language::English),
        "Closing the ask"
    );
    let room = input(r#"{"room_id": "rm_1"}"#);
    let row = self::row("room_wait", &room, &AskTo::Person);
    assert_eq!(
        doing(
            "room_wait",
            &row,
            &sum("room_wait", &room),
            crate::Language::English
        ),
        "Reading a room"
    );
}

/// Each `ask` action's row and working line, in a chat that asks the
/// person, one that asks a named Fonso, and one that asks a Fonso whose
/// name isn't loaded yet. A worker's transcript never says "you".
#[test]
fn an_asks_row_names_whom_the_chat_asks() {
    let person = AskTo::Person;
    let named = AskTo::Fonso("Clio".into());
    let unknown = AskTo::UnknownFonso;
    let cases: [(&str, &AskTo, &str, &str); 21] = [
        ("", &person, "Asked you", "Asking you"),
        ("create", &person, "Asked you", "Asking you"),
        (
            "append",
            &person,
            "Answered your note on the ask",
            "Answering your note on the ask",
        ),
        ("", &named, "Asked Clio", "Asking Clio"),
        ("create", &named, "Asked Clio", "Asking Clio"),
        (
            "append",
            &named,
            "Answered Clio’s note",
            "Answering Clio’s note",
        ),
        ("", &unknown, "Asked its Fonso", "Asking its Fonso"),
        ("create", &unknown, "Asked its Fonso", "Asking its Fonso"),
        (
            "append",
            &unknown,
            "Answered its Fonso’s note",
            "Answering its Fonso’s note",
        ),
        ("update", &person, "Updated the ask", "Updating the ask"),
        ("update", &named, "Updated the ask", "Updating the ask"),
        ("update", &unknown, "Updated the ask", "Updating the ask"),
        ("dismiss", &person, "Closed the ask", "Closing the ask"),
        ("dismiss", &named, "Closed the ask", "Closing the ask"),
        ("dismiss", &unknown, "Closed the ask", "Closing the ask"),
        ("list", &person, "Listed asks", "Listing asks"),
        ("list", &named, "Listed asks", "Listing asks"),
        ("list", &unknown, "Listed asks", "Listing asks"),
        ("read", &person, "Read an ask", "Reading an ask"),
        ("read", &named, "Read an ask", "Reading an ask"),
        ("read", &unknown, "Read an ask", "Reading an ask"),
    ];
    for (action, ask_to, title, working) in cases {
        let given = if action.is_empty() {
            input(r#"{"question": "Which name?"}"#)
        } else {
            input(&format!(
                r#"{{"action": "{action}", "question": "Which name?"}}"#
            ))
        };
        let row = row("ask", &given, ask_to);
        assert_eq!(row.title, title, "{action} to {ask_to:?}");
        assert_eq!(
            doing("ask", &row, &sum("ask", &given), crate::Language::English),
            working,
            "{action} to {ask_to:?}"
        );
        if *ask_to != AskTo::Person {
            assert!(!row.title.contains("you"), "{action} to {ask_to:?}");
        }
    }
}

#[test]
fn a_stretch_of_memory_calls_counts_each_action_as_what_it_did() {
    let phrase = |action: &str, n: usize| {
        let sum = sum("ctx_memory", &input(&format!(r#"{{"action":"{action}"}}"#)));
        if matches!(action, "merge" | "get" | "review_later") {
            assert!(sum.once, "{action}: a countless phrase is said once");
        }
        sum.phrase(n, Language::English)
    };
    assert_eq!(phrase("write", 2), "Saved 2 memories");
    assert_eq!(phrase("update", 1), "Updated 1 memory");
    assert_eq!(phrase("archive", 3), "Archived 3 memories");
    assert_eq!(phrase("accept", 2), "Accepted 2 memory changes");
    assert_eq!(phrase("accept", 1), "Accepted 1 memory change");
    assert_eq!(phrase("keep", 2), "Kept 2 memories unchanged");
    assert_eq!(phrase("keep", 1), "Kept 1 memory unchanged");
    assert_eq!(phrase("merge", 2), "Merged memories");
    assert_eq!(phrase("get", 2), "Looked up memories");
    assert_eq!(phrase("review_later", 2), "Managed memories");
    // Different actions fold apart: a kept memory is never counted as saved.
    let key = |action: &str| sum("ctx_memory", &input(&format!(r#"{{"action":"{action}"}}"#))).key;
    assert_ne!(key("write"), key("keep"));
    assert_ne!(key("accept"), key("keep"));
}

#[test]
fn an_unknown_memory_action_keeps_the_generic_words() {
    let given = input(r#"{"action":"review_later"}"#);
    let row = row("ctx_memory", &given, &AskTo::Person);
    assert_eq!(row.title, "Manage memories");
    assert_eq!(
        doing(
            "ctx_memory",
            &row,
            &sum("ctx_memory", &given),
            crate::Language::English
        ),
        "Managing memories"
    );
}

#[test]
fn each_known_memory_action_names_what_it_does() {
    for (action, title, working) in [
        ("write", "Save a memory", "Saving a memory"),
        ("update", "Update a memory", "Updating a memory"),
        ("archive", "Archive a memory", "Archiving a memory"),
        ("merge", "Merge memories", "Merging memories"),
        ("get", "Look up memories", "Looking up memories"),
    ] {
        let given = input(&format!(r#"{{"action":"{action}"}}"#));
        let row = row("ctx_memory", &given, &AskTo::Person);
        assert_eq!(row.title, title, "{action}");
        assert_eq!(
            doing(
                "ctx_memory",
                &row,
                &sum("ctx_memory", &given),
                crate::Language::English
            ),
            working,
            "{action}"
        );
    }
}

#[test]
fn sentence_titled_tool_rows_have_their_own_working_words() {
    let cases = [
        ("work", r#"{"action":"run"}"#, "Starting a worker"),
        (
            "work",
            r#"{"action":"settle"}"#,
            "Accepting a worker’s delivery",
        ),
        (
            "work",
            r#"{"action":"reject"}"#,
            "Rejecting a worker’s delivery",
        ),
        (
            "work",
            r#"{"action":"show"}"#,
            "Reading a worker’s delivery",
        ),
        ("work", r#"{"action":"prompt"}"#, "Answering a worker"),
        ("work", r#"{"action":"wait"}"#, "Waiting for a worker"),
        ("work", r#"{"action":"cancel"}"#, "Stopping a worker"),
        ("work", r#"{"action":"list"}"#, "Listing delegated work"),
        ("work", r#"{"action":"other"}"#, "Managing workers"),
        (
            "ctx_memory",
            r#"{"action":"write","content":"Remember this"}"#,
            "Saving a memory",
        ),
        ("ctx_memory", r#"{"action":"list"}"#, "Managing memories"),
        ("ctx_note", r#"{"content":"A note"}"#, "Writing a note"),
        (
            "ctx_note",
            r#"{"action":"write","content":"A note"}"#,
            "Writing a note",
        ),
        ("ctx_note", r#"{"action":"read"}"#, "Reading notes"),
        ("ctx_note", r#"{"action":"update"}"#, "Updating a note"),
        ("ctx_note", r#"{"action":"dismiss"}"#, "Dismissing notes"),
        ("athena", r#"{"prompt":"Is it right?"}"#, "Asking the panel"),
        ("athena", r#"{"action":"show"}"#, "Reading a consult"),
        ("athena", r#"{"action":"cancel"}"#, "Stopping a consult"),
        (
            "peer_inbox",
            r#"{"action":"discard"}"#,
            "Discarding a message",
        ),
        (
            "bash_status",
            r#"{"taskId":"bash_1"}"#,
            "Checking a background command",
        ),
        (
            "bash_watch",
            r#"{"taskId":"bash_1"}"#,
            "Waiting for a background command",
        ),
        (
            "bash_kill",
            r#"{"taskId":"bash_1"}"#,
            "Stopping a background command",
        ),
        (
            "room",
            r#"{"action":"post","text":"Hello"}"#,
            "Posting in a room",
        ),
        (
            "room",
            r#"{"action":"post","text":"Hello","urgent":true}"#,
            "Posting in a room",
        ),
        ("codemode", "{}", "Running a program"),
        (
            "codemode",
            r#"{"run_id":"run-1","offset":8192}"#,
            "Reading more of a program\u{2019}s result",
        ),
        (
            "codemode",
            r#"{"description":"Read the queue"}"#,
            "Read the queue",
        ),
        (
            "flow",
            r#"{"action":"create","template":"remind-at"}"#,
            "Setting a reminder",
        ),
        (
            "flow",
            r#"{"action":"instantiate","template":"cortexkit--flow-remind-at"}"#,
            "Setting a reminder",
        ),
        ("flow", r#"{"action":"list"}"#, "Managing automations"),
        ("notify", r#"{"title":"A notice"}"#, "Sending a notice"),
        ("knowhow", r#"{"query":"Help"}"#, "Looking up a how-to"),
        ("peer_list", "{}", "Listing Fonsos"),
        ("athena", r#"{"prompt":"A question"}"#, "Asking the panel"),
    ];
    for (tool, json, expected) in cases {
        let input = input(json);
        assert_eq!(
            doing(
                tool,
                &row(tool, &input, &AskTo::Person),
                &sum(tool, &input),
                crate::Language::English
            ),
            expected,
            "{tool} {json}"
        );
    }
}

#[test]
fn a_command_is_named_by_what_it_is_for_or_else_by_its_first_line() {
    let described = input(r#"{"command": "cargo test\n", "description": "Run the tests"}"#);
    let row = self::row("bash", &described, &AskTo::Person);
    assert_eq!((row.title.as_str(), row.mono), ("Run the tests", false));
    assert_eq!(
        doing(
            "bash",
            &row,
            &sum("bash", &described),
            crate::Language::English
        ),
        "Run the tests"
    );
    let bare = input(r#"{"command": "\ncargo test --locked\nls"}"#);
    let row = self::row("bash", &bare, &AskTo::Person);
    assert_eq!(
        (row.title.as_str(), row.mono),
        ("cargo test --locked", true)
    );
}

#[test]
fn a_tools_kind_can_turn_on_what_it_is_asked() {
    assert_eq!(kind("work", &input(r#"{"action": "run"}"#)), Kind::Workers);
    assert_eq!(
        kind("work", &input(r#"{"action": "settle"}"#)),
        Kind::Housekeeping
    );
    assert_eq!(kind("aft_safety", &input(r#"{"op": "undo"}"#)), Kind::Edits);
    assert_eq!(
        kind("aft_safety", &input(r#"{"op": "list"}"#)),
        Kind::Housekeeping
    );
    assert_eq!(kind("a_new_tool", &Input::new()), Kind::Other);
}

/// The stable id each kind has in the pinned chat-levels JSON, from
/// the variants there: the Shell kind takes the id of the words the
/// panel shows for it ("Commands"), the rest lowercase their variant.
/// Kept next to the table so a new kind fails to compile here until
/// its id is named.
fn kind_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Thinking => "thinking",
        Kind::Commentary => "commentary",
        Kind::Shell => "commands",
        Kind::Edits => "edits",
        Kind::Reads => "reads",
        Kind::Workers => "workers",
        Kind::Sent => "sent",
        Kind::Arrivals => "arrivals",
        Kind::Rides => "rides",
        Kind::Housekeeping => "housekeeping",
        Kind::Other => "other",
    }
}

/// The tool table as the pinned JSON holds it: its rules in order,
/// each with its input condition or null, and the kind a call takes
/// when no rule matches.
fn export_tool_kinds() -> String {
    let rules: Vec<serde_json::Value> = KIND_RULES
        .iter()
        .map(|rule| {
            serde_json::json!({
                "tool": rule.tool,
                "when": rule.when.as_ref().map(|when| serde_json::json!({
                    "field": when.field,
                    "any_of": when.any_of,
                })),
                "kind": kind_id(rule.kind),
            })
        })
        .collect();
    let mut text = serde_json::to_string_pretty(&serde_json::json!({
        "rules": rules,
        "fallback": "other",
    }))
    .expect("the tool table serialises to JSON");
    text.push('\n');
    text
}

// The phone app pins a copy of the tool table
// (`fixtures/chat-levels-v1/tool-kinds.json`) and sorts its own calls
// with it, so this test keeps the checked-in JSON equal to the table,
// byte for byte. With `REGENERATE_CHAT_LEVELS=1` the test writes the
// JSON instead; running the core chat-levels test with the same
// variable set then refreshes the fixture's manifest over every file
// there.
#[test]
fn exported_tool_kinds_match_the_pinned_json() {
    let dir = alfonso_chat_facts::test_support::fixtures().join("chat-levels-v1");
    let text = export_tool_kinds();
    if std::env::var("REGENERATE_CHAT_LEVELS").is_ok() {
        std::fs::write(dir.join("tool-kinds.json"), &text).expect("the JSON writes");
        return;
    }
    let pinned =
        std::fs::read_to_string(dir.join("tool-kinds.json")).expect("the pinned JSON reads");
    assert_eq!(
        pinned, text,
        "tool-kinds.json differs from the tool table; regenerate it with REGENERATE_CHAT_LEVELS=1"
    );
    // Every kind id the table names must be one the pinned levels know.
    let levels =
        std::fs::read_to_string(dir.join("chat-levels.json")).expect("the pinned levels read");
    let levels: serde_json::Value = serde_json::from_str(&levels).expect("the pinned levels parse");
    let known: Vec<&str> = levels["kinds"]
        .as_array()
        .expect("the pinned levels hold kinds")
        .iter()
        .map(|kind| kind["id"].as_str().expect("every kind has an id"))
        .collect();
    for rule in KIND_RULES {
        assert!(
            known.contains(&kind_id(rule.kind)),
            "{} names an unknown kind id",
            rule.tool
        );
    }
    assert!(
        known.contains(&"other"),
        "the pinned levels know the fallback"
    );
}

#[test]
fn a_resumed_web_search_is_called_web_search_and_any_other_by_its_query() {
    for (input, title) in [
        (r#"{"resume_id":"rsm_sample"}"#, "Web search"),
        (r#"{"query":"library hours"}"#, "library hours"),
        (
            r#"{"resume_id":"rsm_sample","query":"library hours"}"#,
            "library hours",
        ),
    ] {
        let row = row("web_search", &self::input(input), &AskTo::Person);
        assert_eq!(row.title, title, "{input}");
        assert_eq!(row.icon, Sign::Globe, "{input}");
        assert!(!row.mono && row.subtitle.is_empty(), "{input}");
    }
}

#[test]
fn an_unknown_tool_shows_by_its_name() {
    let given = input(r#"{"count": 3, "about": "the first words\nand more"}"#);
    let row = row("a_new_tool", &given, &AskTo::Person);
    assert_eq!(row.title, "a_new_tool");
    assert_eq!(row.subtitle, "the first words");
    let sum = sum("a_new_tool", &given);
    assert_eq!(sum.phrase(1, Language::English), "Called a_new_tool");
    assert_eq!(
        doing("a_new_tool", &row, &sum, crate::Language::English),
        "Calling a_new_tool"
    );
}

#[test]
fn a_patch_reads_like_an_edit_of_its_files() {
    let one = input(
        r#"{"patchText": "*** Begin Patch\n*** Update File: src/sample.txt\n@@\n-an old example\n+a new example\n*** End Patch"}"#,
    );
    let row = row("patch", &one, &AskTo::Person);
    assert_eq!(
        (row.title.as_str(), row.subtitle.as_str()),
        ("sample.txt", "src")
    );
    assert_eq!(kind("patch", &one), Kind::Edits);
    let two = input(
        r#"{"patchText": "*** Begin Patch\n*** Update File: src/app/one.rs\n@@\n-a\n+b\n*** Add File: src/app/two.rs\n+c\n*** Update File: src/app/one.rs\n@@\n-d\n+e\n*** End Patch"}"#,
    );
    let row = self::row("patch", &two, &AskTo::Person);
    assert_eq!(
        (row.title.as_str(), row.subtitle.as_str()),
        ("2 files", "src/app")
    );
    let apart = input(
        r#"{"input": "*** Begin Patch\n*** Delete File: docs/a.md\n*** Update File: src/b.rs\n@@\n-x\n+y\n*** End Patch"}"#,
    );
    let row = self::row("apply_patch", &apart, &AskTo::Person);
    assert_eq!((row.title.as_str(), row.subtitle.as_str()), ("2 files", ""));
    let unread = self::row(
        "patch",
        &input(r#"{"patchText": "not a patch"}"#),
        &AskTo::Person,
    );
    assert_eq!(unread.title, "Patch");
}

#[test]
fn a_list_of_outputs_is_counted() {
    assert_eq!(named("3-5,8,12-15"), 8);
    assert_eq!(named(""), 0);
    let row = row("ctx_reduce", &input(r#"{"drop": "1,2,9"}"#), &AskTo::Person);
    assert_eq!(
        row.trailing,
        Some(Trailing::Text(Note::new("3 outputs", Tone::Muted)))
    );
}

#[test]
fn earlier_calls_and_the_current_tool_names_keep_the_same_chat_controls() {
    let fields = input(r#"{"target":"src/one.rs","query":"wind","repo":"weather/guide"}"#);
    for (old, new) in [
        ("aft_search", "search"),
        ("aft_outline", "outline"),
        ("aft_zoom", "zoom"),
        ("aft_inspect", "inspect"),
        ("aft_callgraph", "callgraph"),
        ("aft_conflicts", "conflicts"),
        ("aft_delete", "delete"),
        ("aft_move", "move"),
        ("aft_safety", "safety"),
        ("ast_grep_search", "ast_search"),
        ("ast_grep_replace", "ast_replace"),
        ("code_search", "github_code_search"),
    ] {
        assert_eq!(kind(new, &fields), kind(old, &fields), "{new}");
        assert_ne!(kind(new, &fields), Kind::Other, "{new}");
    }
    assert_eq!(kind("safety", &input(r#"{"op":"restore"}"#)), Kind::Edits);
    assert_eq!(kind("safety", &fields), Kind::Housekeeping);
    for name in ["search", "github_code_search", "aft_search", "code_search"] {
        assert_eq!(row(name, &fields, &AskTo::Person).title, "wind");
        assert_eq!(sum(name, &fields).key, "search");
    }
    assert_eq!(
        row("github_code_search", &fields, &AskTo::Person).subtitle,
        "weather/guide"
    );
    assert_eq!(row("outline", &fields, &AskTo::Person).title, "one.rs");
    assert_eq!(
        file_path("outline", &fields, &[]).as_deref(),
        Some("src/one.rs")
    );
    assert!(file_path("outline", &fields, &["/target".into()]).is_none());
}

/// Before the words of the service have come, a line may not call it a reminder when an automation was only listed or started.
#[test]
fn only_a_reminder_is_counted_as_one() {
    let did = |json: &str, count: usize| {
        let sum = sum("flow", &input(json));
        sum.did
            .phrase(if sum.once { 1 } else { count }, crate::Language::English)
    };
    for template in ["remind-at", "cortexkit--flow-remind-at"] {
        let json = format!(r#"{{"action":"instantiate","template":"{template}"}}"#);
        assert_eq!(did(&json, 2), "Set 2 reminders");
    }
    for json in [
        r#"{"action":"list"}"#,
        r#"{"action":"enable","flow_id":"nightly"}"#,
        r#"{"action":"instantiate","template":"cortexkit--flow-watch-file"}"#,
    ] {
        assert_eq!(did(json, 2), "Managed automations");
    }
}
