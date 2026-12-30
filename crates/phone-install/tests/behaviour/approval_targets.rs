use phone_install::{Action, Event, NoYes, State, Status, What};

use crate::support::*;

#[test]
fn local_approval_cannot_add_packages_change_picks_or_approve_another_release() {
    let original = review("approve-here.json", "phone-prepare");
    let asked = asked_for(&original).unwrap();
    let mut phone = Phone::new();
    phone.event(Event::Open(asked.clone()));
    let (id, params) = phone.ask("catalog.review_prepare");
    assert_eq!(
        params["change"],
        json!({"approve_here": {"name": "@example/persona-cto", "version": "1.0.0"}})
    );
    assert_eq!(phone.asks()[0].1.computer, STUDIO);
    phone.replies(id, answer(&original));
    let page = phone.page().review.unwrap();
    assert!(
        page.packages
            .iter()
            .any(|package| package.name == "@example/flow-board-tidy"
                && package.status == Status::Present
                && package.needs_approval_here)
    );
    phone.says_yes();
    let (_, applied) = phone.apply();
    assert_eq!(applied["review_id"], original["review_id"]);
    assert_eq!(applied["review_digest"], original["review_digest"]);
    assert!(applied.get("selections").is_none());

    let mut different_release = original.clone();
    different_release["subject"]["version"] = json!("1.0.1");
    different_release["change"]["approve_here"]["version"] = json!("1.0.1");
    for package in different_release["packages"].as_array_mut().unwrap() {
        if package["name"] == "@example/persona-cto" {
            package["version"] = json!("1.0.1");
        }
    }
    let mut adds = original.clone();
    let add_review = review("sections.json", "phone-install-with-picks");
    let mut new_package = add_review["packages"][0].clone();
    new_package["name"] = json!("@example/new-flow");
    adds["packages"].as_array_mut().unwrap().push(new_package);
    let mut picks = original.clone();
    picks["picks"] = add_review["picks"].clone();
    let mut omits_flow = original.clone();
    omits_flow["sections"] = json!([]);
    for (case, reply, wrong_target) in [
        ("other installed release", different_release, true),
        ("an added package", adds, false),
        ("new choices", picks, false),
        ("marked flow not disclosed", omits_flow, false),
    ] {
        let mut phone = Phone::new();
        phone.opens_as(asked.clone(), &reply);
        let page = phone.page();
        if wrong_target {
            assert_eq!(page.no_yes, Some(NoYes::NotWhatWasAsked), "{case}");
        } else {
            assert!(
                matches!(page.no_yes, Some(NoYes::NotClear { .. })),
                "{case}"
            );
        }
        phone.says_yes();
        assert!(phone.is_quiet(), "{case}");
    }
}

#[test]
fn add_of_a_present_dependency_is_an_add_not_a_local_approval() {
    let mut dependency = review("phone-checked.json", "phone-approve-here");
    let approved = dependency.clone();
    dependency["change"] = json!({"add": {"name": "@example/hello-skill", "version": "2.0.0"}});
    let package = &mut dependency["packages"][0];
    package.as_object_mut().unwrap().remove("approval_here");
    package["parents"] = json!(["@example/plugin-parent"]);

    let mut phone = Phone::new();
    let asked = asked_for(&dependency).unwrap();
    assert_eq!(asked.what, What::Add);
    phone.opens_as(asked.clone(), &dependency);
    let shown = phone.page().review.unwrap();
    assert_eq!(shown.packages[0].status, Status::Present);
    assert!(!shown.packages[0].needs_approval_here);
    assert_eq!(phone.page().no_yes, None);
    phone.says_yes();
    assert_eq!(phone.state(), State::Saving);
    assert!(
        phone
            .said
            .iter()
            .any(|action| matches!(action, Action::Apply { call, .. }
        if call.operation == "catalog.review_apply_checked" && call.computer == STUDIO))
    );
    let (_, args) = phone.apply();
    assert_eq!(args["review_id"], dependency["review_id"]);
    assert_eq!(args["review_digest"], dependency["review_digest"]);

    phone.event(Event::Close);
    let mut phone = Phone::new();
    phone.opens_as(asked, &approved);
    assert_eq!(phone.page().no_yes, Some(NoYes::NotWhatWasAsked));
    phone.says_yes();
    assert!(phone.is_quiet(), "an approval cannot stand in for the add");
}
