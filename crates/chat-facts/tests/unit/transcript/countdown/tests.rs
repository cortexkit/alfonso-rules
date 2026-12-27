use super::*;
use crate::clock::Zone;
use crate::transcript::recorded_run;

const RECEIVED: i64 = 10_000;

fn detail(name: &str) -> LastRun {
    recorded_run(&sample(name))
}

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/fixtures/phone-reader-run-awaits-v3/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn published_details_and_watch_replies_say_what_the_retry_is_doing() {
    for (details, watch, expected) in [
        (
            "11-details-rate-limited",
            "12-watch-rate-limited",
            Some("Retrying in 4 s. Attempt 2."),
        ),
        (
            "13-details-server-busy",
            "14-watch-server-busy",
            Some("Retrying in 4 s. Attempt 2."),
        ),
        (
            "15-details-provider-retry",
            "16-watch-provider-retry",
            Some("Retrying in 4 s. Attempt 2."),
        ),
        ("17-details-short-wait", "18-watch-short-wait", None),
        (
            "19-details-retry-past-next",
            "20-watch-retry-past-next",
            Some("Retrying now…"),
        ),
        ("21-details-retry-cleared", "22-watch-retry-cleared", None),
    ] {
        for run in [detail(details), recorded_run(&sample(watch))] {
            let actual = run.retry_at(RECEIVED, RECEIVED, crate::Language::English);
            assert_eq!(
                actual.as_ref().map(|(line, _)| line.words.as_str()),
                expected,
                "{details} / {watch}"
            );
            assert_eq!(
                run.ending(RECEIVED, Zone::Utc, crate::Language::English)
                    .map(|line| line.words),
                expected.map(str::to_owned)
            );
            if let Some((line, next)) = actual {
                assert_eq!(line.tone, Tone::Waiting);
                assert_eq!(line.said, run.awaits.unwrap().message);
                assert_eq!(
                    next,
                    (line.words != "Retrying now…").then_some(RECEIVED + 1_000)
                );
            }
        }
    }
}

#[test]
fn countdown_uses_app_time_and_changes_at_the_exact_second_boundary() {
    let mut run = detail("15-details-provider-retry");
    run.state = "paused".into();
    let mut wait = run.retry_wait().unwrap().clone();
    wait.deadline_ms = Some(wait.since_ms + 100_000);
    for (length, elapsed, attempt, expected) in [
        (1_999, 0, Some(2), None),
        (
            2_000,
            0,
            Some(2),
            Some(("Retrying in 2 s. Attempt 2.", Some(1_000))),
        ),
        (4_000, 0, Some(1), Some(("Retrying in 4 s.", Some(1_000)))),
        (4_000, 999, None, Some(("Retrying in 4 s.", Some(1_000)))),
        (4_000, 1_000, None, Some(("Retrying in 3 s.", Some(2_000)))),
        (4_000, 3_999, None, Some(("Retrying in 1 s.", Some(4_000)))),
        (4_000, 4_000, Some(2), Some(("Retrying now…", None))),
        (4_000, 5_000, Some(2), Some(("Retrying now…", None))),
        (60_000, 0, None, Some(("Retrying in 1 min.", Some(1_000)))),
        (
            65_000,
            0,
            Some(3),
            Some(("Retrying in 1 min 5 s. Attempt 3.", Some(1_000))),
        ),
    ] {
        wait.next_ms = Some(wait.since_ms + length);
        wait.attempt = attempt;
        run.awaits = Some(wait.clone());
        let actual = run.retry_at(RECEIVED, RECEIVED + elapsed, crate::Language::English);
        assert_eq!(
            actual
                .as_ref()
                .map(|(line, next)| (line.words.as_str(), next.map(|at| at - RECEIVED))),
            expected,
            "{length} ms wait after {elapsed} ms"
        );
    }
}

#[test]
fn countdown_leaves_other_parties_reasons_and_ended_runs_to_their_own_words() {
    let mut run = detail("15-details-provider-retry");
    run.state = "completed".into();
    assert_eq!(
        run.retry_at(RECEIVED, RECEIVED, crate::Language::English),
        None
    );
    assert_eq!(
        run.ending(RECEIVED, Zone::Utc, crate::Language::English),
        None
    );
    run.state = "active".into();
    run.awaits.as_mut().unwrap().party = "other".into();
    assert_eq!(
        run.retry_at(RECEIVED, RECEIVED, crate::Language::English),
        None
    );
    assert!(
        run.ending(RECEIVED, Zone::Utc, crate::Language::English)
            .unwrap()
            .words
            .starts_with("Waiting")
    );
    let wait = run.awaits.as_mut().unwrap();
    wait.party = "runner".into();
    wait.reason = Some("tool_held".into());
    assert_eq!(
        run.retry_at(RECEIVED, RECEIVED, crate::Language::English),
        None
    );
    assert_eq!(
        run.ending(RECEIVED, Zone::Utc, crate::Language::English),
        None
    );
}

#[test]
fn a_retry_keeps_its_received_time_until_the_wait_changes_or_ends() {
    let mut held: (Option<LastRun>, Option<i64>) = (None, None);
    let mut hears = |run: &LastRun, at: i64| {
        held.1 = received_at(held.0.as_ref(), held.1, Some(run), Some(at));
        held.0 = Some(run.clone());
        held.1
    };
    let mut run = detail("15-details-provider-retry");
    assert_eq!(hears(&run, RECEIVED), Some(RECEIVED));
    assert_eq!(
        hears(&run, RECEIVED + 1_000),
        Some(RECEIVED),
        "re-reading the same wait restarted its countdown"
    );
    run.awaits.as_mut().unwrap().reason = Some("server_busy".into());
    assert_eq!(
        hears(&run, RECEIVED + 1_100),
        Some(RECEIVED),
        "changing the reason restarted the same wait"
    );

    run.awaits.as_mut().unwrap().attempt = Some(3);
    assert_eq!(hears(&run, RECEIVED + 2_000), Some(RECEIVED + 2_000));
    run.awaits.as_mut().unwrap().since_ms += 1;
    assert_eq!(hears(&run, RECEIVED + 2_100), Some(RECEIVED + 2_100));
    run.run_id.push('2');
    assert_eq!(hears(&run, RECEIVED + 2_200), Some(RECEIVED + 2_200));

    let cleared = recorded_run(&sample("22-watch-retry-cleared"));
    assert_eq!(hears(&cleared, RECEIVED + 3_000), None);
}

/// A run paused while its agent's runner restarts, and one that ended after
/// the restart cut the same step three times, as Occipital serves them.
#[test]
fn restart_pause_and_restart_loop_say_what_the_run_is_doing() {
    let read = |name: &str| {
        std::fs::read(format!(
            "{}/fixtures/phone-reader-restart-resume-v1/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    };
    // A restart pause has no `nextMs`, so it counts nothing down; a restart
    // loop has no provider code and reads as any interrupted reply.
    for (details, watch, words, tone) in [
        (
            "01-details-paused",
            "02-watch-paused",
            "Waiting for the Fonso\u{2019}s runner to restart.",
            Tone::Waiting,
        ),
        (
            "03-details-restart-loop",
            "04-watch-restart-loop",
            "The reply was interrupted before it finished.",
            Tone::Stopped,
        ),
    ] {
        for run in [recorded_run(&read(details)), recorded_run(&read(watch))] {
            assert!(
                run.retry_at(RECEIVED, RECEIVED, crate::Language::English)
                    .is_none(),
                "{details}"
            );
            let line = run
                .ending(RECEIVED, Zone::Utc, crate::Language::English)
                .unwrap();
            assert_eq!((line.words.as_str(), line.tone), (words, tone), "{watch}");
        }
    }
}
