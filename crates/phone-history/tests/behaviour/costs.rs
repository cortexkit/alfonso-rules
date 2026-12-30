//! How much work a change makes. It's counted and not timed, because a count says the same on every computer.

use crate::support::*;

#[test]
fn a_part_costs_only_its_own_rows() {
    let written = [
        Written::at(0, (0..400).map(|one| NOON + 2 * one)),
        Written::at(1, (0..400).map(|one| NOON + 2 * one + 1)),
    ];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    let mut readings = 0;
    while phone.page().more == More::Can {
        let before = (phone.history.work(), phone.ids().len() as u64);
        phone.history.more(phone.now);
        readings += 1;
        phone.is_answered(&written);
        let work = phone.history.work();
        let new = phone.ids().len() as u64 - before.1;
        assert_eq!(work.made - before.0.made, new);
        assert!(
            new >= 50,
            "a scroll that brings {new} rows isn't worth a reading"
        );
    }
    assert_eq!((phone.ids().len(), readings), (800, 7));
    let work = phone.history.work();
    assert_eq!((work.read, work.made), (800, 800));

    // Reading anew what hasn't changed makes no row.
    phone.history.refresh(phone.now);
    phone.is_answered(&written);
    assert_eq!(phone.history.work().made, 800);
    let (one, other) = (phone.page().rows, phone.page().rows);
    assert!(
        std::sync::Arc::ptr_eq(&one, &other),
        "and a look at the page copies none"
    );
}

#[test]
fn a_new_name_makes_the_shown_rows_anew_and_no_others() {
    let written = [
        Written::at(0, (0..50).map(|one| NOON + one)),
        Written::at(1, (0..200).map(|one| NOON + 100 + one)),
    ];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    // The first computer's rows are all below the end of the list.
    assert_eq!((phone.ids().len(), phone.history.work().made), (50, 50));
    phone
        .history
        .set_fonsos(vec![fonso("cedar", "Cedar"), fonso("marble", "Marble")]);
    assert_eq!(phone.history.work().made, 50);
    phone.history.set_fonsos(vec![fonso("cedar", "Ash")]);
    assert_eq!(phone.history.work().made, 100);
}
