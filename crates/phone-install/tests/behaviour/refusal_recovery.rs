use phone_install::{Event, Failure, NoYes, Refusal, State, What};

use crate::support::*;

#[test]
fn an_unusable_replacement_detail_cannot_open_another_review() {
    let original = review("compare.json", "prepare-update");
    let asked = asked_for(&original).unwrap();
    for (code, detail, expected) in [
        (
            "review_changed",
            Value::Null,
            State::Refused(Refusal::Changed),
        ),
        (
            "review_changed",
            json!({"review_id": "unrelated"}),
            State::Refused(Refusal::Changed),
        ),
        (
            "review_replaced",
            json!({"review_id": original["review_id"]}),
            State::Failed(Failure::Refused(Refusal::Replaced)),
        ),
    ] {
        let mut phone = Phone::with(&original);
        phone.reads();
        let old_yes = phone.yes();
        phone.event(Event::Yes(old_yes.clone()));
        let (id, _) = phone.apply();
        phone.ends(id, no(code, &detail));
        assert_eq!(phone.state(), expected, "{code}");
        assert_eq!(phone.page().asked, asked);
        assert!(phone.asks().is_empty(), "no usable successor in {code}");
        phone.event(Event::Yes(old_yes));
        assert!(phone.is_quiet());
    }
}

#[test]
fn a_refused_update_cannot_recover_as_add_or_as_permission_to_approve_here() {
    let original = review("compare.json", "prepare-update");
    let target = asked_for(&original).unwrap();
    let mut phone = Phone::with(&original);
    phone.reads();
    let old_yes = phone.yes();
    phone.event(Event::Yes(old_yes.clone()));
    let (id, saved) = phone.apply();
    phone.ends(
        id,
        no(
            "review_changed",
            &json!({"name": "@other/package", "version": "9.9.9"}),
        ),
    );
    assert_eq!(phone.state(), State::Refused(Refusal::Changed));
    assert_eq!(phone.page().asked, target);

    for (index, (file, case)) in [
        ("phone-checked.json", "phone-install"),
        ("phone-checked.json", "phone-approve-here"),
    ]
    .into_iter()
    .enumerate()
    {
        phone.event(Event::CheckAgain);
        let (id, args) = phone.ask("catalog.review_prepare");
        assert_eq!(
            args["change"],
            json!({"update": {"name": "@example/hello-skill", "version": "2.0.0"}})
        );
        assert_eq!(phone.asks()[0].1.computer, STUDIO);
        let mut wrong = review(file, case);
        wrong["review_id"] = json!(format!("wrong-review-{index}"));
        phone.replies(id, answer(&wrong));
        assert_eq!(phone.page().no_yes, Some(NoYes::NotWhatWasAsked));
        phone.says_yes();
        assert!(phone.is_quiet());
    }

    phone.event(Event::CheckAgain);
    let (id, _) = phone.ask("catalog.review_prepare");
    let mut replacement = original;
    replacement["review_id"] = json!("fresh-update-review");
    phone.replies(id, answer(&replacement));
    assert_eq!(
        phone.page().asked.what,
        What::Update {
            from: Some("1.0.0".to_owned())
        }
    );
    phone.reads();
    phone.event(Event::Yes(old_yes));
    assert!(phone.is_quiet());
    phone.says_yes();
    let (_, args) = phone.apply();
    assert_eq!(args["review_id"], "fresh-update-review");
    assert_ne!(args["request_key"], saved["request_key"]);
}

#[test]
fn an_unrecognized_apply_code_does_not_follow_the_review_id_in_its_detail() {
    let original = review("compare.json", "prepare-update");
    let mut phone = Phone::with(&original);
    phone.says_yes();
    let (id, sent) = phone.apply();
    phone.ends(
        id,
        no("a_future_refusal", &json!({"review_id": "unrelated"})),
    );
    let (_, status) = phone.ask("catalog.review_status");
    assert_eq!(status, json!({"request_key": sent["request_key"]}));
    assert_eq!(phone.asks().len(), 1);
    assert_eq!(phone.asks()[0].1.computer, STUDIO);
    assert_eq!(phone.page().review.unwrap().id, sent["review_id"]);
    assert!(phone.is_quiet());
}
