use super::written_at;

#[test]
fn today_reads_as_the_time_and_other_days_name_the_day() {
    let said = |then, now| written_at(then, now, super::Zone::Utc, crate::Language::English);
    let noon = utc(2026, 12, 4, 12, 0, 0);
    assert_eq!(said(utc(2026, 12, 4, 11, 59, 0), noon), "11:59");
    assert_eq!(said(utc(2026, 12, 3, 12, 0, 0), noon), "3 Dec 12:00");
    assert_eq!(said(utc(2025, 10, 30, 12, 0, 0), noon), "30 Oct 2025 12:00");
    // At the turn of a year yesterday has another year, and says it.
    let new_year = utc(2027, 1, 1, 12, 0, 0);
    assert_eq!(
        said(utc(2026, 12, 31, 12, 0, 0), new_year),
        "31 Dec 2026 12:00"
    );
}

/// Milliseconds at a moment in UTC, so the words are known exactly.
fn utc(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> i64 {
    chrono::NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, s)
        .unwrap()
        .and_utc()
        .timestamp_millis()
}

#[test]
fn a_moment_from_which_something_holds_is_never_said_too_early() {
    use super::from_minute;
    let zone = super::Zone::Utc;
    let now = utc(2026, 12, 4, 18, 0, 0);
    let at = |hour, minute, second| utc(2026, 12, 4, hour, minute, second);
    assert_eq!(
        from_minute(at(19, 26, 0), now, zone, crate::Language::English),
        "19:26"
    );
    assert_eq!(
        from_minute(at(19, 26, 0) + 1, now, zone, crate::Language::English),
        "19:27"
    );
    assert_eq!(
        from_minute(at(19, 26, 59), now, zone, crate::Language::English),
        "19:27"
    );
    assert_eq!(
        from_minute(at(23, 59, 1), now, zone, crate::Language::English),
        "5 Dec 00:00"
    );
}

#[test]
fn the_seconds_form_follows_the_same_rule_of_days_and_years() {
    use super::written_at_seconds;
    let zone = super::Zone::Utc;
    let now = utc(2026, 12, 4, 18, 0, 0);
    assert_eq!(
        written_at_seconds(
            utc(2026, 12, 4, 17, 26, 5),
            now,
            zone,
            crate::Language::English
        ),
        "17:26:05"
    );
    assert_eq!(
        written_at_seconds(
            utc(2026, 11, 12, 17, 26, 5),
            now,
            zone,
            crate::Language::English
        ),
        "12 Nov 17:26:05"
    );
    assert_eq!(
        written_at_seconds(
            utc(2025, 11, 12, 17, 26, 5),
            now,
            zone,
            crate::Language::English
        ),
        "12 Nov 2025 17:26:05"
    );
    assert_eq!(
        written_at(
            utc(2025, 11, 12, 17, 26, 5),
            now,
            zone,
            crate::Language::English
        ),
        "12 Nov 2025 17:26"
    );
}
