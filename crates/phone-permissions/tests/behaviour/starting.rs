//! A computer that has just started: its list lacks modules that it can't name, and says so.

use phone_merge::Now;

use crate::support::*;

const SECOND: Millis = 1_000;

fn unchanged_and_starting(version: &str) -> Vec<u8> {
    json!({"version": version, "unchanged": true, "catalog_incomplete": true})
        .to_string()
        .into_bytes()
}

/// The computers that are called still starting, and whether that takes long.
fn still_starting(notes: &[Note]) -> Vec<(ComputerKey, bool)> {
    let its = notes.iter().filter_map(|note| match note {
        Note::StillStarting {
            computer,
            takes_long,
        } => Some((computer.key.clone(), *takes_long)),
        _ => None,
    });
    its.collect()
}

fn is_starting(all: &Permissions) -> bool {
    !still_starting(&all.page().notes).is_empty()
}

fn adas_page(all: &Permissions) -> HolderPage {
    all.holder(&HolderKey::Fonso("ada".into()), NOW)
}

#[test]
fn each_recorded_computer_says_so_until_its_list_is_complete() {
    let samples: Value = serde_json::from_str(include_str!(
        "../../fixtures/permissions-catalog-state-v1/cases.json"
    ))
    .expect("JSON");
    let feature = samples["feature"].as_str().expect("the feature");
    assert!(CLIENT_FEATURES.contains(&feature));
    let cases = samples["cases"].as_object().expect("the cases");
    assert_eq!(cases.len(), 6);
    for (case, steps) in cases {
        let mut all = paired(1);
        let mut seen = 0;
        for step in steps.as_array().expect("the steps") {
            let name = step["step"].as_str().expect("its name");
            let reply = step["reply"].to_string();
            if step["params"].get("clientFeatures").is_none() {
                // An older app gets this one. The same bytes come from a computer that can't say it.
                let mut older = paired(1);
                hears(&mut older, 0, reply.as_bytes(), NOW);
                assert!(!is_starting(&older), "{case}, {name}");
                continue;
            }
            seen += 1;
            let ask = all.ask(&key(0)).expect("a paired computer");
            let sent: Value = serde_json::from_str(&ask.params).expect("JSON");
            // The recording names no version again before the complete list, and this reader does.
            if name != "complete" {
                assert_eq!(
                    sent.get("since_version"),
                    step["params"].get("since_version"),
                    "{case}, {name}"
                );
            }
            let taken = all.heard(ask.id, Came::Answer(reply.as_bytes()), NOW);
            assert_eq!(taken.unexpected, None, "{case}, {name}");
            let page = all.page();
            let expected = if name == "complete" {
                vec![]
            } else {
                vec![(key(0), false)]
            };
            assert_eq!(still_starting(&page.notes), expected, "{case}, {name}");
            assert!(!page.nothing, "{case}, {name}");
            let rows = match name {
                "complete" => 2,
                _ if case.starts_with("no-module") => 0,
                _ => 1,
            };
            assert_eq!(all_rows(&all).len(), rows, "{case}, {name}");
        }
        assert_eq!(seen, 3, "{case}");
    }
}

/// The worst would be that a permission disappears that is still in force, or that one stays that is gone.
#[test]
fn a_known_row_stays_until_a_complete_list_lacks_it() {
    let body = |rows: &[Value]| {
        answer(
            "v1",
            &[
                module("vault", rows),
                module("other", &[with(row("o"), json!({"module": "other"}))]),
            ],
        )
    };
    let other = module("other", &[with(row("o"), json!({"module": "other"}))]);
    let others = std::slice::from_ref(&other);
    let ways: [(Vec<u8>, &[&str]); 3] = [
        (answer("v2", others), &["key o"]),
        // The same modules, and by now they're all.
        (unchanged("v2"), &["key o"]),
        (body(&[row("a")]), &["key a", "key o"]),
    ];
    for (complete, expected) in ways {
        let what = String::from_utf8_lossy(&complete).into_owned();
        let mut all = paired(1);
        hears(&mut all, 0, &body(&[row("a")]), NOW);
        for (later, reply) in [
            (1, starting("v2", others)),
            (2, unchanged_and_starting("v2")),
        ] {
            let taken = hears(&mut all, 0, &reply, NOW + later * HOUR);
            assert_eq!(taken.unexpected, None);
            assert_eq!(taken.list_changed, later == 1, "{what}");
            let rows = all_rows(&all);
            let [missing, there] = &rows[..] else {
                panic!("{rows:#?}");
            };
            assert_eq!(missing.subject.as_str(), "key a");
            assert_eq!(missing.places[0].seen, Seen::NotSince(Some(NOW)));
            assert_eq!(missing.offer, Offer::Nothing, "it couldn't work");
            assert!(!missing.revoked);
            assert_eq!(there.places[0].seen, Seen::WithTheList);
            assert_eq!(there.offer, Offer::Revoke);
            assert!(is_starting(&all));
        }
        let taken = hears(&mut all, 0, &complete, NOW + 3 * HOUR);
        assert!(taken.list_changed, "{what}");
        assert_eq!(subjects(&all), expected, "{what}");
        assert!(all.page().notes.is_empty(), "{what}");
    }
}

/// An older computer can't say that something is missing. A list of it that doesn't name a module proves nothing, before and after.
#[test]
fn a_computer_that_never_said_it_proves_nothing_by_not_saying_it() {
    let mut all = one_with(&[row("a")]);
    for _ in 0..2 {
        hears(&mut all, 0, &answer("v2", &[]), NOW);
        assert_eq!(subjects(&all), ["key a"]);
        assert!(!is_starting(&all));
    }
}

#[test]
fn any_other_value_counts_as_complete_and_is_noted() {
    let odd = [
        json!(false),
        json!(null),
        json!(1),
        json!("true"),
        json!({}),
    ];
    for value in odd {
        let more = json!({"catalog_incomplete": value});
        let body = with(json!({"version": "v2", "modules": []}), more.clone());
        let mut all = paired(1);
        let taken = hears(&mut all, 0, body.to_string().as_bytes(), NOW);
        assert!(taken.unexpected.is_some() && taken.list_changed, "{value}");
        assert!(all.page().nothing, "{value}");
        let body = with(json!({"version": "v2", "unchanged": true}), more);
        let taken = hears(&mut all, 0, body.to_string().as_bytes(), NOW);
        assert!(taken.unexpected.is_some() && !taken.list_changed);
        assert!(all.page().nothing && all.page().notes.is_empty(), "{value}");
    }
    let twice =
        br#"{"version":"v","modules":[],"catalog_incomplete":true,"catalog_incomplete":true}"#;
    let mut all = paired(1);
    assert!(hears(&mut all, 0, twice, NOW).unexpected.is_some());
    assert!(!is_starting(&all), "nobody can say which of them counts");
}

#[test]
fn a_revocation_waits_for_a_complete_list() {
    let pending = br#"{"outcome":"pending"}"#;
    let revoked = br#"{"outcome":"revoked"}"#;
    for (end, is_revoked) in [
        (End::Answer(pending), false),
        (End::Answer(revoked), true),
        (End::NotKnown, false),
    ] {
        for is_still_there in [true, false] {
            let mut all = one_with(&[row("a")]);
            let asks = all.press(&only(&all).key);
            let _ = all.heard(asks[0].id, Came::Answer(&unchanged("v1")), NOW);
            let asked = question(&all);
            let calls = all.confirm(asked.id, &asked.choices[0]);
            let ask = all.ended(calls[0].id, end).ask.expect("a reading");
            let before = states(&only(&all));
            let _ = all.heard(ask.id, Came::Answer(&starting("v2", &[])), NOW + 1);
            for _ in 0..2 {
                let row = only(&all);
                assert_eq!(
                    states(&row),
                    before,
                    "{end:?}: the list knows nothing of it"
                );
                assert_eq!(matches!(before[0], PlaceState::Revoked { .. }), is_revoked);
                hears(&mut all, 0, &unchanged_and_starting("v2"), NOW + 2);
            }
            // It's there after all, or it's gone. Only now somebody knows.
            if is_still_there {
                hears(&mut all, 0, &vault("v3", &[row("a")]), NOW + 3);
                assert_eq!(states(&only(&all)), [PlaceState::Allowed], "{end:?}");
                assert_eq!(only(&all).offer, Offer::Revoke);
            } else {
                hears(&mut all, 0, &unchanged("v2"), NOW + 3);
                assert!(all.page().nothing, "{end:?}");
            }
        }
    }
}

#[test]
fn a_press_on_what_is_not_there_yet_does_not_call_it_gone() {
    let mut all = one_with(&[row("a")]);
    let asks = all.press(&only(&all).key);
    let _ = all.heard(asks[0].id, Came::Answer(&starting("v2", &[])), NOW);
    assert!(matches!(all.asking(), Some(Asking::CantRead { .. })));
    assert!(all.press(&only(&all).key).is_empty());

    // The page of a connection names a rule by its id.
    let rule = with(
        row("r"),
        json!({"module": "plexus", "scope": "target_rule"}),
    );
    for rows in [vec![], vec![rule]] {
        let mut all = paired(1);
        hears(&mut all, 0, &answer("v1", &[module("plexus", &rows)]), NOW);
        let asks = all.press_id(&key(0), "plexus", "r");
        let _ = all.heard(asks[0].id, Came::Answer(&starting("v2", &[])), NOW);
        assert!(matches!(all.asking(), Some(Asking::CantRead { .. })));
        let rules = all.service_rules(&key(0));
        assert_eq!(rules.len(), rows.len());
        assert!(rules.iter().all(|(_, its)| *its == Removable::NotOffered));
    }
}

#[test]
fn one_of_two_computers_keeps_the_page_from_being_called_empty() {
    let mut all = paired(2);
    hears(&mut all, 0, &vault("v1", &[]), NOW);
    hears(&mut all, 1, &starting("v1", &[]), NOW);
    let page = all.page();
    assert!(!page.nothing);
    assert_eq!(still_starting(&page.notes), [(key(1), false)]);
    let empty = adas_page(&all);
    assert!(empty.rows.is_empty());
    assert_eq!(still_starting(&empty.notes), [(key(1), false)]);

    // The complete one can still take its own rows away, and nobody else's.
    let both = shared("s", &["applied", "applied"]);
    hears(&mut all, 0, &vault("v2", &[row("a"), both.clone()]), NOW);
    hears(&mut all, 1, &answer("v2", &[module("vault", &[both])]), NOW);
    hears(&mut all, 1, &starting("v3", &[]), NOW);
    hears(&mut all, 0, &vault("v3", &[]), NOW);
    let row = only(&all);
    assert_eq!(row.subject.as_str(), "key s");
    assert_eq!(row.places[0].computer.key, key(1));
    assert!(!row.revoked);
    hears(&mut all, 1, &answer("v4", &[]), NOW);
    assert!(all.page().nothing && all.page().notes.is_empty());
}

/// Plays the app with the page in front from here on. Gives when each reading was made.
fn wakes(all: &mut Permissions, from: Millis, until: Millis) -> Vec<Millis> {
    let mut at = Vec::new();
    let mut now = from;
    while let Some(next) = all.next_wake() {
        now = next.max(now);
        if now > until {
            break;
        }
        for ask in all.wake(now) {
            at.push(now - from);
            assert_ne!(all.next_wake(), Some(now), "it's under way");
            let _ = all.heard(ask.id, Came::Answer(&unchanged_and_starting("v1")), now);
        }
        assert!(
            all.next_wake().is_none_or(|next| next > now),
            "it never spins"
        );
    }
    at
}

#[test]
fn in_front_it_is_read_again_sooner_and_then_less_often() {
    let mut all = paired(2);
    assert_eq!(all.next_wake(), None);
    hears(&mut all, 0, &vault("v1", &[]), NOW);
    assert_eq!(all.next_wake(), None, "this one is complete");
    hears(&mut all, 1, &starting("v1", &[]), NOW);
    assert_eq!(all.wake(NOW + 5 * SECOND - 1), []);
    let at = wakes(&mut all, NOW, NOW + 260 * SECOND);
    let seconds = [5, 15, 35, 75, 135, 195, 255];
    assert_eq!(at, seconds.map(|at| at * SECOND));

    let asks = {
        let next = all.next_wake().expect("the five minutes");
        assert_eq!(next, NOW + 5 * MINUTE);
        assert_eq!(all.wake(next), [], "only the words change");
        all.wake(NOW + 315 * SECOND)
    };
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].computer, key(1), "the other one has nothing to add");
    let _ = all.heard(
        asks[0].id,
        Came::Answer(&answer("v2", &[])),
        NOW + 316 * SECOND,
    );
    assert_eq!(all.next_wake(), None);
    // The next start begins with five seconds again.
    hears(&mut all, 1, &starting("v3", &[]), NOW + HOUR);
    assert_eq!(all.next_wake(), Some(NOW + HOUR + 5 * SECOND));
}

/// The page reads for other reasons, too. Such a reading must not push the next one away, and one without an answer isn't the last.
#[test]
fn other_readings_and_silence_do_not_stop_it() {
    let mut all = paired(1);
    hears(&mut all, 0, &starting("v1", &[]), NOW);
    for second in 1..5 {
        let now = NOW + second * SECOND;
        hears(&mut all, 0, &unchanged_and_starting("v1"), now);
        assert_eq!(all.next_wake(), Some(NOW + 5 * SECOND));
    }
    let ask = all.ask(&key(0)).expect("paired");
    assert_eq!(all.wake(NOW + 6 * SECOND), [], "it's being read already");
    let _ = all.heard(ask.id, Came::NoAnswer, NOW + 7 * SECOND);
    assert_eq!(all.next_wake(), Some(NOW + 17 * SECOND));
    assert!(is_starting(&all));
    let refused = Came::Refused("permissions_unavailable", None);
    let asks = all.wake(NOW + 17 * SECOND);
    let _ = all.heard(asks[0].id, refused, NOW + 17 * SECOND);
    assert_eq!(all.next_wake(), Some(NOW + 37 * SECOND));
}

/// Behind, the app doesn't call. When it comes back, each computer is asked as ever, and that is the only reading.
#[test]
fn behind_nothing_is_read_and_nothing_is_made_up_for() {
    let mut all = paired(1);
    hears(&mut all, 0, &starting("v1", &[]), NOW);
    let back = NOW + 3 * HOUR;
    let ask = all.ask(&key(0)).expect("paired");
    assert_eq!(all.next_wake(), Some(NOW + 5 * MINUTE), "the words are due");
    assert_eq!(all.wake(back), []);
    let _ = all.heard(ask.id, Came::Answer(&unchanged_and_starting("v1")), back);
    assert_eq!(all.next_wake(), Some(back + 10 * SECOND));
    // Without the reading that every return makes, it's still a single one.
    assert_eq!(all.wake(back + HOUR).len(), 1);
    assert_eq!(all.wake(back + HOUR), []);
}

#[test]
fn after_five_minutes_it_is_no_start_any_more() {
    let mut all = paired(1);
    hears(&mut all, 0, &starting("v1", &[]), NOW);
    let almost = NOW + 5 * MINUTE - 1;
    hears(&mut all, 0, &unchanged_and_starting("v1"), almost);
    let _ = all.wake(almost);
    assert_eq!(still_starting(&all.page().notes), [(key(0), false)]);
    let _ = all.wake(almost + 1);
    assert_eq!(still_starting(&all.page().notes), [(key(0), true)]);
    // An app that doesn't wake hears it with the next reading, whichever way that ends.
    let mut all = paired(1);
    hears(&mut all, 0, &starting("v1", &[]), NOW);
    let ask = all.ask(&key(0)).expect("paired");
    let _ = all.heard(ask.id, Came::NoAnswer, almost + 1);
    assert_eq!(still_starting(&all.page().notes), [(key(0), true)]);
    // It counts anew after a complete list.
    hears(&mut all, 0, &answer("v2", &[]), NOW + HOUR);
    hears(&mut all, 0, &starting("v3", &[]), NOW + 2 * HOUR);
    assert_eq!(still_starting(&all.page().notes), [(key(0), false)]);
}

fn heard_at(all: &mut Permissions, body: &[u8], steady: Millis, real: Millis) {
    let ask = all.ask(&key(0)).expect("paired");
    let _ = all.heard_at(ask.id, Came::Answer(body), Now { steady, real });
}

#[test]
fn a_kept_list_still_says_it_after_a_start_of_the_app() {
    let mut all = one_with(&[row("a")]);
    heard_at(&mut all, &starting("v2", &[]), HOUR, NOW);
    let kept = all.to_keep(&key(0)).expect("a list");
    let restarted = || {
        let mut later = paired(1);
        assert!(later.restore(&key(0), &kept));
        assert_eq!(still_starting(&later.page().notes), [(key(0), false)]);
        assert_eq!(still_starting(&adas_page(&later).notes), [(key(0), false)]);
        assert!(!later.page().nothing);
        assert_eq!(subjects(&later), ["key a"]);
        assert_eq!(later.next_wake(), None, "the page reads when it opens");
        later
    };
    // The unchanged list says it again, so the version can be named.
    let mut later = restarted();
    let ask = later.ask(&key(0)).expect("paired");
    assert!(ask.params.contains(r#""since_version":"v2""#));
    // The clock that nobody can set begins anew with the phone. The time of day says that five minutes are over.
    let _ = later.heard_at(
        ask.id,
        Came::Answer(&unchanged_and_starting("v2")),
        Now {
            steady: SECOND,
            real: NOW + 5 * MINUTE,
        },
    );
    assert_eq!(still_starting(&later.page().notes), [(key(0), true)]);
    assert_eq!(later.next_wake(), Some(6 * SECOND));
    // Somebody has set the clock back. That is no reason to call it long.
    let mut later = restarted();
    heard_at(&mut later, &unchanged_and_starting("v2"), 0, NOW - HOUR);
    assert_eq!(still_starting(&later.page().notes), [(key(0), false)]);
    // The next list says that this was all, so what it doesn't name is gone, as without a start in between.
    let mut later = restarted();
    heard_at(&mut later, &unchanged("v2"), 0, NOW + MINUTE);
    assert!(later.page().nothing && later.page().notes.is_empty());
    let kept = later.to_keep(&key(0)).expect("a list");
    let mut last = paired(1);
    assert!(last.restore(&key(0), &kept));
    assert!(
        !is_starting(&last),
        "a complete list isn't kept as another one"
    );
}

/// What an older version of the app has kept says nothing about it. It didn't name the feature, so the whole list is asked for, once.
#[test]
fn a_list_from_an_older_version_is_asked_for_anew_once() {
    let kept = one_with(&[row("a")]).to_keep(&key(0)).expect("a list");
    let mut kept: Value = serde_json::from_slice(&kept).expect("JSON");
    let features = kept["features"].as_array_mut().expect("the features");
    assert_eq!(features.pop(), Some(json!("permissions-catalog-state")));
    let mut all = paired(1);
    assert!(all.restore(&key(0), kept.to_string().as_bytes()));
    assert!(!is_starting(&all));
    let ask = all.ask(&key(0)).expect("paired");
    assert!(!ask.params.contains("since_version"));
    let _ = all.heard(ask.id, Came::Answer(&vault("v1", &[row("a")])), NOW);
    let ask = all.ask(&key(0)).expect("paired");
    assert!(ask.params.contains("since_version"));
}
