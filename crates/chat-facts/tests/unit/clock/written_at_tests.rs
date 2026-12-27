use super::{clock, day, written_at};

#[test]
fn today_reads_as_the_time_and_other_days_name_the_day() {
    let day_ms = 86_400_000;
    // Noon local time, so a day either side stays on its own date
    // whatever the computer's time zone.
    let now = chrono::Local::now()
        .date_naive()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .timestamp_millis();
    assert_eq!(
        written_at(
            now - 60_000,
            now,
            super::Zone::Local,
            crate::Language::English
        ),
        clock(now - 60_000, super::Zone::Local, crate::Language::English)
    );
    let yesterday = now - day_ms;
    assert_eq!(
        written_at(yesterday, now, super::Zone::Local, crate::Language::English),
        format!(
            "{} {}",
            day(yesterday, super::Zone::Local, crate::Language::English),
            clock(yesterday, super::Zone::Local, crate::Language::English)
        )
    );
    let long_ago = now - 400 * day_ms;
    let said = written_at(long_ago, now, super::Zone::Local, crate::Language::English);
    let year = chrono::DateTime::from_timestamp_millis(long_ago)
        .unwrap()
        .with_timezone(&chrono::Local)
        .format("%Y")
        .to_string();
    assert!(said.contains(&year), "{said} doesn't name its year");
    assert!(
        said.ends_with(&clock(
            long_ago,
            super::Zone::Local,
            crate::Language::English
        )),
        "{said}"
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
