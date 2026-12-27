use super::*;

const BEGAN: i64 = 1_797_249_600_000;

fn after(ms: i64) -> Option<String> {
    so_far(BEGAN, BEGAN + ms, crate::Language::English)
}

#[test]
fn a_running_call_counts_from_its_third_second_on() {
    for (ms, words) in [
        (-5_000, None),
        (0, None),
        (2_000, None),
        (2_999, None),
        (3_000, Some("3 s")),
        (12_900, Some("12 s")),
        (59_999, Some("59 s")),
        (60_000, Some("1 m 00 s")),
        (200_000, Some("3 m 20 s")),
        (3_599_999, Some("59 m 59 s")),
        (3_900_000, Some("1 h 05 m")),
        (90_000_000, Some("25 h 00 m")),
    ] {
        assert_eq!(after(ms).as_deref(), words, "after {ms} ms");
    }
    assert_eq!(
        so_far(0, BEGAN, crate::Language::English),
        None,
        "nobody knows when it began"
    );
    assert_eq!(changes_in(0, BEGAN), None);
}

/// Waiting that long brings other words, and any shorter wait doesn't.
#[test]
fn it_says_when_its_words_change() {
    for ms in [
        // The first is on a computer whose clock is ahead.
        -1_500, 0, 2_999, 3_000, 12_345, 59_999, 61_001, 3_599_500, 3_600_000, 3_723_456,
    ] {
        let wait = changes_in(BEGAN, BEGAN + ms).unwrap().as_millis() as i64;
        assert_ne!(after(ms), after(ms + wait), "{wait} ms after {ms}");
        assert_eq!(after(ms), after(ms + wait - 1), "{wait} ms after {ms}");
    }
}
