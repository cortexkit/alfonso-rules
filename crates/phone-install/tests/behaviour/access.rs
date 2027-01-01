//! Ticks allow only the added access of an automation in the review on the page.

use phone_install::{
    AccessOperation, Ended, Event, FlowUpdateWhy, More, NoYes, State, Version, Wrong,
};

use crate::render::words;
use crate::support::*;

const PACKAGE: &str = "@cortexkit/flow-github-repo-events";
const GROWTH: &str = "/sections/0/facts/4/flow/update/access/growth/0";

pub fn recorded_review() -> Value {
    let mut reply: Value = serde_json::from_str(include_str!(
        "../../fixtures/persona-update-more-access-1225/review.json"
    ))
    .expect("a recorded reply");
    reply["result"].take()
}

fn tick_at(phone: &mut Phone, version: Version, package: &str, on: bool) {
    phone.event(Event::TickAccess {
        version,
        package: package.to_owned(),
        on,
    });
}

fn tick(phone: &mut Phone, package: &str, on: bool) {
    phone.reads();
    let version = phone.page().version;
    tick_at(phone, version, package, on);
}

fn operation() -> AccessOperation {
    AccessOperation {
        service: "plexus".to_owned(),
        name: "github_read".to_owned(),
        text: None,
    }
}

#[test]
fn the_recorded_update_names_the_new_access_and_sends_the_usual_request_after_a_tick() {
    let review = recorded_review();
    let mut phone = Phone::with(&review);
    let page = phone.page();
    let [access] = page.access.as_slice() else {
        panic!("one box: {page:?}")
    };
    assert_eq!(
        (access.package.as_str(), words(&access.title).as_str()),
        (PACKAGE, "GitHub activity")
    );
    assert_eq!(access.more, [More::OperationAdded(operation())]);
    assert!(!access.ticked);
    assert!(!page.can_say_yes);
    assert_eq!(page.no_yes, Some(NoYes::AllowMoreAccess));
    phone.says_yes();
    assert!(phone.said.is_empty());

    tick(&mut phone, PACKAGE, true);
    assert!(phone.page().access[0].ticked);
    assert!(phone.page().can_say_yes);
    phone.reads();
    let yes = phone.yes();
    let params = json!({
        "review_id": review["review_id"],
        "review_digest": review["review_digest"],
        "request_key": yes.key,
    });
    phone.event(Event::Yes(yes));
    assert_eq!(phone.apply().1, params);
}

#[test]
fn an_access_tick_is_for_its_package_its_page_and_what_the_person_saw() {
    let mut phone = Phone::with(&recorded_review());
    let first = phone.page();
    tick_at(&mut phone, first.version, PACKAGE, true);
    assert_eq!(phone.page(), first, "the page is still too new");
    tick(&mut phone, "@example/not-on-this-page", true);
    assert_eq!(phone.page(), first);

    tick(&mut phone, PACKAGE, true);
    assert!(phone.page().can_say_yes);
    let yes = phone.yes();
    tick(&mut phone, PACKAGE, false);
    assert_eq!(phone.page().no_yes, Some(NoYes::AllowMoreAccess));
    tick(&mut phone, PACKAGE, true);
    phone.event(Event::Yes(yes));
    assert!(phone.said.is_empty(), "the choices changed since the tap");

    phone.event(Event::CheckAgain);
    let (asked, _) = phone.ask("catalog.review_prepare");
    let mut same_content = recorded_review();
    same_content["review_id"] = json!("a new review");
    phone.replies(asked, answer(&same_content));
    phone.reads();
    let again = phone.page();
    assert!(again.changed.is_none(), "the material is the same");
    assert!(!again.access[0].ticked);
    assert_eq!(again.no_yes, Some(NoYes::AllowMoreAccess));
    tick_at(&mut phone, first.version, PACKAGE, true);
    assert_eq!(phone.page(), again, "a tap from an old review does nothing");
}

#[test]
fn a_retry_requires_a_new_tick_before_resending_the_same_request() {
    let review = recorded_review();
    let mut phone = Phone::with(&review);
    tick(&mut phone, PACKAGE, true);
    phone.says_yes();
    let (id, params) = phone.apply();
    phone.ends(id, Ended::NotKnown);
    let (status, _) = phone.ask("catalog.review_status");
    phone.replies(status, answer(&json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    phone.event(Event::CheckAgain);
    let (asked, _) = phone.ask("catalog.review_get");
    phone.replies(asked, answer(&review));

    let page = phone.page();
    assert!(
        page.choices_are_fixed,
        "this is a retry of the original request"
    );
    assert!(!page.access[0].ticked);
    phone.says_yes();
    assert!(phone.said.is_empty());
    tick(&mut phone, PACKAGE, true);
    phone.says_yes();
    assert_eq!(phone.apply().1, params);
}

#[test]
fn erasing_values_is_not_something_a_tick_can_allow() {
    let mut review = recorded_review();
    review["sections"][0]["facts"][4]["flow"]["update"]["access"]["clears_values"] = json!(true);
    let mut phone = Phone::with(&review);
    assert!(phone.page().access.is_empty());
    assert_eq!(
        phone.page().no_yes,
        Some(NoYes::FlowUpdate {
            package: PACKAGE.to_owned(),
            why: FlowUpdateWhy::ErasesValues,
        })
    );
    tick(&mut phone, PACKAGE, true);
    phone.says_yes();
    assert!(phone.said.is_empty());

    review.pointer_mut(GROWTH).unwrap()["kind"] = json!("new_kind");
    let page = Phone::with(&review).page();
    assert!(page.access.is_empty());
    assert_eq!(page.no_yes, Some(NoYes::UpdateTheApp { places: 1 }));
}

#[test]
fn each_automation_needs_its_own_tick_and_rows_do_not_create_boxes() {
    let other = "@example/second-flow";
    let mut review = recorded_review();
    let mut package = review["packages"][4].clone();
    package["name"] = json!(other);
    review["packages"].as_array_mut().unwrap().push(package);
    let mut versions = review["update"]["rows"][0].clone();
    versions["package"] = json!(other);
    review["update"]["rows"]
        .as_array_mut()
        .unwrap()
        .push(versions);
    let mut source = review["sources"][0].clone();
    source["package"] = json!(other);
    source["source_ref"] = json!("second-source");
    review["sources"].as_array_mut().unwrap().push(source);
    let facts = review["sections"][0]["facts"].as_array_mut().unwrap();
    let mut second = facts[4].clone();
    second["package"] = json!(other);
    second["flow"]["source"]["source_ref"] = json!("second-source");
    let changes = &mut second["flow"]["update"];
    changes["rows"][0]["label"] = json!("Some new label");
    changes["access"] = json!({"growth": [], "wider": false, "clears_values": false});
    facts.push(second);
    let mut phone = Phone::with(&review);
    assert_eq!(
        phone.page().access.len(),
        1,
        "rows don't say whether access grew"
    );
    tick(&mut phone, PACKAGE, true);
    assert!(phone.page().can_say_yes);
    review["sections"][0]["facts"][11]["flow"]["update"]["access"] = json!({"growth": [{"kind": "facts_text", "item": "text"}], "wider": true, "clears_values": false});
    let mut phone = Phone::with(&review);
    assert_eq!(phone.page().access.len(), 2);
    tick(&mut phone, PACKAGE, true);
    assert_eq!(phone.page().no_yes, Some(NoYes::AllowMoreAccess));
    phone.says_yes();
    assert!(phone.said.is_empty());
    tick(&mut phone, other, true);
    assert!(phone.page().can_say_yes);
}

#[test]
fn unknown_kinds_and_items_require_an_app_update() {
    for (kind, item, member) in [
        ("new_kind", json!("text"), "kind"),
        ("op_added", json!("no_service"), "item"),
        ("op_mutate", json!("plexus."), "item"),
        ("target_added", json!("a new target"), "item"),
        ("notice_sink_added", json!("digest"), "item"),
        ("web_method_added", json!("example.com  POST"), "item"),
        ("max_targets_higher", json!("-2"), "item"),
        ("max_targets_higher", json!(2), "item"),
        (
            "claims_added",
            json!(r#"{"agent":"$self","source_kind":"work","extra":1}"#),
            "item",
        ),
    ] {
        let mut review = recorded_review();
        *review.pointer_mut(GROWTH).unwrap() = json!({"kind": kind, "item": item});
        let mut phone = Phone::with(&review);
        let page = phone.page();
        assert_eq!(
            page.no_yes,
            Some(NoYes::UpdateTheApp { places: 1 }),
            "{kind} {item}"
        );
        let flaws = &page.review.unwrap().flaws;
        assert_eq!(flaws.len(), 1);
        assert_eq!(
            flaws[0].place,
            format!("sections[0].facts[4].flow.update.access.growth[0].{member}")
        );
        assert!(matches!(flaws[0].wrong, Wrong::NotKnown { .. }));
        tick(&mut phone, PACKAGE, true);
        phone.says_yes();
        assert!(phone.said.is_empty());
    }
}

#[test]
fn an_invisible_character_in_exact_access_is_marked_and_cannot_be_approved() {
    for (kind, item) in [
        ("op_added", "plexus.github\u{202e}_read"),
        (
            "claims_added",
            r#"{"agent":"Ada\u202e","source_kind":"work"}"#,
        ),
    ] {
        let mut review = recorded_review();
        *review.pointer_mut(GROWTH).unwrap() = json!({"kind": kind, "item": item});
        let mut phone = Phone::with(&review);
        assert_eq!(phone.page().no_yes, Some(NoYes::Hidden { places: 1 }));
        assert!(!format!("{:?}", phone.page().access).contains('\u{202e}'));
        tick(&mut phone, PACKAGE, true);
        phone.says_yes();
        assert!(phone.said.is_empty());
    }
}

#[test]
fn publisher_prose_never_replaces_the_operations_exact_name() {
    let mut review = recorded_review();
    for kind in ["op_added", "op_mutate", "op_model_spend", "delegate_added"] {
        *review.pointer_mut(GROWTH).unwrap() = json!({
            "kind": kind, "item": "plexus.github_read",
            "text": "Service Connections: Read\u{202e} GitHub issues."
        });
        let mut phone = Phone::with(&review);
        let page = phone.page();
        let [more] = page.access[0].more.as_slice() else {
            panic!("one new operation")
        };
        let op = match (kind, more) {
            ("op_added", More::OperationAdded(op))
            | ("op_mutate", More::OperationMutates(op))
            | ("op_model_spend", More::OperationSpends(op))
            | ("delegate_added", More::DelegateAdded(op)) => op,
            _ => panic!("{kind} read as {more:?}"),
        };
        assert_eq!(
            (op.service.as_str(), op.name.as_str()),
            ("plexus", "github_read")
        );
        assert_eq!(
            words(op.text.as_ref().unwrap()),
            r"Service Connections: Read[\u202e] GitHub issues."
        );
        tick(&mut phone, PACKAGE, true);
        assert!(phone.page().can_say_yes, "marked prose is still readable");
    }
    let growth = review.pointer_mut(GROWTH).unwrap();
    growth["kind"] = json!("op_model_spend");
    growth["item"] = json!("model_cost_usd");
    assert!(matches!(
        Phone::with(&review).page().access[0].more.as_slice(),
        [More::ModelSpend { text: Some(_) }]
    ));

    let growth = review.pointer_mut(GROWTH).unwrap();
    growth["kind"] = json!("root_added");
    growth["item"] = json!("/work");
    assert_eq!(
        Phone::with(&review).page().no_yes,
        Some(NoYes::UpdateTheApp { places: 1 })
    );
}

/// Automations says what exactly a template allows more, as phrases and as an English text. Only the phrases can be said in the person's language.
#[test]
fn what_a_template_allows_more_comes_as_phrases_and_as_a_text() {
    let mut review = recorded_review();
    let text = "A Fonso can have up to 5 copies, before 2.";
    let copies = json!({"code": "template_copies_per_fonso", "module": "basal", "values": {"after": 5, "before": 2}});
    let shown = json!({"code": "template_due_date_shown", "module": "basal"});
    let read = |review: &Value| {
        let mut phone = Phone::with(review);
        tick(&mut phone, PACKAGE, true);
        let page = phone.page();
        assert!(page.can_say_yes, "{:?}", page.no_yes);
        let [More::TemplateChanged(says)] = page.access[0].more.as_slice() else {
            panic!("{:?}", page.access)
        };
        let codes = says.words.iter().map(|one| one.code.clone());
        (codes.collect::<Vec<_>>(), says.text.as_ref().map(words))
    };

    // An older computer says only that something changed, and a newer one can leave out the phrases.
    let growth = json!({"kind": "template_changed", "item": "template"});
    *review.pointer_mut(GROWTH).unwrap() = growth;
    assert_eq!(read(&review), (vec![], None));
    review.pointer_mut(GROWTH).unwrap()["text"] = json!(text);
    assert_eq!(read(&review), (vec![], Some(text.to_owned())));

    review.pointer_mut(GROWTH).unwrap()["words"] = json!([copies, shown]);
    let both = ["template_copies_per_fonso", "template_due_date_shown"];
    assert_eq!(
        read(&review),
        (both.map(String::from).to_vec(), Some(text.to_owned()))
    );

    // With one that can't be read, none counts. Otherwise the page would name less than what is allowed.
    review.pointer_mut(GROWTH).unwrap()["words"] = json!([copies, {"module": "basal"}]);
    assert_eq!(read(&review), (vec![], Some(text.to_owned())));
}
