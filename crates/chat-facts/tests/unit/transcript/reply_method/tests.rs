use super::super::*;
use super::ReplyMethod::{Say, Text, Unknown};
use serde_json::json;

fn pin(set: &str, name: &str) -> Vec<u8> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
    std::fs::read(format!("{root}/phone-reader-{set}/{name}.json")).unwrap()
}

fn recording(name: &str) -> Vec<u8> {
    pin("reply-method-v3", name)
}

fn read(bytes: &[u8]) -> Vec<Message> {
    page_messages(bytes)
}

fn row<'a>(rows: &'a [Message], id: &str) -> &'a Message {
    rows.iter().find(|row| row.message_id == id).unwrap()
}

fn message_part(row: &Message) -> &SayMessage {
    let Some(Part::Message(part)) = row.parts.last() else {
        panic!("expected a message part on {}", row.message_id);
    };
    part
}

#[test]
fn server_fallback_leaves_only_the_model_reply_and_thinking() {
    for (name, prefix) in [("01-opencode2-page", "anthropic/"), ("02-pi-page", "")] {
        let page = read(&pin("server-fallback-v1", name));
        let [message] = &page[..] else {
            panic!("one assistant message")
        };
        let models = message.model_fallback.as_ref().unwrap();
        assert_eq!(models.requested, format!("{prefix}claude-fable-5-2"));
        assert_eq!(models.answered, format!("{prefix}claude-opus-4-8"));
        assert!(models.reason.is_none());
        assert!(
            matches!(&message.parts[..],[Part::Reasoning {..},Part::Text(reply)] if reply=="Synthetic reply.")
        );
    }
}

#[test]
fn tagged_simple_rule_four_keeps_final_text() {
    let wire: Value = serde_json::from_slice(&recording("05-simple-page")).unwrap();
    let simple = read(&recording("05-simple-page"));
    for (id, words, method) in [
        ("m2", "Yes, it's in docs/report.md.", Unknown),
        ("m10", "Two files changed: a.rs and b.rs.", Unknown),
        ("m12", "Two small files.", Text),
    ] {
        let row = row(&simple, id);
        assert_eq!(row.parts, [Part::Text(words.into())], "{id}");
        assert_eq!(row.reply_method, method, "{id}");
        let recorded = wire["result"]["messages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["messageId"] == id)
            .unwrap();
        assert_eq!(recorded["text"], "");
    }
    assert!(
        !simple
            .iter()
            .any(|row| matches!(row.message_id.as_str(), "m6" | "m16"))
    );
}

#[test]
fn wire_methods_are_lenient_and_only_attribute_assistant_rows() {
    let body = json!({"result":{"messages":[
        {"messageId":"a","role":"assistant","parts":[]},
        {"messageId":"b","role":"assistant","parts":[],"replyMethod":null},
        {"messageId":"c","role":"assistant","parts":[],"replyMethod":"future"},
        {"messageId":"d","role":"assistant","parts":[],"replyMethod":false},
        {"messageId":"e","role":"user","parts":[],"replyMethod":"say"},
        {"messageId":"f","role":"tool","parts":[],"replyMethod":"text"},
    ]}});
    let page = read(&serde_json::to_vec(&body).unwrap());
    assert_eq!(page.len(), 6);
    assert!(page.iter().all(|row| row.reply_method == Unknown));
}

#[test]
fn say_v4_keeps_the_served_part_kind_across_plan_changes_and_exact_reads() {
    let read_say = |name| read(&pin("say-v4", name));
    let recorded = read_say("01-newest-page");
    let without_say = read_say("04-newest-page-plan-without-say");
    let exact = exact_message(
        &pin("say-v4", "02-exact-read"),
        "m2",
        crate::Language::English,
    )
    .unwrap();
    let row_m2 = row(&recorded, "m2");
    assert_eq!(row_m2.reply_method, Say);
    assert_eq!(row(&without_say, "m2"), row_m2);
    assert_eq!(exact.message.reply_method, Say);
    assert_eq!(message_part(&exact.message), message_part(row_m2));
    assert!(matches!(row(&recorded, "m5").parts.as_slice(),
        [Part::Tool { tool, is_error: Some(true), .. }] if tool == "say"));
    assert!(row(&recorded, "m7").parts.is_empty());

    let unrecorded = read_say("06-newest-page-unknown-method");
    let ordinary_call = row(&unrecorded, "m2");
    assert_eq!(ordinary_call.reply_method, Unknown);
    assert!(matches!(ordinary_call.parts.last(), Some(Part::Tool { tool, .. }) if tool == "say"));
    assert!(matches!(row(&unrecorded, "m7").parts.last(),
        Some(Part::Tool { tool, finished_at_ms: None, .. }) if tool == "say"));

    let with_records = read_say("07-newest-page-with-records");
    let exact = exact_message(
        &pin("say-v4", "08-exact-read-with-records"),
        "m2",
        crate::Language::English,
    )
    .unwrap();
    let row_m2 = row(&with_records, "m2");
    assert_eq!(row_m2.reply_method, Unknown);
    assert_eq!(exact.message.reply_method, Unknown);
    let said = message_part(row_m2);
    assert_eq!(message_part(&exact.message), said);
    assert_eq!(said.call_key.as_deref(), Some("ck_say"));
    assert!(said.reply_to.as_ref().unwrap().verified);
    assert!(!said.media.is_empty());
    assert!(
        !message_part(row(&with_records, "m8"))
            .reply_to
            .as_ref()
            .unwrap()
            .verified
    );
    assert!(matches!(row(&with_records, "m7").parts.last(),
        Some(Part::Tool { tool, call_key: Some(key), .. }) if tool == "say" && key == "ck_running"));
}
