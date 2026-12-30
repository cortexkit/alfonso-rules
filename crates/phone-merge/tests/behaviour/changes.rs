//! The changes between two lists.

use phone_merge::{Change, Keyed, changes};

use crate::support::check_changes;

#[derive(Clone, Debug, PartialEq)]
pub struct Row(pub u32, pub u32);

impl Keyed for Row {
    type Key = u32;
    fn key(&self) -> &u32 {
        &self.0
    }
}

pub fn rows(keys: impl IntoIterator<Item = u32>) -> Vec<Row> {
    keys.into_iter().map(|key| Row(key, 0)).collect()
}

#[test]
fn each_small_difference_is_one_step() {
    let before = rows(0..100);
    assert_eq!(changes(&before, &before), []);

    let mut one_more = before.clone();
    one_more.push(Row(100, 0));
    assert_eq!(
        changes(&before, &one_more),
        [Change::Put {
            after: Some(99),
            row: Row(100, 0)
        }]
    );
    one_more.rotate_right(1);
    assert_eq!(
        changes(&before, &one_more),
        [Change::Put {
            after: None,
            row: Row(100, 0)
        }]
    );

    assert_eq!(
        changes(&before, &rows((0..100).filter(|key| *key != 40))),
        [Change::Remove(40)]
    );

    let mut other_content = before.clone();
    other_content[40].1 = 7;
    assert_eq!(
        changes(&before, &other_content),
        [Change::Replace(Row(40, 7))]
    );
}

#[test]
fn a_row_that_moves_is_taken_out_and_put_in() {
    let before = rows(0..100);
    for (from, to) in [(0, 99), (99, 0), (20, 60), (60, 20), (5, 6), (6, 5)] {
        let mut after = before.clone();
        let row = after.remove(from);
        after.insert(to, row.clone());
        let steps = changes(&before, &after);
        assert_eq!(steps.len(), 2, "from {from} to {to}: {steps:?}");
        assert_eq!(check_changes(&before, &after), 2);
    }
    let mut last_to_front = before.clone();
    last_to_front.rotate_right(1);
    let expected = [
        Change::Remove(99),
        Change::Put {
            after: None,
            row: Row(99, 0),
        },
    ];
    assert_eq!(changes(&before, &last_to_front), expected);
}

#[test]
fn from_nothing_and_to_nothing() {
    assert_eq!(check_changes(&[], &rows(0..3)), 3);
    assert_eq!(check_changes(&rows(0..3), &[]), 3);
    assert_eq!(check_changes(&rows(0..3), &rows(5..8)), 6);
}
