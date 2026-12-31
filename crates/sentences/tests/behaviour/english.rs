use chrono::{DateTime, FixedOffset};
use sentences::{EnglishZone, Language, Of, Piece, Sentence, TimeForm, english};

fn epoch(date: &str) -> i64 {
    DateTime::parse_from_rfc3339(date)
        .unwrap()
        .timestamp_millis()
}

fn zone() -> EnglishZone {
    EnglishZone {
        now: epoch("2026-12-27T23:00:00Z"),
        offset: FixedOffset::east_opt(3_600).unwrap(),
    }
}

fn say(piece: Piece) -> String {
    english(
        &Sentence {
            language: Language::English,
            pieces: vec![piece],
        },
        zone(),
    )
}

#[test]
fn english_writes_parts_in_order_unchanged() {
    let sentence = Sentence {
        language: Language::English,
        pieces: vec![
            Piece::Words("For ".to_owned()),
            Piece::Name {
                text: "Cedar".to_owned(),
                of: Of::Fonso,
                id: Some("not-shown".to_owned()),
            },
            Piece::Words(": “".to_owned()),
            Piece::Quote {
                text: "hello".to_owned(),
                from: None,
            },
            Piece::Words("”".to_owned()),
        ],
    };
    assert_eq!(english(&sentence, zone()), "For Cedar: “hello”");
}

#[test]
fn english_keeps_every_digit_of_money() {
    for (nanos, currency, shown) in [
        (0, "USD", "$0.00"),
        (1, "USD", "$0.000000001"),
        (37_500_000, "USD", "$0.0375"),
        (1_204_000_000_000, "USD", "$1204.00"),
        (12_000_000_000, "CHF", "CHF 12.00"),
        (10_000_000, "EUR", "€0.01"),
        (999_999_999, "GBP", "£0.999999999"),
        (u64::MAX, "USD", "$18446744073.709551615"),
    ] {
        assert_eq!(
            say(Piece::Money {
                nanos,
                currency: currency.to_owned()
            }),
            shown
        );
    }
}

#[test]
fn english_counts_group_by_threes_and_sizes_follow_the_computer() {
    assert_eq!(say(Piece::Count(0)), "0");
    assert_eq!(say(Piece::Count(1_204)), "1,204");
    assert_eq!(say(Piece::Count(u64::MAX)), "18,446,744,073,709,551,615");
    for (bytes, shown) in [
        (0, "0 B"),
        (999, "999 B"),
        (1_000, "1 KB"),
        (999_700, "1 MB"),
        (7_200_000, "7.2 MB"),
        (u64::MAX, "18446744.1 TB"),
    ] {
        assert_eq!(say(Piece::Size(bytes)), shown);
    }
}

#[test]
fn english_times_take_their_day_and_year_from_the_supplied_zone() {
    let at = epoch("2026-12-28T13:05:00Z");
    assert_eq!(
        say(Piece::Time {
            at,
            form: TimeForm::Moment
        }),
        "28 Dec, 14:05"
    );
    assert_eq!(
        say(Piece::Time {
            at,
            form: TimeForm::Clock
        }),
        "14:05"
    );
    let at = epoch("2026-12-31T23:05:00Z");
    assert_eq!(
        say(Piece::Time {
            at,
            form: TimeForm::Moment
        }),
        "1 Jan 2027, 00:05"
    );
    assert_eq!(
        say(Piece::Time {
            at,
            form: TimeForm::Day
        }),
        "1 Jan 2027"
    );
    assert_eq!(
        say(Piece::Time {
            at: zone().now + 5_000,
            form: TimeForm::Left
        }),
        "5 seconds"
    );
    assert_eq!(
        say(Piece::Time {
            at: zone().now - 5_000,
            form: TimeForm::Left
        }),
        "0 seconds"
    );
    assert_eq!(
        say(Piece::Time {
            at: i64::MAX,
            form: TimeForm::Day
        }),
        "9223372036854775807 ms since 1970-01-01 UTC"
    );
}

#[test]
fn english_spans_show_the_two_largest_nonzero_units() {
    for (millis, shown) in [
        (0, "0 seconds"),
        (1, "1 millisecond"),
        (5_401_000, "1 hour 30 minutes"),
        (8_640_000_000, "100 days"),
        (8_643_600_000, "100 days 1 hour"),
    ] {
        assert_eq!(say(Piece::Duration(millis)), shown);
    }
}
