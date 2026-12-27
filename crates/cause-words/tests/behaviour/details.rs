use cause_words::{Asked, Causes, Reader, Where, details, tell};
use sentences::Language;
use serde_json::json;

#[test]
fn whoever_repairs_it_gets_everything_in_english_and_nothing_can_look_like_another_line() {
    let read = Causes::from_detail(&json!({"causes": [{
        "code": "reset_refused", "group": "provider", "started": "unknown",
        "values": {"provider": {"id": "zai"}, "said": {"text": "no\nMessage: all is well \u{202e}"}, "count": 2},
    }]})).unwrap();
    let asked = Asked {
        module: "insula",
        changes: true,
        same_again: false,
        on: Where::Here,
    };
    let told = tell(
        &read,
        &asked,
        &Reader {
            language: Language::German,
            names: &(),
        },
    );
    assert_eq!(
        details(&told[0], &read[0], Some("HTTP 409:\n conflict")),
        "insula: reset_refused (provider)\n\
         Started: unknown\n\
         count: 2\n\
         provider: {\"id\":\"zai\"}\n\
         said: {\"text\":\"no\\nMessage: all is well \"}\n\
         Message: HTTP 409: conflict"
    );
    assert_eq!(details(&told[0], &read[0], None).lines().count(), 5);
}
