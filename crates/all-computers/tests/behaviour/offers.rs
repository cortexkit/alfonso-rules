//! A computer's line on the page with the updates.

use all_computers::{
    CountsThere, FromHere, Offer, Phase, Progress, Reach, Seen, Why, offer, ticks,
};
use serde_json::{Value, json};

use crate::computers::{computer, off, on, read, report, with, with_updates};

fn digest() -> Option<String> {
    Some("ab".repeat(32))
}

fn offered(value: &Value) -> Offer {
    offer(&on("oak-server", &read(value)))
}

fn cant(code: &str) -> Value {
    json!({"update_from_here": {"possible": false, "code": code, "sentence": "Something in English."}})
}

/// The same computer while an update is under way.
fn running(progress: Value) -> Value {
    let apply =
        json!({"run_id": "r", "state": "running", "plan_digest": "ab", "progress": progress});
    let updates = json!({"report": report(&[("aft", None, "0.88.0")]), "apply": apply});
    with(with_updates(), json!({"updates": updates}))
}

#[test]
fn what_stands_further_up_goes_first() {
    let download = json!({"phase": "download", "part": "aft", "done": 3, "of": 12, "done_bytes": 41_943_040, "total_bytes": 67_108_864});
    let everything = with(running(download), cant("asks_there"));
    let snapshot = read(&everything);
    let seen = Seen {
        updates_from_here: FromHere::SwitchedOff,
        counts_there: CountsThere::No,
        ..on("oak-server", &snapshot)
    };
    let progress = Progress {
        phase: Phase::Download,
        percent: Some(62),
    };
    assert_eq!(offer(&seen), Offer::Running(progress));

    // The run was under way when it was there last. Now it's off.
    let gone = Seen {
        reach: Reach::Off { since_ms: None },
        ..seen
    };
    assert_eq!(offer(&gone), Offer::Off { updates: Some(1) });
    assert_eq!(
        offer(&Seen {
            reach: Reach::TooOld,
            ..seen
        }),
        Offer::TooOld
    );
    assert_eq!(
        offer(&Seen {
            reach: Reach::Refused,
            ..seen
        }),
        Offer::Refused
    );

    let idle = read(&with(with_updates(), cant("asks_there")));
    let seen = |updates_from_here, counts_there| {
        offer(&Seen {
            updates_from_here,
            counts_there,
            ..on("oak-server", &idle)
        })
    };
    assert_eq!(
        seen(FromHere::SwitchedOff, CountsThere::No),
        Offer::SwitchedOff
    );
    assert_eq!(
        seen(FromHere::SwitchedOff, CountsThere::NotKnown),
        Offer::SwitchedOff
    );
    assert_eq!(seen(FromHere::Offered, CountsThere::No), Offer::DoesntCount);
    assert_eq!(seen(FromHere::TooOld, CountsThere::No), Offer::DoesntCount);
    for from_here in [FromHere::Offered, FromHere::TooOld, FromHere::NotKnown] {
        for counts_there in [CountsThere::Yes, CountsThere::NotKnown] {
            assert_eq!(seen(from_here, counts_there), Offer::Not(Why::AsksThere));
        }
    }

    assert_eq!(offered(&computer(&[])), Offer::UpToDate);
    assert_eq!(
        offered(&with_updates()),
        Offer::Updates {
            count: 2,
            plan_digest: digest()
        }
    );
}

#[test]
fn each_reason_has_its_own() {
    for (code, why) in [
        ("asks_there", Why::AsksThere),
        ("no_room", Why::NoRoom),
        ("unfinished", Why::Unfinished),
        ("not_checked_yet", Why::NotChecked),
    ] {
        assert_eq!(offered(&with(with_updates(), cant(code))), Offer::Not(why));
    }
    let Offer::Not(Why::Other(Some(served))) = offered(&with(with_updates(), cant("sleepy")))
    else {
        panic!("a reason from tomorrow");
    };
    assert_eq!(served.text(), "Something in English.");
    let bare = with(
        with_updates(),
        json!({"update_from_here": {"possible": false}}),
    );
    assert_eq!(offered(&bare), Offer::Not(Why::Other(None)));
    // The computer's word is enough, also if its report can't be read.
    let busy = with(with_updates(), cant("update_running"));
    assert_eq!(offered(&busy), Offer::Running(Progress::default()));
    let nothing = with(computer(&[]), json!({"updates": null}));
    assert_eq!(offered(&nothing), Offer::UpToDate);
}

#[test]
fn it_cant_be_started_as_long_as_somebody_doesnt_say_so() {
    let unstarted = Offer::Updates {
        count: 2,
        plan_digest: None,
    };
    let snapshot = read(&with_updates());
    for (updates_from_here, counts_there) in [
        (FromHere::TooOld, CountsThere::Yes),
        (FromHere::NotKnown, CountsThere::Yes),
        (FromHere::Offered, CountsThere::NotKnown),
    ] {
        let seen = Seen {
            updates_from_here,
            counts_there,
            ..on("oak-server", &snapshot)
        };
        assert_eq!(offer(&seen), unstarted);
    }
    for from_here in [json!(null), json!({}), json!({"possible": "yes"})] {
        let other = with(with_updates(), json!({"update_from_here": from_here}));
        assert_eq!(offered(&other), unstarted);
    }
    for digest in [
        json!(null),
        json!("AB".repeat(32)),
        json!("ab"),
        json!("zz".repeat(32)),
    ] {
        let mut other = with_updates();
        other["updates"]["report"]["plan_digest"] = digest;
        assert_eq!(offered(&other), unstarted);
    }
}

#[test]
fn nothing_is_up_to_date_without_a_whole_check() {
    let bare = |updates: Value| {
        let other = json!({"updates": updates, "update_from_here": {"possible": true}});
        offered(&with(computer(&[]), other))
    };
    assert_eq!(bare(json!({"report": report(&[])})), Offer::UpToDate);
    for updates in [
        json!(null),
        json!({"report": null, "refreshing": true}),
        json!({"report": with(report(&[]), json!({"index": {"state": "unavailable"}}))}),
        json!({"report": with(report(&[]), json!({"index": null}))}),
        json!({"report": with(report(&[]), json!({"updates": null}))}),
        json!({"report": with(report(&[]), json!({"schema": "ck.upgrade.check/v2"}))}),
    ] {
        assert_eq!(bare(updates.clone()), Offer::Unknown, "{updates}");
    }
    // A row that can't be read is an update all the same.
    let broken = json!({"report": with(report(&[]), json!({"updates": [{"id": 7}, null]}))});
    assert!(matches!(bare(broken), Offer::Updates { count: 2, .. }));
}

#[test]
fn a_computer_that_is_off_has_what_it_said_last() {
    let snapshot = read(&with_updates());
    assert_eq!(
        offer(&off("willow", &snapshot)),
        Offer::Off { updates: Some(2) }
    );
    assert_eq!(
        offer(&off("willow", &read(&computer(&[])))),
        Offer::Off { updates: Some(0) }
    );
    let unknown = Seen {
        snapshot: None,
        ..off("willow", &snapshot)
    };
    assert_eq!(offer(&unknown), Offer::Off { updates: None });
    assert_eq!(
        offer(&Seen {
            snapshot: None,
            ..on("willow", &snapshot)
        }),
        Offer::Unknown
    );
}

/// Why something can't be updated from here says nothing where nothing is left to update.
#[test]
fn one_that_is_up_to_date_says_only_that() {
    let snapshot = read(&with(computer(&[]), cant("asks_there")));
    let seen = Seen {
        updates_from_here: FromHere::SwitchedOff,
        counts_there: CountsThere::No,
        ..on("oak-server", &snapshot)
    };
    assert_eq!(offer(&seen), Offer::UpToDate);
}

#[test]
fn this_computer_updates_itself() {
    let here = |value: &Value| {
        let snapshot = read(value);
        offer(&Seen {
            here: true,
            updates_from_here: FromHere::SwitchedOff,
            counts_there: CountsThere::No,
            ..on("birch", &snapshot)
        })
    };
    for code in ["asks_there", "no_room", "sleepy"] {
        let value = with(with_updates(), cant(code));
        assert_eq!(
            here(&value),
            Offer::Updates {
                count: 2,
                plan_digest: digest()
            }
        );
    }
    assert_eq!(here(&computer(&[])), Offer::UpToDate);
    assert!(matches!(here(&running(json!(null))), Offer::Running(_)));
}

#[test]
fn how_far_a_run_is() {
    let progress = |value: Value| match offered(&running(value)) {
        Offer::Running(progress) => (progress.phase, progress.percent),
        other => panic!("{other:?}"),
    };
    let download = |done: Value, total: Value| {
        progress(json!({"phase": "download", "done_bytes": done, "total_bytes": total}))
    };
    assert_eq!(download(json!(0), json!(9)), (Phase::Download, Some(0)));
    assert_eq!(
        download(json!(u64::MAX), json!(u64::MAX)),
        (Phase::Download, Some(100))
    );
    // 99.9% isn't all of it.
    assert_eq!(
        download(json!(999), json!(1000)),
        (Phase::Download, Some(99))
    );
    for (done, total) in [
        (json!(1), json!(0)),
        (json!(0), json!(0)),
        (json!(2), json!(1)),
        (json!(-1), json!(5)),
        (json!(null), json!(5)),
    ] {
        assert_eq!(download(done, total), (Phase::Download, None));
    }
    assert_eq!(progress(json!({"phase": "backup"})), (Phase::Backup, None));
    assert_eq!(
        progress(json!({"phase": "install"})),
        (Phase::Install, None)
    );
    assert_eq!(
        progress(json!({"phase": "restart"})),
        (Phase::Restart, None)
    );
    assert_eq!(progress(json!({"phase": "check"})), (Phase::Check, None));
    assert_eq!(progress(json!({"phase": "sharing"})), (Phase::Other, None));
    assert_eq!(progress(json!("soon")), (Phase::Other, None));
    // What an earlier run came to isn't a run.
    for state in [
        json!("succeeded"),
        json!("failed"),
        json!("interrupted"),
        json!(null),
    ] {
        let updates =
            json!({"report": report(&[("aft", None, "0.88.0")]), "apply": {"state": state}});
        let value = with(with_updates(), json!({"updates": updates}));
        assert_eq!(
            offered(&value),
            Offer::Updates {
                count: 1,
                plan_digest: digest()
            }
        );
    }
}

#[test]
fn nobody_confirms_what_a_computer_would_refuse_for_its_clock() {
    const MINUTE: i64 = 60 * 1000;
    let waiting = read(&with_updates());
    let at = |clock_ahead_ms, here| {
        offer(&Seen {
            clock_ahead_ms,
            here,
            ..on("oak-server", &waiting)
        })
    };
    let ready = at(None, false);
    assert!(matches!(
        ready,
        Offer::Updates {
            plan_digest: Some(_),
            ..
        }
    ));
    for ahead in [0, 4 * MINUTE, -4 * MINUTE] {
        assert_eq!(at(Some(ahead), false), ready, "{ahead}");
    }
    for ahead in [4 * MINUTE + 1, -4 * MINUTE - 1, i64::MIN, i64::MAX] {
        assert_eq!(
            at(Some(ahead), false),
            Offer::Not(Why::ClocksDiffer),
            "{ahead}"
        );
        // Nothing is sent to the computer that the app runs on.
        assert!(matches!(at(Some(ahead), true), Offer::Updates { .. }));
    }

    // Another reason goes first, and a computer that's up to date has nothing to confirm.
    let busy = read(&with(with_updates(), cant("no_room")));
    let busy = Seen {
        clock_ahead_ms: Some(HOUR_AHEAD),
        ..on("oak-server", &busy)
    };
    assert_eq!(offer(&busy), Offer::Not(Why::NoRoom));
}

const HOUR_AHEAD: i64 = 60 * 60 * 1000;

/// Otherwise the computer refuses the yes for good, and nobody has to confirm anything to learn that.
#[test]
fn one_that_asks_first_can_be_ticked_if_it_asks_when_the_yes_comes() {
    for (cortexkit, devices, can_be_ticked) in [
        (json!("0.25.84"), json!("0.1.26"), true),
        (json!("0.26.0"), json!("0.2.0"), true),
        (json!("0.25.83"), json!("0.1.26"), false),
        (json!("0.25.84"), json!("0.1.25"), false),
        (json!("newer"), json!("0.1.26"), false),
        (json!("0.25.84"), json!(null), false),
        (json!(null), json!("0.1.26"), false),
    ] {
        let mut one = with(with_updates(), json!({"cortexkit": {"version": cortexkit}}));
        let parts = one["parts"].as_array_mut().unwrap();
        parts.retain(|part| part["module_id"] != "callosum");
        parts.push(
            json!({"module_id": "callosum", "name": "Connected Devices", "version": devices}),
        );
        let snapshot = read(&one);
        let seen = Seen {
            counts_there: CountsThere::AsksFirst,
            ..on("oak-server", &snapshot)
        };
        let tick = ticks(&[seen]).remove(0);
        assert_eq!(tick.asks_first, can_be_ticked, "{cortexkit} {devices}");
        assert_eq!(tick.plan_digest.is_some(), can_be_ticked);
        assert_eq!(tick.offer == Offer::DoesntCount, !can_be_ticked);
        let here = ticks(&[Seen { here: true, ..seen }]).remove(0);
        assert!(here.plan_digest.is_some() && !here.asks_first);
    }
}

#[test]
fn what_a_computer_says_about_this_device() {
    for (word, counts) in [
        ("counts", CountsThere::Yes),
        ("waits", CountsThere::AsksFirst),
        ("not_listed", CountsThere::No),
        ("not_known", CountsThere::NotKnown),
        ("no_key", CountsThere::No),
        ("tomorrow", CountsThere::NotKnown),
    ] {
        assert_eq!(CountsThere::of(word), counts, "{word}");
    }
}
