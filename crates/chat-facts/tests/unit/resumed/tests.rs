use serde_json::{Map, Value, json};

use super::*;

const PIN: &str =
    "tp1:web_search:bb1cb93661317195944ef73b2ab7ac7a7821c50340ad1907e95ab9655e6729e1:2";

fn input(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

/// The recorded web search view's summary: one `read` case whose `what` is
/// the record's `query`.
fn summary() -> Value {
    let views: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/phone-reader-search-views-v2/01-views.json"
    ))
    .unwrap();
    views["result"]["views"][PIN]["summary"].clone()
}

#[test]
fn only_an_input_that_asks_to_resume_alone_is_a_resumed_search() {
    let resume = input(json!({"resume_id": "rsm_sample"}));
    assert!(resumes_only(&resume));
    assert!(is_resumed(PIN, &resume, &[]));
    let of_a_version = PIN.replace("tp1:", "tp2:");
    assert!(is_resumed(&of_a_version, &resume, &[]));
    for other in [
        json!({"query": "weather stations"}),
        json!({"resume_id": "rsm_sample", "query": "weather stations"}),
        json!({"resume_id": 7}),
        json!({}),
    ] {
        assert!(!resumes_only(&input(other.clone())), "{other}");
        assert!(!is_resumed(PIN, &input(other.clone()), &[]), "{other}");
    }
    // A cut input may have held more than it shows.
    assert!(!is_resumed(PIN, &resume, &["/resume_id".into()]));
    for pin in [
        "tp1:code_search:3679ba1a9176b57ac0b1d211c5c63a63f49cc87eec690a690d8777328c244a7f:2",
        "tp1:web_search::2",
        "tp3:web_search:bb1c:2",
        "tp1:web_search:bb1c:",
        "tp1:web_search:not-hex:2",
        "tp1:web_search:bb1c:2:extra",
        "web_search",
    ] {
        assert!(!is_resumed(pin, &resume, &[]), "{pin}");
    }
}

#[test]
fn a_final_record_stands_over_a_start_whatever_it_names() {
    let summary = summary();
    let summary = Some(&summary);
    let start = json!({"query": "recent public library opening times"});
    let start = Some(&start);
    let said = |record: Option<Value>, start: Option<&Value>| {
        stored_query(summary, record.as_ref(), start)
    };
    assert_eq!(
        said(None, start).as_deref(),
        Some("recent public library opening times")
    );
    assert_eq!(
        said(
            Some(json!({"outcome": "success", "query": "library hours", "results": 2})),
            start
        )
        .as_deref(),
        Some("library hours")
    );
    // The provider's own redaction is kept as it wrote it.
    assert_eq!(
        said(
            Some(json!({"outcome": "error", "query": "docs for [redacted]"})),
            start
        )
        .as_deref(),
        Some("docs for [redacted]")
    );
    // A final record with no words for the query leaves none, never the
    // start's.
    for record in [
        json!({"outcome": "success", "results": 2}),
        json!({"outcome": "success", "query": null}),
        json!({"outcome": "success", "query": ""}),
        json!({"outcome": "success", "query": "   "}),
        json!({"outcome": "success", "query": {"redacted": true}}),
        json!("not an object"),
    ] {
        assert_eq!(said(Some(record.clone()), start), None, "{record}");
    }
    assert_eq!(said(None, None), None);
    // Without the view's summary the shared library has no words for it.
    assert_eq!(stored_query(None, None, start), None);
}
