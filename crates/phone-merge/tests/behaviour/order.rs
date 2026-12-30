//! The iPhone's cases for the order in the dock, `AttentionOrderTests.swift`, under the same names. All results are the
//! same. The iPhone computes a number for each Fonso and this crate compares line by line, so "more" is "comes first".

use std::cmp::Ordering;

use phone_merge::{FonsoId, Need, arrange};

fn need(id: &str) -> Need {
    Need {
        fonso: id.into(),
        stopping: 0,
        others: 0,
        blocked: false,
        working: false,
        latest_activity: None,
    }
}

fn comes_first(a: &Need, b: &Need) -> bool {
    a.neediest_first(b) == Ordering::Less && b.neediest_first(a) == Ordering::Greater
}

fn ids(order: &[FonsoId]) -> Vec<&str> {
    order.iter().map(FonsoId::as_str).collect()
}

#[test]
fn one_blocking_ask_outranks_any_pending_count() {
    // The ids are the other way round, so that they can't decide it.
    let stopping = Need {
        stopping: 1,
        ..need("z")
    };
    assert!(comes_first(
        &stopping,
        &Need {
            others: 99,
            ..need("b")
        }
    ));
    // The iPhone counts up to 99 and stops there. Here there is no end.
    assert!(comes_first(
        &stopping,
        &Need {
            others: u32::MAX,
            blocked: true,
            working: true,
            ..need("b")
        }
    ));
}

#[test]
fn pending_asks_outrank_blocked_which_outranks_working() {
    let pending = Need {
        others: 1,
        ..need("z")
    };
    let blocked = Need {
        blocked: true,
        ..need("y")
    };
    let working = Need {
        working: true,
        ..need("x")
    };
    let idle = need("a");
    assert!(comes_first(&pending, &blocked));
    assert!(comes_first(&blocked, &working));
    assert!(comes_first(&working, &idle));
}

#[test]
fn active_stays_centered_and_neediest_flank_it() {
    let needs = [
        need("idle"),
        need("me"),
        Need {
            stopping: 2,
            ..need("worst")
        },
        Need {
            stopping: 1,
            ..need("second")
        },
        Need {
            others: 5,
            ..need("third")
        },
    ];
    let (order, middle) = arrange(Some(&"me".into()), &needs);
    assert_eq!(ids(&order), ["idle", "second", "me", "worst", "third"]);
    assert_eq!(middle, 2);
}

#[test]
fn equal_inputs_arrange_deterministically() {
    let mut needs = [need("b"), need("a"), need("me"), need("c")];
    let first = arrange(Some(&"me".into()), &needs);
    needs.reverse();
    assert_eq!(arrange(Some(&"me".into()), &needs), first);
    needs.swap(0, 2);
    assert_eq!(arrange(Some(&"me".into()), &needs), first);
}

#[test]
fn missing_active_falls_back_to_pure_need_order() {
    let needs = [
        need("calm"),
        Need {
            stopping: 1,
            ..need("busy")
        },
    ];
    let (order, middle) = arrange(Some(&"gone".into()), &needs);
    assert_eq!(ids(&order), ["busy", "calm"]);
    assert_eq!(middle, 0);
}

#[test]
fn among_equals_the_newest_activity_comes_first_and_then_the_id() {
    let at = |id: &str, latest_activity| Need {
        latest_activity,
        ..need(id)
    };
    let needs = [
        at("a", None),
        at("c", Some(5)),
        at("b", Some(5)),
        at("z", Some(9)),
    ];
    assert_eq!(ids(&arrange(None, &needs).0), ["z", "b", "c", "a"]);
}
