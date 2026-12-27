//! Each rule by name.

use super::*;
use crate::list::making::tests::recorded::recorded;
use crate::transcript::{HostFrame, ReplyMethod, Role};

fn place(at: u32) -> Option<String> {
    Some(format!("{at:010}.00000"))
}

fn calls(places: std::ops::Range<u32>) -> Vec<Entry> {
    let one = |at| call(&format!("e{at}"), at, "read", json!({"filePath": "/a.rs"}));
    places.map(one).collect()
}

fn names(places: impl IntoIterator<Item = u32>) -> Vec<String> {
    places.into_iter().map(|at| format!("e{at}")).collect()
}

#[test]
fn it_covers_one_stretch_and_says_whether_the_chat_goes_on() {
    let mut reader = Reader::new();
    let edges = |reader: &Reader| (reader.messages.above(), reader.messages.below());
    assert_eq!(edges(&reader), (Edge::Unknown, Edge::Unknown));
    reader.opens(place(20).as_deref(), calls(20..30));
    reader.reads(Stretch::new(place(5), place(10)), calls(5..10));
    reader.looks();
    assert_eq!(reader.names(), names(20..30));
    assert_eq!(edges(&reader), (Edge::More, Edge::Whole));

    reader.around = Some("e7".into());
    assert!(reader.looks());
    assert_eq!(reader.names(), names(5..10));
    assert_eq!(edges(&reader), (Edge::More, Edge::More));
    assert_eq!(reader.messages.call("e25"), None);

    // Who went to an entry stays there when it is taken back.
    assert!(reader.told(vec![withdrawn("e7")]));
    assert_eq!(reader.names(), names([5, 6, 8, 9]));

    reader.reads(Stretch::new(None, place(20)), calls(1..20));
    reader.around = None;
    assert!(reader.looks());
    assert_eq!(reader.names(), names((1..7).chain(8..30)));
    assert_eq!(edges(&reader), (Edge::Whole, Edge::Whole));
}

/// The end of the chat can be let go, and then there is nothing to tell of it.
#[test]
fn it_tells_nothing_of_a_stretch_that_isnt_held() {
    let mut reader = Reader::of(calls(1..4));
    reader.lets_go(&Stretch::new(place(2), None));
    assert!(reader.looks());
    assert!(reader.messages.all().is_empty());
    assert_eq!(reader.messages.above(), Edge::Unknown);
    assert_eq!(reader.messages.neighbours("e1"), Neighbours::default());
}

#[test]
fn a_step_that_has_just_begun_is_a_message_like_any_other() {
    let (_, chat) = recorded().find(|(name, _)| *name == "pi").unwrap();
    let mut reader = Reader::new();
    assert_eq!(reader.held.opened(&chat.opened), Taken::Done);
    let live = "live-35c6718e-6cd3-493d-a916-c9e645d33fa5";
    let entries = (format!("{live}#1"), format!("{live}#2"));
    let mut seen = Vec::new();
    for notice in &chat.notices {
        assert_eq!(reader.held.noticed(notice), Taken::Done);
        reader.revision += 1;
        reader.looks();
        let Some(step) = reader.messages.all().get(1) else {
            continue;
        };
        let part = reader.messages.stored_part(&entries.0);
        assert_eq!(part, step.ordinal.map(|_| 1), "known once it is stored");
        assert_eq!(reader.messages.all().len(), 2, "never under two names");
        assert_eq!(
            (&step.role, &step.parts[0]),
            (&Role::Assistant, &text("Ordered reply"))
        );
        seen.push((step.message_id.clone(), step.ordinal, step.parts.len()));
        let made_of = reader.messages.entries_of(&step.message_id).unwrap();
        let last = [&entries.0, &entries.1][step.parts.len() - 1];
        assert_eq!(made_of, (&*entries.0, &**last));
    }
    // The runner names the message when it is stored.
    let live = |parts| (live.to_owned(), None, parts);
    let stored = ("0810dc5a".to_owned(), Some(3), 2);
    assert_eq!(seen, [live(1), live(2), live(2), stored]);
    assert_eq!(reader.messages.entries_of(&live(1).0), None);
    let call = reader.messages.call(&entries.1).unwrap();
    assert_eq!((&*call.message.message_id, call.runs), ("0810dc5a", false));
}

#[test]
fn a_call_is_named_by_its_entry() {
    let step = |blocks: &[&str]| -> Vec<Entry> {
        let one = |(at, name): (u32, &&str)| {
            let id = format!("m1#c{name}");
            let mut call = call(&id, at, name, json!({}));
            call.content
                .insert("callKey".into(), format!("key-{name}").into());
            block(call, "m1", &at.to_string())
        };
        (1..).zip(blocks).map(one).collect()
    };
    let mut reader = Reader::of(step(&["a", "b", "c", "d", "e"]));
    let messages = &reader.messages;
    let tool = |messages: &Messages, entry: &str| match messages.call(entry)?.part {
        Part::Tool { tool, .. } => Some(tool.clone()),
        other => panic!("{other:?}"),
    };
    assert_eq!(tool(messages, "m1#cc").as_deref(), Some("c"));
    assert_eq!(messages.by_key("key-c"), Some("m1#cc"));
    let calls: Vec<&str> = messages.calls().map(|call| call.entry).collect();
    assert_eq!(calls, ["m1#ca", "m1#cb", "m1#cc", "m1#cd", "m1#ce"]);
    let third = messages.neighbours("m1#cc");
    assert_eq!((third.number, third.total), (3, 5));
    assert_eq!((third.before, third.after), (Some("m1#cb"), Some("m1#cd")));
    assert_eq!(third.near, ["m1#cb", "m1#cd", "m1#ca", "m1#ce"]);
    let first = messages.neighbours("m1#ca");
    assert_eq!((first.number, first.before), (1, None));
    assert_eq!(first.near, ["m1#cb", "m1#cc"]);

    // The step is written again, and its first calls are none any more.
    reader.told(vec![withdrawn("m1#ca"), withdrawn("m1#cb")]);
    let messages = &reader.messages;
    assert_eq!(tool(messages, "m1#cc").as_deref(), Some("c"));
    assert_eq!(messages.call("m1#ca"), None);
    assert!(!messages.has("m1#ca") && messages.has("m1#cc"));
    assert_eq!(messages.by_key("key-a"), None);
    assert_eq!(messages.neighbours("m1#cc").near, ["m1#cd", "m1#ce"]);
    let gone = messages.neighbours("m1#ca");
    assert_eq!((gone.number, gone.total, gone.near.len()), (0, 3, 0));

    // A key that two calls have names neither.
    let mut twin = call("m2#cx", 9, "x", json!({}));
    twin.content.insert("callKey".into(), "key-d".into());
    reader.told(vec![twin]);
    assert_eq!(reader.messages.by_key("key-d"), None);
    assert_eq!(reader.messages.by_key("key-e"), Some("m1#ce"));
}

#[test]
fn a_call_says_whether_it_runs() {
    let states = [
        (State::Writing, true),
        (State::Running, true),
        (State::Settled, false),
        (State::Failed, false),
        (State::Unanswered, false),
        (State::Other, false),
    ];
    let mut reader = Reader::of(Vec::new());
    for (state, runs) in states {
        let input = json!({"filePath": "/a.rs"});
        reader.told(vec![in_state(call("a", 1, "read", input), state)]);
        let call = reader.messages.call("a").unwrap();
        assert_eq!(call.runs, runs, "{state:?}");
        let Part::Tool {
            arguments,
            is_error,
            unanswered,
            ..
        } = call.part
        else {
            panic!("a call");
        };
        assert_eq!(*is_error, (state == State::Failed).then_some(true));
        assert_eq!(unanswered.is_some(), state == State::Unanswered);
        // The list has only the input so far, and it is all there is.
        assert_eq!(arguments.as_deref(), Some(r#"{"filePath":"/a.rs"}"#));
    }
    // No other entry is a call.
    let text = reply("t", 2, "Words");
    reader.told(vec![text]);
    assert_eq!(reader.messages.call("t"), None);
    assert_eq!(reader.messages.call("nobody"), None);
}

#[test]
fn what_is_no_stored_message_is_left_out() {
    let plain = fixture!("chat-list-draft-6/plain-text.json");
    let plain: Answer = serde_json::from_str(plain).unwrap();
    let mut reader = Reader::of(plain.entries);
    assert_eq!(reader.names(), ["m1", "m2", "m4", "m5", "m6", "m8"]);
    let with_a_notice = reader.one("m2");
    assert_eq!(with_a_notice.parts.len(), 2, "its words and its call");
    assert_eq!(with_a_notice.marks, Default::default());
    let made_of = reader.messages.entries_of("m2");
    assert_eq!(made_of, Some(("m2#k0", "m2#ccall_run")));

    let unsent = [State::Waiting, State::Unknown, State::Refused, State::Other];
    let unsent = unsent.map(|state| in_state(waiting(&format!("{state:?}"), "Hurry"), state));
    assert!(!reader.told(unsent.into()));
    // The Fonso took one, and it has no stored name yet.
    let mut taken = person("Waiting", 9, "Hurry");
    taken.message = None;
    assert!(reader.told(vec![taken]));
    let taken = reader.one("Waiting");
    assert_eq!(taken.client_message_id.as_deref(), Some("Waiting"));
    assert_eq!((taken.ordinal, &*taken.parts), (None, &[text("Hurry")][..]));
}

#[test]
fn what_cant_be_shown_keeps_its_place() {
    let newer = json!({"log": "log", "asOf": 1, "entries": [
        {"id": "m1", "kind": "hologram", "message": "m1", "place": "1", "rev": 1},
        {"id": "m2#1", "kind": "hologram", "message": "m2", "part": "1", "place": "2", "rev": 1},
        {"id": "m3", "kind": "say", "place": 3, "rev": 1},
    ]});
    let newer: Answer = serde_json::from_value(newer).unwrap();
    let mut entries = newer.entries;
    entries[2].place = "3".into();
    let damaged = entry("m2#2", Kind::Unreadable, 0, json!({}));
    entries.push(block(damaged, "m2", "2"));
    entries[3].place = "2.2".into();
    let mut whole = entry("m4", Kind::Unreadable, 0, json!({"unreadable": true}));
    whole.place = "4".into();
    entries.push(whole);
    let reader = Reader::of(entries);
    assert_eq!(reader.names(), ["m1", "m2", "m3", "m4"]);
    // The shared crate reads every kind it doesn't know as this one.
    let other = Part::Other("other".into());
    let unknown = Role::Other("unknown".into());
    let is = |name: &str| {
        (
            reader.one(name).role.clone(),
            reader.one(name).parts.clone(),
        )
    };
    assert_eq!(is("m1"), (unknown.clone(), vec![other.clone()]));
    let both = vec![other.clone(), Part::Unreadable];
    assert_eq!(is("m2"), (Role::Assistant, both));
    assert_eq!(is("m3"), (unknown.clone(), vec![other]));
    assert_eq!(is("m4"), (unknown, vec![Part::Unreadable]));
}

#[test]
fn a_text_held_only_in_part_says_so() {
    let long = |text: &str| {
        let mut long = reply("a", 1, text);
        long.content.insert("length".into(), 10.into());
        long
    };
    let mut reader = Reader::of(vec![long("The f"), reply("b", 2, "All of it")]);
    assert_eq!(reader.messages.whole("a"), Some(10));
    assert_eq!(reader.messages.whole("b"), None);
    assert_eq!(reader.messages.whole("nobody"), None);
    reader.told(vec![long("The f\u{fc}rst")]);
    assert_eq!(reader.messages.whole("a"), None, "it is all there");
}

/// A chat draws nothing for either, but a run's page and a log of steps do.
#[test]
fn instructions_and_a_closing_step_are_told() {
    let mut told = entry("m1", Kind::Instructions, 1, json!({"text": "Be brief."}));
    told.content.insert("length".into(), 5_000.into());
    let step = json!({"partIndex": 1, "step": {"completedAtMs": 9, "replyMethod": "say"}});
    let closes = block(entry("m2#1", Kind::Closing, 2, step), "m2", "1");
    let reader = Reader::of(vec![told, closes, reply("m3", 3, "Words")]);
    assert_eq!(reader.names(), ["m1", "m2", "m3"]);
    let system = reader.one("m1");
    assert_eq!(system.role, Role::Other("system".into()));
    assert_eq!(system.parts, [text("Be brief.")]);
    assert_eq!(system.client_message_id, None);
    assert_eq!(reader.messages.whole("m1"), Some(5_000));
    let closed = reader.one("m2");
    assert_eq!(closed.role, Role::Assistant);
    assert_eq!(closed.reply_method, ReplyMethod::Say);
    assert_eq!(closed.parts, [Part::ClosingOnly]);
    assert_eq!(reader.messages.stored_part("m2#1"), Some(1));
    assert_eq!(reader.messages.call("m2#1"), None);
}

/// Here the list has an entry for each of the messages, and all of them say that
/// they are the one part of the stored message.
#[test]
fn a_recorded_message_with_several_in_it_has_a_part_for_each() {
    let several = fixture!("chat-list-draft-6/several-in-one.json");
    let several: Answer = serde_json::from_str(several).unwrap();
    let reader = Reader::of(several.entries);
    assert_eq!(reader.names(), ["m1", "m2"]);
    let notice = Part::Injected {
        text: "The build finished.".into(),
        host_code: None,
    };
    let one = reader.one("m1");
    let each = [text("First thing."), text("Second thing."), notice];
    assert_eq!(one.parts, each);
    assert_eq!(one.marks, Default::default(), "no one sender for all of it");
    for entry in ["c-first", "c-second", "m1#s2"] {
        assert_eq!(reader.messages.stored_part(entry), Some(0), "{entry}");
    }
    let made_of = reader.messages.entries_of("m1");
    assert_eq!(made_of, Some(("c-first", "m1#s2")));
}

/// Claude Code stores what the person sent while it worked in one message,
/// and each of those is an entry.
#[test]
fn messages_that_a_host_stored_in_one_are_one_message() {
    let sent = |id: &str, at: u32, key: &str, words: &str| {
        let frames = json!([{"partKey": "1", "code": "claude_code_mid_turn"},
            {"partKey": "4", "code": "claude_code_mid_turn"}]);
        let parts = json!([{"type": "text", "text": words, "partKey": key}]);
        let content = json!({"text": words, "parts": parts, "hostFrames": frames});
        let mut sent = entry(id, Kind::Person, at, content);
        sent.message = Some("m1".into());
        sent
    };
    let mut reader = Reader::of(vec![
        sent("m1#k1", 1, "1", "First"),
        sent("c-2", 2, "4", "Second"),
    ]);
    let frame = |part| HostFrame {
        part,
        code: "claude_code_mid_turn".into(),
    };
    let one = reader.one("m1");
    assert_eq!(one.parts, [text("First"), text("Second")]);
    assert_eq!(one.host_frames, [frame(0), frame(1)]);
    // The first was typed in the terminal.
    assert_eq!(one.client_message_id.as_deref(), Some("c-2"));

    // The stretch begins between the two.
    reader.lets_go(&Stretch::new(None, place(2)));
    reader.looks();
    let one = reader.one("m1");
    assert_eq!(
        (&*one.parts, &*one.host_frames),
        (&[text("Second")][..], &[frame(0)][..])
    );
}

#[test]
fn a_modules_words_in_one_message_with_the_persons_arent_theirs() {
    let mut own = person("m1#s0", 1, "Mine");
    own.message = Some("m1".into());
    let parts = json!([{"type": "text", "text": "Flow run finished."}]);
    let content = json!({"text": "Flow run finished.", "parts": parts,
        "sentBy": {"module": "basal"}});
    let mut other = entry("m1#s1", Kind::Arrival, 2, content);
    other.message = Some("m1".into());
    let reader = Reader::of(vec![own, other.clone()]);
    let both = reader.one("m1");
    let injected = Part::Injected {
        text: "Flow run finished.".into(),
        host_code: None,
    };
    assert_eq!(both.parts, [text("Mine"), injected]);
    assert_eq!(both.marks, Default::default());
    // By itself, its mark says whose it is, as on a stored message.
    let reader = Reader::of(vec![other]);
    let alone = reader.one("m1");
    assert_eq!(alone.parts, [text("Flow run finished.")]);
    assert_eq!(alone.marks.sent_by.as_ref().unwrap().module, "basal");
}

/// Some runners store the result of a call in another message, for which a chat
/// has no entry. In the recording one such message has the results of four calls.
/// It isn't among the messages, and neither is a step that isn't stored yet.
#[test]
fn only_messages_with_something_of_their_own_are_named_as_stored() {
    let every = fixture!("chat-list-draft-6/every-kind.json");
    let every: Answer = serde_json::from_str(every).unwrap();
    let mut entries = every.entries;
    let results = |entry: &&Entry| entry.content.get("resultMessage") == Some(&json!("m7"));
    assert_eq!(entries.iter().filter(results).count(), 4);
    entries.push(call("m99", 99, "read", json!({"path": "a"})));
    let reader = Reader::of(entries);
    let stored: Vec<&str> = reader
        .messages
        .stored()
        .iter()
        .map(String::as_str)
        .collect();
    let at = stored.iter().position(|name| *name == "m6").unwrap();
    assert_eq!(stored[at..=at + 1], ["m6", "m8"]);
    assert!(reader.messages.message("m99").is_some());
    assert!(!stored.contains(&"m99"), "it has no number yet");
}

/// The notice of a message to the person names the call it was sent with.
#[test]
fn a_key_finds_what_was_said() {
    let mut said = say("m1#cs", 1, "Done.", None);
    said.content.insert("callKey".into(), "key-s".into());
    let reader = Reader::of(vec![said]);
    assert_eq!(reader.messages.by_key("key-s"), Some("m1#cs"));
    assert_eq!(reader.messages.call("m1#cs"), None);
    assert_eq!(reader.messages.neighbours("m1#cs").total, 0);
}

/// A mark or a fact this version can't read hides nothing else.
#[test]
fn a_member_that_cant_be_read_is_as_good_as_none() {
    let content = json!({"text": "Hi", "speaksFor": 3, "notice": {"sender": "aft"}});
    let step = json!({"replyMethod": "say", "error": 4, "modelFallback": "no"});
    let mut said = say("m2", 2, "Done.", None);
    said.content.insert("step".into(), step);
    let reader = Reader::of(vec![entry("m1", Kind::Arrival, 1, content), said]);
    let marks = &reader.one("m1").marks;
    assert_eq!(marks.speaks_for, None);
    assert_eq!(marks.notice.as_ref().unwrap().sender, "aft");
    let said = reader.one("m2");
    assert_eq!((said.reply_method, &said.error), (ReplyMethod::Say, &None));
    assert!(matches!(&said.parts[0], Part::Message(said) if said.text == "Done."));
}

/// No model gets them, so the chat has no such message.
#[test]
fn words_that_it_was_stopped_at_are_in_no_message() {
    let words = |state| {
        in_state(
            entry("m#0", Kind::Passage, 2, json!({"text": "Half of"})),
            state,
        )
    };
    let mut reader = Reader::of(vec![person("p", 1, "Go"), words(State::Writing)]);
    assert_eq!(reader.names(), ["p", "m"]);
    assert!(reader.told(vec![words(State::Stopped)]));
    assert_eq!(reader.names(), ["p"]);
}

/// Whoever shows a call that waits for a command finds what it is called.
#[test]
fn a_command_in_the_background_is_found_by_its_task() {
    let wait = call("m#1", 2, "bash_watch", json!({"taskId": "bash-2f9"}));
    let mut reader = Reader::of(vec![wait]);
    let asks = r#"{"taskId":"bash-2f9"}"#;
    assert_eq!(reader.messages.command_of("bash_watch", asks), None);
    let begun = in_background("a#1", 1, "bash-2f9", "Running the tests");
    assert!(reader.told(vec![begun]));
    let messages = &reader.messages;
    assert_eq!(
        messages.command_of("mcp__aft__bash_kill", asks),
        Some("Running the tests")
    );
    assert_eq!(messages.command_of("read", asks), None);
    let other = r#"{"taskId":"bash-7c1"}"#;
    assert_eq!(messages.command_of("bash_watch", other), None);
}
