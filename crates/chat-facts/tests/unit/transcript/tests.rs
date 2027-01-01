//! What the app reads of a recorded message and of how a run ended.

use super::ending::*;
use super::*;

#[test]
#[should_panic(expected = "unreadable recorded messages: [\"broken:")]
fn a_malformed_row_among_readable_rows_fails_the_recording_test() {
    page_messages(
        br#"{"result":{"messages":[
        {"messageId":"first","role":"user","parts":[{"type":"text","text":"First."}]},
        {"messageId":"broken","role":false,"parts":[]},
        {"messageId":"last","role":"assistant","parts":[{"type":"text","text":"Last."}]}
    ]}}"#,
    );
}

#[test]
#[should_panic(expected = "a recorded run has lastRun")]
fn a_missing_last_run_fails_the_recording_test() {
    recorded_run(br#"{"result":{"messages":[]}}"#);
}

/// A recorded page, as far as these tests read it.
struct Page {
    messages: Vec<Message>,
    /// The rows that nobody could read, by their ids.
    unreadable: Vec<String>,
    last_run: Option<LastRun>,
}

fn page(body: &[u8]) -> Result<Page, serde_json::Error> {
    let mut page: Value = crate::decode(body)?;
    let rows = serde_json::from_value(page["messages"].take())?;
    let (messages, unreadable) = messages(rows);
    Ok(Page {
        messages,
        unreadable,
        last_run: serde_json::from_value(page["lastRun"].take())?,
    })
}

/// Occipital's `phone-reader-host-notes-v3`: OpenCode 2's three notes
/// asking the agent to go on read as their kinds, from the host part's
/// `hostCode`, never as the person's text or the host's own sentence.
#[test]
fn host_notes_read_by_their_code() {
    let page = page(fixture_bytes!(
        "phone-reader-host-notes-v3/01-page-host-notes.json"
    ))
    .unwrap();
    let parts: Vec<&Part> = page.messages.iter().flat_map(|m| &m.parts).collect();
    assert_eq!(
        parts,
        [
            &Part::HostNote(HostNote::ContinuedAfterInterruption),
            &Part::HostNote(HostNote::ContinuedAfterRestart),
            &Part::HostNote(HostNote::ContinuedAfterOutputLimit),
        ]
    );
    // Its text is an instruction to the model, which a person never reads.
    let reminder: Part = serde_json::from_value(serde_json::json!({
        "type": "injected", "host": true, "hostCode": "answer_check", "partIndex": 0, "partKey": "0",
        "text": "The user wrote to you in this turn and hasn't got an answer: only `say` reaches them."
    }))
    .unwrap();
    assert_eq!(reminder, Part::HostNote(HostNote::AnswerCheck));
    assert_eq!(
        HostNote::AnswerCheck.words(Language::English),
        "The Fonso hadn\u{2019}t answered you yet, so it was reminded."
    );
    // A code this app doesn't know, or a note not marked as the host's,
    // stays the injected text it was.
    let unknown: Part = serde_json::from_value(serde_json::json!({
        "type": "injected", "host": true, "hostCode": "something_new", "text": "Go on."
    }))
    .unwrap();
    assert_eq!(unknown.chat_notice_text(), Some("Go on."));
    let not_host: Part = serde_json::from_value(serde_json::json!({
        "type": "injected", "hostCode": "claude_code_mid_turn", "text": "Go on."
    }))
    .unwrap();
    assert_eq!(not_host.chat_notice_text(), Some("Go on."));
}

#[test]
fn runner_contract_host_frames_resolve_to_parts_on_full_and_simple_pages() {
    let bytes = fixture_bytes!("phone-reader-host-frames-v2/01-newest-page.json");
    let decoded = page(bytes).unwrap();
    let raw: Value = serde_json::from_slice(bytes).unwrap();
    let rows = raw["result"]["messages"].as_array().unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 13);
    // These are array positions: the wrappers share the words' wire part number.
    let parts: [&[usize]; 13] = [
        &[1],
        &[1],
        &[1],
        &[1],
        &[1],
        &[1],
        &[],
        &[1, 4],
        &[1],
        &[1],
        &[],
        &[1, 4],
        &[],
    ];
    for (index, ((row, wire), expected_parts)) in
        decoded.messages.iter().zip(rows).zip(parts).enumerate()
    {
        assert_eq!(row.ordinal, Some(index as u64 + 1));
        let expected: Vec<_> = expected_parts
            .iter()
            .map(|&part| HostFrame {
                part,
                code: "claude_code_mid_turn".into(),
            })
            .collect();
        assert_eq!(row.host_frames, expected, "{}", row.message_id);
        if index < 6 {
            let words = wire["text"].as_str().unwrap();
            assert_eq!(row.role, Role::User);
            assert_eq!(
                row.client_message_id,
                Some(format!("client-steer-{}", index + 1))
            );
            assert_eq!(
                row.parts,
                [
                    Part::Injected {
                        text: wire["parts"][0]["text"].as_str().unwrap().into(),
                        host_code: Some("claude_code_mid_turn".into()),
                    },
                    Part::Text(words.into()),
                    Part::Injected {
                        text: wire["parts"][2]["text"].as_str().unwrap().into(),
                        host_code: Some("claude_code_mid_turn".into()),
                    },
                ]
            );
        } else if index == 12 {
            let words = wire["text"].as_str().unwrap();
            assert_eq!(row.role, Role::Other("system".into()));
            assert_eq!(row.parts, [Part::Text(words.into())]);
            assert!(words.contains(rows[0]["text"].as_str().unwrap()));
        }
    }
    let two = &decoded.messages[7];
    assert_eq!(
        two.parts[two.host_frames[0].part],
        Part::Text("Try the blue dial. ".into())
    );
    assert_eq!(
        two.parts[two.host_frames[1].part],
        Part::Text("Leave the brass latch open.".into())
    );
    let wake = &decoded.messages[11];
    assert!(
        matches!(&wake.parts[wake.host_frames[0].part], Part::Injected { text, host_code: None }
        if text.contains("Inbox: 1 notice (1 wake)."))
    );
    assert_eq!(
        wake.parts[wake.host_frames[1].part],
        Part::Text("Leave the brass latch open.".into())
    );

    let simple = page(fixture_bytes!(
        "phone-reader-host-frames-v2/02-simple-page.json"
    ))
    .unwrap();
    assert!(simple.unreadable.is_empty());
    let wake = simple
        .messages
        .iter()
        .find(|row| row.ordinal == Some(12))
        .unwrap();
    assert_eq!(
        wake.host_frames,
        [HostFrame {
            part: 0,
            code: "claude_code_mid_turn".into()
        }]
    );
    assert_eq!(
        wake.parts,
        [Part::Text("Leave the brass latch open.".into())]
    );
}

#[test]
fn invalid_host_frames_leave_the_message_and_its_parts_intact() {
    for list in [
        serde_json::json!(null),
        serde_json::json!({"partKey":"1","code":"any_host"}),
        serde_json::json!([{"partKey":"1","code":"any_host"},{"partKey":"missing","code":"any_host"}]),
        serde_json::json!([{"partKey":"1","code":"any_host"},{"partKey":"1","code":"other_host"}]),
    ] {
        let row: Message = serde_json::from_value(serde_json::json!({
            "messageId":"sent", "role":"user", "hostFrames":list,
            "parts":[
                {"partKey":"1","type":"text","text":"First"},
                {"partKey":"2","type":"injected","text":"Second"}
            ]
        }))
        .unwrap();
        assert_eq!(row.message_id, "sent");
        assert!(row.host_frames.is_empty());
        assert_eq!(
            row.parts,
            [
                Part::Text("First".into()),
                Part::Injected {
                    text: "Second".into(),
                    host_code: None
                },
            ]
        );
    }
}

#[test]
fn claude_code_host_frames_are_not_chat_notices() {
    let decoded = page(fixture_bytes!(
        "phone-reader-host-frames-v2/01-newest-page.json"
    ))
    .unwrap();
    for row in &decoded.messages[..6] {
        assert!(matches!(row.parts[0], Part::Injected { .. }));
        assert!(matches!(row.parts[2], Part::Injected { .. }));
        assert_eq!(row.parts[0].chat_notice_text(), None);
        assert_eq!(row.parts[2].chat_notice_text(), None);
    }
}

#[test]
fn runner_contract_runner_entry_page_reads_every_row_and_part() {
    let decoded = page(fixture_bytes!(
        "phone-reader-runner-entry-v1/01-newest-page.json"
    ))
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 5);
    for (index, row) in decoded.messages.iter().enumerate() {
        assert_eq!(row.ordinal, Some(index as u64 + 1));
        assert_eq!(
            row.role,
            if index == 0 {
                Role::User
            } else {
                Role::Assistant
            }
        );
        assert_eq!(
            row.parts,
            match index {
                0 => vec![Part::Text("synthetic please".into())],
                1 => vec![Part::Text("No response requested.".into())],
                _ => vec![],
            }
        );
    }
    assert_eq!(
        decoded.messages[2].runner_entry,
        Some(RunnerEntry {
            code: RunnerEntryCode::HostStoredNoReply,
        }),
        "row 3 is an empty entry written by the runner"
    );
    assert_eq!(
        decoded.messages[3].runner_entry,
        Some(RunnerEntry {
            code: RunnerEntryCode::Other("a_later_code".into()),
        })
    );
    for index in [0, 1, 4] {
        assert_eq!(decoded.messages[index].runner_entry, None);
    }
}

#[test]
fn empty_step_words_distinguish_the_runner_from_the_model() {
    let decoded = page(fixture_bytes!(
        "phone-reader-runner-entry-v1/01-newest-page.json"
    ))
    .unwrap();
    let rows = &decoded.messages;
    assert_eq!(step_reply(rows, 0, false, crate::Language::English), None);
    assert_eq!(step_reply(rows, 1, false, crate::Language::English), None);
    assert_eq!(
        step_reply(rows, 2, false, crate::Language::English),
        Some(StepReply::RunnerWritten {
            summary: "No reply saved".into(),
            detail: "The host saved no reply for this step, so the runner wrote this empty entry."
                .into(),
        })
    );
    assert_eq!(
        step_reply(&rows[..4], 3, true, crate::Language::English),
        Some(StepReply::RunnerWritten {
            summary: "Written by the runner".into(),
            detail: "The runner wrote this empty entry. Its reason: a_later_code.".into(),
        }),
        "a marked entry is already final even at the end of a running turn"
    );
    assert_eq!(step_reply(rows, 4, true, crate::Language::English), None);
    assert_eq!(
        step_reply(rows, 4, false, crate::Language::English),
        Some(StepReply::Failed("Failed, no reply".into()))
    );
}

#[test]
fn runner_contract_fallback_reason_page_reads_every_row_and_part() {
    let decoded = page(fixture_bytes!(
        "phone-reader-fallback-reason-v2/01-newest-page.json"
    ))
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 4);
    for (index, (row, reason)) in decoded
        .messages
        .iter()
        .zip([
            Some(ModelFallbackReason {
                by: ModelFallbackBy::Client,
                category: Some("cyber".into()),
                cause: ModelFallbackCause::RefusedHere,
            }),
            Some(ModelFallbackReason {
                by: ModelFallbackBy::Provider,
                category: Some("cyber".into()),
                cause: ModelFallbackCause::Round,
            }),
            None,
            // A provider that names no refusal category: the reason
            // stands without one.
            Some(ModelFallbackReason {
                by: ModelFallbackBy::Provider,
                category: None,
                cause: ModelFallbackCause::RefusedHere,
            }),
        ])
        .enumerate()
    {
        let ordinal = index as u64 + 1;
        assert_eq!(row.ordinal, Some(ordinal));
        assert_eq!(row.role, Role::Assistant);
        assert_eq!(row.parts, [Part::Text(format!("Reply {ordinal}."))]);
        assert_eq!(
            row.model_fallback,
            Some(ModelFallback {
                requested: "claude-opus-5-5".into(),
                answered: "claude-opus-4-8".into(),
                reason,
            })
        );
    }
}

#[test]
fn null_runner_entry_and_fallback_read_as_absent() {
    let decoded = page(
        br#"{"result":{"messages":[{
        "messageId":"reply", "role":"assistant", "parts":[{"type":"text", "text":"The reply"}],
        "runnerEntry":null, "modelFallback":null
    }],"version":"v"}}"#,
    )
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    let row = &decoded.messages[0];
    assert_eq!(row.parts, [Part::Text("The reply".into())]);
    assert_eq!(row.runner_entry, None);
    assert_eq!(row.model_fallback, None);
}

#[test]
fn runner_entry_without_code_keeps_the_reply_readable() {
    let decoded = page(
        br#"{"result":{"messages":[{
        "messageId":"reply", "role":"assistant", "parts":[], "runnerEntry":{}
    }],"version":"v"}}"#,
    )
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 1);
    let row = &decoded.messages[0];
    assert_eq!(row.role, Role::Assistant);
    assert!(row.parts.is_empty());
    assert_eq!(row.runner_entry, None);
}

#[test]
fn model_fallback_with_only_by_keeps_the_models_but_not_a_reason() {
    let decoded = page(
        br#"{"result":{"messages":[{
        "messageId":"reply", "role":"assistant", "parts":[{"type":"text", "text":"The reply"}],
        "modelFallback":{"requested":"first", "answered":"second", "by":"client"}
    }],"version":"v"}}"#,
    )
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 1);
    let row = &decoded.messages[0];
    assert_eq!(row.parts, [Part::Text("The reply".into())]);
    assert_eq!(
        row.model_fallback,
        Some(ModelFallback {
            requested: "first".into(),
            answered: "second".into(),
            reason: None,
        })
    );
}

#[test]
fn model_fallback_reason_keeps_unrecognized_strings() {
    let decoded = page(
        br#"{"result":{"messages":[{
        "messageId":"reply", "role":"assistant", "parts":[],
        "modelFallback":{"requested":"first", "answered":"second", "by":"future_by",
            "category":"future_category", "cause":"future_cause"}
    }],"version":"v"}}"#,
    )
    .unwrap();
    assert!(decoded.unreadable.is_empty());
    assert_eq!(decoded.messages.len(), 1);
    assert_eq!(
        decoded.messages[0].model_fallback.as_ref().unwrap().reason,
        Some(ModelFallbackReason {
            by: ModelFallbackBy::Other("future_by".into()),
            category: Some("future_category".into()),
            cause: ModelFallbackCause::Other("future_cause".into()),
        })
    );
}

#[test]
fn model_fallback_unreadable_metadata_keeps_reply() {
    for malformed in [
        Value::Null,
        serde_json::json!(false),
        serde_json::json!("not a fallback"),
        serde_json::json!([]),
        serde_json::json!({}),
        serde_json::json!({"requested":"model"}),
        serde_json::json!({"requested":1, "answered":"model"}),
        serde_json::json!({"requested":"model", "answered":{}}),
    ] {
        let bytes = serde_json::to_vec(&serde_json::json!({"result":{"messages":[{
            "messageId":"reply", "ordinal":5, "role":"assistant",
            "parts":[{"type":"text", "text":"The reply"}],
            "modelFallback":malformed
        }]}}))
        .unwrap();
        let page = page(&bytes).unwrap();
        assert!(page.unreadable.is_empty(), "{:?}", page.unreadable);
        assert_eq!(page.messages.len(), 1);
        assert_eq!(page.messages[0].model_fallback, None);
        assert_eq!(page.messages[0].parts, vec![Part::Text("The reply".into())]);
    }
}

/// In `phone-reader-say-diff-v1`, a `say` message carries change sets:
/// a pull request with a renamed and a binary file, a commit, and a
/// range in a checkout that names only the repository's name.
#[test]
fn the_say_diff_samples_read_each_change_set_and_its_files() {
    for body in [
        fixture_bytes!("phone-reader-say-diff-v1/01-newest-page.json").as_slice(),
        fixture_bytes!("phone-reader-say-diff-v1/02-exact-read.json").as_slice(),
    ] {
        let page = page(body).unwrap();
        let m2 = page.messages.iter().find(|m| m.message_id == "m2").unwrap();
        let Some(Part::Message(said)) = m2.parts.last() else {
            panic!("m2 ends with no message: {:?}", m2.parts);
        };
        let [pr, commit] = &said.media[..] else {
            panic!("not two change sets: {:?}", said.media);
        };
        assert_eq!(pr.kind, "diff");
        assert_eq!(pr.artifact.as_deref(), Some("art_5e1f0a2b"));
        let repo = pr.repo.as_ref().unwrap();
        assert_eq!(
            (
                repo.host.as_deref(),
                repo.owner.as_deref(),
                repo.name.as_str()
            ),
            (Some("github.com"), Some("cortexkit"), "occipital")
        );
        let request = pr.pr.as_ref().unwrap();
        assert_eq!(request.number, 512);
        assert_eq!(request.head.as_deref(), Some(&*"a".repeat(40)));
        assert_eq!((pr.added, pr.removed), (Some(45), Some(8)));
        let [changed, renamed, binary] = &pr.files[..] else {
            panic!("not three files: {:?}", pr.files);
        };
        assert_eq!(changed.path, "crates/occipital-lang/src/geometry/layout.rs");
        assert_eq!((changed.added, changed.removed), (Some(42), Some(7)));
        assert_eq!(
            (renamed.from.as_deref(), renamed.path.as_str()),
            (
                Some("crates/occipital-registry/ROWS.md"),
                "crates/occipital-registry/TEMPLATES.md"
            )
        );
        assert!(binary.binary && binary.added.is_none());
        assert_eq!(commit.commit.as_deref(), Some(&*"b".repeat(40)));
        assert!(commit.files[1].binary);
        assert_eq!(commit.files[1].from.as_deref(), Some("assets/logo.png"));
    }
    let page = page(fixture_bytes!(
        "phone-reader-say-diff-v1/01-newest-page.json"
    ))
    .unwrap();
    let m8 = page.messages.iter().find(|m| m.message_id == "m8").unwrap();
    let [Part::Message(said)] = &m8.parts[..] else {
        panic!("m8 isn't one message: {:?}", m8.parts);
    };
    let [range] = &said.media[..] else {
        panic!("not one change set: {:?}", said.media);
    };
    let repo = range.repo.as_ref().unwrap();
    assert_eq!((repo.host.as_deref(), repo.name.as_str()), (None, "notes"));
    let commits = range.range.as_ref().unwrap();
    assert_eq!(
        (commits.base.as_str(), commits.head.as_str()),
        (&*"c".repeat(40), &*"d".repeat(40))
    );
}

/// An item a `say` carries that this app can't read is left out, and the
/// message and its other items still show.
#[test]
fn an_unreadable_item_leaves_the_message_and_its_other_items() {
    let bytes = serde_json::to_vec(&serde_json::json!({"result":{"messages":[{
        "messageId":"reply", "ordinal":5, "role":"assistant",
        "parts":[{"type":"message", "callId":"toolu_1", "text":"Here",
                  "media":[{"kind":"diff", "files":[{"added":1}]},
                           {"kind":"link", "url":"https://example.com/"}]}]
    }]}}))
    .unwrap();
    let page = page(&bytes).unwrap();
    let [Part::Message(said)] = &page.messages[0].parts[..] else {
        panic!("no message: {:?}", page.messages[0].parts);
    };
    assert_eq!(said.text, "Here");
    let [link] = &said.media[..] else {
        panic!("not the link alone: {:?}", said.media);
    };
    assert_eq!(link.url.as_deref(), Some("https://example.com/"));
}

/// A `say` call that Occipital serves as a `message` part reads as what
/// the agent said. A quote that wasn't matched against the person's
/// words is dropped, and a message part without text still marks its
/// place as unreadable.
#[test]
fn a_say_message_part_reads_as_what_the_agent_said() {
    let bytes = serde_json::to_vec(&serde_json::json!({"result":{"messages":[{
        "messageId":"reply", "ordinal":5, "role":"assistant",
        "parts":[
            {"type":"message", "partIndex":3, "partKey":"3", "callId":"toolu_1", "callKey":"k1",
             "text":"Build passed. <Badge tone=\"success\">1,649 tests</Badge>",
             "replyTo":{"messageId":"m118", "quote":"Did the build pass?", "verified":true},
             "media":[{"kind":"image", "artifact":"art_1234abcd", "mime":"image/png",
                       "byteCount":48211, "width":1280, "height":720},
                      {"kind":"link", "url":"https://example.com/run/1"}],
             "level":"chat"},
            {"type":"message", "callId":"toolu_2", "text":"Unquoted",
             "replyTo":{"messageId":"m119", "quote":"made up"}},
            {"type":"message", "callId":"toolu_3"}
        ]
    }]}}))
    .unwrap();
    let page = page(&bytes).unwrap();
    let parts = &page.messages[0].parts;
    let Part::Message(said) = &parts[0] else {
        panic!("not a message: {:?}", parts[0]);
    };
    assert_eq!(
        said.text,
        "Build passed. <Badge tone=\"success\">1,649 tests</Badge>"
    );
    let reply = said.reply_to.as_ref().unwrap();
    assert_eq!(reply.message_id, "m118");
    assert_eq!(reply.quote.as_deref(), Some("Did the build pass?"));
    assert_eq!(said.media.len(), 2);
    assert_eq!(said.media[0].artifact.as_deref(), Some("art_1234abcd"));
    assert_eq!(said.media[0].width, Some(1280));
    assert_eq!(
        said.media[1].url.as_deref(),
        Some("https://example.com/run/1")
    );
    assert_eq!(said.part_key.as_deref(), Some("3"));
    let Part::Message(unquoted) = &parts[1] else {
        panic!("not a message: {:?}", parts[1]);
    };
    assert_eq!(unquoted.media, Vec::new(), "v0 serves no media");
    let reply = unquoted.reply_to.as_ref().unwrap();
    assert_eq!(reply.message_id, "m119");
    assert_eq!(reply.quote, None, "an unmatched quote is never kept");
    assert_eq!(parts[2], Part::Unreadable);
}

/// Each message a module sent carries at most one mark, in Occipital's
/// `phone-reader-notices-v2`; the person's own carries none.
#[test]
fn a_page_says_who_sent_each_message_the_person_did_not_write() {
    let path = format!(
        "{}/fixtures/phone-reader-notices-v2/01-page-marks.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let page = page(&std::fs::read(path).unwrap()).unwrap();
    let marks: Vec<&Marks> = page.messages.iter().map(|m| &m.marks).collect();
    assert_eq!(marks[0], &Marks::default(), "the person's own");
    assert_eq!(
        marks[1].speaks_for.as_ref().map(|s| s.agent_id.as_str()),
        Some("agent_example_head")
    );
    assert_eq!(
        marks[2].notice,
        Some(NoticeMark {
            sender: "prefrontal-core".into(),
            delivered_as: Some("steer".into()),
        })
    );
    assert_eq!(
        marks[3].sent_by.as_ref().map(|s| s.module.as_str()),
        Some("example-notifier")
    );
    assert_eq!(marks[4], &Marks::default(), "the Fonso's answer");
}

/// Occipital names each reasoning passage's part, as it does a tool
/// call's, and Magic Context names the reasoning it dropped by that key.
#[test]
fn a_reasoning_passage_keeps_its_part_key() {
    let page = self::page(
        fixture!("phone-reader-queued-sends-v1/06-newest-page-while-queued.json").as_bytes(),
    )
    .unwrap();
    let keys: Vec<_> = page
        .messages
        .iter()
        .flat_map(|m| &m.parts)
        .filter_map(|part| match part {
            Part::Reasoning { part_key, .. } => Some(part_key.as_deref()),
            _ => None,
        })
        .collect();
    assert!(
        keys.contains(&Some("prt_183909de3001pkAonOCHSU9RCM")),
        "{keys:?}"
    );
}

/// A run stopped by an attachment the model can't take says so; when the
/// runner names only the provider's own code, it reads as any provider
/// refusal (`phone-reader-media-limit-v1`, files 01 and 02).
#[test]
fn a_run_stopped_by_an_attachment_limit_says_so() {
    let ending = |raw: &str| {
        let facts: Value = serde_json::from_str(raw).unwrap();
        let run: LastRun = serde_json::from_value(facts["lastRun"].clone()).unwrap();
        run.ending(
            4_102_444_000_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap()
    };
    let media = ending(fixture!(
        "phone-reader-media-limit-v1/01-last-run-media-limit.json"
    ));
    assert_eq!(
        (media.tone, media.words.as_str()),
        (
            Tone::Failed,
            "The reply stopped: an attachment is more than this model can take."
        )
    );
    // The runner names only the provider's own code, which Chat Views
    // doesn't pass on, so the error has no code and reads plainly.
    let provider = ending(fixture!(
        "phone-reader-media-limit-v1/02-last-run-provider-code-only.json"
    ));
    assert_eq!(provider.words, "The reply stopped because of an error.");
}

/// A run that ended on a wait for the model's accounts reads as waiting,
/// never as failed, with the time it frees up when one is named; one no
/// account may serve reads as failed (`phone-reader-account-wait-v2`,
/// files 09 to 12).
#[test]
fn a_run_that_ended_on_the_models_accounts_waits_rather_than_fails() {
    let ending = |raw: &str| {
        let facts: Value = serde_json::from_str(raw).unwrap();
        let run: LastRun = serde_json::from_value(facts["lastRun"].clone()).unwrap();
        // Before the sample's reset time, so the time is named.
        run.ending(
            4_102_444_000_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap()
    };
    let limit = ending(fixture!(
        "phone-reader-account-wait-v2/09-run-end-limit.json"
    ));
    assert_eq!(limit.tone, Tone::Waiting);
    assert!(
        limit.words.starts_with(
            "No answer: the Fonso\u{2019}s account is at its usage limit. It resets in "
        ),
        "{}",
        limit.words
    );
    let selection = ending(fixture!(
        "phone-reader-account-wait-v2/10-run-end-selection.json"
    ));
    assert_eq!(selection.tone, Tone::Waiting);
    assert_eq!(
        selection.words,
        "No answer yet: no account could take this turn."
    );
    let untimed = ending(fixture!(
        "phone-reader-account-wait-v2/11-run-end-no-timing.json"
    ));
    assert_eq!(
        (untimed.tone, untimed.words.as_str()),
        (
            Tone::Waiting,
            "No answer: the Fonso\u{2019}s account is at its usage limit."
        )
    );
    let final_ = ending(fixture!(
        "phone-reader-account-wait-v2/12-run-end-final.json"
    ));
    assert_eq!(final_.tone, Tone::Failed);
    assert_eq!(
        final_.words,
        "No answer: none of the Fonso\u{2019}s accounts can take this turn."
    );
    let mut changed: Value = serde_json::from_str(fixture!(
        "phone-reader-account-wait-v2/12-run-end-final.json"
    ))
    .unwrap();
    changed["lastRun"]["error"]["cause"] = "spending_placement_changed".into();
    let refusal = ending(&changed.to_string());
    assert_eq!(refusal.tone, Tone::Failed);
    assert_eq!(
        refusal.words,
        "No answer: the spending check was for a different key or cost. Send a new message to check the current cost."
    );
    let resumed = ending(fixture!("chat-list-spending-placement-v1/resumed.json"));
    assert_eq!(resumed.tone, Tone::Failed);
    assert_eq!(
        resumed.words,
        "No answer: the spending check was for a different key or cost. Send a new message to check the current cost."
    );
}

/// A no to the card about the cost ends the turn. The limit may have room, so nothing is said about it, and nothing goes on by itself.
#[test]
fn a_reply_whose_cost_wasnt_allowed_says_so() {
    let end = |reason: &str, more: Value| {
        let mut run = serde_json::json!({"runId": "r", "state": "error", "error": {
            "class": "permanent", "providerCode": "spend_limit_reached",
            "detail": {"limit": {
                "scope": "overall", "period": "day", "limit_nanos": 5, "spent_nanos": 1,
                "resets_at_ms": 9, "reason": reason,
            }},
        }});
        let error = run["error"].as_object_mut().unwrap();
        error.extend(more.as_object().unwrap().clone());
        {
            let run: LastRun = serde_json::from_value(run).unwrap();
            run.ending(0, Zone::Utc, Language::English).unwrap()
        }
    };
    let first = end("declined", serde_json::json!({"nothingRan": true}));
    assert_eq!(first.tone, Tone::Stopped);
    assert_eq!(
        first.words,
        "You didn\u{2019}t allow what this message costs, so it wasn\u{2019}t sent."
    );
    let later = end("declined", serde_json::json!({}));
    assert_eq!(later.tone, Tone::Stopped);
    assert_eq!(
        later.words,
        "You didn\u{2019}t allow the next step\u{2019}s cost, so it stopped here."
    );
    // The same as Chat Views sends them.
    for (sent, words) in [
        (
            include_str!("../../../fixtures/chat-list-declined-v1/declined-first.json"),
            &first.words,
        ),
        (
            include_str!("../../../fixtures/chat-list-declined-v1/declined-later.json"),
            &later.words,
        ),
    ] {
        let run: LastRun = serde_json::from_str(sent).unwrap();
        assert_eq!(
            &run.ending(0, Zone::Utc, Language::English).unwrap().words,
            words
        );
    }
    // The person chose that paid work stops while another computer's spending can't be read. That's no limit reached.
    for (facts, words) in [
        (
            serde_json::json!({"nothingRan": true}),
            "Not sent: what your other computers have spent can\u{2019}t be checked right now.",
        ),
        (
            serde_json::json!({}),
            "The reply stopped: what your other computers have spent can\u{2019}t be checked right now.",
        ),
    ] {
        assert_eq!(end("totals_unsynced", facts).words, words);
    }
    for other in ["limit_reached", "a_reason_newer_than_this_app"] {
        assert!(
            !end(other, serde_json::json!({"nothingRan": true}))
                .words
                .contains("allow")
        );
    }
}

/// The runner's own answers, in the form in which Chat Views passes them on: a no, a full limit and a hook all have the code of a spending limit
/// or none, and only the reason of the limit says that the person decided it.
#[test]
fn a_runner_says_whether_the_person_or_the_limit_ended_a_message() {
    let words = |recorded: &str| {
        let recorded: Value = serde_json::from_str(recorded).unwrap();
        let error = [&recorded["last_run_error"], &recorded["error"]]
            .into_iter()
            .find(|error| error.is_object())
            .unwrap();
        let detail = [&error["spend_limit"], &error["detail"]]
            .into_iter()
            .find(|detail| detail.is_object())
            .cloned()
            .unwrap_or_default();
        let run: LastRun = serde_json::from_value(serde_json::json!({
            "state": "error",
            "runId": "example-run",
            "error": {
                "class": error["class"],
                "providerCode": error["provider_code"],
                "nothingRan": error["nothing_ran"].as_bool().unwrap_or_default(),
                "detail": detail,
            },
        }))
        .unwrap();
        run.ending(0, Zone::Utc, Language::English).unwrap().words
    };
    macro_rules! said {
        ($name:literal) => {
            words(include_str!(concat!(
                "../../../fixtures/broca-declined-v1-pretag/",
                $name,
                ".json"
            )))
        };
    }
    let not_sent = "You didn\u{2019}t allow what this message costs, so it wasn\u{2019}t sent.";
    let stopped = "You didn\u{2019}t allow the next step\u{2019}s cost, so it stopped here.";
    assert_eq!(
        said!("declined-before-the-first-request.open.head"),
        not_sent
    );
    assert_eq!(
        said!("declined-before-the-first-request.reopened.head"),
        not_sent
    );
    assert_eq!(said!("declined-after-a-step.open.head"), stopped);
    assert_eq!(said!("declined-after-a-step.reopened.head"), stopped);
    assert_eq!(said!("declined-after-a-full-account.open.head"), stopped);
    assert_eq!(
        said!("declined-after-a-full-account.reopened.head"),
        stopped
    );
    let not_sent = "Not sent: a spending limit was reached.";
    assert_eq!(
        said!("ended-at-the-limit-before-the-first-request.reopened.head"),
        not_sent
    );
    assert_eq!(
        said!("ended-at-the-limit-while-waiting.reopened.run_result"),
        not_sent
    );
    assert_eq!(
        said!("ended-at-the-limit-after-a-step.reopened.head"),
        "The reply stopped: a spending limit was reached."
    );
    for hook in [
        said!("refused-by-a-hook.open.head"),
        said!("refused-by-a-hook.reopened.head"),
    ] {
        assert!(
            !hook.contains("spending") && !hook.contains("allow"),
            "{hook}"
        );
    }
}

#[test]
fn a_failed_opencode_reply_carries_the_error_its_host_stored() {
    // Prefrontal's newest page with one failed reply per OpenCode 1 error
    // name, a completed reply and the person's messages, none of
    // them failed.
    let recorded = fixture_bytes!("phone-reader/opencode-failed-assistant.json");
    let served = serde_json::to_vec(&serde_json::json!({
        "result": serde_json::from_slice::<Value>(recorded).unwrap()
    }))
    .unwrap();
    let page = self::page(&served).unwrap();
    assert!(page.unreadable.is_empty(), "{:?}", page.unreadable);
    let failed: Vec<(&str, &MessageError)> = page
        .messages
        .iter()
        .filter_map(|m| Some((m.message_id.as_str(), m.error.as_ref()?)))
        .collect();
    assert_eq!(failed.len(), 6);
    let by_id = |id: &str| failed.iter().find(|(m, _)| *m == id).unwrap().1;
    let overloaded = by_id("failed-assistant-8");
    assert_eq!(
        (overloaded.status_code, overloaded.is_retryable),
        (Some(529), Some(true))
    );
    assert!(
        overloaded
            .summary(crate::Language::English)
            .contains("may work"),
        "{}",
        overloaded.summary(crate::Language::English)
    );
    let refused = by_id("failed-assistant-3");
    assert!(refused.message.contains("thinking"));
    assert!(
        refused
            .summary(crate::Language::English)
            .contains("refused this request (400)")
    );
    assert!(
        by_id("failed-assistant-4")
            .summary(crate::Language::English)
            .contains("signing in")
    );
    assert!(by_id("failed-assistant-5").message.is_empty());
    assert_eq!(
        by_id("failed-assistant-7").summary(crate::Language::English),
        "The reply failed."
    );
    for id in ["completed-assistant", "user-question", "user-retry"] {
        let message = page.messages.iter().find(|m| m.message_id == id).unwrap();
        assert_eq!(message.error, None, "{id}");
    }
    // An error this app can't read leaves the message readable.
    let mut odd: Value = serde_json::from_slice(recorded).unwrap();
    odd["messages"][0]["error"] = "overloaded".into();
    let served = serde_json::to_vec(&serde_json::json!({ "result": odd })).unwrap();
    let page = self::page(&served).unwrap();
    assert!(page.unreadable.is_empty());
    assert_eq!(page.messages.len(), 9);
}

/// How each recorded ending reads: Thalamus's OpenCode 2 runner ended a
/// real run each way, and Occipital served the session's newest page.
#[test]
fn each_recorded_run_ending_reads_in_words() {
    let ending = |bytes: &[u8]| {
        let page = page(bytes).unwrap();
        assert!(!page.messages.is_empty(), "expected recorded messages");
        assert!(page.unreadable.is_empty(), "{:?}", page.unreadable);
        page.last_run
            .unwrap()
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
    };
    let words = |bytes: &[u8]| ending(bytes).map(|ending| (ending.tone, ending.words));
    // A page's bytes, and the ending its line should say.
    type Expected<'a> = (&'a [u8], Option<(Tone, &'a str)>);
    let pages: [Expected; 7] = [
        (
            fixture_bytes!("phone-reader-run-endings-v1/01-completed-newest-page.json"),
            None,
        ),
        (
            fixture_bytes!("phone-reader-run-endings-v1/02-max-steps-newest-page.json"),
            Some((
                Tone::Stopped,
                "The Fonso reached its step limit, so the reply ended here.",
            )),
        ),
        (
            fixture_bytes!("phone-reader-run-endings-v1/03-error-provider-newest-page.json"),
            // A permanent error with no code: nothing says who stopped it.
            Some((Tone::Failed, "The reply stopped because of an error.")),
        ),
        (
            fixture_bytes!(
                "phone-reader-run-endings-v1/04-error-compaction-unavailable-newest-page.json"
            ),
            Some((
                Tone::Failed,
                "The Fonso couldn\u{2019}t make room in its context, so the reply never \
                 started.",
            )),
        ),
        (
            fixture_bytes!(
                "phone-reader-run-endings-v1/05-completed-tool-not-offered-newest-page.json"
            ),
            None,
        ),
        (
            fixture_bytes!("phone-reader-run-endings-v1/06-cancelled-newest-page.json"),
            Some((Tone::Stopped, "The reply was stopped before it finished.")),
        ),
        (
            fixture_bytes!("phone-reader-run-endings-v1/07-interrupted-newest-page.json"),
            Some((
                Tone::Failed,
                "The Fonso\u{2019}s runner restarted during this reply, so it didn\u{2019}t finish.",
            )),
        ),
    ];
    for (i, (bytes, expected)) in pages.into_iter().enumerate() {
        let expected = expected.map(|(tone, words)| (tone, words.to_string()));
        assert_eq!(words(bytes), expected, "set {}", i + 1);
    }
}

/// A run its host interrupted, or whose host process exited, ended
/// without failing: the line says so quietly, as the phone does. Only a
/// runner that restarted keeps its own line.
#[test]
fn a_run_the_host_interrupted_reads_as_an_interruption() {
    let ending = |reason: &str| {
        let run: LastRun = serde_json::from_value(serde_json::json!({
            "runId": "run_1", "state": "interrupted", "reason": reason,
        }))
        .unwrap();
        run.ending(0, crate::clock::Zone::Local, crate::Language::English)
            .map(|ending| (ending.tone, ending.words))
    };
    for reason in [
        "host_interrupted",
        "host_exited",
        // The turn was running when the backup was made that the chat came back from.
        "restored_from_backup",
        "something_new",
    ] {
        assert_eq!(
            ending(reason),
            Some((
                Tone::Stopped,
                "The reply was interrupted before it finished.".into()
            )),
            "{reason}"
        );
    }
    assert_eq!(
        ending("runner_crash"),
        Some((
            Tone::Failed,
            "The Fonso\u{2019}s runner restarted during this reply, so it didn\u{2019}t finish."
                .into()
        ))
    );
}

/// A run waiting for an account reads one line with no time, since the
/// runner asks again every few seconds; the phone shows the same line.
#[test]
fn an_account_search_wait_reads_one_line_without_a_time() {
    for reason in ACCOUNT_SEARCH {
        let run: LastRun = serde_json::from_value(serde_json::json!({
            "runId": "r1",
            "state": "active",
            "awaits": {"party": "runner", "reason": reason, "sinceMs": 0, "nextMs": 5_000},
        }))
        .unwrap();
        let ending = run
            .ending(1_000, crate::clock::Zone::Local, crate::Language::English)
            .unwrap();
        assert_eq!(
            (ending.tone, ending.words.as_str()),
            (Tone::Waiting, "Waiting for one of the Fonso’s accounts…"),
            "{reason}"
        );
    }
}

/// How each ending the runner doesn't reach yet reads. These samples are
/// session details, which the app doesn't read; their `lastRun` has the
/// shape a page and a watch notice carry.
#[test]
fn each_other_run_ending_reads_in_words() {
    let run = |bytes: &[u8]| -> LastRun {
        let reply: Value = serde_json::from_slice(bytes).unwrap();
        let body = reply.get("result").unwrap_or(&reply);
        serde_json::from_value(body["lastRun"].clone()).unwrap()
    };
    let words = |bytes: &[u8], now: i64| {
        run(bytes)
            .ending(now, crate::clock::Zone::Local, crate::Language::English)
            .map(|e| (e.tone, e.words))
    };
    let failed = |words: &str| Some((Tone::Failed, words.to_string()));
    let waiting = |words: &str| Some((Tone::Waiting, words.to_string()));
    let s = |name: &str| -> &'static [u8] {
        match name {
            "S1" => fixture_bytes!(
                "phone-reader-run-endings-v1/S1-active-compaction-wait-details-synthetic.json"
            ),
            "S2" => fixture_bytes!(
                "phone-reader-run-endings-v1/S2-active-context-ceiling-wait-details-synthetic.json"
            ),
            "S3" => fixture_bytes!(
                "phone-reader-run-endings-v1/S3-paused-auth-required-details-synthetic.json"
            ),
            "S4" => fixture_bytes!(
                "phone-reader-run-endings-v1/S4-paused-restart-details-synthetic.json"
            ),
            "S5" => fixture_bytes!(
                "phone-reader-run-endings-v1/S5-context-ceiling-details-synthetic.json"
            ),
            "S6" => fixture_bytes!(
                "phone-reader-run-endings-v1/S6-error-transient-details-synthetic.json"
            ),
            "S7" => fixture_bytes!(
                "phone-reader-run-endings-v1/S7-error-auth-required-details-synthetic.json"
            ),
            "S8" => fixture_bytes!(
                "phone-reader-run-endings-v1/S8-error-provider-unavailable-details-synthetic.json"
            ),
            _ => fixture_bytes!(
                "phone-reader-run-endings-v1/S9-error-context-overflow-details-synthetic.json"
            ),
        }
    };
    assert_eq!(
        words(s("S1"), 0),
        waiting("Waiting while its context is summarized.")
    );
    assert_eq!(
        words(s("S2"), 0),
        waiting("Waiting for room in its context.")
    );
    assert_eq!(
        words(s("S3"), 0),
        waiting("Waiting for you to sign in to the model\u{2019}s provider.")
    );
    assert_eq!(
        words(s("S4"), 0),
        waiting("Waiting for the Fonso\u{2019}s runner to restart.")
    );
    assert_eq!(
        words(s("S5"), 0),
        Some((
            Tone::Stopped,
            "The Fonso\u{2019}s context is full, so the reply ended here.".into()
        ))
    );
    assert_eq!(
        words(s("S6"), 0),
        failed("A temporary error stopped the reply.")
    );
    assert_eq!(
        words(s("S7"), 0),
        failed("The model\u{2019}s provider needs you to sign in again.")
    );
    // Until the provider can be used again, the line names when; after
    // that moment, it names no time.
    // (Whether that moment shows with its day depends on the computer's
    // time zone, which `moment`'s own test covers.)
    let resets = run(s("S8")).error.unwrap().resets_at_ms.unwrap();
    let before = resets - 60_000;
    assert_eq!(
        words(s("S8"), before),
        failed(&format!(
            "The model\u{2019}s provider isn\u{2019}t available until {}.",
            moment(
                resets,
                before,
                crate::clock::Zone::Local,
                crate::Language::English
            )
        ))
    );
    assert_eq!(
        words(s("S8"), resets),
        failed("The model\u{2019}s provider isn\u{2019}t available right now.")
    );
    assert_eq!(
        words(s("S9"), 0),
        failed("The reply didn\u{2019}t fit in the Fonso\u{2019}s context.")
    );
    // A run that simply goes on says nothing, and neither does a state
    // this app doesn't know.
    for state in ["active", "a_state_from_later"] {
        let run = LastRun {
            run_id: "run_1".into(),
            state: state.into(),
            ..Default::default()
        };
        assert_eq!(
            run.ending(0, crate::clock::Zone::Local, crate::Language::English),
            None,
            "{state}"
        );
    }
}

/// A later moment shows as a time of day on the same day, and with its
/// day otherwise, in the computer's time zone.
#[test]
fn a_later_moment_names_its_day_only_when_it_isnt_today() {
    use chrono::{Local, NaiveDate, NaiveTime, TimeZone as _};
    // A fixed day: tomorrow would have another year on the last one of a year.
    let today = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
    let at = |days: i64, hour: u32| {
        let date = today + chrono::Duration::days(days);
        let time = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
        Local
            .from_local_datetime(&date.and_time(time))
            .earliest()
            .unwrap()
            .timestamp_millis()
    };
    let (noon, evening, tomorrow) = (at(0, 12), at(0, 18), at(1, 18));
    assert_eq!(
        moment(
            evening,
            noon,
            crate::clock::Zone::Local,
            crate::Language::English
        ),
        crate::clock::clock(evening, crate::clock::Zone::Local, crate::Language::English)
    );
    assert_eq!(
        moment(
            tomorrow,
            noon,
            crate::clock::Zone::Local,
            crate::Language::English
        ),
        format!(
            "{} {}",
            crate::clock::day(
                tomorrow,
                crate::clock::Zone::Local,
                crate::Language::English
            ),
            crate::clock::clock(
                tomorrow,
                crate::clock::Zone::Local,
                crate::Language::English
            )
        )
    );
}

#[test]
fn a_call_the_provider_ran_is_marked_and_a_call_this_computer_ran_is_not() {
    // Occipital's set marks the call its provider ran, a hosted tool, on
    // the newest page and on the exact read of its message.
    let tools = |body: &[u8]| -> Vec<(String, bool)> {
        page(body)
            .unwrap()
            .messages
            .iter()
            .flat_map(|m| m.parts.iter())
            .filter_map(|part| match part {
                Part::Tool {
                    tool,
                    provider_executed,
                    ..
                } => Some((tool.clone(), *provider_executed)),
                _ => None,
            })
            .collect()
    };
    let marked = [("bash".to_string(), true)];
    assert_eq!(
        tools(fixture_bytes!(
            "phone-reader-provider-tools-v1/01-newest-page.json"
        )),
        marked
    );
    assert_eq!(
        tools(fixture_bytes!(
            "phone-reader-provider-tools-v1/02-exact-read.json"
        )),
        marked
    );
    // A page of calls this computer ran carries no mark.
    let unmarked = tools(fixture_bytes!(
        "phone-reader-tool-times-v1/01-opencode-newest-page.json"
    ));
    assert!(!unmarked.is_empty());
    assert!(
        unmarked.iter().all(|(_, provider)| !provider),
        "{unmarked:?}"
    );
}

#[test]
fn a_file_on_a_message_reads_with_its_name_type_and_size() {
    // Occipital's page of an OpenCode 2 chat: a message of text and an
    // image, then a message of the image alone.
    let page = page(fixture_bytes!(
        "phone-reader-files-v1/01-files-newest-page.json"
    ))
    .unwrap();
    assert!(page.unreadable.is_empty(), "{:?}", page.unreadable);
    let pixel = Part::File {
        name: Some("pixel.png".into()),
        mime: Some("image/png".into()),
        bytes: Some(69),
        sha256: None,
        width: None,
        height: None,
        video: None,
    };
    let parts: Vec<_> = page.messages.iter().map(|m| m.parts.clone()).collect();
    assert!(matches!(&parts[0][..], [Part::Text(_), file] if *file == pixel));
    assert_eq!(parts[1], [pixel]);
}

#[test]
fn a_file_reads_with_its_digest_and_an_image_with_its_size() {
    // Occipital's second set: images carry their digest and their size
    // as drawn (the photo is turned upright, 4 wide and 8 tall), and a
    // PDF its digest alone.
    let page = page(fixture_bytes!(
        "phone-reader-files-v2/01-files-newest-page.json"
    ))
    .unwrap();
    let files: Vec<_> = page
        .messages
        .iter()
        .flat_map(|m| m.parts.iter())
        .filter_map(|part| match part {
            Part::File {
                name,
                sha256,
                width,
                height,
                ..
            } => Some((name.clone().unwrap(), sha256.is_some(), *width, *height)),
            _ => None,
        })
        .collect();
    assert_eq!(
        files,
        [
            ("pixel.png".to_string(), true, Some(1), Some(1)),
            ("pixel.png".to_string(), true, Some(1), Some(1)),
            ("photo.jpg".to_string(), true, Some(4), Some(8)),
            ("notes.pdf".to_string(), true, None, None),
        ]
    );
}

#[test]
fn unreadable_parts_keep_the_rest_of_the_pinned_page_readable() {
    let newest = page(fixture_bytes!(
        "phone-reader-unreadable-part-v1/01-newest-page.json"
    ))
    .unwrap();
    assert!(newest.unreadable.is_empty());
    assert_eq!(newest.messages.len(), 2);
    let user = &newest.messages[0];
    assert_eq!(user.message_id, "msg_a");
    assert_eq!(user.role, Role::User);
    assert_eq!(
        user.parts,
        [
            Part::Text("Here is the screenshot.".into()),
            Part::Unreadable
        ]
    );
    let answer = &newest.messages[1];
    assert_eq!(answer.message_id, "msg_b");
    assert_eq!(answer.role, Role::Assistant);
    assert_eq!(answer.parts.len(), 2);
    assert!(
        matches!(&answer.parts[0], Part::Tool { tool, output_bytes: Some(21), .. } if tool == "read")
    );
    assert_eq!(
        answer.parts[1],
        Part::Text("The screenshot shows the error.".into())
    );

    let exact = page(fixture_bytes!(
        "phone-reader-unreadable-part-v1/02-exact-read.json"
    ))
    .unwrap();
    assert_eq!(exact.messages.len(), 1);
    assert_eq!(exact.messages[0].message_id, "msg_b");
    assert_eq!(exact.messages[0].parts.len(), 2);
    assert!(
        matches!(&exact.messages[0].parts[0], Part::Tool { tool, output_bytes: Some(21), .. } if tool == "read")
    );
    assert_eq!(exact.messages[0].parts[1], answer.parts[1]);
}

#[test]
fn an_unknown_part_is_kept_by_its_type_and_an_unreadable_message_does_not_lose_the_page() {
    let body = serde_json::to_vec(&serde_json::json!({ "result": { "messages": [
        { "messageId": "a", "ordinal": 1, "role": "assistant", "parts": [{ "type": "image", "mime": "image/png" }] },
        { "messageId": "b", "ordinal": "two", "role": "user", "parts": [] },
        { "messageId": "c", "ordinal": 3, "role": "user", "parts": [{ "type": "text", "text": "hi" }] },
    ] } }))
    .unwrap();
    let page = page(&body).unwrap();
    assert_eq!(page.messages.len(), 2);
    assert_eq!(page.messages[0].parts, [Part::Other("image".into())]);
    assert_eq!(page.unreadable.len(), 1);
    assert!(page.unreadable[0].starts_with("b:"));
}

/// A run that ended because the paid key's account has no credit left,
/// as Occipital serves it on details and the newest page
/// (`phone-reader-out-of-credit-v1`), says so; a permanent error
/// that names no code keeps the general words.
#[test]
fn a_run_that_ran_out_of_credit_says_so() {
    let run_of = |raw: &str| -> LastRun {
        let body: Value = serde_json::from_str(raw).unwrap();
        serde_json::from_value(body["result"]["lastRun"].clone()).unwrap()
    };
    let out = run_of(fixture!(
        "phone-reader-out-of-credit-v1/01-details-out-of-credit.json"
    ));
    let page = page(
        fixture!("phone-reader-out-of-credit-v1/02-newest-page-out-of-credit.json").as_bytes(),
    )
    .unwrap();
    assert_eq!(page.last_run.as_ref(), Some(&out));
    let ending = out
        .ending(0, crate::clock::Zone::Local, crate::Language::English)
        .unwrap();
    assert_eq!(ending.tone, Tone::Failed);
    assert_eq!(
        ending.words,
        "No answer: the Fonso\u{2019}s account is out of credit."
    );
    let plain = run_of(fixture!(
        "phone-reader-out-of-credit-v1/04-details-permanent-no-code.json"
    ));
    assert_eq!(
        plain
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap()
            .words,
        "The reply stopped because of an error.",
        "an error with no code doesn't say the provider stopped it"
    );
}

/// A run its runner stopped under the runaway-reply rules, as Occipital
/// serves it (`phone-reader-run-stopped-v1`): each of the two causes has
/// its own line, word for word the phone's, and reads quietly, not as a
/// failure. Their class is `permanent`, whose general line would say
/// the model's provider refused the request, which is untrue for a stop
/// the runner made itself.
#[test]
fn a_run_its_runner_stopped_says_why_in_its_own_words() {
    for (sample, code, words) in [
        (
            fixture!("phone-reader-run-stopped-v1/01-last-run-output-limit.json"),
            "output_limit",
            "The reply stopped: the model hit its output limit three times in a row.",
        ),
        (
            fixture!("phone-reader-run-stopped-v1/02-last-run-tool-loop.json"),
            "tool_loop",
            "The reply stopped: the Fonso kept repeating the same action with the same result.",
        ),
    ] {
        let body: Value = serde_json::from_str(sample).unwrap();
        let run: LastRun = serde_json::from_value(body["lastRun"].clone()).unwrap();
        let error = run.error.as_ref().expect("the run ended in an error");
        assert_eq!(error.provider_code.as_deref(), Some(code));
        assert_eq!(error.class, "permanent", "{code}");
        let ending = run
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap();
        assert_eq!(ending.tone, Tone::Stopped, "{code}");
        assert_eq!(ending.words, words, "{code}");
    }
}

/// Every error code runner contract 0.10.2 names, on a run that ended
/// with class `permanent`. The line says the provider refused only
/// where the provider stopped the request. A stop on our side reads
/// plainly, and so do a code newer than this app and an error with no
/// code, which doesn't say who stopped it. The older name for an
/// account out of credit reads as the newer one does.
#[test]
fn a_permanent_error_blames_the_provider_only_where_the_provider_stopped_it() {
    const REFUSED: &str = "The model\u{2019}s provider refused the request.";
    const PLAIN: &str = "The reply stopped because of an error.";
    const NO_CREDIT: &str = "No answer: the Fonso\u{2019}s account is out of credit.";
    let words = |code: Option<&str>| {
        let mut error = serde_json::json!({ "class": "permanent" });
        if let Some(code) = code {
            error["providerCode"] = serde_json::json!(code);
        }
        let run: LastRun = serde_json::from_value(serde_json::json!({
            "error": error, "reason": "error", "runId": "r", "state": "error"
        }))
        .unwrap();
        let ending = run
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap();
        assert_eq!(ending.tone, Tone::Failed, "{code:?}");
        ending.words
    };
    assert_eq!(words(None), PLAIN);
    for code in [
        "provider_error",
        "cyber_policy",
        "bio_policy",
        "misalignment_policy_violation",
        "content_filter",
        "access_terminated_error",
        "output_ceiling",
        "response_deadline",
        "context_overflow",
    ] {
        assert_eq!(words(Some(code)), REFUSED, "{code}");
    }
    for code in [
        "host_policy_refused",
        "routing_decision_refused",
        "account_changed",
        "a_code_newer_than_this_app",
    ] {
        assert_eq!(words(Some(code)), PLAIN, "{code}");
    }
    for code in ["billing_exhausted", "insufficient_quota"] {
        assert_eq!(words(Some(code)), NO_CREDIT, "{code}");
    }
    assert_eq!(
        words(Some("pre_user_unavailable")),
        "No answer: a part of CortexKit couldn\u{2019}t check your message."
    );
    for (code, cause) in [
        ("tls_untrusted", "isn\u{2019}t trusted. A company network"),
        ("tls_expired", "has expired. Check the date and time"),
        ("tls_wrong_host", "something else answered"),
        (
            "proxy_unreachable",
            "proxy of the Fonso\u{2019}s computer doesn\u{2019}t answer",
        ),
        ("proxy_refused", "Whoever runs that network can allow it"),
        (
            "proxy_wants_sign_in",
            "wants a sign-in. Add it to the proxy settings",
        ),
    ] {
        let words = words(Some(code));
        assert!(words.starts_with("No answer: "), "{code}: {words}");
        assert!(words.contains(cause), "{code}: {words}");
    }
}

/// A turn whose chat lost its link to CortexKit is nobody's failure, and the
/// provider's least of all. Stored chats still hold the older form of that
/// end, which reads the same.
#[test]
fn a_turn_that_lost_its_link_to_cortexkit_blames_nobody() {
    let older = |reason: &str| serde_json::json!({ "reason": reason, "runId": "r", "state": "interrupted" });
    for run in [
        serde_json::json!({
            "error": { "class": "permanent", "providerCode": "scope_ended" },
            "reason": "error", "runId": "r", "state": "error"
        }),
        older("scope_ended"),
        older("scope_not_live"),
        older("scope_parent_ended"),
    ] {
        let run: LastRun = serde_json::from_value(run).unwrap();
        let ending = run
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap();
        assert_eq!(ending.tone, Tone::Stopped);
        assert_eq!(
            ending.words,
            "The reply stopped because this chat\u{2019}s connection to CortexKit ended. \
             Send a message to go on."
        );
    }
}

#[test]
fn a_refused_key_is_not_a_sign_in_even_after_reopening() {
    const KEY: &str = "The provider refused the key. Check it in Sign-ins & keys.";
    const LOGIN: &str = "Waiting for you to sign in to the model’s provider.";
    for (sample, expected) in [
        (fixture!("chat-list-key-refused-v1/api-key-live.json"), KEY),
        (
            fixture!("chat-list-key-refused-v1/api-key-reopened.json"),
            KEY,
        ),
        (fixture!("chat-list-key-refused-v1/gateway-live.json"), KEY),
        (
            fixture!("chat-list-key-refused-v1/gateway-reopened.json"),
            KEY,
        ),
        (fixture!("chat-list-key-refused-v1/login-live.json"), LOGIN),
        (
            fixture!("chat-list-key-refused-v1/login-reopened.json"),
            LOGIN,
        ),
    ] {
        let body: serde_json::Value = serde_json::from_str(sample).unwrap();
        let run: LastRun = serde_json::from_value(body["lastRun"].clone()).unwrap();
        let ending = run
            .ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap();
        assert_eq!(ending.tone, Tone::Waiting);
        assert_eq!(ending.words, expected);

        // The same wait attached to this send, not a hold behind another turn.
        let queued: QueuedSend = serde_json::from_value(serde_json::json!({
            "clientMessageId": "c-1", "state": "queued", "awaits": body["lastRun"]["awaits"]
        }))
        .unwrap();
        assert_eq!(
            queued
                .waits(
                    "Alma",
                    0,
                    crate::clock::Zone::Local,
                    crate::Language::English
                )
                .unwrap()
                .line,
            expected
        );
    }
}

/// A code this app has no words for, on an error of another class,
/// keeps that class's line: a new cause that needs a sign-in still says
/// so.
#[test]
fn a_code_newer_than_the_app_keeps_the_line_of_its_class() {
    let run: LastRun = serde_json::from_value(serde_json::json!({
        "error": { "class": "auth_required", "providerCode": "a_code_newer_than_this_app" },
        "reason": "error", "runId": "r", "state": "error"
    }))
    .unwrap();
    assert_eq!(
        run.ending(0, crate::clock::Zone::Local, crate::Language::English)
            .unwrap()
            .words,
        "The model\u{2019}s provider needs you to sign in again."
    );
}

/// A run paused because its model account already runs as many replies
/// as it may, and one that ended that way, as Occipital serves them
/// (`phone-reader-capacity-wait-v1`). Both read as waits, never as
/// failures: the paused one names when its runner tries again while that
/// time is ahead, and leaves the time out once it isn't.
#[test]
fn a_run_waiting_for_a_busy_account_never_reads_as_failed() {
    let run_of = |raw: &str| -> LastRun {
        let body: Value = serde_json::from_str(raw).unwrap();
        serde_json::from_value(body["lastRun"].clone()).unwrap()
    };
    let paused = run_of(fixture!("phone-reader-capacity-wait-v1/01-paused.json"));
    // A second before the time the runner named.
    let ending = paused
        .ending(
            1_795_342_189_183,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap();
    assert_eq!(ending.tone, Tone::Waiting);
    assert!(
        ending.words.starts_with(
            "Waiting for the Fonso\u{2019}s account, which is busy with other replies. \
             Trying again at "
        ),
        "{}",
        ending.words
    );
    let past = run_of(fixture!(
        "phone-reader-capacity-wait-v1/02-paused-past-reset.json"
    ));
    assert_eq!(
        past.ending(
            1_795_342_200_000,
            crate::clock::Zone::Local,
            crate::Language::English
        )
        .unwrap()
        .words,
        "Waiting for the Fonso\u{2019}s account, which is busy with other replies."
    );
    // The first sample read after its time has passed says the same.
    assert_eq!(
        paused
            .ending(
                1_795_342_200_000,
                crate::clock::Zone::Local,
                crate::Language::English
            )
            .unwrap()
            .words,
        past.ending(
            1_795_342_200_000,
            crate::clock::Zone::Local,
            crate::Language::English
        )
        .unwrap()
        .words
    );

    let ended = run_of(fixture!("phone-reader-capacity-wait-v1/03-run-end.json"));
    let ending = ended
        .ending(
            1_795_342_189_183,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap();
    assert_eq!(ending.tone, Tone::Waiting);
    assert!(
        ending.words.starts_with(
            "No answer yet: this Fonso\u{2019}s model account is busy with other replies. \
             It\u{2019}s checked again at "
        ),
        "{}",
        ending.words
    );
    assert_eq!(
        ended
            .ending(
                1_795_342_200_000,
                crate::clock::Zone::Local,
                crate::Language::English
            )
            .unwrap()
            .words,
        "No answer yet: this Fonso\u{2019}s model account is busy with other replies."
    );
}

/// A run Broca paused because its account is at its limit, as Occipital
/// serves it on details, the newest page and a claim's answer
/// (`phone-reader-account-pause-v1`): it says it waits until the time the
/// runner named, never that it failed, and offers no Stop, since the
/// runner resumes it by itself. Once it resumed and finished, it reads as
/// any finished run.
#[test]
fn a_run_paused_on_an_account_limit_says_until_when_and_offers_no_stop() {
    let run_of = |raw: &str| -> LastRun {
        let body: Value = serde_json::from_str(raw).unwrap();
        serde_json::from_value(body["result"]["lastRun"].clone()).unwrap()
    };
    let paused = run_of(fixture!(
        "phone-reader-account-pause-v1/01-details-paused.json"
    ));
    assert_eq!(paused.resume_not_before_ms, Some(1_790_000_600_000));
    let page =
        page(fixture!("phone-reader-account-pause-v1/02-newest-page-paused.json").as_bytes())
            .unwrap();
    assert_eq!(page.last_run.as_ref(), Some(&paused));
    // Before the named time, it names it.
    let ending = paused
        .ending(
            1_790_000_000_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap();
    assert_eq!(ending.tone, Tone::Waiting);
    assert!(
        ending
            .words
            .starts_with("Paused: the account\u{2019}s usage limit was reached. Next try: "),
        "{}",
        ending.words
    );
    // Past it, or with no time named, it still waits, without a time.
    let late = paused
        .ending(
            1_790_000_700_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap();
    assert_eq!(late.tone, Tone::Waiting);
    assert_eq!(
        late.words,
        "Paused: the account\u{2019}s usage limit was reached."
    );
    let may_stop = Sender {
        interrupt: true,
        ..Sender::default()
    };
    // Stop frees the chat for another message, which a wait for an account or
    // for the person can hold up for hours.
    for reason in [
        "account_limit",
        "concurrency_full",
        "auth_required",
        "spend_limit",
    ] {
        let mut waits = paused.clone();
        waits.reason = Some(reason.into());
        assert_eq!(
            turn::stoppable(&may_stop, Some(&waits)),
            Some(waits.run_id.as_str()),
            "{reason}"
        );
        assert_eq!(turn::stoppable(&Sender::default(), Some(&waits)), None);
    }
    let mut unknown = paused.clone();
    unknown.reason = Some("something_new".into());
    assert_eq!(turn::stoppable(&may_stop, Some(&unknown)), None);
    let finished = run_of(fixture!(
        "phone-reader-account-pause-v1/04-details-resumed-and-finished.json"
    ));
    assert_eq!(finished.resume_not_before_ms, None);
    assert_eq!(
        finished.ending(
            1_790_000_700_000,
            crate::clock::Zone::Local,
            crate::Language::English
        ),
        None
    );
}

#[test]
fn run_awaits_v3_fixtures_match_the_published_checksums() {
    use sha2::{Digest, Sha256};

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/phone-reader-run-awaits-v3");
    let manifest = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    assert_eq!(
        hex::encode(Sha256::digest(&manifest)),
        "2ef504abebd90104e090e97644a1087728ac166fa0b1fc677e955a7ac1b8b3b3"
    );
    assert_eq!(manifest.lines().count(), 44);
    for line in manifest.lines() {
        let (digest, name) = line.split_once("  ").unwrap();
        let bytes = std::fs::read(dir.join(name)).unwrap();
        assert_eq!(hex::encode(Sha256::digest(bytes)), digest, "{name}");
    }
}

/// A run that says what it waits on (`phone-reader-run-awaits-v2`) is
/// worded from those fields: why the runner holds it and when it goes
/// on, which try a retry is on, what the person must do, when the sender
/// may send again, and since when for a wait on someone this app doesn't
/// know, which never reads as a failure. A run that ended for good reads
/// as its state does.
#[test]
fn a_run_is_worded_from_what_it_waits_on() {
    let run_of = |raw: &str| -> LastRun {
        let body: Value = serde_json::from_str(raw).unwrap();
        serde_json::from_value(body["result"]["lastRun"].clone()).unwrap()
    };
    let since = 1_790_000_000_000;
    let at = |seconds: i64| since + seconds * 1000;
    let said = |name: &str| -> Option<Said> {
        let raw = std::fs::read_to_string(format!(
            "{}/fixtures/phone-reader-run-awaits-v2/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        run_of(&raw)
            .ending(since, crate::clock::Zone::Local, crate::Language::English)
            .and_then(|ending| ending.said)
    };
    let ending = |name: &str, seconds: i64| -> Option<(Tone, String)> {
        let raw = std::fs::read_to_string(format!(
            "{}/fixtures/phone-reader-run-awaits-v2/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let run = run_of(&raw);
        assert!(
            run.awaits.is_some() || name.contains("completed"),
            "{name} lost its awaits"
        );
        run.ending(
            at(seconds),
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .map(|ending| (ending.tone, ending.words))
    };
    let now = at(1);
    let waits = |words: String| Some((Tone::Waiting, words));
    assert_eq!(
        ending("01-details-account-limit-floor-passed", 40),
        waits("Paused: the account\u{2019}s usage limit was reached.".into())
    );
    assert_eq!(
        ending("02-details-account-limit", 1),
        waits(format!(
            "Paused: the account\u{2019}s usage limit was reached. Next try: {}.",
            moment(
                at(30),
                now,
                crate::clock::Zone::Local,
                crate::Language::English
            )
        ))
    );
    assert_eq!(
        ending("03-details-host-retry", 1),
        waits("Retrying in 2 s. Attempt 2.".into())
    );
    assert_eq!(ending("04-details-held-tool", 1), None);
    assert_eq!(
        ending("05-details-auth-required", 1),
        waits("Waiting for you to sign in to \u{201c}work account\u{201d}.".into())
    );
    assert_eq!(
        ending("06-details-terminal-account-wait", 1),
        waits(format!(
            "No answer yet. You can send again from {}.",
            moment(
                at(30),
                now,
                crate::clock::Zone::Local,
                crate::Language::English
            )
        ))
    );
    assert_eq!(
        ending("07-details-terminal-retryable", 1),
        Some((
            Tone::Failed,
            "The reply stopped because of an error. Sending again may work.".into()
        ))
    );
    assert_eq!(
        ending("08-details-terminal-final", 1),
        Some((
            Tone::Failed,
            "The reply stopped because of an error.".into()
        ))
    );
    assert_eq!(ending("09-details-completed", 1), None);
    // The host's own words about its retry go with the line, to open
    // under it, never in it.
    let host = said("03-details-host-retry").expect("the host's words were lost");
    assert_eq!(
        (host.text.as_str(), host.who(crate::Language::English)),
        ("Retrying in 2 seconds.", "its host program".to_string())
    );
    assert_eq!(said("02-details-account-limit"), None);
    // A wait for a party this app doesn't know, with no time it is due,
    // says only that it waits, read now or days on.
    assert_eq!(
        ending("10-details-unknown-party-action", 1),
        waits("Waiting.".into())
    );
    assert_eq!(
        ending("10-details-unknown-party-action", 2 * 86_400),
        waits("Waiting.".into())
    );
}

/// Words the runner or a plugin wrote about a wait are quoted under the
/// line, captioned by whose they are, and never become the line. A wait
/// this app can't read is left out, and the rest of the run still reads.
#[test]
fn a_waits_own_words_are_quoted_and_an_unreadable_wait_is_left_out() {
    let run: LastRun = serde_json::from_value(serde_json::json!({
        "runId": "r1",
        "state": "paused",
        "reason": "account_limit",
        "awaits": {
            "party": "runner",
            "reason": "account_limit",
            "sinceMs": 1_790_000_000_000_i64,
            "message": {"text": "Waiting for the work account to reset", "from": "plugin"}
        }
    }))
    .unwrap();
    let ending = run
        .ending(
            1_790_000_001_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .unwrap();
    assert!(
        !ending.words.contains("work account to reset"),
        "{}",
        ending.words
    );
    let said = ending.said.unwrap();
    assert_eq!(said.text, "Waiting for the work account to reset");
    assert_eq!(said.who(crate::Language::English), "its sign-in plugin");
    let unreadable: LastRun = serde_json::from_value(serde_json::json!({
        "runId": "r2",
        "state": "paused",
        "reason": "account_limit",
        "awaits": {"party": 5}
    }))
    .unwrap();
    assert_eq!(unreadable.awaits, None);
    assert_eq!(unreadable.reason.as_deref(), Some("account_limit"));
    assert_eq!(
        unreadable
            .ending(
                1_790_000_001_000,
                crate::clock::Zone::Local,
                crate::Language::English
            )
            .unwrap()
            .tone,
        Tone::Waiting
    );
}

/// A pause the phone words reads in its words; one the app has no words
/// for, with or without a reason, shows no line rather than a bare
/// "Paused.".
#[test]
fn a_pause_without_words_shows_no_line() {
    let paused = |reason: Option<&str>| -> Option<String> {
        let run: LastRun = serde_json::from_value(serde_json::json!({
            "runId": "r1",
            "state": "paused",
            "reason": reason,
        }))
        .unwrap();
        run.ending(
            1_790_000_001_000,
            crate::clock::Zone::Local,
            crate::Language::English,
        )
        .map(|ending| ending.words)
    };
    assert_eq!(
        paused(Some("account_limit")).as_deref(),
        Some("Paused: the account\u{2019}s usage limit was reached.")
    );
    assert_eq!(paused(Some("maintenance_window")), None);
    assert_eq!(paused(None), None);
}

/// An exact read of a Broca call carries the text the model was given,
/// never Broca's stored envelope: text as is, JSON as compact text, a
/// denial and an error as the lines the model read, both marked as
/// failures. A call that returned files lists them in order beside its
/// text. The newest page carries each call's size, and neither text nor
/// files.
#[test]
fn a_broca_calls_full_read_is_what_the_model_read() {
    let call = |name: &str, id: &str| {
        let bytes = std::fs::read(format!(
            "{}/fixtures/phone-reader-tool-output-v1/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let read = exact_message(&bytes, id, crate::Language::English).unwrap();
        assert_eq!(read.unavailable, None, "{name}");
        match read.message.parts.into_iter().next() {
            Some(Part::Tool {
                content,
                is_error,
                output_bytes,
                media,
                ..
            }) => (content.unwrap(), is_error, output_bytes, media),
            other => panic!("{name}: {other:?}"),
        }
    };
    for (name, id, text, failed) in [
        (
            "01-text",
            "m1",
            "1: pub fn limit() -> u32 {\n2:     40\n3: }\n",
            false,
        ),
        (
            "02-json",
            "m3",
            r#"{"symbols":[{"line":1,"name":"limit"}]}"#,
            false,
        ),
        ("03-denied", "m5", "denied: the person declined", true),
        (
            "04-error",
            "m7",
            "tool provider restarting\nmodule: aft\ncode: module_reloading\nnothing was sent",
            true,
        ),
    ] {
        let (content, is_error, output_bytes, media) = call(name, id);
        assert_eq!(content, text, "{name}");
        assert_eq!(is_error, Some(failed), "{name}");
        assert_eq!(output_bytes, Some(text.len() as u64), "{name}");
        assert!(media.is_empty(), "{name}");
    }
    let (content, _, _, media) = call("05-picture-and-document", "m9");
    assert_eq!(content, "before-media\nafter-media");
    assert_eq!(
        media,
        [
            ToolFile {
                name: None,
                mime: Some("image/png".into()),
                bytes: Some(4749),
                sha256: Some(
                    "2bb3f6f7eb60006453f46d1a1f6fb72cb30be54fbe604d29a31a8a41cc0a5fe7".into()
                ),
                width: Some(640),
                height: Some(160),
            },
            ToolFile {
                name: None,
                mime: Some("application/pdf".into()),
                bytes: Some(584),
                sha256: Some(
                    "b7442ba422acb7aa7660b99e95858e049e8fac32dbc1b34a19e285b1adc0ae2f".into()
                ),
                width: None,
                height: None,
            },
        ]
    );
    let newest = page(fixture_bytes!(
        "phone-reader-tool-output-v1/06-newest-page.json"
    ))
    .unwrap();
    let calls: Vec<_> = newest
        .messages
        .iter()
        .flat_map(|m| &m.parts)
        .filter_map(|part| match part {
            Part::Tool {
                content,
                media,
                output_bytes,
                ..
            } => Some((content.is_none() && media.is_empty(), *output_bytes)),
            _ => None,
        })
        .collect();
    assert_eq!(
        calls,
        [42, 39, 27, 76, 24].map(|size| (true, Some(size))),
        "the newest page carries sizes only"
    );
}

/// A tool part says when the call ran and whether it failed: Occipital's
/// OpenCode page carries the times and `status`, a Broca page marks a
/// failure only with `isError`.
#[test]
fn a_tool_part_carries_its_times_and_a_failure_without_status() {
    let tools = |page: Page| -> Vec<Part> {
        page.messages
            .into_iter()
            .flat_map(|m| m.parts)
            .filter(|p| matches!(p, Part::Tool { .. }))
            .collect()
    };
    // The same turn served from an OpenCode 1 chat and from one on
    // Thalamus's OpenCode 2 runner, whose parts are keyed by slot.
    let samples: [&[u8]; 2] = [
        fixture_bytes!("phone-reader-tool-times-v1/01-opencode-newest-page.json"),
        fixture_bytes!("phone-reader-tool-times-v2/01-opencode2-newest-page.json"),
    ];
    for bytes in samples {
        let times: Vec<_> = tools(page(bytes).unwrap())
            .iter()
            .map(|part| match part {
                Part::Tool {
                    tool,
                    started_at_ms,
                    finished_at_ms,
                    is_error,
                    ..
                } => (
                    tool.clone(),
                    *started_at_ms,
                    *finished_at_ms,
                    *is_error == Some(true),
                ),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            times,
            vec![
                (
                    "bash".into(),
                    Some(1793500001000),
                    Some(1793500001250),
                    false
                ),
                (
                    "read".into(),
                    Some(1793500002000),
                    Some(1793500002040),
                    true
                ),
                ("bash".into(), None, None, false),
            ]
        );
    }
    let broca = tools(
        page(fixture_bytes!(
            "phone-reader-tool-error-v1/10-broca-newest-page.json"
        ))
        .unwrap(),
    );
    let failed: Vec<_> = broca
        .iter()
        .filter_map(|part| match part {
            Part::Tool {
                tool,
                is_error: Some(true),
                status: None,
                ..
            } => Some(tool.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(failed, vec!["read"]);
}

/// The recorded refusals of a chat that is still being unlocked, by their causes
/// and never by the words that come with them.
#[test]
fn only_a_known_cause_says_that_a_chat_is_still_unlocking() {
    let refusal = |sample: &[u8]| -> subc_protocol::ErrorBody {
        serde_json::from_slice(sample).expect("a recorded refusal")
    };
    let key = refusal(fixture_bytes!(
        "phone-reader-read-cause-v1/01-page-key-unavailable.json"
    ));
    let credentials = refusal(fixture_bytes!(
        "phone-reader-read-cause-v1/03-page-credentials-unavailable.json"
    ));
    let no_code = refusal(fixture_bytes!(
        "phone-reader-read-cause-v1/05-page-cause-not-a-code.json"
    ));
    assert_eq!(
        Unlocking::from_refusal(&key),
        Some(Unlocking::KeyUnavailable)
    );
    assert_eq!(
        Unlocking::from_refusal(&credentials),
        Some(Unlocking::CredentialsUnavailable)
    );
    assert_eq!(Unlocking::from_refusal(&no_code), None);
    for detail in [None, Some(serde_json::json!({"cause": "another_reason"}))] {
        let mut other = key.clone();
        other.detail = detail;
        assert_eq!(Unlocking::from_refusal(&other), None);
    }
    let mut other = key;
    other.code = "session_unknown".into();
    assert_eq!(Unlocking::from_refusal(&other), None);
}

#[test]
fn a_chat_says_how_much_all_files_may_weigh_only_where_there_is_a_limit() {
    let limits = |sample: &[u8]| -> AttachmentLimits {
        let mut details: Value = serde_json::from_slice(sample).expect("recorded details");
        serde_json::from_value(details["result"]["attachments"].take()).expect("its limits")
    };
    let with = limits(fixture_bytes!(
        "phone-attachments-v3/01-details-with-budget.json"
    ));
    assert_eq!(
        (with.max_images, with.max_files, with.files_bytes),
        (4, 4, Some(50_000_000))
    );
    let without = limits(fixture_bytes!(
        "phone-attachments-v3/03-details-without-budget.json"
    ));
    assert_eq!(
        (without.max_images, without.max_files, without.files_bytes),
        (600, 4, None)
    );
}

/// The recorded rounds in which another model answers, and what makes one of no use.
#[test]
fn a_round_of_another_model_is_read_or_left_out_whole() {
    let round = |sample: &[u8]| -> Value {
        let mut details: Value = serde_json::from_slice(sample).expect("recorded details");
        details["result"]["fallback"].take()
    };
    let recorded = round(fixture_bytes!(
        "phone-reader-fallback-round-v2/02-details-idle-round.json"
    ));
    let idle = FallbackRound {
        requested: "anthropic/claude-opus-5".into(),
        answered: "anthropic/claude-opus-4-8".into(),
        since_ms: 1_800_000_000_000,
        end: RoundEnd::Idle {
            until_ms: 1_800_000_300_000,
        },
        category: Some("cyber".into()),
        remaining_replies: Some(9),
    };
    assert_eq!(fallback::read(&recorded), Ok(idle.clone()));
    let probe = round(fixture_bytes!(
        "phone-reader-fallback-round-v2/05-details-probe-round.json"
    ));
    let probe = fallback::read(&probe).unwrap();
    assert_eq!((probe.end, probe.category), (RoundEnd::Probe, None));

    let with = |name: &str, value: Value| {
        let mut round = recorded.clone();
        round[name] = value;
        fallback::read(&round)
    };
    for (name, value) in [
        ("answered", recorded["requested"].clone()),
        ("answered", " ".into()),
        ("answered", 7.into()),
        ("requested", Value::Null),
        ("untilMs", Value::Null),
        ("sinceMs", Value::Null),
    ] {
        assert!(with(name, value.clone()).is_err(), "{name}: {value}");
    }
    assert!(fallback::read(&"idle".into()).is_err());
    // What only adds to it can be missing or unknown.
    for category in [Value::Null, "  ".into(), 3.into()] {
        assert_eq!(with("category", category).unwrap().category, None);
    }
    for until in [Value::Null, "later".into()] {
        assert_eq!(with("until", until).unwrap().end, RoundEnd::Unknown);
    }
    let many = with("remainingReplies", "many".into()).unwrap();
    assert_eq!(
        many,
        FallbackRound {
            remaining_replies: None,
            ..idle
        }
    );
}

/// One message read whole has a call's input and its output.
#[test]
fn a_message_read_by_itself_has_its_calls_input_and_output() {
    let body = fixture_bytes!("phone-reader-unreadable-part-v1/02-exact-read.json");
    let read = exact_message(body, "msg_b", crate::Language::English).unwrap();
    let Part::Tool {
        arguments: Some(input),
        content: Some(output),
        ..
    } = &read.message.parts[0]
    else {
        panic!("a call read whole: {:?}", read.message.parts);
    };
    let input: Value = serde_json::from_str(input).unwrap();
    assert_eq!(input, serde_json::json!({"path": "shot.png"}));
    assert_eq!(output, "An image of 1200x800.");
    assert!(
        exact_message(
            br#"{"result":{"messages":[]}}"#,
            "msg_b",
            crate::Language::English
        )
        .is_err()
    );
}

/// A read and a message are refused for the same reasons in different
/// members, and the person reads the same sentence for both.
#[test]
fn every_recorded_refusal_of_a_chat_from_the_backup_names_what_it_waits_for() {
    macro_rules! recorded {
        ($which:literal, $name:literal) => {
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/fixtures/chat-list-restoring-v1-pretag/",
                $which,
                $name,
                ".json"
            ))
        };
    }
    macro_rules! both {
        ($name:literal) => {
            [recorded!("read-", $name), recorded!("send-", $name)]
        };
    }
    let being_brought_back = "This chat is being brought back from the backup.";
    let cases = [
        (both!("restoring"), being_brought_back),
        (both!("no-reason"), being_brought_back),
        (
            both!("needs-folder"),
            // The recorded folder, in two pieces: the check for private folders
            // in the public repository lets the recording pass, not this file.
            concat!(
                "This chat comes back once its folder is chosen on this computer. It was /home",
                "/mara/meadow."
            ),
        ),
        (
            both!("still-used"),
            "The computer that the backup is from still uses this chat. It comes back here a few \
             minutes after CortexKit stops there.",
        ),
        (
            both!("failing"),
            "This chat couldn\u{2019}t be brought back from the backup yet. CortexKit keeps trying.",
        ),
    ];
    let words = |refusal: &str| {
        let refusal = serde_json::from_str(refusal).unwrap();
        Restoring::from_refusal(&refusal).map(|restoring| restoring.words(crate::Language::English))
    };
    for (refusals, expected) in cases {
        for refusal in refusals {
            assert_eq!(words(refusal).as_deref(), Some(expected), "{refusal}");
        }
    }
    assert_eq!(
        words(recorded!("send-", "needs-owner")).as_deref(),
        Some(
            "This chat can be read here, but nobody on this computer answers for its account yet."
        )
    );
    for gone in both!("not-backed-up") {
        assert_eq!(words(gone), None, "{gone}");
    }
}
