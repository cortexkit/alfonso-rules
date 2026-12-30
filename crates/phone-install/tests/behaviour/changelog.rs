//! What publishers say about new versions stands on the page, and nothing depends on it: no yes, no choice and no request.

use phone_install::{Changelog, Ended, Event, NoYes, Page, State, Wrong};

use crate::render::words;
use crate::support::*;

const FILE: &str = "review-changelog.json";

/// An update of `skill-notes` from 1.0.0 to 1.0.3 that also updates `skill-format`. Both have notes.
fn update() -> Value {
    review(FILE, "prepare-update-with-changelog")
}

/// A first installation of `skill-fresh` 1.0.3.
fn install() -> Value {
    review(FILE, "prepare-install-with-changelog")
}

fn without_notes(review: &Value) -> Value {
    let mut review = review.clone();
    for package in review["packages"].as_array_mut().expect("packages") {
        package.as_object_mut().expect("one").remove("changelog");
    }
    review
}

fn notes_of(page: &Page) -> Vec<Option<Changelog>> {
    let review = page.review.as_ref().expect("a review");
    let packages = review.packages.iter();
    packages.map(|package| package.changelog.clone()).collect()
}

/// The page with these notes for the last package, which is the one that was tapped. Whatever they are, there's a yes.
fn with(review: &Value, changelog: Value) -> Option<Changelog> {
    let mut review = review.clone();
    let packages = review["packages"].as_array_mut().expect("packages");
    packages.last_mut().expect("one")["changelog"] = changelog;
    let page = Phone::with(&review).page();
    assert_eq!(page.review.as_ref().expect("a review").flaws, []);
    assert_eq!((&page.state, &page.no_yes), (&State::Reviewing, &None));
    assert!(page.can_say_yes);
    notes_of(&page).pop().expect("a package")
}

fn entry(version: &str) -> Value {
    json!({"version": version, "changes": ["Small fixes."]})
}

fn notes(entries: &[Value]) -> Value {
    json!({"source": "publisher", "entries": entries, "earlier_missing": false})
}

#[test]
fn the_recorded_notes_stand_with_their_packages() {
    let page = Phone::with(&update()).page();
    let shown = notes_of(&page).into_iter().map(|notes| {
        let notes = notes.expect("notes");
        let entries = notes.entries.iter().map(|entry| {
            let changes = entry.changes.iter().map(words).collect::<Vec<_>>();
            (entry.version.clone(), changes)
        });
        (entries.collect::<Vec<_>>(), notes.earlier_are_missing)
    });
    let one = |version: &str, change: &str| (version.to_owned(), vec![change.to_owned()]);
    assert_eq!(
        shown.collect::<Vec<_>>(),
        [
            (vec![one("1.0.3", "Preserve list indentation.")], false),
            (
                vec![
                    one("1.0.3", "Clarify the meeting summary."),
                    one("1.0.2", "Keep headings consistent."),
                ],
                true
            ),
        ]
    );
    let page = Phone::with(&install()).page();
    let notes = notes_of(&page).pop().flatten().expect("notes");
    assert_eq!(notes.entries.len(), 1);
    assert!(!notes.earlier_are_missing);
}

/// The same person does the same with the review with its notes and without them. Everything that leaves the phone is the same, letter by
/// letter, and also what it writes down.
#[test]
fn notes_change_neither_the_yes_nor_the_request_nor_the_record() {
    let mut with_a_choice = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-one_of_three-prepare",
    );
    let its = with_a_choice["packages"].as_array_mut().expect("packages");
    let its = (its.iter_mut())
        .find(|its| its["status"] == "updated")
        .expect("an update");
    let version = its["version"].as_str().expect("a version").to_owned();
    its["changelog"] = notes(&[entry(&version)]);
    for review in [update(), install(), with_a_choice] {
        let plain = without_notes(&review);
        assert_ne!(review, plain);
        let [one, other] = [&review, &plain].map(|review| {
            let mut phone = Phone::with(review);
            let page = phone.page();
            let has_notes = notes_of(&page).iter().any(Option::is_some);
            phone.reads();
            let before = phone.page();
            // Whatever is to be chosen is chosen the same way.
            let lists = before.review.as_ref().expect("a review").choices.clone();
            for list in &lists {
                let chosen = before.choosing.iter().find(|its| its.list == list.key);
                let chosen = chosen.map(|its| its.chosen.clone()).unwrap_or_default();
                if let Some(option) = list.options.iter().find(|it| !chosen.contains(&it.id)) {
                    phone.chooses(&list.key, &option.id, true);
                }
            }
            let page = phone.page();
            let facts = (
                page.choosing.clone(),
                page.access.clone(),
                page.no_yes.clone(),
                page.can_say_yes,
                page.asks_twice,
                page.version,
                page.review.as_ref().expect("a review").digest.clone(),
            );
            phone.says_yes();
            let sent = format!("{:?}", phone.said);
            assert!(!sent.contains("changelog") && !sent.contains("Small fixes"));
            assert!(!sent.contains("Clarify the meeting summary"));
            (has_notes, facts, phone.said.clone(), phone.records.clone())
        });
        assert!(one.0 && !other.0);
        assert_eq!(one.1, other.1);
        assert_eq!(one.2, other.2);
        assert_eq!(one.3, other.3);
        assert!(!one.3.is_empty(), "the yes was given");
    }
}

/// The review of a lost request comes back from a computer that sends no notes any more. It's still the same one, and so is the request.
#[test]
fn a_review_that_comes_back_without_its_notes_is_the_same_one() {
    let mut phone = Phone::with(&update());
    phone.says_yes();
    let (id, first) = phone.apply();
    phone.ends(id, Ended::NotKnown);
    let (id, _) = phone.ask("catalog.review_status");
    phone.replies(id, answer(&json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    phone.event(Event::CheckAgain);
    let (id, _) = phone.ask("catalog.review_get");
    phone.replies(id, answer(&review(FILE, "get-without-changelog")));
    let page = phone.page();
    assert_eq!(
        (&page.state, page.choices_are_fixed),
        (&State::Reviewing, true)
    );
    assert_eq!(notes_of(&page), [None, None], "none are kept from before");
    phone.says_yes();
    assert_eq!(phone.apply().1, first);
}

/// Another review is read for itself: it has its own notes or none, a new page, and no yes of the one before.
#[test]
fn a_new_review_keeps_nothing_of_the_notes_before_it() {
    let mut phone = Phone::with(&update());
    phone.reads();
    let before = phone.yes();
    phone.event(Event::CheckAgain);
    let (late, _) = phone.ask("catalog.review_prepare");
    let mut next = without_notes(&update());
    next["review_id"] = json!("another-review");
    next["review_digest"] = json!("ab".repeat(32));
    phone.replies(late, answer(&next));
    assert_eq!(notes_of(&phone.page()), [None, None]);
    assert_eq!(
        phone.page().changed,
        None,
        "notes are no change of the review"
    );
    phone.reads();
    phone.event(Event::Yes(before));
    assert!(phone.is_quiet());
    // The answer for the last question comes once more, with notes.
    phone.replies(late, answer(&update()));
    assert_eq!(notes_of(&phone.page()), [None, None]);
}

/// A computer from before there were notes gets the question in its own form, and its answer has none.
#[test]
fn an_older_computer_is_asked_without_the_word_for_notes() {
    let mut phone = Phone::new();
    phone.event(Event::Open(asked_for(&update()).expect("tapped")));
    let (id, params) = phone.ask("catalog.review_prepare");
    let accepts = params["accepts"].as_array().expect("a list");
    assert!(accepts.contains(&json!("package.changelog")));
    phone.replies(id, refused("invalid_params", &Value::Null));
    let (id, params) = phone.ask("catalog.review_prepare");
    assert_eq!(params.get("accepts"), None);
    phone.replies(id, answer(&without_notes(&update())));
    assert_eq!(notes_of(&phone.page()), [None, None]);
    phone.says_yes();
    let (_, params) = phone.apply();
    assert_eq!(params.get("accepts"), None);
}

#[test]
fn notes_that_are_not_sound_are_left_out_and_the_yes_stays() {
    let update = update();
    let good = notes(&[entry("1.0.3"), entry("1.0.1")]);
    assert!(with(&update, good.clone()).is_some());
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut other = good.clone();
        change(&mut other);
        other
    };
    let text = |text: &str| changed(&|it| it["entries"][0]["changes"][0] = json!(text));
    let mut strange = vec![
        Value::Null,
        json!([]),
        json!({}),
        json!("Small fixes."),
        json!(["publisher", [entry("1.0.3")], false]),
        notes(&[]),
        changed(&|it| it["source"] = json!("registry")),
        changed(&|it| it["source"] = Value::Null),
        changed(&|it| it["more"] = json!(1.5)),
        changed(&|it| it["earlier_missing"] = Value::Null),
        changed(&|it| it["earlier_missing"] = json!("no")),
        changed(&|it| it["entries"][0]["link"] = json!("https://example.invalid")),
        changed(&|it| it["entries"][0]["changes"] = json!([])),
        changed(&|it| it["entries"][0]["changes"] = json!([7])),
        changed(&|it| it["entries"][0]["changes"] = json!(vec!["Small fixes."; 11])),
        text(""),
        text("   "),
        text("\u{200b}"),
        text(&"é".repeat(201)),
        // Versions.
        notes(&[entry("1.0.4"), entry("1.0.3")]),
        notes(&[entry("1.0.3"), entry("1.0.0")]),
        notes(&[entry("1.0.3"), entry("0.9.9")]),
        notes(&[entry("1.0.1"), entry("1.0.3")]),
        notes(&[entry("1.0.3"), entry("1.0.3")]),
        notes(&[entry("1.0.3-01")]),
        notes(&[entry("latest")]),
        notes(&[entry("1.0")]),
        notes(
            &(0..21)
                .rev()
                .map(|at| entry(&format!("1.0.3-{at}")))
                .collect::<Vec<_>>(),
        ),
    ];
    for hidden in [
        '\u{0}', '\t', '\n', '\u{1f}', '\u{7f}', '\u{85}', '\u{9f}', '\u{61c}', '\u{200e}',
        '\u{200f}',
    ]
    .into_iter()
    .chain('\u{2028}'..='\u{202e}')
    .chain('\u{2066}'..='\u{2069}')
    {
        strange.push(text(&format!("Small{hidden} fixes.")));
    }
    for one in strange {
        assert_eq!(with(&update, one.clone()), None, "{one}");
    }
    for name in ["source", "entries"] {
        let less = changed(&|it| drop(it.as_object_mut().expect("one").remove(name)));
        assert_eq!(with(&update, less), None, "{name}");
    }
}

#[test]
fn the_largest_notes_are_shown() {
    let update = update();
    // Characters count, not bytes.
    let long = json!({"version": "1.0.3", "changes": vec!["é".repeat(200); 10]});
    assert!(with(&update, notes(&[long])).is_some());
    let many = (0..20).rev().map(|at| entry(&format!("1.0.3-{at}")));
    let many = notes(&many.collect::<Vec<_>>());
    assert_eq!(with(&update, many).expect("notes").entries.len(), 20);
    // Early versions come before the finished one, and numbers in them count as numbers.
    let early = notes(&["1.0.3", "1.0.3-rc.10", "1.0.3-rc.9", "1.0.3-rc", "1.0.3-7"].map(entry));
    assert!(with(&update, early).is_some());
    // An author's text stays the text that it is.
    let text = json!({"version": "1.0.3", "changes": ["**Bold** [a link](https://example.invalid) <b>x</b>"]});
    let shown = with(&update, notes(&[text])).expect("notes");
    assert_eq!(
        words(&shown.entries[0].changes[0]),
        "**Bold** [a link](https://example.invalid) <b>x</b>"
    );
}

#[test]
fn a_first_installation_only_has_the_notes_of_its_own_version() {
    let install = install();
    assert!(with(&install, notes(&[entry("1.0.3")])).is_some());
    let mut missing = notes(&[entry("1.0.3")]);
    missing["earlier_missing"] = json!(true);
    for other in [
        missing,
        notes(&[entry("1.0.2")]),
        notes(&[entry("1.0.3"), entry("1.0.2")]),
    ] {
        assert_eq!(with(&install, other.clone()), None, "{other}");
    }
}

#[test]
fn without_a_word_about_it_an_update_may_miss_earlier_changes() {
    let says_nothing = |review: &Value| {
        let notes = json!({"source": "publisher", "entries": [entry("1.0.3")]});
        with(review, notes).expect("notes").earlier_are_missing
    };
    assert!(says_nothing(&update()));
    assert!(!says_nothing(&install()));
}

/// All notes of a review together. One byte too many takes away all of them, not only the last ones.
#[test]
fn too_many_notes_are_all_left_out() {
    let sized = |size: usize| {
        let mut review = update();
        for package in review["packages"].as_array_mut().expect("packages") {
            let rows = (0..9).rev().map(
                |at| json!({"version": format!("1.0.3-{at}"), "changes": vec!["x".repeat(180); 9]}),
            );
            package["changelog"] = notes(&rows.collect::<Vec<_>>());
        }
        let bytes = |review: &Value| {
            let packages = review["packages"].as_array().expect("packages").iter();
            let all = packages.map(|package| package["changelog"].to_string().len());
            all.sum::<usize>()
        };
        // The points become longer until it's exactly so much.
        let mut left = size - bytes(&review);
        let packages = review["packages"].as_array_mut().expect("packages");
        let entries = (packages.iter_mut()).flat_map(|package| {
            package["changelog"]["entries"]
                .as_array_mut()
                .expect("entries")
        });
        for change in entries.flat_map(|entry| entry["changes"].as_array_mut().expect("changes")) {
            let more = left.min(20);
            *change = json!("x".repeat(180 + more));
            left -= more;
        }
        assert_eq!(bytes(&review), size);
        let page = Phone::with(&review).page();
        assert!(page.can_say_yes);
        let shown = notes_of(&page);
        shown.iter().filter(|notes| notes.is_some()).count()
    };
    assert_eq!(sized(32_768), 2);
    assert_eq!(sized(32_769), 0);
}

/// Only what is installed or updated can have notes. Everywhere else the member is one that this version doesn't know.
#[test]
fn notes_at_any_other_place_take_the_yes_away() {
    let its_notes = notes(&[entry("1.0.3")]);
    let mut review = update();
    review["changelog"] = its_notes.clone();
    let mut subject = update();
    subject["subject"]["changelog"] = its_notes.clone();
    let mut row = update();
    row["update"]["rows"][0]["changelog"] = its_notes.clone();
    let mut present = crate::support::review(
        "agent-plugin-present-dependency.json",
        "agent-plugin-present-dependency-prepare",
    );
    assert_eq!(present["packages"][1]["status"], "present");
    present["packages"][1]["changelog"] = its_notes;
    for strange in [review, subject, row, present] {
        let page = Phone::with(&strange).page();
        let flaws = &page.review.as_ref().expect("a review").flaws;
        assert_eq!(flaws.len(), 1, "{flaws:?}");
        assert!(flaws[0].place.ends_with("changelog"));
        assert_eq!(flaws[0].wrong, Wrong::NotKnown { word: None });
        assert_eq!(page.no_yes, Some(NoYes::UpdateTheApp { places: 1 }));
    }
    // Beside sound notes, everything else is as strict as before.
    let mut other = update();
    other["packages"][1]["news"] = json!("Small fixes.");
    let page = Phone::with(&other).page();
    assert_eq!(page.no_yes, Some(NoYes::UpdateTheApp { places: 1 }));
}

/// "No additional access." stands on the page only when a computer has compared everything that changes.
#[test]
fn only_a_whole_comparison_says_that_nothing_more_is_allowed() {
    let says_it = |review: &Value| {
        let mut phone = Phone::new();
        phone.opens_as(asked_for(review).expect("tapped"), review);
        let page = phone.page();
        let update = page
            .review
            .as_ref()
            .and_then(|review| review.update.as_ref());
        update.is_some_and(|update| update.adds_no_access)
    };
    // Nobody compares what skills may do, whatever their publisher writes.
    assert!(!says_it(&update()));
    // This one only loses an action.
    let case = "phone-plugin-update-keeps-access-prepare";
    let plugin = review("plugin-update-keeps-access.json", case);
    assert!(says_it(&plugin));
    let mut asks_anew = plugin.clone();
    asks_anew["sections"][0]["facts"][0]["update"]["keeps_access"] = json!(false);
    assert!(!says_it(&asks_anew));
    for (file, case) in [
        (
            "plugin-update-action-rows.json",
            "phone-plugin-update-action-rows-prepare",
        ),
        (
            "google-slack-slack-scope-update.json",
            "phone-slack-scope-update",
        ),
        ("plugin-update-url.json", "phone-plugin-update-url-prepare"),
    ] {
        assert!(!says_it(&review(file, case)), "{case}");
    }

    let mut flow = review("phone.json", "phone-prepare-board-tidy-update");
    assert!(!says_it(&flow), "its computer couldn't compare it");
    flow["sections"][0]["facts"][0]["flow"]["update"]["access"] =
        json!({"clears_values": false, "growth": [], "wider": false});
    assert!(says_it(&flow));
    let other = |place: &str, value: Value| {
        let mut other = flow.clone();
        *other.pointer_mut(place).expect("it's there") = value;
        says_it(&other)
    };
    let access = "/sections/0/facts/0/flow/update/access";
    assert!(!other(access, Value::Null));
    assert!(!other(&format!("{access}/clears_values"), json!(true)));
    let more = json!([{"item": "calendar.list", "kind": "op_added"}]);
    assert!(!other(
        access,
        json!({"clears_values": false, "growth": more, "wider": true})
    ));
    let row =
        json!([{"label": "Can change", "change": "added", "before": null, "after": "A room"}]);
    assert!(!other("/sections/0/facts/0/flow/update/rows", row));
    let mut strange = flow.clone();
    strange["something_new"] = json!(true);
    assert!(!says_it(&strange));
    let mut brings_more = flow.clone();
    let mut another = update()["packages"][0].clone();
    another["status"] = json!("added");
    let fields = another.as_object_mut().expect("a package");
    fields.remove("from_version");
    fields.remove("changelog");
    brings_more["packages"]
        .as_array_mut()
        .expect("packages")
        .push(another);
    assert!(!says_it(&brings_more));
}
