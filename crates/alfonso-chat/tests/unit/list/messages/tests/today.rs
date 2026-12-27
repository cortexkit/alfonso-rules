//! The messages of a chat from its list and from the reader of stored messages,
//! which served the same chats before there was a list.

use super::*;
use crate::list::making::tests::recorded::recorded;
use crate::transcript::{ReplyMethod, Role, page_messages};

/// The recorded chats that were served in both forms. The one of Antigravity
/// isn't among them: its page is of another chat with the same first words.
pub(super) const PAGES: [(&str, &str); 8] = [
    (
        "anthropic",
        fixture!("phone-reader-ordered-v9/anthropic-page.json"),
    ),
    (
        "claude-code",
        fixture!("phone-reader-ordered-v9/claude-code-page.json"),
    ),
    (
        "gemini",
        fixture!("phone-reader-ordered-v9/gemini-page.json"),
    ),
    (
        "openai-chat",
        fixture!("phone-reader-ordered-v9/openai-chat-unordered-page.json"),
    ),
    (
        "openai-responses",
        fixture!("phone-reader-ordered-v9/openai-responses-page.json"),
    ),
    (
        "openai-responses-no-summary",
        fixture!("phone-reader-ordered-v9/openai-responses-no-summary-page.json"),
    ),
    (
        "opencode2",
        fixture!("phone-reader-ordered-v9/opencode2-page.json"),
    ),
    ("pi", fixture!("phone-reader-ordered-v9/pi-page.json")),
];

/// A stored message without what the list leaves out of one.
pub(super) fn as_the_list_has_it(mut stored: Message) -> Message {
    // An entry stands where its order puts it, and doesn't name that. Only
    // the way from a live reply to its stored copy ever read the numbers.
    stored.orders.clear();
    // A text without words is nothing to see, so it has no entry.
    let is_blank = |part: &Part| matches!(part, Part::Text(text) if text.trim().is_empty());
    if stored.role == Role::Assistant {
        stored.parts.retain(|part| !is_blank(part));
    }
    stored
}

#[test]
fn a_recorded_chat_has_the_messages_the_reader_of_stored_ones_gives() {
    for (name, stored) in PAGES {
        let (_, chat) = recorded().find(|(chat, _)| *chat == name).unwrap();
        let stored = page_messages(stored.as_bytes());
        let mut stored: Vec<Message> = stored.into_iter().map(as_the_list_has_it).collect();
        let mut reader = Reader::of(chat.screen);
        for (message, own) in stored.iter_mut().zip(&mut reader.messages.all) {
            differs_by_its_recording(name, message, own);
        }
        same(name, reader.messages.all(), &stored);
    }
}

/// The stored message can have a part above that no entry stands for, and it
/// counts. So a page of stored messages is asked for the part with this number.
#[test]
fn an_entry_says_which_part_of_the_stored_message_it_is() {
    let (mut same, mut elsewhere) = (0, 0);
    for (name, stored) in PAGES {
        let (_, chat) = recorded().find(|(chat, _)| *chat == name).unwrap();
        let entries: Vec<String> = chat.screen.iter().map(|one| one.id.clone()).collect();
        let stored: Value = serde_json::from_str(stored).unwrap();
        let stored = &stored["result"]["messages"];
        let reader = Reader::of(chat.screen);
        let messages = &reader.messages;
        for entry in entries {
            let (at, index) = messages.finds.entries[&entry];
            let here = messages.made[at].of[index].part;
            let there = messages.stored_part(&entry).expect("it is stored");
            let mut parts = stored[at]["parts"].as_array().unwrap().iter();
            let part = parts.find(|part| part["partIndex"] == there);
            let part = part.expect("the page has a part of this number");
            match &messages.all()[at].parts[here] {
                Part::Text(text) | Part::Reasoning { text, .. } => {
                    assert_eq!(part["text"], **text, "{name}, {entry}");
                }
                Part::Tool { call_id, .. } => {
                    let id = call_id.as_deref().expect("a call has an id");
                    assert_eq!(part["callId"], *id, "{name}, {entry}");
                }
                other => panic!("{other:?}"),
            }
            match here == there {
                true => same += 1,
                false => elsewhere += 1,
            }
        }
    }
    assert!(same > 10 && elsewhere >= 8, "{same} {elsewhere}");
}

/// The two forms were recorded on different days from the same words, and
/// here that shows. Each of these is held to be so, so that none hides
/// another difference.
fn differs_by_its_recording(name: &str, page: &mut Message, list: &mut Message) {
    // The page's chat belongs to a test module, which sent the words. The list was
    // played without it.
    if let Some(sent) = page.marks.sent_by.take() {
        assert_eq!(sent.module, "conformance-owner");
        assert_eq!((&page.role, &list.marks.sent_by), (&Role::User, &None));
    }
    for (stored, own) in page.parts.iter_mut().zip(&mut list.parts) {
        let (
            Part::Tool {
                input,
                output_bytes,
                ..
            },
            Part::Tool {
                input: own_input,
                output_bytes: own_bytes,
                ..
            },
        ) = (stored, own)
        else {
            continue;
        };
        // The page was read before the call had ended.
        if output_bytes.is_none() && own_bytes.is_some() {
            let harnesses = ["claude-code", "opencode2", "pi"];
            assert!(!harnesses.contains(&name), "{name} has both");
            (*input, *output_bytes) = (own_input.clone(), *own_bytes);
        }
    }
}

/// The messages of `every-kind.json` as the reader of stored messages serves
/// each of their kinds. The facts are those of the list. The form is that of
/// recorded pages, which are in these folders of `fixtures/`:
///
/// - words, a voice call and a module's message: `phone-reader-simple-hand-off-v8`
/// - a notice: `phone-reader-wake-ask-answer-v1`
/// - a note of the host program: `phone-reader-host-notes-v3`
/// - a picture: `phone-reader-files-v2`
/// - a message through `say`: `phone-reader-say-v4`
/// - a step without a reply: `phone-reader-runner-entry-v1`
/// - a reply of another model: `phone-reader-fallback-reason-v2`
/// - a message that can't be read: `phone-reader-send-awaits-v2`
/// - what a run was told: `phone-reader-host-frames-v4`
pub(super) fn every_kind() -> Vec<Value> {
    let given = |at: u32, parts: Value| {
        json!({"messageId": format!("m{at}"), "ordinal": at, "createdAtMs": at * 1_000,
            "role": "user", "network": "unknown", "blockSummaries": [], "parts": parts})
    };
    let step = |at: u32, parts: Value| {
        let mut step = given(at, parts);
        step["role"] = "assistant".into();
        step["replyMethod"] = "say".into();
        step["completedAtMs"] = (at * 1_000).into();
        step
    };
    let with = |mut message: Value, member: &str, value: Value| {
        message[member] = value;
        message
    };
    let words = |kind: &str, at: u32, text: &str| json!({"type": kind, "partIndex": at, "partKey": at.to_string(), "text": text});
    let inbox = "<system-reminder>\nInbox: 1 notice.\n</system-reminder>";
    let notice = json!({"sender": "prefrontal", "deliveredAs": "idle_start"});
    let photo = json!({"type": "file", "partIndex": 1, "partKey": "1", "mime": "image/png",
        "byteCount": 3592, "width": 640, "height": 160, "sha256": "ab".repeat(32)});
    let mut stopped = words("injected", 0, "[Request interrupted by user]");
    stopped["host"] = true.into();
    stopped["hostCode"] = "interrupted".into();
    let mut said = words("message", 2, "The banner is too wide for a phone.");
    said["callId"] = "call_say".into();
    said["callKey"] = "ck_say".into();
    said["level"] = "chat".into();
    let asks =
        r#"{"options":["Make it narrower","Leave it"],"question":"Make the banner narrower?"}"#;
    let tool = |at: u32, tool: &str, name: &str, arguments: &str, pin: char| {
        let input: Value = serde_json::from_str(arguments).unwrap();
        let hash = pin.to_string().repeat(64);
        json!({"type": "tool", "partIndex": at, "partKey": at.to_string(), "tool": tool,
            "callId": format!("call_{name}"), "callKey": format!("ck_{name}"),
            "arguments": arguments, "argumentsTruncated": false, "input": input,
            "inputTruncatedFields": [], "schemaPin": format!("tp1:{tool}:{hash}:1"),
            "startedAtMs": 6_100})
    };
    let mut ask = tool(3, "ask", "ask", asks, 'a');
    ask["finishedAtMs"] = 6_300.into();
    ask["outputBytes"] = 28.into();
    let mut fails = tool(4, "bash", "fail", r#"{"command":"false"}"#, 'b');
    fails["finishedAtMs"] = 6_400.into();
    fails["outputBytes"] = 6.into();
    fails["isError"] = true.into();
    let writes = r#"{"message":"Thanks, that works.","reply_to_pmid":"pm_1111111111111111"}"#;
    let mut peer = tool(5, "peer_send", "peer", writes, 'c');
    peer["finishedAtMs"] = 6_500.into();
    peer["outputBytes"] = 6.into();
    let rich = json!({"dialect": "1.0",
        "catalogDigest": "4e256f56bf6a6f69d85f0bd9a101fd53637784fd76f7e8c53447069fd1dd77f5"});
    let mut system = given(
        15,
        json!([words("text", 0, "Check the banner on a phone.")]),
    );
    system["role"] = "system".into();
    let call = "The person said on the call:\nIs the release ready to tag?\n\
        Answer with say, replying to this message.";
    let instead = json!({"requested": "claude-opus-5-5", "answered": "claude-opus-4-8",
        "by": "client", "category": "cyber", "cause": "refused_here"});
    let mut unreadable = given(12, json!([{"type": "unreadable"}]));
    unreadable["role"] = "unknown".into();
    unreadable["unreadable"] = true.into();
    let mut file = photo.clone();
    let named = ["type", "partKey"];
    if let Some(file) = file.as_object_mut() {
        file.retain(|name, _| !named.contains(&name.as_str()));
    }
    vec![
        given(1, json!([words("text", 0, "Is the page ready?")])),
        step(2, json!([words("text", 0, "Working on it.")])),
        with(
            given(3, json!([words("injected", 0, inbox)])),
            "notice",
            notice.clone(),
        ),
        with(
            with(
                given(4, json!([words("text", 0, "What is wrong here?"), photo])),
                "clientMessageId",
                "c-photo".into(),
            ),
            "files",
            json!([file]),
        ),
        given(5, json!([stopped])),
        with(
            step(
                6,
                json!([
                    words("reasoning", 0, "The banner is cut off."),
                    words("text", 1, "Checking the picture."),
                    said,
                    ask,
                    fails,
                    peer
                ]),
            ),
            "richUi",
            rich,
        ),
        with(
            given(8, json!([words("injected", 0, inbox)])),
            "notice",
            notice,
        ),
        with(
            with(
                given(9, json!([words("text", 0, call)])),
                "handOff",
                true.into(),
            ),
            "sentBy",
            json!({"module": "colliculus"}),
        ),
        with(
            step(10, json!([])),
            "runnerEntry",
            json!({"code": "host_stored_no_reply"}),
        ),
        with(
            step(11, json!([words("text", 0, "Answered by another model.")])),
            "modelFallback",
            instead,
        ),
        // The page has a text here in brackets that says it can't be read.
        unreadable,
        with(
            given(14, json!([words("text", 0, "Flow run finished.")])),
            "sentBy",
            json!({"module": "basal"}),
        ),
        system,
    ]
}

#[test]
fn a_message_of_every_kind_equals_what_stands_today() {
    let list = fixture!("chat-list-draft-6/every-kind.json");
    let list: Answer = serde_json::from_str(list).unwrap();
    let reader = Reader::of(list.entries);
    let body = json!({"result": {"messages": every_kind()}});
    let stored = page_messages(body.to_string().as_bytes());
    assert_eq!(stored.len(), 13, "each of them can be read");
    same("every kind", reader.messages.all(), &stored);
}

/// What no recorded chat has: the reasons of a failed reply, the display tags
/// it may use, a file in it and a message with what is sent along.
#[test]
fn a_reply_with_every_fact_equals_what_stands_today() {
    let error = json!({"name": "APIError", "message": "Overloaded", "statusCode": 529,
        "isRetryable": true});
    let rich = json!({"dialect": "ckrl1", "catalogDigest": "0ab1"});
    let media = json!([{"kind": "link", "url": "https://example.com", "title": "The page"}]);
    let to = json!({"messageId": "m1", "quote": "Is it", "verified": true});
    let file = json!({"mime": "video/mp4", "filename": "tour.mp4", "byteCount": 9,
        "sha256": "ab", "video": {"width": 640, "height": 360, "durationMs": 1_000}});
    let tool = json!({"tool": "web_search", "arguments": "{}", "argumentsTruncated": false,
        "callId": "c", "status": "completed", "providerExecuted": true,
        "unanswered": "interrupted"});
    let blocks = [
        ("text", Kind::Passage, json!({"text": "Look:"})),
        (
            "message",
            Kind::Say,
            json!({"text": "Here.", "replyTo": to, "media": media,
            "level": "info", "callId": "s", "callKey": "k"}),
        ),
        ("file", Kind::File, file),
        ("tool", Kind::Call, tool),
        ("unreadable", Kind::Unreadable, json!({})),
    ];
    let step = json!({"replyMethod": "text", "error": error, "completedAtMs": 9});
    let (mut entries, mut parts) = (Vec::new(), Vec::new());
    for (at, (kind, of, content)) in (0..).zip(blocks) {
        let mut part = content.clone();
        part["type"] = kind.into();
        part["partKey"] = at.to_string().into();
        parts.push(part);
        let mut own = block(
            entry(&format!("m2#{at}"), of, at, content),
            "m2",
            &at.to_string(),
        );
        own.content.insert("step".into(), step.clone());
        if of == Kind::Passage {
            own.content.insert("richUi".into(), rich.clone());
        }
        own.ordinal = Some(2);
        entries.push(own);
    }
    let stored = json!({"messageId": "m2", "role": "assistant", "ordinal": 2,
        "createdAtMs": entries[0].at_ms, "replyMethod": "text", "error": error,
        "richUi": rich, "parts": parts});
    let body = json!({"result": {"messages": [stored]}});
    let stored = page_messages(body.to_string().as_bytes());
    let one = &stored[0];
    assert!(one.error.is_some() && one.rich_ui.is_some());
    assert_eq!(one.reply_method, ReplyMethod::Text);
    let reader = Reader::of(entries);
    same("a reply", reader.messages.all(), &stored);
}
