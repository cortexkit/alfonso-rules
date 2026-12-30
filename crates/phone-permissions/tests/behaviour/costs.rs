//! What a change and a look cost. A count says the same on every computer; a time doesn't.

use std::{hint::black_box, time::Instant};

use crate::support::*;

const MANY: usize = 2_000;

/// 2,000 permissions of 40 Fonsos on two computers, and half of them are shared.
fn many() -> [Vec<Value>; 2] {
    let one = |index: usize| {
        let fonso = format!("fonso-{}", index % 40);
        let states: &[&str] = if index.is_multiple_of(2) {
            &["applied", "applied"]
        } else {
            &[]
        };
        let base = if states.is_empty() {
            row(&index.to_string())
        } else {
            shared(&index.to_string(), states)
        };
        with(
            base,
            json!({
                "agent_id": fonso, "holder": {"kind": "agent", "agent_id": fonso},
                "subject_label": format!("Key number {}", index * 7_919 % MANY),
            }),
        )
    };
    let all: Vec<Value> = (0..MANY).map(one).collect();
    let second = all.iter().step_by(2).cloned().collect();
    [all, second]
}

fn read(lists: &[Vec<Value>; 2]) -> Permissions {
    let mut all = paired(2);
    all.set_fonsos(
        (0..40)
            .map(|index| fonso(&format!("fonso-{index}"), &format!("Name {index}"), 0))
            .collect(),
    );
    for (index, list) in lists.iter().enumerate() {
        hears(&mut all, index, &vault("v1", list), NOW);
    }
    all
}

#[test]
fn an_answer_without_news_and_a_look_put_nothing_in_order_again() {
    let mut all = read(&many());
    let before = all.work();
    hears(&mut all, 0, &unchanged("v1"), NOW);
    hears(&mut all, 1, &vault("v1", &many()[1]), NOW);
    let holders = all.page().holders;
    assert_eq!(all.work(), before, "the first level makes no row");
    assert_eq!(all.holder(&holders[3].key, NOW).rows.len(), MANY / 40);
    let after = all.work();
    assert_eq!(
        (after.compared, after.made),
        (before.compared, before.made + MANY as u64 / 40)
    );
}

#[test]
fn a_new_list_compares_each_shared_row_once_and_sorts_once() {
    let mut lists = many();
    let mut all = read(&lists);
    let before = all.work().compared;
    lists[0][1]["scope_label"] = "something else".into();
    hears(&mut all, 0, &vault("v2", &lists[0]), NOW);
    let compared = all.work().compared - before;
    // Each shared row is compared with its other copy, and 40 lists of 50 rows are sorted.
    let most = MANY as u64 / 2 + MANY as u64 * 7;
    assert!(compared <= most, "{compared} of {most}");
}

#[test]
fn a_search_looks_at_each_row_once_and_makes_only_what_it_finds() {
    let all = read(&many());
    let before = all.work();
    let found = all.search("number 1999", NOW);
    let after = all.work();
    let rows: usize = found.iter().map(|one| one.rows.len()).sum();
    assert!(rows < 5, "{rows}");
    assert_eq!(after.searched - before.searched, MANY as u64);
    assert_eq!(after.made - before.made, rows as u64);
    assert_eq!(after.compared, before.compared);
}

/// Each row could look through all others for the refusal that stops it. The list is gone through once instead.
#[test]
fn what_keeps_others_from_counting_is_looked_for_once_for_each_list() {
    let mut lists = many();
    let mut all = read(&lists);
    assert_eq!(all.work().linked, 0, "nothing is stopped");
    for (index, row) in lists[0].iter_mut().enumerate() {
        if index.is_multiple_of(50) {
            row["effect"] = "deny".into();
        } else {
            row["stopped_by"] = (index / 50 * 50).to_string().into();
        }
    }
    hears(&mut all, 0, &vault("v2", &lists[0]), NOW);
    let after = all.work();
    // A shared one reads differently on the two computers when only one of them refuses.
    let rows = MANY + MANY / 50;
    assert_eq!(after.linked, rows as u64);
    let is_led = |row: &Row| {
        let mut places = row.places.iter();
        places.any(|place| matches!(place.stopped_by, Some(StoppedBy::Refusal(_))))
    };
    let led = all_rows(&all).iter().filter(|row| is_led(row)).count();
    assert_eq!(led, MANY - MANY / 50);
    assert_eq!(
        all.work().linked,
        after.linked,
        "a look doesn't look for it again"
    );
}

#[test]
fn a_look_copies_no_text() {
    let all = read(&many());
    let texts = || -> Vec<*const u8> {
        let rows = all_rows(&all);
        let of = |row: &Row| {
            let sentence = row.sentence.as_ref().unwrap().as_str().as_ptr();
            [
                row.key.as_str().as_ptr(),
                row.subject.as_str().as_ptr(),
                sentence,
                row.places[0].computer.name.as_ptr(),
            ]
        };
        rows.iter().flat_map(of).collect()
    };
    let one = texts();
    assert_eq!(one.len(), 4 * MANY);
    assert_eq!(one, texts());
}

/// Not a test: it prints times for whoever wants to know them. `cargo test --release -- --ignored --nocapture times`
#[test]
#[ignore = "it measures and proves nothing"]
fn times() {
    let lists = many();
    let bodies = [vault("v1", &lists[0]), vault("v1", &lists[1])];
    println!("{} and {} bytes", bodies[0].len(), bodies[1].len());
    let mut all = read(&lists);
    let mut best = |what: &str, run: &mut dyn FnMut(&mut Permissions)| {
        let least = (0..20).map(|_| {
            let start = Instant::now();
            run(&mut all);
            start.elapsed()
        });
        println!("{what}: {:?}", least.min().unwrap());
    };
    let mut version = 0;
    best("reading a whole answer and joining it", &mut |all| {
        version += 1;
        let mut list = lists[0].clone();
        list[0]["scope_label"] = version.to_string().into();
        let body = vault("v", &list);
        let start = Instant::now();
        hears(all, 0, &body, NOW);
        if version == 20 {
            println!("  without making the answer: {:?}", start.elapsed());
        }
    });
    let mut turn = false;
    best("joining and ordering", &mut |all| {
        turn = !turn;
        all.set_fonsos(vec![fonso("ada", if turn { "Ada" } else { "Eda" }, 0)]);
    });
    best("all rows", &mut |all| {
        black_box(all_rows(all));
    });
    best("a search that finds one", &mut |all| {
        black_box(all.search("number 1999", NOW));
    });
    best("a search that finds all", &mut |all| {
        black_box(all.search("number", NOW));
    });
    let kept = all.to_keep(&key(0)).unwrap();
    let start = Instant::now();
    let mut later = paired(1);
    assert!(later.restore(&key(0), &kept));
    println!("restoring {} bytes: {:?}", kept.len(), start.elapsed());
}
