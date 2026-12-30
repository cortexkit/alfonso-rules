//! The two choices above the list, and what an empty list says.

use crate::support::*;

fn params(phone: &mut Phone) -> Vec<String> {
    phone.asks().into_iter().map(|ask| ask.params).collect()
}

#[test]
fn the_computers_are_asked_for_what_was_chosen() {
    let mut phone = Phone::opened(1);
    assert_eq!(
        params(&mut phone),
        [r#"{"limit":50,"answered_by":"person"}"#]
    );
    phone.history.choose_by(Whose::YourFonsos, 0);
    assert_eq!(
        params(&mut phone),
        [r#"{"limit":50,"answered_by":"fonso"}"#]
    );
    phone.history.choose_fonso(Some("cedar".into()), 0);
    let both = r#"{"limit":50,"answered_by":"fonso","agent_id":"cedar"}"#;
    assert_eq!(params(&mut phone), [both]);
    phone.history.choose_fonso(Some("cedar".into()), 0);
    assert_eq!(phone.asks().len(), 0, "the same again changes nothing");
    phone.history.show_all(0);
    assert_eq!(params(&mut phone), [r#"{"limit":50}"#]);

    phone.history.open(Some("cedar".into()), 0);
    let one = r#"{"limit":50,"answered_by":"person","agent_id":"cedar"}"#;
    assert_eq!(params(&mut phone), [one]);
    phone.history.choose_fonso(None, 0);
    assert_eq!(phone.asks().len(), 0, "that page is about Cedar alone");
    phone.history.show_all(0);
    assert_eq!(params(&mut phone), [r#"{"limit":50,"agent_id":"cedar"}"#]);
    assert!(phone.page().is_about_one);
}

/// Whoever sends only a few questions at a time forgets the others. Else the new list would wait behind them.
#[test]
fn a_reading_that_nobody_needs_any_more_can_be_forgotten() {
    let written = [Written::at(0, [NOON])];
    let mut phone = Phone::opened(1);
    let old = phone.asks().remove(0);
    assert!(phone.history.waits_for(old.id));
    phone.history.choose_by(Whose::YourFonsos, 0);
    let new = phone.asks().remove(0);
    let waits = |phone: &Phone| [&old, &new].map(|ask| phone.history.waits_for(ask.id));
    assert_eq!(waits(&phone), [false, true]);
    phone.hears(&new, &written[0].answer(&new.params, 50, NOON));
    assert_eq!(waits(&phone), [false, false], "it has come");

    phone.history.refresh(0);
    let last = phone.asks().remove(0);
    assert!(phone.history.waits_for(last.id));
    phone.history.close();
    assert!(!phone.history.waits_for(last.id));
}

#[test]
fn an_answer_for_another_choice_changes_nothing() {
    let written = [Written::at(0, [NOON])];
    let mut phone = Phone::opened(1);
    let old = phone.asks().remove(0);
    phone.history.choose_by(Whose::YourFonsos, 0);
    phone.hears(&old, &written[0].answer(&old.params, 50, NOON));
    assert!(phone.page().is_reading);
    // A question that hasn't gone out yet needn't any more.
    phone.history.choose_by(Whose::You, 0);
    assert_eq!(
        params(&mut phone),
        [r#"{"limit":50,"answered_by":"person"}"#]
    );

    let mut phone = Phone::opened(1);
    phone.is_answered(&written);
    assert_eq!(phone.ids(), ["0-0"]);
    phone.history.choose_by(Whose::YourFonsos, 0);
    assert_eq!(phone.ids().len(), 0);
    phone.is_answered(&written);
    assert_eq!(phone.page().empty, Some(Empty::NoneOfThese));
    phone.history.show_all(0);
    phone.is_answered(&written);
    assert_eq!(phone.ids(), ["0-0"]);
}

#[test]
fn nothing_is_only_said_when_every_computer_has_said_it() {
    let nothing = [Written::default(), Written::default()];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    phone.hears(&asks[0], &nothing[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.page().empty, None);
    phone.hears_nothing(&asks[1]);
    let page = phone.page();
    assert_eq!(
        (page.is_reading, page.empty, page.rows.len()),
        (false, None, 0)
    );
    phone.history.is_there(&key(1), 0);
    phone.is_answered(&nothing);
    assert_eq!(phone.page().empty, Some(Empty::NothingYet));

    let empty = |phone: &mut Phone| {
        phone.is_answered(&nothing);
        phone.page().empty
    };
    phone.history.choose_fonso(Some("cedar".into()), 0);
    assert_eq!(empty(&mut phone), Some(Empty::NoneOfThese));
    phone.history.show_all(0);
    assert_eq!(
        empty(&mut phone),
        Some(Empty::NothingYet),
        "all is shown already"
    );
    phone.history.open(Some("cedar".into()), 0);
    assert_eq!(empty(&mut phone), Some(Empty::NothingYet));

    // An entry that can't be read isn't nothing.
    let phone = answered(json!({"entries": [{"id": "x"}], "servedAtMs": NOON}));
    assert_eq!(
        (phone.page().empty, phone.named()),
        (None, vec![(0, Missing::Entries(1))])
    );
    // And without computers nobody can say anything.
    let mut phone = Phone::opened(0);
    assert_eq!(phone.asks().len(), 0);
    assert_eq!(phone.page().empty, None);
}

#[test]
fn the_fonsos_to_choose_from_are_those_of_the_phone_and_of_the_answers() {
    let phone = answered(json!({
        "entries": [], "servedAtMs": NOON,
        "names": {"ash": "Ásh", "cedar": "An old name", "nobody": "nobody", "broken": 5},
    }));
    let page = phone.page();
    let names: Vec<_> = page
        .fonsos
        .iter()
        .map(|one| one.name.as_deref().unwrap())
        .collect();
    assert_eq!(names, ["Ásh", "Cedar", "Marble"]);
}

#[test]
fn nothing_stays_when_the_page_is_closed() {
    let mut phone = Phone::opened(1);
    phone.is_answered(&[Written::at(0, [NOON])]);
    let row = phone.page().rows[0].key.clone();
    phone.history.close();
    assert_eq!(phone.history.page(), None);
    assert!(!phone.history.open_answer(&row));
    phone.history.more(0);
    phone.history.refresh(0);
    phone.history.is_there(&key(0), 0);
    assert_eq!((phone.asks().len(), phone.history.wake_at()), (0, None));
    phone.history.open(None, 0);
    assert!(phone.page().is_reading && phone.ids().is_empty());
}
