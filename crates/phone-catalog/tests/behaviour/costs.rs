//! What is done for one change. A count says the same on every computer, and a time doesn't.

use crate::support::*;

fn many() -> (Phone, Vec<Value>) {
    let names: Vec<String> = (0..500)
        .map(|number| format!("@example/p{number:03}"))
        .collect();
    let rows: Vec<Value> = names.iter().map(|name| listing(name)).collect();
    let held: Vec<Value> = names.iter().map(|name| held(name, "1.0.0")).collect();
    let mut phone = Phone::open(2);
    for page in 0..9 {
        phone.page(&rows[page * 50..][..50], Some(&page.to_string()));
    }
    phone.lists(&rows[450..]);
    phone.says(0, &installed(&held));
    phone.says(1, &installed(&held));
    phone.wait(3 * SECOND);
    (phone, held)
}

fn made(phone: &mut Phone, what: impl FnOnce(&mut Phone)) -> u64 {
    let before = phone.catalog.work().made;
    what(phone);
    phone.catalog.work().made - before
}

#[test]
fn one_changed_package_makes_one_row() {
    let (mut phone, mut held) = many();
    let same = installed(&held);
    assert_eq!(made(&mut phone, |phone| phone.changes(0, 1, &same)), 0);
    held[250] = with(held[250].clone(), json!({"update": {"version": "1.1.0"}}));
    let other = installed(&held);
    assert_eq!(made(&mut phone, |phone| phone.changes(0, 2, &other)), 1);
    assert!(phone.row("@example/p250").update);
}

#[test]
fn looking_searching_and_the_time_make_no_row() {
    let (mut phone, _) = many();
    let before = phone.list().rows;
    let count = made(&mut phone, |phone| {
        phone.looks(Filter::Flows, "p25");
        assert_eq!(phone.list().rows.len(), 10);
        phone.looks(Filter::All, "");
        phone.package("@example/p007");
        phone.event(Event::Names(Names::default()));
        phone.event(Event::Tick);
    });
    assert_eq!(count, 0);
    // The screen can see that nothing is new.
    let after = phone.list().rows;
    assert!(
        before
            .iter()
            .zip(&after)
            .all(|(one, other)| std::sync::Arc::ptr_eq(one, other))
    );
}

#[test]
fn the_same_public_list_once_more_makes_no_row() {
    let rows: Vec<Value> = (0..50)
        .map(|number| listing(&format!("@example/p{number}")))
        .collect();
    let mut phone = Phone::read(&rows, &[]);
    phone.wait(2 * MINUTE);
    let mut newer = rows.clone();
    newer[7] = with(newer[7].clone(), json!({"summary": "Another one."}));
    let again = |rows: Vec<Value>| {
        move |phone: &mut Phone| {
            phone.event(Event::TryAgain);
            phone.lists(&rows);
        }
    };
    assert_eq!(made(&mut phone, again(rows)), 0);
    assert_eq!(made(&mut phone, again(newer)), 1);
}

/// Without a search nothing is looked through.
#[test]
fn a_search_looks_at_each_row_of_the_filter_once() {
    let (mut phone, _) = many();
    let searched = |phone: &mut Phone, filter, words: &str| {
        phone.looks(filter, words);
        let before = phone.catalog.work().searched;
        phone.list();
        phone.catalog.work().searched - before
    };
    assert_eq!(searched(&mut phone, Filter::All, ""), 0);
    assert_eq!(searched(&mut phone, Filter::All, "p1 example"), 500);
    assert_eq!(searched(&mut phone, Filter::Skills, "p1"), 0);
}
