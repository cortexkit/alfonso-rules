//! What may be typed, and what it means.

use mail_page::facts::{Draft, Field, Invalid, LIMITS, Limits, Rule};

use crate::recorded;

fn with_from() -> Draft {
    let mut draft = Draft::default();
    draft.add(Field::From);
    draft
}

#[test]
fn a_sender_keeps_its_spelling_without_a_display_name_and_only_case_makes_it_the_same() {
    let mut draft = with_from();
    draft.type_from(
        "\"Moreau, Ada\" <Ada@example.org>, ada@EXAMPLE.ORG\nada+tag@example.org, a.da@example.org, wrong@, bo@example.net",
        LIMITS,
    );
    assert_eq!(
        draft.from.as_deref().unwrap(),
        [
            "Ada@example.org",
            "ada+tag@example.org",
            "a.da@example.org",
            "bo@example.net"
        ]
    );
    assert_eq!(draft.typed_from, "wrong@");
    assert_eq!(draft.issue(Field::From, LIMITS), Some(Invalid::From));
    assert!(draft.rule(LIMITS).is_none());
    for bad in [
        "*@example.org",
        "a@b@c",
        "Ada ada@example.org",
        "ada@ex\u{e4}mple.org",
    ] {
        draft.type_from(bad, LIMITS);
        draft.end_from(LIMITS);
        assert_eq!(draft.typed_from, bad);
    }
    draft.type_from(&format!("{}@b", "a".repeat(99)), LIMITS);
    draft.end_from(LIMITS);
    assert_eq!(draft.typed_from.len(), 101);
    draft.remove_from("ada+tag@example.org");
    assert_eq!(draft.from.as_ref().unwrap().len(), 3);
}

/// Nobody reads "Enter one email address" after the first letter.
#[test]
fn a_sender_isnt_called_wrong_while_somebody_is_typing_it() {
    let mut draft = with_from();
    for typed in ["a", "ada@", "ada@ex ample"] {
        draft.type_from(typed, LIMITS);
        assert_eq!(draft.issue(Field::From, LIMITS), None, "{typed}");
        assert!(draft.rule(LIMITS).is_none(), "{typed}");
    }
    draft.end_from(LIMITS);
    assert_eq!(draft.issue(Field::From, LIMITS), Some(Invalid::From));
    draft.type_from("ada@example", LIMITS);
    assert_eq!(draft.issue(Field::From, LIMITS), None);
}

/// The services share these examples, so the page and they never disagree about an address.
#[test]
fn what_the_services_dont_take_as_an_address_isnt_taken_here() {
    for bad in recorded::matching()["invalid_addresses"]
        .as_array()
        .unwrap()
    {
        let bad = bad.as_str().unwrap();
        // The page parts a list itself, takes the address out of a display name and cuts spaces away.
        if bad.contains(',') || bad.contains('<') || bad.trim() != bad || bad.is_empty() {
            continue;
        }
        let mut draft = with_from();
        draft.type_from(bad, LIMITS);
        draft.end_from(LIMITS);
        assert_eq!(draft.from.as_deref(), Some(&[][..]), "{bad}");
        assert_eq!(
            draft.issue(Field::From, LIMITS),
            Some(Invalid::From),
            "{bad}"
        );
    }
}

#[test]
fn senders_and_subjects_match_as_in_the_services() {
    let matching = recorded::matching();
    let rule = Rule {
        from: vec![matching["address"].as_str().unwrap().into()],
        subject: None,
    };
    for one in matching["addresses"].as_array().unwrap() {
        let (from, counts) = (one[0].as_str().unwrap(), one[1].as_bool().unwrap());
        assert_eq!(rule.applies(from, ""), counts, "{from}");
    }
    for one in matching["subjects"].as_array().unwrap() {
        let rule = Rule {
            from: Vec::new(),
            subject: Some(one[1].as_str().unwrap().into()),
        };
        let subject = one[0].as_str().unwrap();
        assert_eq!(
            rule.applies("", subject),
            one[2].as_bool().unwrap(),
            "{one}"
        );
    }
}

#[test]
fn both_fields_have_to_match_in_the_same_message() {
    let mut rule = Rule {
        from: vec!["ada@example.org".into()],
        subject: Some("factura".into()),
    };
    assert!(rule.applies("ADA@example.org", "Re: FACTURA"));
    assert!(!rule.applies("Ada <ada@example.org>", "Re: FACTURA"));
    assert!(!rule.applies("ada+tag@example.org", "Re: FACTURA"));
    assert!(!rule.applies("ada@example.org", "Another email in the same conversation"));
    rule.subject = Some("café + 2".into());
    assert!(rule.applies("ada@example.org", "RE: CAFE\u{301} + 2"));
    assert!(!rule.applies("ada@example.org", "RE: cafe + 2"));
    assert!(!rule.applies("ada@example.org", "RE: café  2"));
}

#[test]
fn a_subject_is_one_line_and_an_empty_one_is_none() {
    let mut draft = Draft::default();
    draft.type_subject("Invoice");
    assert_eq!(draft.subject, None, "the field isn't there");
    draft.add(Field::Subject);
    draft.type_subject("Hi\nthere\u{7}");
    assert_eq!(draft.subject.as_ref().unwrap(), "Hi there ");
    draft.type_subject("  ");
    assert_eq!(draft.rule(LIMITS), Some(Rule::default()));
    draft.type_subject(&"ü".repeat(256));
    assert!(draft.rule(LIMITS).is_some());
    draft.type_subject(&"ü".repeat(257));
    assert_eq!(
        draft.issue(Field::Subject, LIMITS),
        Some(Invalid::SubjectTooLong(256))
    );
    assert!(draft.rule(LIMITS).is_none());
}

#[test]
fn more_senders_than_fit_stay_in_the_field() {
    let limits = Limits { from: 2, ..LIMITS };
    let mut draft = with_from();
    draft.type_from("a@example.org,b@example.org,c@example.org", limits);
    assert_eq!(draft.from.as_ref().unwrap().len(), 2);
    assert_eq!(draft.typed_from, "c@example.org");
    assert_eq!(draft.issue(Field::From, limits), Some(Invalid::TooMany(2)));
    assert!(draft.rule(limits).is_none());
    draft.type_from("", limits);
    assert!(draft.rule(limits).is_some(), "as many as fit are fine");
}
