use super::{super as tools, *};
use tools::{AskTo, doing, only_names, sum};

fn input(json: &str) -> Input {
    serde_json::from_str(json).unwrap()
}

/// A row's title, what stands beside it, and what the call says while it runs.
fn said(tool: &str, given: &str) -> (String, String, String) {
    let given = input(given);
    let names = |id: &str| (id == "agent_a1a1a1a1a1a1a1a1").then(|| "Wren".to_owned());
    let row = tools::row(
        tool,
        &given,
        &AskTo::Person,
        &names,
        crate::Language::English,
    );
    let doing = doing(tool, &row, &sum(tool, &given), crate::Language::English);
    (row.title, row.subtitle, doing)
}

/// The rows of the tools that have words of their own in the chat, with the
/// calls that the crate keeps as samples. The head's words never replace them.
const OWN: &[(&str, &str, &str, &str, &str)] = &[
    (
        "outline",
        r#"{"target":"src/station.rs"}"#,
        "station.rs",
        "src",
        "Reading station.rs",
    ),
    (
        "search",
        r#"{"query":"Where is rain estimated?","pattern":"rain","topK":1}"#,
        "Where is rain estimated?",
        "",
        "Searching Where is rain estimated?",
    ),
    (
        "zoom",
        r#"{"batch":[{"target":"src/station.rs","symbols":["record"]}],"contextLines":1,"callgraph":true}"#,
        "Read a symbol",
        "",
        "Reading a symbol",
    ),
    (
        "ask",
        r#"{"action":"create","question":"Which gauge should we clean first?","options":["West","East"],"why_it_matters":"The filters differ.","attachments":[{"path":"coast.png","title":"Where the gauges stand"}]}"#,
        "Asked you",
        "",
        "Asking you",
    ),
    (
        "athena",
        r#"{"title":"Winds","question":"What do the winds of last week say about the coast?","evidence":["wind.md","rain.md"]}"#,
        "Ask the panel",
        "",
        "Asking the panel",
    ),
    (
        "bash",
        r#"{"command":"cd /work/stations && ./export.sh --coast","description":"Export the coastal readings","timeout":120000}"#,
        "Export the coastal readings",
        "",
        "Export the coastal readings",
    ),
    (
        "bash_kill",
        r#"{"taskId":"bash-0123456789abcdef"}"#,
        "Stop a background command",
        "bash-0123456789abcdef",
        "Stopping a background command",
    ),
    (
        "bash_status",
        r#"{"taskId":"bash-0123456789abcdef"}"#,
        "Check a background command",
        "bash-0123456789abcdef",
        "Checking a background command",
    ),
    (
        "bash_watch",
        r#"{"taskId":"bash-0123456789abcdef","timeoutMs":12000,"pattern":"finished"}"#,
        "Wait for a background command",
        "bash-0123456789abcdef",
        "Waiting for a background command",
    ),
    (
        "board",
        r#"{"verb":"show","lane":"coast"}"#,
        "Read the board",
        "",
        "Reading the board",
    ),
    (
        "github_code_search",
        r#"{"query":"wind_speed","language":["Rust"],"repo":"example/weather"}"#,
        "wind_speed",
        "example/weather",
        "Searching wind_speed",
    ),
    (
        "codemode",
        r#"{"code":"const north = await tools.read({path: 'north.txt'});\nreturn { north };","description":"Read two stations"}"#,
        "Read two stations",
        "",
        "Read two stations",
    ),
    (
        "computer_use",
        r#"{"action":"screenshot","app":"Station Viewer"}"#,
        "screenshot",
        "Station Viewer",
        "Using the computer",
    ),
    (
        "ctx_expand",
        r#"{"start":31,"end":32}"#,
        "Read older history",
        "",
        "Reading older history",
    ),
    (
        "ctx_memory",
        r#"{"action":"write","category":"PROJECT_RULES","content":"Record the station clock first."}"#,
        "Save a memory",
        "Record the station clock first.",
        "Saving a memory",
    ),
    (
        "ctx_note",
        r#"{"action":"write","content":"Review both station exports."}"#,
        "Note",
        "Review both station exports.",
        "Writing a note",
    ),
    (
        "ctx_reduce",
        r#"{"drop":"21-22,25"}"#,
        "Stamp old outputs",
        "",
        "Stamping old outputs",
    ),
    (
        "ctx_search",
        r#"{"query":"café station","limit":5,"from":"2026-11-01"}"#,
        "café station",
        "",
        "Searching café station",
    ),
    (
        "flow",
        r#"{"action":"instantiate","template":"remind-at","params":{"at":"2026-12-05T10:45:00Z","note":"Check the next reading."},"expires_in":"3d"}"#,
        "Set a reminder",
        "2026-12-05T10:45:00Z",
        "Setting a reminder",
    ),
    (
        "glob",
        r#"{"path":"/work/stations","pattern":"*.csv"}"#,
        "*.csv",
        "",
        "Searching *.csv",
    ),
    (
        "grep",
        r#"{"pattern":"^rain|sleet\\b","path":"src","include":"*.rs"}"#,
        "^rain|sleet\\b",
        "*.rs",
        "Searching ^rain|sleet\\b",
    ),
    (
        "knowhow",
        r#"{"query":"clean a gauge"}"#,
        "Look up a how-to",
        "clean a gauge",
        "Looking up a how-to",
    ),
    (
        "notify",
        r#"{"action":"send","title":"Snow at the coast","body":"Cover the northern gauge.","severity":"attention","key":"snow"}"#,
        "Notify",
        "Snow at the coast",
        "Sending a notice",
    ),
    (
        "peer_inbox",
        r#"{"action":"list","state":"read"}"#,
        "Read messages",
        "",
        "Reading messages",
    ),
    (
        "peer_list",
        r#"{"query":"WREN","limit":5}"#,
        "List Fonsos",
        "",
        "Listing Fonsos",
    ),
    (
        "read",
        r#"{"path":"src/station.rs","startLine":8,"endLine":12}"#,
        "station.rs",
        "src",
        "Reading station.rs",
    ),
    (
        "room",
        r#"{"action":"post","room_id":"rm_weather","reply_to_seq":801,"text":"The batteries are fresh."}"#,
        "Room post",
        "",
        "Posting in a room",
    ),
    (
        "room_wait",
        r#"{"room_id":"rm_weather","ack_through":801,"budget_ms":120000}"#,
        "Read a room",
        "",
        "Reading a room",
    ),
    (
        "sidekick",
        r#"{"title":"Check the outdoor gauges","tasks":[{"review":"rain.md","root":"/work/stations"},{"explore":"How is snow counted?"}]}"#,
        "Check the outdoor gauges",
        "",
        "Asking sidekick",
    ),
    (
        "web_search",
        r#"{"query":"weather stations on islands","recency":"month"}"#,
        "weather stations on islands",
        "",
        "Searching the web",
    ),
    (
        "work",
        r#"{"action":"run","title":"Compare the coastal gauges","prompt":"Compare observed and reported rain for the three coastal stations.\n\nWrite down each difference above 2 mm, with its hour.","iq":50}"#,
        "Start a worker",
        "Compare the coastal gauges",
        "Starting a worker",
    ),
];

/// Tools whose calls stand in the chat as a message and never as a row.
const MESSAGES: &[&str] = &["peer_send", "say"];

#[test]
fn a_tool_with_words_of_its_own_keeps_them() {
    for (tool, given, title, beside, working) in OWN {
        let row = said(tool, given);
        assert_eq!(row.0, *title, "{tool}");
        assert_eq!(row.1, *beside, "{tool}");
        assert_eq!(row.2, *working, "{tool}");
    }
}

#[test]
fn every_tool_with_a_page_has_words_for_its_row() {
    for tool in occipital_call_view::tools() {
        let own = OWN.iter().any(|(named, ..)| view_key(named) == tool);
        let headed = TOOLS.iter().any(|(named, _)| *named == tool);
        if MESSAGES.contains(&tool) {
            continue;
        }
        assert!(
            own != headed,
            "{tool}: own words {own}, the head's {headed}"
        );
    }
}

#[test]
fn a_tool_without_words_says_what_heads_the_page_behind_its_row() {
    let cases = [
        (
            "callgraph",
            r#"{"op":"callers","path":"src/a.rs","symbol":"wind"}"#,
            "wind",
            "who calls it",
            "Tracing wind",
        ),
        (
            "aft_callgraph",
            r#"{"op":"impact","path":"src/a.rs","symbol":"wind"}"#,
            "wind",
            "what it affects",
            "Tracing wind",
        ),
        (
            "conflicts",
            r#"{"path":"/work/stations"}"#,
            "Check merge conflicts",
            "",
            "Checking merge conflicts",
        ),
        (
            "delete",
            r#"{"files":["src/daily.rs"]}"#,
            "Delete daily.rs",
            "",
            "Deleting daily.rs",
        ),
        (
            "delete",
            r#"{"files":["a.rs","b.rs"]}"#,
            "Delete 2 paths",
            "",
            "Deleting 2 paths",
        ),
        (
            "aft_import",
            r#"{"op":"add","path":"src/weather.rs","module":"rain"}"#,
            "Add an import to weather.rs",
            "",
            "Adding an import to weather.rs",
        ),
        (
            "aft_import",
            r#"{"op":"remove","path":"src/weather.rs","module":"rain"}"#,
            "Remove an import from weather.rs",
            "",
            "Removing an import from weather.rs",
        ),
        (
            "aft_import",
            r#"{"op":"organize","path":"src/weather.rs"}"#,
            "Organize imports in weather.rs",
            "",
            "Organizing imports in weather.rs",
        ),
        (
            "inspect",
            "{}",
            "Check code health",
            "",
            "Checking code health",
        ),
        (
            "inspect",
            r#"{"scope":"src/weather"}"#,
            "Health of src/weather",
            "",
            "Checking the health of src/weather",
        ),
        (
            "move",
            r#"{"path":"src/daily.rs","destination":"src/days.rs"}"#,
            "Move daily.rs",
            "",
            "Moving daily.rs",
        ),
        (
            "safety",
            r#"{"op":"undo"}"#,
            "Undo an edit",
            "",
            "Undoing an edit",
        ),
        (
            "safety",
            r#"{"op":"history","path":"a.rs"}"#,
            "Show edit history",
            "",
            "Reading edit history",
        ),
        (
            "safety",
            r#"{"op":"checkpoint","name":"before"}"#,
            "Save an edit checkpoint",
            "",
            "Saving an edit checkpoint",
        ),
        (
            "safety",
            r#"{"op":"restore","name":"before"}"#,
            "Restore an edit checkpoint",
            "",
            "Restoring an edit checkpoint",
        ),
        (
            "safety",
            r#"{"op":"list"}"#,
            "List edit checkpoints",
            "",
            "Listing edit checkpoints",
        ),
        (
            "safety",
            r#"{"op":"purge","path":"a.rs"}"#,
            "Delete edit backups",
            "",
            "Deleting edit backups",
        ),
        (
            "ast_replace",
            r#"{"pattern":"$A","rewrite":"$B","lang":"rust"}"#,
            "Replace a pattern in code",
            "",
            "Replacing a pattern in code",
        ),
        (
            "ast_replace",
            r#"{"pattern":"$A","rewrite":"$B","lang":"rust","dryRun":true}"#,
            "Preview a replacement in code",
            "",
            "Previewing a replacement in code",
        ),
        (
            "ast_search",
            r#"{"pattern":"struct $A","lang":"rust"}"#,
            "struct $A",
            "",
            "Searching struct $A",
        ),
        (
            "athena_view",
            r#"{"id":"forecast-panel"}"#,
            "Read a panel\u{2019}s answer",
            "",
            "Reading a panel\u{2019}s answer",
        ),
        (
            "bash_write",
            r#"{"taskId":"bash-0123456789abcdef","input":"y"}"#,
            "Write to a running program",
            "",
            "Writing to a running program",
        ),
        (
            "browser_use",
            r#"{"action":"snapshot","url":"https://weather.example"}"#,
            "Read the page",
            "https://weather.example",
            "Reading the page",
        ),
        (
            "browser_use",
            r#"{"action":"screenshot"}"#,
            "Take a screenshot",
            "Browser",
            "Taking a screenshot",
        ),
        (
            "browser_use",
            r#"{"action":"click"}"#,
            "Press a button",
            "Browser",
            "Pressing a button",
        ),
        (
            "browser_use",
            r#"{"action":"type"}"#,
            "Enter text",
            "Browser",
            "Entering text",
        ),
        (
            "browser_use",
            r#"{"action":"scroll"}"#,
            "Use the browser",
            "Browser",
            "Using the browser",
        ),
        (
            "hire",
            r#"{"action":"propose","name":"Tern"}"#,
            "Propose to hire Tern",
            "",
            "Proposing to hire Tern",
        ),
        (
            "hire",
            r#"{"action":"retire","agent_id":"agent_a1a1a1a1a1a1a1a1"}"#,
            "Propose to retire Wren",
            "",
            "Proposing to retire Wren",
        ),
        (
            "hire",
            r#"{"action":"retire","agent_id":"agent_b2b2b2b2b2b2b2b2"}"#,
            "Propose to retire a Fonso",
            "",
            "Proposing to retire a Fonso",
        ),
        (
            "hire",
            r#"{"action":"list"}"#,
            "The Fonsos it proposed or leads",
            "",
            "Listing the Fonsos it proposed or leads",
        ),
        (
            "inbox",
            r#"{"action":"list"}"#,
            "Read the inbox",
            "",
            "Reading the inbox",
        ),
        (
            "review",
            r#"{"action":"read"}"#,
            "Review a note",
            "",
            "Reviewing a note",
        ),
        (
            "review",
            r#"{"action":"reply","text":"Use the observed time.\nIt is the later one."}"#,
            "Use the observed time.",
            "",
            "Answering a note",
        ),
        (
            "submit_result",
            r#"{"status":"completed","summary":"Read both."}"#,
            "Submitted the result",
            "",
            "Submitting the result",
        ),
        // What the Fonso itself says that the call is for.
        (
            "move",
            r#"{"path":"a.rs","destination":"b.rs","description":"Use the shorter name"}"#,
            "Use the shorter name",
            "",
            "Use the shorter name",
        ),
    ];
    for (tool, given, title, beside, working) in cases {
        let row = said(tool, given);
        assert_eq!(
            (row.0.as_str(), row.1.as_str(), row.2.as_str()),
            (title, beside, working),
            "{tool} {given}"
        );
    }
    for (tool, _) in TOOLS {
        assert!(
            cases.iter().any(|case| view_key(case.0) == *tool),
            "{tool} has no case here"
        );
    }
}

#[test]
fn a_tool_nobody_has_words_for_shows_by_its_name() {
    let given = input(r#"{"station":"Quill Point","query":"wind"}"#);
    let row = tools::row(
        "lookup_tide",
        &given,
        &AskTo::Person,
        &|_| None,
        crate::Language::English,
    );
    assert_eq!(row.title, "lookup_tide");
    assert_eq!(row.subtitle, "Quill Point");
    assert_eq!(row.icon, Sign::Wrench);
    let sum = sum("lookup_tide", &given);
    assert_eq!(
        doing("lookup_tide", &row, &sum, crate::Language::English),
        "Calling lookup_tide"
    );
    assert!(only_names(&row, &sum));
}

/// The line at the chat's end takes a row's words, or else those that go by the
/// tool's name. So each tool with a page needs one of the two, also before its
/// input is there.
#[test]
fn a_tool_with_a_page_never_shows_its_name_at_the_chats_end() {
    use alfonso_chat_facts::transcript::{NoFacts, Running, moving_words};
    let language = crate::Language::English;
    for tool in occipital_call_view::tools() {
        let given = Input::default();
        let row = tools::row(tool, &given, &AskTo::Person, &|_| None, language);
        let is_card = MESSAGES.contains(&tool);
        if !is_card && !only_names(&row, &sum(tool, &given)) {
            continue;
        }
        let call = Running {
            call_key: "ck".into(),
            tool: tool.into(),
            pin: None,
            started_at_ms: None,
        };
        let words = moving_words(Some(&call), &NoFacts, language);
        assert_ne!(words, format!("Using {tool}"));
    }
}

/// The input arrives piece by piece, and the words come with the piece that
/// says what the call is about.
#[test]
fn a_call_that_does_not_say_yet_what_it_is_about_shows_by_its_name() {
    for (tool, _) in TOOLS {
        // These have a head whatever they are asked.
        if matches!(
            *tool,
            "aft_conflicts" | "aft_inspect" | "athena_view" | "inbox" | "review" | "submit_result"
        ) {
            continue;
        }
        assert_eq!(said(tool, "{}").0, *tool);
    }
}
