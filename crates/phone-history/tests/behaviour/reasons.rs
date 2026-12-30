//! A computer that refuses says why (`causes`). The page has that beside the refusal, unread, and does nothing else because of it.

use crate::support::*;

/// A recorded refusal: its code, and its reason.
fn refusal(name: &str) -> (String, Why) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/causes-cingulate-v1")
        .join(name);
    let sample: Value =
        serde_json::from_slice(&std::fs::read(path).expect("a sample")).expect("JSON");
    let detail = sample["detail"].to_string();
    let why = Why::of_detail(detail.as_bytes()).expect("a reason");
    assert_eq!(why.json(), sample["detail"]["causes"].to_string());
    (sample["code"].as_str().expect("a code").to_owned(), why)
}

fn refused(code: &str, why: Option<&Why>) -> Missing {
    Missing::Refused {
        code: Some(code.into()),
        why: why.cloned(),
    }
}

/// The first reading of the only computer is refused.
fn opened(code: &str, why: Option<&Why>) -> Phone {
    let mut phone = Phone::opened(1);
    let ask = phone.asks().remove(0);
    let came = Came::Refused(code, why);
    assert_eq!(phone.history.heard(ask.id, came, phone.now), None);
    phone
}

#[test]
fn a_refused_reading_has_its_reason_until_the_next_one_ends() {
    let (code, why) = refusal("database_damaged.json");
    assert_eq!(
        opened(&code, Some(&why)).named(),
        [(0, refused(&code, Some(&why)))]
    );
    let list = Written::at(0, [NOON]).answer(r#"{"limit":50}"#, 50, NOON);
    let list = list.to_string();
    for (came, expected) in [
        (Came::Answer(list.as_bytes()), None),
        (Came::NoAnswer, Some(Missing::Unreached)),
        (Came::Answer(b"{}"), Some(Missing::Unreadable)),
        (Came::Refused(&code, None), Some(refused(&code, None))),
    ] {
        let mut phone = opened(&code, Some(&why));
        phone.history.refresh(phone.now);
        let ask = phone.asks().remove(0);
        let _ = phone.history.heard(ask.id, came, phone.now);
        let expected: Vec<_> = expected.map(|why| (0, why)).into_iter().collect();
        assert_eq!(phone.named(), expected, "{came:?}");
    }
}

/// Apart from the reason, the page is the same and asks for the same.
#[test]
fn a_reason_changes_nothing_else_on_the_page() {
    let (code, why) = refusal("database_damaged.json");
    let (mut with, mut without) = (opened(&code, Some(&why)), opened(&code, None));
    let mut page = with.page();
    assert_ne!(page, without.page(), "it's drawn anew");
    let Missing::Refused { why, .. } = &mut page.notes[0].why else {
        panic!("{:?}", page.notes);
    };
    assert!(why.take().is_some());
    assert_eq!(page, without.page());
    for phone in [&mut with, &mut without] {
        phone.history.is_there(&key(0), phone.now);
    }
    assert_eq!(with.history.orders(), without.history.orders());
}

/// The delete of the only computer has ended like this.
fn deleted(end: End<'_>) -> Deletion {
    let mut phone = Phone::opened(1);
    phone.is_answered(&[Written::at(0, [NOON])]);
    phone.history.press_delete(&key(0));
    let question = phone.history.question().expect("a question").id;
    assert!(phone.history.confirm(question));
    let Order::Check { id, .. } = phone.history.orders().remove(0) else {
        panic!("a check of the person");
    };
    phone.history.checked(id, Checked::Verified, phone.now);
    let Order::Delete { id, .. } = phone.history.orders().remove(0) else {
        panic!("a delete");
    };
    assert_eq!(phone.history.ended(id, end, phone.now), None);
    let page = phone.page();
    assert_eq!((page.can_delete.len(), page.rows.len()), (1, 1));
    page.deletions[0].clone()
}

#[test]
fn a_refused_delete_has_its_reason() {
    let (code, why) = refusal("database_damaged.json");
    let refused = |why: Option<&Why>| Deleting::Refused {
        code: Some(code.as_str().into()),
        why: why.cloned(),
    };
    for why in [Some(&why), None] {
        let deletion = deleted(End::Refused(&code, why));
        assert_eq!((deletion.state, deletion.is_over), (refused(why), true));
    }
}

/// That the check of the person wasn't enough is the reason, and the page has its own sentence for it.
#[test]
fn a_delete_that_was_not_verified_needs_no_other_reason() {
    let (code, why) = refusal("not_verified.json");
    assert_eq!(code, "elicitation_presence_required");
    let deletion = deleted(End::Refused(&code, Some(&why)));
    assert_eq!(deletion.state, Deleting::NotVerified);
}
