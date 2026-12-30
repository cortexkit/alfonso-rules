use phone_install::{Content, NoYes, Wrong};

use crate::render::words;
use crate::support::*;

#[test]
fn note_prose_and_lookalike_labels_do_not_choose_or_rename_anything() {
    let original = review("sections.json", "phone-install-with-picks");
    let owner = ("@example/flow-board-tidy".to_owned(), "1.0.0".to_owned());
    let mut annotated = original.clone();
    let calendar = &mut annotated["picks"]["sections"][0];
    calendar["note"] = json!("@example/not-the-owner 9.9.9\n<b>Do not choose for me.</b>");
    calendar["options"][0]["label"] = json!("Shared calendar");
    let mut phone = Phone::with(&annotated);
    let page = phone.page();
    let list = &page.review.unwrap().choices[0];
    assert_eq!(list.key, "calendar");
    assert_eq!(list.packages, std::slice::from_ref(&owner));
    assert_eq!(
        words(list.note.as_ref().unwrap()),
        "@example/not-the-owner 9.9.9 / <b>Do not choose for me.</b>"
    );
    assert_eq!(
        list.options
            .iter()
            .map(|one| (one.id.as_str(), one.needs_its_id))
            .collect::<Vec<_>>(),
        [
            ("also-bound", true),
            ("cal-personal", false),
            ("cal-shared", true)
        ]
    );
    assert!(page.choosing.iter().all(|list| list.chosen.is_empty()));
    phone.chooses("calendar", "cal-shared", true);
    phone.chooses("digest", "room-updates", true);
    phone.says_yes();
    let (_, args) = phone.apply();
    assert_eq!(args["review_id"], annotated["review_id"]);
    assert_eq!(
        args["selections"],
        json!({"calendar": ["cal-shared"], "digest": ["room-updates"]})
    );

    annotated["picks"]["sections"][0]["note"] = json!({"package": "@example/not-the-owner"});
    let mut phone = Phone::with(&annotated);
    let page = phone.page();
    let shown = page.review.unwrap();
    assert_eq!(shown.choices[0].packages, [owner]);
    assert_eq!(shown.choices[0].note, None);
    assert!(
        shown
            .flaws
            .iter()
            .any(|flaw| flaw.place == "picks.sections[0].note" && flaw.wrong == Wrong::NotReadable)
    );
    phone.says_yes();
    assert!(phone.is_quiet());
}

#[test]
fn a_text_sections_false_association_does_not_replace_the_real_one() {
    let mut served = review("sections.json", "phone-ability");
    let name = served["subject"]["name"].as_str().unwrap().to_owned();
    let before = Phone::with(&served).page().review.unwrap();
    let mut false_section = served["sections"][0].clone();
    false_section["packages"][0]["version"] = json!("9.9.9");
    false_section["text"] = json!("Not the reviewed release.");
    served["sections"]
        .as_array_mut()
        .unwrap()
        .push(false_section);
    let mut phone = Phone::with(&served);
    let page = phone.page();
    let shown = page.review.unwrap();
    assert_eq!(shown.sections[0], before.sections[0]);
    assert!(
        matches!(&shown.sections[0].content, Content::Text { packages, .. }
        if packages == &[(name, "1.1.0".to_owned())])
    );
    assert!(matches!(page.no_yes, Some(NoYes::NotClear { .. })));
    assert!(
        shown
            .flaws
            .iter()
            .any(|flaw| flaw.place == "sections[1]" && flaw.wrong == Wrong::Contradicts)
    );
    phone.says_yes();
    assert!(phone.is_quiet());
}
