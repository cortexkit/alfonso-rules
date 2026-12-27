//! Pages of stored messages told as lists by [`Sample`], held to what Chat
//! Views itself served of the same chats.

use super::today::{PAGES, as_the_list_has_it, every_kind};
use super::*;
use crate::list::making::tests::recorded::recorded;
use crate::list::sample::Sample;
use crate::transcript::page_messages;

/// The entries of a sample but for the one of how the chat stands.
fn told(sample: &Sample) -> Vec<Entry> {
    sample.assert_complete();
    let mut entries = sample.opening().entries;
    entries.retain(|entry| entry.kind != Kind::Chat);
    entries
}

/// Compares entries by everything a page can say. It names no turns, so what
/// counts is which entries have the same one. A version counts what happened,
/// and only its order is said by both.
#[track_caller]
fn same_entries(what: &str, mut own: Vec<Entry>, mut list: Vec<Entry>) {
    let turns = |entries: &[Entry]| -> Vec<bool> {
        let pairs = entries.windows(2);
        pairs.map(|pair| pair[0].turn == pair[1].turn).collect()
    };
    assert_eq!(turns(&own), turns(&list), "{what}: the turns");
    for entries in [&mut own, &mut list] {
        assert!(entries.is_sorted_by_key(|entry| entry.rev), "{what}");
        for entry in entries {
            assert!(entry.turn.is_some() && entry.rev > 0);
            (entry.turn, entry.rev) = (None, 0);
        }
    }
    same(what, &own, &list);
}

#[test]
fn a_page_gives_the_entries_that_chat_views_gave_of_the_same_chat() {
    for (name, stored) in PAGES {
        let mut stored: Value = serde_json::from_str(stored).unwrap();
        let bare = stored.get("result").is_none();
        let stored = if bare {
            &mut stored
        } else {
            &mut stored["result"]
        };
        for row in stored["messages"].as_array_mut().unwrap() {
            // The page's chat belongs to a test module, which sent the words.
            // The list was played without it, so there they are the person's.
            let sent = row.as_object_mut().unwrap().remove("sentBy");
            let of_a_test = json!({"module": "conformance-owner"});
            assert!(sent.is_none_or(|sent| sent == of_a_test), "{name}");
        }
        let (_, chat) = recorded().find(|(chat, _)| *chat == name).unwrap();
        let mut own = told(&Sample::checked(stored));
        for (own, list) in own.iter_mut().zip(&chat.screen) {
            // These lists are of `chat-list-played-draft-6`, which left out which
            // network a message came from. Those of `chat-list-draft-6` have it.
            assert!(!list.content.contains_key("network"));
            let network = own.content.remove("network");
            assert!(network.is_none_or(|network| network == "unknown"));
            if own.kind != Kind::Call {
                continue;
            }
            // Five of the pages were read before their call had ended.
            for member in ["input", "outputBytes"] {
                if let (None, Some(value)) = (own.content.get(member), list.content.get(member)) {
                    let harnesses = ["claude-code", "opencode2", "pi"];
                    assert!(!harnesses.contains(&name), "{name} has both");
                    own.content.insert(member.into(), value.clone());
                }
            }
        }
        same_entries(name, own, chat.screen);
    }
}

#[test]
fn a_page_told_as_a_list_gives_back_its_messages() {
    for (name, stored) in PAGES {
        let sample = Sample::checked(&serde_json::from_str(stored).unwrap());
        let stored = page_messages(stored.as_bytes());
        assert!(!stored.is_empty(), "{name}: expected recorded messages");
        let stored: Vec<Message> = stored.into_iter().map(as_the_list_has_it).collect();
        let reader = Reader::of(told(&sample));
        same(name, reader.messages.all(), &stored);
    }
}

/// The entries of a recorded list, but for the one of how the chat stands.
/// `results` of its calls have to say which message their result is in. That
/// is left out, as no page says it.
fn entries(list: &str, results: usize) -> Vec<Entry> {
    let list: Answer = serde_json::from_str(list).unwrap();
    let mut entries = list.entries;
    entries.retain(|entry| entry.kind != Kind::Chat);
    let named = entries.iter_mut();
    let named = named.filter_map(|entry| entry.content.remove("resultMessage"));
    assert_eq!(named.count(), results);
    entries
}

#[test]
fn every_kind_of_row_gives_its_entry() {
    let page = json!({"messages": every_kind(), "turnEnds": ["m3"]});
    let mut sample = Sample::checked(&page);
    // What the records of two messages and two calls say is read beside a page.
    let mut list = entries(fixture!("chat-list-draft-6/every-kind.json"), 4);
    let content = |id: &str, member: &str| {
        let entry = list.iter().find(|entry| entry.id == id).unwrap();
        entry.content[member].clone()
    };
    let call = |id: &str| json!({"record": content(id, "record"), "detail": content(id, "detail")});
    sample.knows(&json!({"result": {
        "messages": {"m8": content("m8", "wake")},
        "notices": {"m9": content("m9", "noticeRecord")},
        "calls": {"ck_ask": call("m6#ccall_ask"), "ck_peer": call("m6#ccall_peer")},
    }}));
    let mut own = told(&sample);
    // No page says when a message through `say` began.
    let said = |entry: &&mut Entry| entry.kind == Kind::Say;
    let said = list.iter_mut().find(said).unwrap();
    assert_eq!(said.content.remove("startedAtMs"), Some(json!(6_100)));
    // They are told again with their records, so under higher versions.
    own.iter_mut()
        .zip(1..)
        .for_each(|(entry, rev)| entry.rev = rev);
    same_entries("every kind", own, list);
}

/// The messages of `plain-text.json` as the reader of stored messages serves
/// them. The results of calls are rows of their own there, m3 and m7, of which
/// the list has nothing.
#[test]
fn a_fonso_without_say_and_a_notice_that_came_with_a_call() {
    let row = |at: u32, role: &str, parts: Value| {
        let mut row = json!({"messageId": format!("m{at}"), "ordinal": at, "role": role,
            "createdAtMs": at * 1_000, "network": "unknown", "parts": parts});
        if role == "assistant" {
            row["completedAtMs"] = (at * 1_000).into();
        }
        row
    };
    let text = |words: &str| json!({"type": "text", "partIndex": 0, "partKey": "0", "text": words});
    let speaks = |mut row: Value| {
        row["replyMethod"] = "text".into();
        row
    };
    let run = json!({"type": "tool", "partIndex": 1, "partKey": "1", "tool": "bash",
        "arguments": r#"{"command":"ls"}"#, "argumentsTruncated": false, "callId": "call_run",
        "callKey": "ck_run", "startedAtMs": 2_100, "finishedAtMs": 2_400, "outputBytes": 9,
        "input": {"command": "ls"}, "inputTruncatedFields": [],
        "schemaPin": format!("tp1:bash:{}:1", "b".repeat(64))});
    let read = json!({"type": "tool", "partIndex": 1, "partKey": "1", "tool": "read",
        "arguments": r#"{"path":"README.md"}"#, "argumentsTruncated": false,
        "callId": "call_read", "outputBytes": 7});
    let page = json!({"messages": [
        row(1, "user", json!([text("Which files are there?")])),
        row(2, "assistant", json!([text("Let me look."), run])),
        row(3, "tool", json!([text("README.md")])),
        row(4, "assistant", json!([text("Only README.md.")])),
        row(5, "user", json!([text("What does it say?")])),
        speaks(row(6, "assistant", json!([text("I'm reading it."), read]))),
        row(7, "tool", json!([text("# Notes")])),
        speaks(row(8, "assistant", json!([text("It has one section.")]))),
    ], "turnEnds": ["m4", "m8"], "turnSaid": {"m4": false}});
    let mut sample = Sample::checked(&page);
    let told_before = told(&sample);
    let came = sample.knows(&json!({"result": {"calls": {"ck_run": [{
        "sender": "aft", "sendId": "bash-1", "deliveredAs": "tool_result",
        "text": "The background command finished.",
    }]}}}));
    let names: Vec<&str> = came.entries.iter().map(|entry| &*entry.id).collect();
    assert_eq!(names, ["m2#ccall_run", "rode/aft/bash-1"]);
    assert_eq!(told_before.len() + 1, told(&sample).len());
    let mut own = told(&sample);
    own.iter_mut()
        .zip(1..)
        .for_each(|(entry, rev)| entry.rev = rev);
    let list = entries(fixture!("chat-list-draft-6/plain-text.json"), 2);
    same_entries("plain text", own, list);
}
