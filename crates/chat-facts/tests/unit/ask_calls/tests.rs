use super::*;

#[test]
fn reads_the_ask_append_id_and_text_only_if_the_call_did_not_fail() {
    let value = serde_json::json!({"action": "append", "id": "ask_2", "text": "Details"});
    let input = value.as_object().unwrap();
    assert_eq!(append("ask", input, None, true), None);
    assert_eq!(append("other", input, None, false), None);
    assert_eq!(
        append("ask", input, None, false),
        Some(Append {
            id: Some("ask_2"),
            text: Some("Details"),
            position: None,
        })
    );
    for id in [Value::Null, Value::from(""), Value::from(123)] {
        let mut input = input.clone();
        input.insert("askId".into(), Value::from("ask_not_the_input_field"));
        input.insert("ask_id".into(), Value::from("ask_not_the_input_field"));
        input.insert("id".into(), id);
        assert_eq!(append("ask", &input, None, false).unwrap().id, None);
        input.remove("id");
        assert_eq!(append("ask", &input, None, false).unwrap().id, None);
    }
}

fn position_from(reply: &str) -> Option<usize> {
    let input = serde_json::json!({"action": "append", "id": "ask_2", "text": "Details"});
    append("ask", input.as_object().unwrap(), Some(reply), false)
        .unwrap()
        .position
}

/// Prefrontal's reply to an append that made the thread `entries` long.
fn appended(entries: &str) -> String {
    format!(
        "ask_2 · clarification appended ({entries}). The user reads it in the ask's thread, \
             in the chat and on the phone, so don't repeat it in your reply."
    )
}

#[test]
fn ask_append_reads_its_place_from_the_reply_bare_or_inside_json() {
    let bare = appended("2 thread entries");
    assert_eq!(position_from(&bare), Some(2));
    let wrapped = serde_json::json!({
        "content": [{"text": bare, "type": "text"}],
        "isError": false,
    });
    assert_eq!(position_from(&wrapped.to_string()), Some(2));
    assert_eq!(position_from(&appended("1 thread entries")), Some(1));
    assert_eq!(position_from(&appended("12 thread entries")), Some(12));
}

#[test]
fn ask_append_accepts_a_reply_without_a_position() {
    assert_eq!(position_from(r#"{}"#), None);
    assert_eq!(position_from("ask_2 · appended."), None);
    // A member prefrontal never sends is not a place.
    assert_eq!(position_from(r#"{"threadLength":2}"#), None);
}

#[test]
fn ask_append_ignores_a_reply_without_a_positive_whole_place() {
    for entries in [
        "1.5 thread entries",
        "0 thread entries",
        "-1 thread entries",
        " thread entries",
        "two thread entries",
        "2 other things",
        "2 thread entry",
        "2",
    ] {
        assert_eq!(position_from(&appended(entries)), None, "{entries}");
    }
}

fn closed(closing: Closing, answer: Option<&str>) -> Standing {
    Standing::Ended(Ended::Closed {
        closing,
        answer: answer.map(str::to_string),
        options: Vec::new(),
        form: false,
        recipient: None,
    })
}

/// A card opens an ask that waits and one whose ending is kept, and
/// nothing else.
#[test]
fn a_card_opens_only_an_ask_that_waits_or_whose_ending_is_kept() {
    let answered = Closing::Answered {
        at: 5,
        delivered: true,
    };
    assert!(Standing::Open.opens());
    assert!(closed(answered, None).opens());
    assert!(!Standing::Checking.opens());
    assert!(!Standing::NotFiled.opens());
    assert!(!Standing::Ended(Ended::Pruned).opens());
}

/// Whom a question went to, by the name that is known, and without one in words
/// that name nobody.
#[test]
fn a_question_with_another_fonso_names_it_where_it_can() {
    let ada = Recipient {
        agent: Some("agent_b".into()),
        name: Some("Ada".into()),
    };
    let nobody = Recipient::default();
    let says = |fonso: &Recipient| {
        [
            fonso.asked(crate::Language::English),
            fonso.waits(crate::Language::English),
            fonso.answered(crate::Language::English),
        ]
    };
    assert_eq!(says(&ada), ["Asked Ada", "Waits for Ada", "Ada answered"]);
    assert_eq!(
        says(&nobody),
        ["Asked another Fonso", "Waits for its answer", "It answered"]
    );
    assert_eq!(
        ada.not_yours("Birch", crate::Language::English),
        "Birch asked Ada, not you. Ada answers it."
    );
    assert_eq!(
        nobody.not_yours("Birch", crate::Language::English),
        "Birch asked another Fonso, not you. That Fonso answers it."
    );
    let fleet = |id: &str| (id == "agent_b").then(|| "Adele".to_owned());
    assert_eq!(ada.named(fleet).name.as_deref(), Some("Adele"));
    assert_eq!(ada.named(|_| None), ada);
    assert!(Standing::With(ada.clone()).opens());
    // The accent marks what waits for the person, which this doesn't.
    assert_eq!(
        Standing::With(ada).words(crate::Language::English),
        ("Waits for Ada".into(), false)
    );
}

/// The row carries the ask's own id and how it ended, with its time. An
/// ask with no known ending reads as answered at no time.
#[test]
fn a_closed_asks_row_says_how_and_when_it_ended() {
    let row = |standing: Standing| standing.closed_row("ask_7", "Which gate?");
    let answered = row(closed(
        Closing::Answered {
            at: 1_700,
            delivered: false,
        },
        Some("The north gate"),
    ));
    assert_eq!(
        (answered.id.as_str(), answered.question.as_str()),
        ("ask_7", "Which gate?")
    );
    assert_eq!(
        (
            answered.outcome.as_str(),
            answered.answer.as_deref(),
            answered.closed_at
        ),
        ("answered", Some("The north gate"), 1_700)
    );
    let ended = |closing| {
        let row = row(closed(closing, Some("kept out")));
        (row.outcome, row.answer, row.closed_at)
    };
    assert_eq!(
        ended(Closing::Dismissed { at: 3, note: None }),
        ("dismissed".into(), None, 3)
    );
    assert_eq!(
        ended(Closing::Cancelled { at: 4, cause: None }),
        ("dismissed".into(), None, 4)
    );
    assert_eq!(
        ended(Closing::Proceeded { at: 6, with: None }),
        ("expired".into(), None, 6)
    );
    let unknown = row(Standing::Open);
    assert_eq!(
        (unknown.outcome.as_str(), unknown.answer, unknown.closed_at),
        ("answered", None, 0)
    );
}
