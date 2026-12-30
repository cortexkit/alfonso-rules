//! When the dock is sorted, and when it isn't.

use phone_merge::{Dock, DockEvent, DockView, FonsoId, Need};

use crate::support::{Random, cases};

const MINUTE: i64 = 60_000;

/// The Fonsos of the dock, the neediest first: the first has the most questions, and the last has none.
fn view(neediest_first: &[&str]) -> DockView {
    let needs = neediest_first
        .iter()
        .rev()
        .enumerate()
        .map(|(others, fonso)| Need {
            fonso: (*fonso).into(),
            stopping: 0,
            others: others as u32,
            blocked: false,
            working: false,
            latest_activity: None,
        });
    DockView {
        needs: needs.collect(),
        names_read: true,
    }
}

fn ids(order: &[FonsoId]) -> Vec<&str> {
    order.iter().map(FonsoId::as_str).collect()
}

/// The dock after a start, with `a b c d e` from the disk and `c` chosen.
fn from_disk() -> Dock {
    Dock::new(
        ["a", "b", "c", "d", "e"].map(Into::into).to_vec(),
        Some("c".into()),
    )
}

/// The same dock when nothing is waited for any more.
fn settled() -> Dock {
    let mut dock = from_disk();
    dock.handle(
        DockEvent::Touched(true),
        &view(&["a", "b", "c", "d", "e"]),
        0,
    );
    dock.handle(
        DockEvent::Touched(false),
        &view(&["a", "b", "c", "d", "e"]),
        0,
    );
    dock
}

const OTHER_NEEDS: [&str; 5] = ["e", "a", "d", "b", "c"];
const SORTED: [&str; 5] = ["b", "a", "c", "e", "d"];

#[test]
fn the_first_list_is_sorted_at_once_around_the_neediest() {
    let mut dock = Dock::new(vec![], None);
    let order = dock
        .handle(DockEvent::Rows, &view(&["a", "b", "c", "d"]), 0)
        .expect("there is an order now");
    assert_eq!(ids(&order), ["c", "a", "b", "d"]);
    assert_eq!(dock.chosen(), Some(&"a".into()));
}

#[test]
fn after_a_start_the_order_from_the_disk_stays_until_all_have_answered() {
    let mut dock = from_disk();
    assert_eq!(dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 0), None);
    assert_eq!(dock.wake_at(), None);
    assert_eq!(
        dock.handle(DockEvent::Answered { all: false }, &view(&OTHER_NEEDS), 100),
        None
    );
    assert_eq!(dock.wake_at(), Some(2_100));
    let order = dock
        .handle(DockEvent::Answered { all: true }, &view(&OTHER_NEEDS), 700)
        .expect("it's sorted");
    assert_eq!(ids(&order), SORTED);
    // Once is enough.
    let others = view(&["a", "b", "c", "d", "e"]);
    assert_eq!(
        dock.handle(DockEvent::Answered { all: true }, &others, 800),
        None
    );
    assert_eq!(dock.handle(DockEvent::Rows, &others, 9_000), None);
}

#[test]
fn after_a_start_a_silent_computer_is_waited_for_two_seconds() {
    let mut dock = from_disk();
    dock.handle(DockEvent::Answered { all: false }, &view(&OTHER_NEEDS), 100);
    assert_eq!(
        dock.handle(
            DockEvent::Answered { all: false },
            &view(&OTHER_NEEDS),
            1_500
        ),
        None
    );
    assert_eq!(
        dock.wake_at(),
        Some(2_100),
        "the second answer made the wait longer"
    );
    assert_eq!(
        dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 2_099),
        None
    );
    assert!(
        dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 2_100)
            .is_some()
    );
    assert_eq!(dock.wake_at(), None);
}

#[test]
fn after_a_start_nothing_is_sorted_when_the_person_was_faster() {
    let mut dock = from_disk();
    dock.handle(DockEvent::Answered { all: false }, &view(&OTHER_NEEDS), 100);
    assert_eq!(
        dock.handle(DockEvent::Touched(true), &view(&OTHER_NEEDS), 200),
        None
    );
    assert_eq!(
        dock.handle(DockEvent::Touched(false), &view(&OTHER_NEEDS), 300),
        None
    );
    assert_eq!(dock.wake_at(), None);
    assert_eq!(
        dock.handle(DockEvent::Answered { all: true }, &view(&OTHER_NEEDS), 400),
        None
    );
    assert_eq!(
        dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 9_000),
        None
    );
}

#[test]
fn needs_that_change_move_nobody() {
    let mut dock = settled();
    assert_eq!(dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 0), None);
}

#[test]
fn choosing_a_fonso_doesnt_sort() {
    let mut dock = settled();
    assert_eq!(
        dock.handle(DockEvent::Chosen("e".into()), &view(&OTHER_NEEDS), 0),
        None
    );
    assert_eq!(dock.chosen(), Some(&"e".into()));
    dock.handle(DockEvent::Chosen("nobody".into()), &view(&OTHER_NEEDS), 0);
    assert_eq!(
        dock.chosen(),
        Some(&"e".into()),
        "one that isn't in the dock can't stand in the middle"
    );
}

#[test]
fn a_new_filter_sorts() {
    let mut dock = settled();
    let order = dock
        .handle(DockEvent::Filter, &view(&["e", "c", "a"]), 0)
        .expect("it's sorted");
    assert_eq!(ids(&order), ["a", "c", "e"]);
}

#[test]
fn nothing_is_sorted_under_a_finger_nor_made_up_for_afterwards() {
    let mut dock = settled();
    dock.handle(DockEvent::Touched(true), &view(&OTHER_NEEDS), 0);
    assert_eq!(dock.handle(DockEvent::Filter, &view(&OTHER_NEEDS), 1), None);
    assert_eq!(dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 2), None);
    assert_eq!(
        dock.handle(DockEvent::Touched(false), &view(&OTHER_NEEDS), 3),
        None
    );
    assert_eq!(dock.handle(DockEvent::Rows, &view(&OTHER_NEEDS), 4), None);
}

#[test]
fn after_a_long_time_away_it_waits_for_the_answers_as_after_a_start() {
    let mut dock = settled();
    let needs = view(&OTHER_NEEDS);
    assert_eq!(
        dock.handle(DockEvent::Front { away: 5 * MINUTE }, &needs, 0),
        None
    );
    assert_eq!(
        dock.handle(DockEvent::Answered { all: true }, &needs, 10),
        None,
        "five minutes aren't more than five"
    );

    assert_eq!(
        dock.handle(
            DockEvent::Front {
                away: 5 * MINUTE + 1
            },
            &needs,
            20
        ),
        None,
        "the needs are old ones yet"
    );
    assert_eq!(
        dock.handle(DockEvent::Answered { all: false }, &needs, 100),
        None
    );
    assert_eq!(dock.wake_at(), Some(2_100));
    // The person leaves again at once and comes back: now the wait begins anew.
    assert_eq!(
        dock.handle(DockEvent::Front { away: 500 }, &needs, 1_000),
        None
    );
    assert_eq!(dock.wake_at(), None);
    assert_eq!(dock.handle(DockEvent::Rows, &needs, 5_000), None);
    dock.handle(DockEvent::Answered { all: false }, &needs, 6_000);
    let order = dock
        .handle(DockEvent::Rows, &needs, 8_000)
        .expect("it's sorted");
    assert_eq!(ids(&order), SORTED);
}

#[test]
fn a_touch_that_ended_outside_the_app_doesnt_stop_the_sorting_for_ever() {
    let mut dock = settled();
    let needs = view(&OTHER_NEEDS);
    dock.handle(DockEvent::Touched(true), &needs, 0);
    dock.handle(DockEvent::Front { away: 10 * MINUTE }, &needs, 0);
    assert!(
        dock.handle(DockEvent::Answered { all: true }, &needs, 10)
            .is_some()
    );
}

#[test]
fn one_that_joins_comes_last_and_one_that_leaves_is_taken_out() {
    let mut dock = settled();
    let order = dock
        .handle(
            DockEvent::Rows,
            &view(&["new", "e", "a", "newer", "d", "c"]),
            0,
        )
        .expect("it has changed");
    assert_eq!(ids(&order), ["a", "c", "d", "e", "new", "newer"]);
    assert_eq!(dock.chosen(), Some(&"c".into()));
}

#[test]
fn when_the_chosen_one_goes_its_right_neighbour_takes_the_middle_else_the_left_one() {
    let mut dock = settled();
    dock.handle(DockEvent::Rows, &view(&["a", "b", "e"]), 0);
    assert_eq!(
        dock.chosen(),
        Some(&"e".into()),
        "d has gone with it, so the next one is e"
    );
    dock.handle(DockEvent::Rows, &view(&["a", "b"]), 0);
    assert_eq!(dock.chosen(), Some(&"b".into()));
    // The new filter hides the chosen one: the neighbour takes the middle, and the others are sorted around it.
    let mut dock = settled();
    let order = dock
        .handle(DockEvent::Filter, &view(&["a", "e", "d"]), 0)
        .expect("it's sorted");
    assert_eq!(dock.chosen(), Some(&"d".into()));
    assert_eq!(ids(&order), ["e", "d", "a"]);
}

#[test]
fn after_a_filter_that_left_nobody_the_one_from_before_is_chosen_again() {
    let mut dock = settled();
    dock.handle(DockEvent::Filter, &view(&[]), 0);
    dock.handle(DockEvent::Filter, &view(&[]), 0);
    assert_eq!((dock.chosen(), dock.order().len()), (None, 0));
    assert_eq!(dock.to_remember(), Some(&"c".into()));
    // The app can end meanwhile.
    let mut after_a_start = Dock::new(Vec::new(), dock.to_remember().cloned());
    after_a_start.handle(DockEvent::Rows, &view(&[]), 0);
    for dock in [&mut dock, &mut after_a_start] {
        dock.handle(DockEvent::Filter, &view(&["a", "b", "c", "d"]), 0);
        assert_eq!(dock.chosen(), Some(&"c".into()));
    }
    // It's gone for good, so the neediest takes its place.
    dock.handle(DockEvent::Filter, &view(&[]), 0);
    dock.handle(DockEvent::Filter, &view(&["d", "a"]), 0);
    assert_eq!(dock.chosen(), Some(&"d".into()));
}

#[test]
fn an_empty_list_empties_the_dock_only_when_names_were_read() {
    let mut dock = settled();
    let unread = DockView {
        needs: vec![],
        names_read: false,
    };
    assert_eq!(dock.handle(DockEvent::Rows, &unread, 0), None);
    assert_eq!(dock.order().len(), 5);
    assert_eq!(dock.handle(DockEvent::Rows, &view(&[]), 0), Some(vec![]));
    assert_eq!(dock.chosen(), None);
}

/// Whatever happens: the dock has exactly the Fonsos of the list, the chosen one is among them, and those that stay
/// keep their order under a finger.
#[test]
fn random_events_never_lose_a_fonso_or_sort_under_a_finger() {
    const ALL: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
    cases(
        "random_events_never_lose_a_fonso_or_sort_under_a_finger",
        300,
        |random| {
            let mut dock = from_disk();
            let mut touching = false;
            let mut now = 0;
            for _ in 0..30 {
                now += random.below(1_500) as i64;
                let event = event(random, &ALL);
                touching = match &event {
                    DockEvent::Touched(on) => *on,
                    DockEvent::Front { .. } => false,
                    _ => touching,
                };
                let mut present: Vec<&str> =
                    ALL.into_iter().filter(|_| !random.once_in(5)).collect();
                random.shuffle(&mut present);
                let before = dock.order().to_vec();
                let answer = dock.handle(event.clone(), &view(&present), now);
                assert_eq!(answer.is_some(), before != dock.order(), "{event:?}");

                let mut standing = ids(dock.order());
                assert!(
                    present.is_empty()
                        || standing.contains(&dock.chosen().expect("one is chosen").as_str())
                );
                if touching && !before.is_empty() {
                    let stayed: Vec<_> = before
                        .iter()
                        .filter(|fonso| dock.order().contains(fonso))
                        .collect();
                    assert_eq!(
                        dock.order().iter().take(stayed.len()).collect::<Vec<_>>(),
                        stayed,
                        "{event:?}"
                    );
                }
                standing.sort_unstable();
                present.sort_unstable();
                assert_eq!(standing, present, "{event:?}");
            }
        },
    );
}

fn event(random: &mut Random, all: &[&str]) -> DockEvent {
    match random.below(7) {
        0 | 1 => DockEvent::Rows,
        2 => DockEvent::Answered {
            all: random.once_in(2),
        },
        3 => DockEvent::Touched(random.once_in(2)),
        4 => DockEvent::Front {
            away: random.below(10) as i64 * MINUTE,
        },
        5 => DockEvent::Filter,
        _ => DockEvent::Chosen(all[random.below(all.len())].into()),
    }
}
