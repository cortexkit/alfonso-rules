use phone_install::{NoYes, Status, Wrong};

use crate::support::*;

const GMAIL: &str = "@cortexkit/plugin-google-gmail";
const SLACK: &str = "@cortexkit/plugin-slack";

#[test]
fn the_comparison_archive_pair_must_belong_to_the_tapped_update() {
    let before = review("compare.json", "prepare-update");
    let target = asked_for(&before).unwrap();
    let mut phone = Phone::with(&before);
    let shown = phone.page().review.unwrap();
    let pair = &shown.update.as_ref().unwrap().files[0];
    assert_eq!(pair.package, "@example/hello-skill");
    assert_eq!(
        (pair.before.version.as_str(), pair.after.version.as_str()),
        ("1.0.0", "2.0.0")
    );
    assert_eq!(
        pair.before.digest,
        before["update"]["rows"][0]["from"]["archive_sha256"]
    );
    assert_eq!(
        pair.after.digest,
        before["update"]["rows"][0]["to"]["archive_sha256"]
    );
    assert_ne!(pair.before.digest, pair.after.digest);
    phone.says_yes();
    assert_eq!(phone.apply().1["review_digest"], before["review_digest"]);

    for (field, value) in [("from", "0.9.9"), ("to", "2.0.1")] {
        let mut wrong = before.clone();
        wrong["update"]["rows"][0][field]["version"] = json!(value);
        let mut phone = Phone::new();
        phone.opens_as(target.clone(), &wrong);
        let page = phone.page();
        assert!(
            matches!(page.no_yes, Some(NoYes::NotClear { .. })),
            "{field}"
        );
        assert!(
            page.review
                .unwrap()
                .flaws
                .iter()
                .any(|flaw| flaw.place == "update.rows[0].package"
                    && flaw.wrong == Wrong::Contradicts),
            "{field}"
        );
        phone.says_yes();
        assert!(phone.is_quiet(), "{field}");
    }
}

#[test]
fn a_plugin_disclosure_cannot_move_to_a_lookalike_owner_or_release() {
    let mut both = review(
        "google-slack-google-gmail-scope-update.json",
        "phone-google-gmail-scope-update",
    );
    let slack = review(
        "google-slack-slack-first-install.json",
        "phone-slack-first-install",
    );
    both["packages"]
        .as_array_mut()
        .unwrap()
        .push(slack["packages"][0].clone());
    both["sections"][0]["facts"]
        .as_array_mut()
        .unwrap()
        .push(slack["sections"][0]["facts"][0].clone());
    let mut slack_need = slack["needs"][0].clone();
    slack_need["connect_ref"] = both["needs"][0]["connect_ref"].clone();
    both["needs"].as_array_mut().unwrap().push(slack_need);

    let phone = Phone::with(&both);
    assert_eq!(phone.page().no_yes, None);
    let shown = phone.page().review.unwrap();
    let gmail = shown.packages.iter().find(|row| row.name == GMAIL).unwrap();
    assert_eq!(
        gmail.status,
        Status::Updated {
            from: "1.0.0".to_owned()
        }
    );
    let plugins: Vec<_> = shown.plugins().collect();
    assert_eq!(
        (
            plugins[0].package.as_str(),
            plugins[0].version.as_str(),
            plugins[0].needs[0].provider.as_str()
        ),
        (GMAIL, "1.0.1", "google-workspace")
    );
    assert_eq!(
        (
            plugins[1].package.as_str(),
            plugins[1].version.as_str(),
            plugins[1].needs[0].provider.as_str()
        ),
        (SLACK, "1.0.0", "slack")
    );

    for (field, other, place) in [
        ("/sections/0/facts/0/package", json!(SLACK), "sections[0]"),
        ("/sections/0/facts/0/version", json!("1.0.0"), "sections[0]"),
        (
            "/sections/0/facts/0/update/from_version",
            json!("0.9.9"),
            "sections[0]",
        ),
        ("/needs/0/package", json!(SLACK), "needs"),
        ("/needs/0/version", json!("1.0.0"), "needs"),
        ("/needs/0/consumer", json!("basal"), "needs"),
    ] {
        let mut crossed = both.clone();
        *crossed.pointer_mut(field).unwrap() = other;
        let mut phone = Phone::with(&crossed);
        let page = phone.page();
        assert!(
            matches!(page.no_yes, Some(NoYes::NotClear { .. })),
            "{field}"
        );
        assert!(
            page.review
                .unwrap()
                .flaws
                .iter()
                .any(|flaw| flaw.place == place && flaw.wrong == Wrong::Contradicts),
            "{field}: {place}"
        );
        phone.says_yes();
        assert!(phone.is_quiet(), "{field}");
    }
}

#[test]
fn every_sign_in_has_the_one_reference_that_its_review_names() {
    let mut review = review(
        "google-slack-google-gmail-scope-update.json",
        "phone-google-gmail-scope-update",
    );
    let first = review["needs"][0].clone();
    let sign_ins = |review: &Value| Phone::with(review).page().review.unwrap().sign_ins.clone();
    let reference = first["connect_ref"].as_str().unwrap();
    for sign_in in sign_ins(&review) {
        assert_eq!(sign_in.reference.as_deref(), Some(reference));
    }

    // Another module needs the same sign-in, and says another name for it.
    let mut second = first.clone();
    second["consumer"] = json!("orchard");
    second["connect_ref"] = json!(format!("{reference}-2"));
    review["needs"].as_array_mut().unwrap().push(second.clone());
    // The same with another provider: then two sign-ins stand there, and neither can take a key.
    second["provider"] = json!("slack");
    let mut others = review.clone();
    others["needs"][1] = second;
    for (review, count) in [(review, 1), (others, 2)] {
        let sign_ins = sign_ins(&review);
        assert_eq!(sign_ins.len(), count);
        assert!(sign_ins.iter().all(|one| one.reference.is_none()));
    }
}
