//! Reviews with something in them that this version doesn't know. What it can't show, it can't install.

use std::collections::{BTreeMap, BTreeSet};

use phone_install::{Event, NoYes, State, Wrong};

use crate::shown::pattern;
use crate::support::*;

/// Each recorded review once, with the name of its case.
pub fn reviews() -> Vec<(String, Value)> {
    let mut seen = BTreeSet::new();
    let all = all_exchanges().into_iter().filter(Exchange::is_review);
    let all = all.filter(|one| asked_for(&one.reply).is_some());
    all.filter(|one| seen.insert(one.reply.to_string()))
        .map(|one| (format!("{} {}", one.file, one.case), one.reply))
        .chain([
            (
                "a flow that may do more".to_owned(),
                a_flow_that_may_do_more(),
            ),
            (
                "ticks that sign".to_owned(),
                crate::ticks::plugin("signs", MINUTE),
            ),
        ])
        .collect()
}

/// What a section promises. Nobody reads its words, and every one of them comes again with the answer for the ticks, in the bytes that are
/// signed. So all that counts is that it can be read as a whole.
fn is_a_promise(place: &str) -> bool {
    place.starts_with("/picks/") && place.contains("/grant/")
}

/// The publishers' own notes only stand on the page. What is wrong in them takes them away and not the yes, see `changelog.rs`.
pub fn is_in_the_notes(place: &str) -> bool {
    let mut parts = place.split('/');
    parts.next() == Some("")
        && parts.next() == Some("packages")
        && parts
            .next()
            .is_some_and(|index| index.parse::<usize>().is_ok())
        && parts.next() == Some("changelog")
}

#[test]
fn only_the_exact_publisher_notes_field_is_display_only() {
    assert!(is_in_the_notes("/packages/0/changelog"));
    assert!(is_in_the_notes("/packages/1/changelog/entries/0/changes"));
    for path in [
        "/packages/0/changelog_extra",
        "/packages/1/changelog.more",
        "/changelog",
        "/packages/1/permissions/changelog",
    ] {
        assert!(!is_in_the_notes(path), "{path}");
    }
}

/// The recorded update of a flow that asks for more is one of several at once, for which the phone never asks. So its words are put
/// into the update of a single one.
fn a_flow_that_may_do_more() -> Value {
    let several = review("multi-update-flows.json", "prepare");
    let more = several["sections"][0]["facts"][1]["flow"]["update"].clone();
    assert_eq!(more["access"]["wider"], true);
    let mut one = review("phone.json", "phone-prepare-board-tidy-update");
    one["sections"][0]["facts"][0]["flow"]["update"] = more;
    one
}

/// The places of everything within a value, as JSON pointers. Of a long list, only the first two and the last entry.
pub fn places(value: &Value, is_wanted: fn(&Value) -> bool) -> Vec<String> {
    fn walk(value: &Value, at: &str, is_wanted: fn(&Value) -> bool, all: &mut Vec<String>) {
        if is_wanted(value) {
            all.push(at.to_owned());
        }
        match value {
            Value::Object(members) => {
                for (name, inner) in members {
                    let name = name.replace('~', "~0").replace('/', "~1");
                    walk(inner, &format!("{at}/{name}"), is_wanted, all);
                }
            }
            Value::Array(entries) => {
                for (number, inner) in entries.iter().enumerate() {
                    if entries.len() < 6 || number < 2 || number == entries.len() - 1 {
                        walk(inner, &format!("{at}/{number}"), is_wanted, all);
                    }
                }
            }
            _ => {}
        }
    }
    let mut all = Vec::new();
    walk(value, "", is_wanted, &mut all);
    all
}

/// Whether the page offers a yes, or would after something is chosen.
fn could_be_a_yes(phone: &Phone) -> bool {
    let page = phone.page();
    page.state == State::Reviewing && matches!(page.no_yes, None | Some(NoYes::Choose { .. }))
}

/// Tries to say yes all the same, as a page with a mistake in it would.
fn presses_all_the_same(phone: &mut Phone) {
    if phone.page().review.is_some() {
        phone.reads();
        let yes = phone.yes();
        phone.event(Event::Yes(yes));
        assert!(phone.is_quiet(), "{:?}", phone.said);
    }
}

#[test]
fn one_unknown_member_at_any_place_takes_the_yes_away() {
    let mut count = 0;
    for (case, review) in reviews() {
        let mut phone = Phone::with(&review);
        let had_a_yes = could_be_a_yes(&phone);
        phone.event(Event::Close);
        let all = places(&review, Value::is_object);
        for place in all.into_iter().filter(|place| !is_in_the_notes(place)) {
            let mut strange = review.clone();
            let object = strange.pointer_mut(&place).and_then(Value::as_object_mut);
            object
                .expect("an object")
                .insert("something_new".to_owned(), json!(true));
            phone.opens(&strange);
            let page = phone.page();
            assert!(!could_be_a_yes(&phone), "{case} {place}");
            let review = page.review.expect("the rest is still shown");
            let named = review.flaws.iter().any(|flaw| {
                let is_there = flaw.place.ends_with("something_new")
                    // The owner's library reads it whole, and doesn't say what it hasn't understood.
                    || place.contains("/grant") && flaw.place == "picks.sections[0].grant";
                is_there && flaw.wrong == Wrong::NotKnown { word: None }
            });
            assert!(named, "{case} {place}: {:?}", review.flaws);
            if had_a_yes {
                assert!(
                    matches!(page.no_yes, Some(NoYes::UpdateTheApp { places: 1 })),
                    "{case} {place}: {:?} {:?}",
                    page.no_yes,
                    review.flaws
                );
            }
            presses_all_the_same(&mut phone);
            phone.event(Event::Close);
            count += 1;
        }
    }
    assert!(count > 1_500, "{count}");
}

/// The places at which only a few words can stand. A star is any entry of a list.
const WORDS: &[&str] = &[
    "/subject/kind",
    "/packages/*/kind",
    "/packages/*/status",
    "/packages/*/approval_here",
    "/sections/*/module_id",
    "/sections/*/facts/*/status",
    "/sections/*/facts/*/flow/update/access/growth/*/kind",
    "/sections/*/facts/*/flow/update/rows/*/change",
    "/sections/*/facts/*/connector/tools",
    "/sections/*/facts/*/update/rows/*/change",
    "/sections/*/facts/*/update/rows/*/before/risk",
    "/sections/*/facts/*/update/rows/*/after/risk",
    "/picks/sections/*/kind",
    "/update/used_by/*/user/kind",
];

pub fn fits(place: &str, pattern: &str) -> bool {
    let (place, pattern) = (place.split('/'), pattern.split('/'));
    place.clone().count() == pattern.clone().count()
        && place
            .zip(pattern)
            .all(|(one, other)| one == other || other == "*")
}

#[test]
fn an_unknown_word_where_only_a_few_can_stand_takes_the_yes_away() {
    let mut seen = BTreeSet::new();
    for (case, review) in reviews() {
        for place in places(&review, Value::is_string) {
            let Some(pattern) = WORDS.iter().find(|pattern| fits(&place, pattern)) else {
                continue;
            };
            seen.insert(*pattern);
            let mut strange = review.clone();
            *strange.pointer_mut(&place).expect("it's there") = json!("something_new");
            let mut phone = Phone::new();
            phone.opens_as(asked_for(&review).expect("tapped"), &strange);
            assert!(!could_be_a_yes(&phone), "{case} {place}");
            let review = phone.page().review.expect("the rest is still shown");
            let named = review.flaws.iter().any(|flaw| {
                matches!(&flaw.wrong, Wrong::NotKnown { word: Some(word) } if word == "something_new")
            });
            assert!(named, "{case} {place}: {:?}", review.flaws);
            presses_all_the_same(&mut phone);
        }
    }
    // A row that is in no sample proves nothing.
    assert_eq!(seen, WORDS.iter().copied().collect());
}

/// Whatever a computer sends: no panic, and never a yes to something that has another meaning than it had.
#[test]
fn a_member_of_another_kind_never_slips_through() {
    let others = [
        Value::Null,
        json!(-1),
        json!("\u{202e}"),
        json!([]),
        json!({}),
        json!(true),
    ];
    let mut slipped = BTreeSet::new();
    // The same place stands in many reviews, and a few of them are enough.
    let mut times = BTreeMap::<(String, String), usize>::new();
    for (case, review) in reviews() {
        for place in places(&review, |_| true)
            .iter()
            .filter(|place| !place.is_empty() && !is_in_the_notes(place))
        {
            for other in &others {
                let mut strange = review.clone();
                let slot = strange.pointer_mut(place).expect("it's there");
                if slot == other {
                    continue;
                }
                let time = times
                    .entry((pattern(place), other.to_string()))
                    .or_default();
                *time += 1;
                if *time > 6 {
                    continue;
                }
                *slot = other.clone();
                let mut phone = Phone::new();
                phone.opens_as(asked_for(&review).expect("tapped"), &strange);
                // An empty list where a list was, or a flag that is on, can be right. Then the page shows it.
                let is_plausible = matches!(other, Value::Array(_) | Value::Bool(_))
                    || *other == json!("\u{202e}") && (is_prose(place) || is_the_computers_own(place))
                    // A time that can't be right means a wrong clock, and the computer knows its own.
                    || *other == json!(-1) && place == "/expires_at_ms"
                    || other.is_null() && can_be_null(place)
                    || is_a_promise(place);
                if !could_be_a_yes(&phone) {
                    presses_all_the_same(&mut phone);
                } else if !is_plausible {
                    slipped.insert(format!("{case} {place} = {other}"));
                }
            }
        }
    }
    assert!(slipped.is_empty(), "{slipped:#?}");
}

/// The members that can be left out, because nothing is missing without them, or because the page then shows something else.
const CAN_BE_LEFT_OUT: &[&str] = &[
    "/subject/title",
    "/packages/*/publisher/first_party",
    "/packages/*/bundled_skills",
    "/packages/*/approval_here",
    // Many services don't say which permissions they ask for, and then the page has none to show. That's the same on the iPhone.
    "/sections/*/facts/*/connector/scopes",
    // An action always has its name.
    "/sections/*/facts/*/update/rows/*/before/title",
    "/sections/*/facts/*/update/rows/*/after/title",
    "/picks",
    "/picks/sections/*/note",
    "/picks/sections/*/preselected",
    // The ticks then only count on that computer, as they did before there was such a thing.
    "/picks/sections/*/grant",
];

#[test]
fn a_member_that_is_gone_never_slips_through() {
    let mut slipped = BTreeSet::new();
    for (case, review) in reviews() {
        let all = places(&review, |_| true);
        for place in all.into_iter().filter(|place| !is_in_the_notes(place)) {
            let Some((parent, name)) = place.rsplit_once('/') else {
                continue;
            };
            let mut strange = review.clone();
            let parent = strange.pointer_mut(parent).and_then(Value::as_object_mut);
            if parent.and_then(|parent| parent.remove(name)).is_none() {
                continue;
            }
            let mut phone = Phone::new();
            phone.opens_as(asked_for(&review).expect("tapped"), &strange);
            if !could_be_a_yes(&phone) {
                presses_all_the_same(&mut phone);
            } else if place == "/needs" && strange["sections"][0]["module_id"] == "basal" {
                // Only a plugin says a second time which sign-ins it needs. A flow says which keys it uses, in words.
            } else if is_a_promise(&place) {
                // Then somebody can be ticked without a permission for all computers, or a name is missing.
                assert!(
                    place.contains("/holders/") || place.contains("/subject_names"),
                    "{place}"
                );
            } else if !CAN_BE_LEFT_OUT.iter().any(|pattern| fits(&place, pattern)) {
                slipped.insert(format!("{case} {place}"));
            }
        }
    }
    assert!(slipped.is_empty(), "{slipped:#?}");
}

/// Two members of one name: one app would read the first and another the last.
#[test]
fn a_member_that_is_there_twice_takes_the_yes_away() {
    let review = review("phone.json", "phone-prepare-board-tidy-update");
    let text = json!({ "result": review }).to_string();
    for (once, twice) in [
        (r#""complete":true"#, r#""complete":true,"complete":true"#),
        (
            r#""can_change":[]"#,
            r#""can_change":["Everything"],"can_change":[]"#,
        ),
        (
            r#""scope":"@example""#,
            r#""scope":"@cortexkit","scope":"@example""#,
        ),
        (
            r#""status":"updated""#,
            r#""status":"present","status":"updated""#,
        ),
    ] {
        assert!(text.contains(once), "{once}");
        let mut phone = Phone::new();
        phone.event(Event::Open(asked_for(&review).expect("tapped")));
        let (id, _) = phone.ask("catalog.review_prepare");
        let body = text.replacen(once, twice, 1).into_bytes();
        phone.replies(id, phone_install::Reply::Answered(body));
        assert!(!could_be_a_yes(&phone), "{twice}");
        presses_all_the_same(&mut phone);
    }
}

/// Names that only mean something to the computer. They go back to it as they came, and no page shows them.
fn is_the_computers_own(place: &str) -> bool {
    place == "/review_id" || place.ends_with("/connect_ref")
}

/// Texts of an author, in which a character that nobody can see is written as its code.
fn is_prose(place: &str) -> bool {
    [
        "summary",
        "purpose",
        "runs",
        "explanation",
        "changes",
        "text",
        "title",
        "note",
    ]
    .iter()
    .any(|name| place.ends_with(&format!("/{name}")) && !place.contains("/rows/"))
        || place.contains("/warnings/")
}

/// Where the service itself writes null. A plugin without a service says so on the page.
fn can_be_null(place: &str) -> bool {
    if place.ends_with("/connector") {
        return true;
    }
    place.ends_with("/label") && place.contains("scopes") || place.ends_with("/flow/update/changes")
}
