//! English from row builders, including each locally worded tool action.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alfonso_chat_facts::{
    chat_levels::{Level, Stretches},
    notices::NoticeRecord,
    transcript::NoFacts,
};
use alfonso_chat_rows::{
    rows::{
        self, What, fold,
        items::{Call, Entry, Item, Trailing},
        tools::{self, AskTo, Input},
    },
    words::{self, Delivery, Mark},
};
use serde_json::{Value, json};

fn line(out: &mut String, label: impl std::fmt::Display, value: impl AsRef<str>) {
    writeln!(out, "{label}: {:?}", value.as_ref()).unwrap();
}

fn call(tool: &str, input: &Input, row: tools::Row) -> Entry {
    Entry::Call(Call {
        id: tool.into(),
        group: tools::kind(tool, input),
        icon: row.icon,
        title: row.title,
        subtitle: row.subtitle,
        mono: row.mono,
        cut_middle: row.cut_middle,
        failed: false,
        stamped: false,
        dropped: false,
        not_sent: false,
        trailing: row.trailing,
        body: row.body,
        preview: None,
        took: String::new(),
        tokens: None,
        at: 0,
        end: 0,
        sum: Some(tools::sum(tool, input)),
        doing: None,
        resumed: None,
        pinned: None,
    })
}

fn stretch(entries: Vec<Entry>) -> Vec<String> {
    let mut view = Level::Everything.view();
    view.stretches = Stretches::Collapsed;
    let item = Item::Work {
        id: "work".into(),
        entries,
    };
    rows::rows_with(
        &[item],
        &view,
        &HashMap::new(),
        false,
        &NoFacts,
        alfonso_chat_facts::Language::English,
    )
    .into_iter()
    .filter_map(|row| match row.what {
        What::Stretch { summary, .. } => Some(summary.phrases),
        _ => None,
    })
    .flatten()
    .collect()
}

fn tool_case(out: &mut String, tool: &str, case: &str, given: Value, ask_to: &AskTo) {
    let args = given.as_object().unwrap();
    let row = tools::row(
        tool,
        args,
        ask_to,
        &|_| Some("Sam".into()),
        alfonso_chat_facts::Language::English,
    );
    let sum = tools::sum(tool, args);
    let id = (tool, case);
    line(out, format_args!("{id:?}/title"), &row.title);
    if !row.subtitle.is_empty() {
        line(out, format_args!("{id:?}/subtitle"), &row.subtitle);
    }
    if let Some(Trailing::Text(note)) = &row.trailing {
        line(out, format_args!("{id:?}/note"), &note.text);
    }
    line(
        out,
        format_args!("{id:?}/running"),
        tools::doing(tool, &row, &sum, alfonso_chat_facts::Language::English),
    );

    let one = call(tool, args, row);
    for words in stretch(vec![one.clone()]) {
        line(out, format_args!("{id:?}/folded one"), words);
    }
    let Entry::Call(mut two) = one.clone() else {
        unreachable!()
    };
    two.id.push('2');
    if let Some(thing) = two.sum.as_mut().and_then(|sum| sum.thing.as_mut()) {
        thing.push('2');
    }
    for words in stretch(vec![one, Entry::Call(two)]) {
        line(out, format_args!("{id:?}/folded two"), words);
    }
}

fn actions(out: &mut String) {
    let person = AskTo::Person;
    for (tool, actions) in [
        (
            "work",
            &[
                "run", "settle", "reject", "show", "prompt", "wait", "cancel", "list", "resume",
                "pause", "",
            ][..],
        ),
        (
            "ctx_memory",
            &[
                "write", "accept", "keep", "update", "archive", "merge", "get", "",
            ],
        ),
        ("ctx_note", &["read", "update", "dismiss", ""]),
        (
            "room",
            &[
                "post", "create", "invite", "join", "leave", "adjourn", "mute", "unmute", "",
            ],
        ),
        (
            "computer_use",
            &[
                "read_state",
                "press_element",
                "press_point",
                "write_text",
                "type",
                "keys",
                "takeover_move",
                "takeover_drag",
                "takeover_scroll",
                "wait",
                "list_apps",
                "open_app",
                "new_action",
            ],
        ),
        ("peer_inbox", &["discard", "read", ""]),
        ("athena", &["list", "show", "pause", "resume", "cancel", ""]),
    ] {
        for action in actions {
            tool_case(
                out,
                tool,
                action,
                json!({"action": action, "room_id": "room-1", "id": "one"}),
                &person,
            );
        }
    }
    for (who, recipient) in [
        ("person", person.clone()),
        ("named", AskTo::Fonso("Sam".into())),
        ("unnamed", AskTo::UnknownFonso),
    ] {
        for action in ["create", "update", "append", "dismiss", "list", "read", ""] {
            tool_case(
                out,
                "ask",
                &format!("{action}/{who}"),
                json!({"action": action, "id": "ask-1"}),
                &recipient,
            );
        }
    }
}

fn tools(out: &mut String) {
    let person = AskTo::Person;
    for (tool, case, input) in [
        ("bash", "bare", json!({"command": "cargo build"})),
        (
            "bash",
            "described",
            json!({"command": "cargo build", "description": "Build the app"}),
        ),
        ("bash_status", "task", json!({"taskId": "bash-example"})),
        ("bash_watch", "task", json!({"taskId": "bash-example"})),
        ("bash_kill", "task", json!({"taskId": "bash-example"})),
        ("edit", "file", json!({"path": "src/window.rs"})),
        ("write", "file", json!({"path": "src/window.rs"})),
        ("read", "file", json!({"path": "src/window.rs"})),
        (
            "read",
            "one end",
            json!({"path": "src/window.rs", "startLine": 2}),
        ),
        (
            "read",
            "two ends",
            json!({"path": "src/window.rs", "startLine": 2, "endLine": 7}),
        ),
        ("patch", "empty", json!({})),
        (
            "patch",
            "one file",
            json!({"patchText": "*** Begin Patch\n*** Delete File: one.txt\n*** End Patch"}),
        ),
        (
            "patch",
            "two files",
            json!({"patchText": "*** Begin Patch\n*** Delete File: one.txt\n*** Delete File: two.txt\n*** End Patch"}),
        ),
        ("grep", "path", json!({"pattern": "needle", "path": "src"})),
        (
            "grep",
            "include",
            json!({"pattern": "needle", "include": "*.rs"}),
        ),
        ("glob", "pattern", json!({"pattern": "*.rs"})),
        ("aft_search", "pattern", json!({"pattern": "needle"})),
        (
            "aft_search",
            "query",
            json!({"query": "Find the window code"}),
        ),
        ("aft_outline", "single", json!({"target": "src/window.rs"})),
        (
            "aft_outline",
            "several",
            json!({"target": ["src/window.rs", "src/list.rs"]}),
        ),
        ("aft_zoom", "symbol", json!({})),
        (
            "code_search",
            "query",
            json!({"query": "needle", "repo": "owner/repo"}),
        ),
        (
            "web_search",
            "resumed",
            json!({"resume_id": "resume-example"}),
        ),
        ("web_search", "query", json!({"query": "Weather tomorrow"})),
        ("sidekick", "none", json!({})),
        ("sidekick", "one", json!({"tasks": [{}]})),
        (
            "sidekick",
            "two",
            json!({"title": "Compare reports", "tasks": [{}, {}]}),
        ),
        ("board", "read", json!({"verb": "show"})),
        ("board", "update none", json!({})),
        ("board", "update one", json!({"ops": [{}]})),
        ("board", "update two", json!({"ops": [{}, {}]})),
        ("ctx_reduce", "none", json!({})),
        ("ctx_reduce", "one", json!({"drop": "1"})),
        ("ctx_reduce", "many", json!({"drop": "1-3,5"})),
        ("ctx_search", "query", json!({"query": "Earlier decision"})),
        ("ctx_expand", "history", json!({})),
        (
            "room",
            "urgent",
            json!({"action": "post", "urgent": true, "text": "Finished"}),
        ),
        ("room_wait", "room", json!({"room_id": "room-1"})),
        ("codemode", "run", json!({"code": "return 1"})),
        ("codemode", "read on", json!({"run_id": "run-example"})),
        (
            "codemode",
            "described",
            json!({"description": "Read both pages"}),
        ),
        (
            "flow",
            "reminder",
            json!({"template": "remind-at", "params": {"at": "tomorrow"}}),
        ),
        ("flow", "other", json!({"action": "list"})),
        ("notify", "notice", json!({"title": "Finished"})),
        ("knowhow", "id", json!({"id": "skill-1"})),
        ("knowhow", "query", json!({"query": "Publish a report"})),
        ("peer_list", "all", json!({})),
        ("unknown_tool", "unknown", json!({"target": "something"})),
    ] {
        tool_case(out, tool, case, input, &person);
    }
}

fn cards(out: &mut String) {
    for (label, words) in [
        (
            "copy hint",
            words::copy_hint(alfonso_chat_facts::Language::English),
        ),
        (
            "approval closed",
            words::approval_closed(alfonso_chat_facts::Language::English),
        ),
        (
            "ask unavailable",
            words::ask_unavailable(alfonso_chat_facts::Language::English),
        ),
    ] {
        line(out, label, words);
    }
    for mark in [
        Mark::Message,
        Mark::Rooms,
        Mark::Worker,
        Mark::WorkerAsks,
        Mark::Sidekick,
        Mark::Approval,
        Mark::Flow,
        Mark::Ask,
        Mark::Command,
        Mark::Notice,
    ] {
        line(
            out,
            format_args!("mark/{mark:?}"),
            mark.name(alfonso_chat_facts::Language::English),
        );
        for (how, delivery) in [
            ("none", None),
            ("woken", Some(Delivery::Woken("12:03".into()))),
            ("arrived", Some(Delivery::Arrived("12:03".into()))),
            ("result", Some(Delivery::WithResult("12:03".into()))),
        ] {
            for item in ["", "12:03", "12:00"] {
                for single in [false, true] {
                    let same_minute = delivery.is_some() && item == "12:03";
                    if let Some(text) = words::time_hint(
                        mark,
                        item,
                        delivery.as_ref(),
                        single,
                        same_minute,
                        alfonso_chat_facts::Language::English,
                    ) {
                        line(
                            out,
                            format_args!("hint/{mark:?}/{how}/{item}/{single}"),
                            text,
                        );
                    }
                }
            }
        }
    }
    for span in [
        0, 980, 1_000, 3_173, 10_000, 59_999, 60_000, 119_999, 3_600_000, 5_123_456,
    ] {
        line(
            out,
            format_args!("lasted/{span}"),
            fold::lasted(span, alfonso_chat_facts::Language::English),
        );
    }
}

fn command_records(out: &mut String) {
    for (status, exit) in [
        ("running", None),
        ("killed", None),
        ("timed_out", None),
        ("failed", None),
        ("done", None),
        ("done", Some(0)),
        ("failed", Some(7)),
    ] {
        for duration in [None, Some(4_000)] {
            for matched in [false, true] {
                let record = NoticeRecord {
                    sender: "aft".into(),
                    view: "nv1:aft:bash_watch:1".into(),
                    key: None,
                    data: json!({
                        "task_id": "task-example", "status": status, "exit_code": exit,
                        "elapsed_ms": duration, "duration_ms": duration, "command": "cargo build",
                        "watch_reason": if matched { "pattern_match" } else { "" },
                        "output_cut": true,
                    }),
                };
                let command =
                    words::Command::from_record(&record, alfonso_chat_facts::Language::English)
                        .unwrap();
                line(
                    out,
                    format_args!("command/{status}/{exit:?}/{duration:?}/{matched}"),
                    &command.standing,
                );
                line(
                    out,
                    "command cut note",
                    command
                        .cut_note(alfonso_chat_facts::Language::English)
                        .unwrap(),
                );
            }
        }
    }
    for (why, failed) in [
        (None, false),
        (None, true),
        (Some("cancelled"), false),
        (Some("denied"), false),
        (Some("not_executed"), false),
        (Some(""), false),
        (Some("other_failure"), false),
    ] {
        if let Some(Trailing::Text(note)) =
            rows::ending::ended_note(why, failed, alfonso_chat_facts::Language::English)
        {
            line(out, format_args!("call end/{why:?}/{failed}"), note.text);
        }
    }
    for others in [0, 1, 2] {
        let words = words::Words {
            others,
            excerpt: true,
            ..Default::default()
        };
        line(
            out,
            "notice cut note",
            words
                .cut_note(alfonso_chat_facts::Language::English)
                .unwrap(),
        );
        if let Some(note) = words.others_note(alfonso_chat_facts::Language::English) {
            line(out, format_args!("notice others/{others}"), note);
        }
    }
    line(
        out,
        "notice woke",
        words::woke_line("Sam", "12:04", alfonso_chat_facts::Language::English),
    );
}

#[test]
fn english_texts() {
    let mut out = String::new();
    actions(&mut out);
    tools(&mut out);
    cards(&mut out);
    command_records(&mut out);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/texts/english.txt");
    if std::env::var_os("UPDATE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &out).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), out);
}
