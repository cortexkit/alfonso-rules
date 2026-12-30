use phone_install::{Event, NoYes, State, TextContent, TextState, Wrong};

use crate::render::words;
use crate::support::*;
use crate::texts::{opens_files, opens_source, piece, reads_all, shown, with_program};

#[test]
fn one_mebibyte_is_read_and_a_split_utf8_scalar_survives_the_join() {
    let program = format!(
        "{}aaaé\n{}xx\nlast();",
        "a();\n".repeat(3_276),
        "b();\n".repeat(206_436)
    );
    assert_eq!(program.len(), 1_048_576);
    let reviewed = with_program(&program);
    let mut phone = Phone::with(&reviewed);
    opens_source(&mut phone);
    assert_eq!(reads_all(&mut phone, &reviewed, program.as_bytes()), 64);
    let text = shown(&phone).expect("joined source");
    let TextContent::Source { text, .. } = text.content else {
        panic!("source, not files")
    };
    assert_eq!(words(&text).replace(" / ", "\n"), program);
    assert_eq!(phone.page().text.unwrap().state, TextState::Ready);

    let oversized = with_program(&(program + "!"));
    let mut phone = Phone::with(&oversized);
    let page = phone.page();
    assert!(matches!(page.no_yes, Some(NoYes::NotClear { .. })));
    assert!(page.review.unwrap().flaws.iter().any(|flaw| flaw.place
        == "sections[0].facts[0].flow.source.bytes"
        && flaw.wrong == Wrong::NotReadable));
    phone.says_yes();
    assert!(phone.is_quiet());
}

#[test]
fn an_old_source_reply_cannot_fill_the_child_of_a_new_review() {
    let first = with_program("first();\n");
    let mut second = with_program("second();\n");
    second["review_id"] = json!("second-source-review");
    second["sources"][0]["source_ref"] = json!("second-source");
    second["sections"][0]["facts"][0]["flow"]["source"]["source_ref"] = json!("second-source");
    let mut phone = Phone::with(&first);
    opens_source(&mut phone);
    let (old, old_params) = phone.ask("catalog.review_source");
    assert_eq!(old_params["source_ref"], first["sources"][0]["source_ref"]);
    phone.event(Event::CloseText);
    phone.event(Event::Close);
    phone.opens(&second);
    opens_source(&mut phone);
    let (new, args) = phone.ask("catalog.review_source");
    assert_eq!(args["review_id"], "second-source-review");
    assert_eq!(args["source_ref"], "second-source");
    let untouched = phone.page().text;
    phone.replies(old, answer(&piece(&first, b"first();\n", 0)));
    assert_eq!(phone.state(), State::Reviewing);
    assert_eq!(phone.page().text, untouched);
    assert!(shown(&phone).is_none());
    phone.replies(new, answer(&piece(&second, b"second();\n", 0)));
    assert!(
        matches!(shown(&phone).unwrap().content, TextContent::Source { text, .. }
        if words(&text).replace(" / ", "\n") == "second();\n")
    );
}

#[test]
fn a_comparison_callback_stays_with_its_original_reviewed_archive_pair() {
    const SKILL: &str = "@example/hello-skill";
    let first = review("compare.json", "prepare-update");
    let mut second = first.clone();
    second["review_id"] = json!("second-comparison-review");
    let another_archive = "cb".repeat(32);
    second["update"]["rows"][0]["to"]["archive_sha256"] = json!(another_archive);
    let comparison = exchange("compare.json", "compare");
    let mut phone = Phone::with(&first);
    opens_files(&mut phone, SKILL);
    let (old, args) = phone.ask("catalog.review_compare");
    assert_eq!(args["review_id"], first["review_id"]);
    phone.event(Event::CloseText);
    phone.event(Event::Close);
    phone.opens(&second);
    let review = phone.page().review.unwrap();
    let reviewed = &review.update.as_ref().unwrap().files[0];
    assert_eq!(reviewed.package, SKILL);
    assert_eq!(
        reviewed.before.digest,
        first["update"]["rows"][0]["from"]["archive_sha256"]
    );
    assert_eq!(reviewed.after.digest, another_archive);
    assert_ne!(
        reviewed.after.digest,
        first["update"]["rows"][0]["to"]["archive_sha256"]
    );
    opens_files(&mut phone, SKILL);
    let (new, args) = phone.ask("catalog.review_compare");
    assert_eq!(
        args,
        json!({"review_id": "second-comparison-review", "package": SKILL})
    );
    let child = phone.page().text.unwrap();
    phone.replies(old, comparison.to_reply());
    assert_eq!(phone.page().text, Some(child.clone()));
    assert!(shown(&phone).is_none());
    phone.replies(new, comparison.to_reply());
    let shown = shown(&phone).expect("the current answer fills the child");
    assert_eq!(shown.id, child.id);
    assert!(matches!(shown.content, TextContent::Files(files) if !files.files.is_empty()));
}

#[test]
fn a_closed_source_child_cannot_publish_into_its_reopened_copy() {
    let program = "from_the_review();\n";
    let review = with_program(program);
    let mut phone = Phone::with(&review);
    opens_source(&mut phone);
    let (old, _) = phone.ask("catalog.review_source");
    let closed = phone.page().text.unwrap().id;
    phone.event(Event::CloseText);
    assert_eq!(phone.page().text, None);

    opens_source(&mut phone);
    let (current, _) = phone.ask("catalog.review_source");
    let reopened = phone.page().text.unwrap();
    assert_ne!(old, current);
    assert_ne!(closed, reopened.id);
    phone.replies(old, answer(&piece(&review, program.as_bytes(), 0)));
    assert!(
        shown(&phone).is_none(),
        "the closed child's reply published text in the reopened child"
    );
    assert_eq!(phone.page().text, Some(reopened.clone()));
    phone.replies(current, answer(&piece(&review, program.as_bytes(), 0)));
    assert_eq!(shown(&phone).unwrap().id, reopened.id);
}

#[test]
fn a_closed_comparison_child_cannot_publish_into_its_reopened_copy() {
    const SKILL: &str = "@example/hello-skill";
    let review = review("compare.json", "prepare-update");
    let comparison = exchange("compare.json", "compare");
    let mut phone = Phone::with(&review);
    opens_files(&mut phone, SKILL);
    let (old, _) = phone.ask("catalog.review_compare");
    let closed = phone.page().text.unwrap().id;
    phone.event(Event::CloseText);
    assert_eq!(phone.page().text, None);

    opens_files(&mut phone, SKILL);
    let (current, _) = phone.ask("catalog.review_compare");
    let reopened = phone.page().text.unwrap();
    assert_ne!(old, current);
    assert_ne!(closed, reopened.id);
    phone.replies(old, comparison.to_reply());
    assert!(
        shown(&phone).is_none(),
        "the closed child's reply published files in the reopened child"
    );
    assert_eq!(phone.page().text, Some(reopened.clone()));
    phone.replies(current, comparison.to_reply());
    assert_eq!(shown(&phone).unwrap().id, reopened.id);
}
