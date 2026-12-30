//! Everything that a computer says is on the page, or on the list of what isn't, with the reason.
//!
//! The iPhone's page had read things and then not drawn them, and "Install" stood there all the same. So each member of each recorded
//! review is changed here, one after the other, and the page has to change with it.

use std::collections::BTreeSet;

use phone_install::{End, Event, NOT_ON_THE_PAGE, Page, State, Wrong};

use crate::strange::{is_in_the_notes, places, reviews};
use crate::support::*;

/// All that the page has of a review, without what is wrong with it.
fn content(page: &Page) -> impl PartialEq + std::fmt::Debug + use<> {
    let review = page.review.as_ref().expect("a review");
    (
        (
            review.id.clone(),
            review.digest.clone(),
            review.subject.clone(),
            review.proposal.clone(),
        ),
        (
            review.is_complete,
            review.not_checked.clone(),
            review.packages.clone(),
        ),
        (
            review.sections.clone(),
            review.sign_ins.clone(),
            review.choices.clone(),
        ),
        (review.update.clone(), page.choosing.clone(), page.end),
    )
}

/// The place as the list writes it: `/packages/1/kind` is `packages[*].kind`.
pub fn pattern(place: &str) -> String {
    let mut all = String::new();
    for part in place.split('/').skip(1) {
        if part.bytes().all(|byte| byte.is_ascii_digit()) {
            all.push_str("[*]");
        } else {
            if !all.is_empty() {
                all.push('.');
            }
            all.push_str(part);
        }
    }
    all
}

/// The entry of the list that this place belongs to.
fn reason(place: &str) -> Option<&'static str> {
    let place = pattern(place);
    let mut all = NOT_ON_THE_PAGE.iter().map(|(name, _)| *name);
    all.find(|name| {
        place == *name
            || place
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(['.', '[']))
    })
}

/// Whether the page says that it doesn't know the word at this place, and shows it.
fn is_named_as_unknown(page: &Page, place: &str) -> bool {
    let review = page.review.as_ref().expect("a review");
    let last = place.rsplit('/').next().expect("a name");
    review.flaws.iter().any(|flaw| {
        flaw.place.ends_with(last) && matches!(&flaw.wrong, Wrong::NotKnown { word: Some(_) })
    })
}

/// Another value of the same kind.
fn another(value: &Value) -> Option<Value> {
    Some(match value {
        Value::Null => json!("now something"),
        Value::Bool(is_set) => json!(!is_set),
        // An hour of the computer's clock is too much to be noticed as another time.
        Value::Number(number) => json!(number.as_i64()? + 1),
        // Digests stay digests, so that they are read.
        Value::String(text) if text.len() == 64 => {
            let first = if text.starts_with('a') { "b" } else { "a" };
            json!(format!("{first}{}", &text[1..]))
        }
        Value::String(text) => json!(format!("{text}x")),
        Value::Array(entries) if !entries.is_empty() => json!(entries[1..]),
        Value::Array(_) | Value::Object(_) => return None,
    })
}

#[test]
fn whatever_is_changed_in_a_review_changes_the_page_or_is_on_the_list() {
    let mut used = BTreeSet::new();
    let mut count = 0;
    let mut unseen = BTreeSet::new();
    for (case, review) in reviews() {
        let before = content(&Phone::with(&review).page());
        for place in places(&review, |_| true) {
            let Some(other) = review.pointer(&place).and_then(another) else {
                continue;
            };
            let mut changed = review.clone();
            *changed.pointer_mut(&place).expect("it's there") = other;
            let mut phone = Phone::new();
            phone.opens_as(asked_for(&review).expect("tapped"), &changed);
            if phone.state() != State::Reviewing {
                // Nothing of it is shown, and nothing can be installed.
                continue;
            }
            count += 1;
            let is_same = content(&phone.page()) == before;
            match reason(&place) {
                Some(name) => {
                    used.insert(name);
                }
                // In the place of nothing there's something now that can't be read, and that's named.
                None if review.pointer(&place) == Some(&Value::Null) => {
                    let flaws = &phone.page().review.expect("a review").flaws;
                    assert!(!is_same || !flaws.is_empty(), "{case}: {place}");
                }
                None if is_same && !is_named_as_unknown(&phone.page(), &place) => {
                    unseen.insert(format!("{case}: {place} was read and isn't on the page"));
                }
                None => {}
            }
            // What isn't on the page has to be what follows from the rest, so another value takes the yes away.
            // Only the computer's own name for a sign-in stands nowhere else, and it means nothing to a person.
            // And what the ticks can allow comes once more with the answer for them, where it's read and shown.
            let is_only_a_name = place.ends_with("/connect_ref") || place.contains("/grant/");
            if is_same && !is_only_a_name && phone.page().no_yes.is_none() {
                unseen.insert(format!("{case}: {place} can be another one unseen"));
            }
        }
    }
    assert!(unseen.is_empty(), "{unseen:#?}");
    assert!(count > 5_000, "{count}");
    let all: BTreeSet<_> = NOT_ON_THE_PAGE.iter().map(|(name, _)| *name).collect();
    // `state` makes it something else than a review, and a list that is empty in every sample can't be changed.
    let missing: BTreeSet<_> = all.difference(&used).copied().collect();
    assert_eq!(missing, ["sections[*].facts[*].choices", "state"].into());
}

/// "The review changed" is only worth something if it says what.
#[test]
fn a_changed_review_says_what_is_different() {
    let mut silent = BTreeSet::new();
    for (case, review) in reviews() {
        for place in places(&review, |_| true) {
            let name = pattern(&place);
            let is_only_a_name = ["review_id", "review_digest", "expires_at_ms"].contains(&&*name);
            let Some(other) = review.pointer(&place).and_then(another) else {
                continue;
            };
            let was_nothing = review.pointer(&place) == Some(&Value::Null);
            // The publishers' own notes are no part of what the person agrees to, so other ones are no other review.
            let is_beside_it = is_in_the_notes(&place) || reason(&place).is_some();
            if is_only_a_name || was_nothing || is_beside_it {
                continue;
            }
            let mut changed = review.clone();
            *changed.pointer_mut(&place).expect("it's there") = other;
            changed["review_id"] = json!("the new one");
            let mut phone = Phone::with(&review);
            phone.event(Event::CheckAgain);
            let (id, params) = phone.ask("catalog.review_prepare");
            assert_eq!(params["replaces"], review["review_id"]);
            phone.replies(id, answer(&changed));
            let page = phone.page();
            if page.state != State::Reviewing {
                continue;
            }
            let is_unknown = is_named_as_unknown(&page, &place);
            let Some(changes) = page.changed else {
                if !is_unknown {
                    silent.insert(format!("{case}: {place}"));
                }
                continue;
            };
            assert!(changes.packages.iter().all(|one| !one.aspects.is_empty()));
            assert_eq!(
                changes.before.id,
                review["review_id"].as_str().expect("an id")
            );
        }
    }
    assert!(silent.is_empty(), "these aren't named: {silent:#?}");
}

#[test]
fn the_same_review_once_more_has_nothing_that_is_different() {
    for (_, review) in reviews() {
        let mut phone = Phone::with(&review);
        phone.event(Event::CheckAgain);
        let (id, _) = phone.ask("catalog.review_prepare");
        let mut same = review.clone();
        same["review_id"] = json!("the new one");
        phone.replies(id, answer(&same));
        let page = phone.page();
        assert_eq!((page.state, page.changed), (State::Reviewing, None));
        assert!(matches!(page.end, Some(End::At { .. })));
    }
}
