//! Until when something can be signed, also by a clock that is wrong.

use cingulate_grant::Names;
use phone_signed::{CantSign, Clock, Now, SignedCard, TimeState};
use serde_json::{Value, json};

use crate::support::{
    FILED, MINUTE, Phone, at, bare, by, canonical, permission_card, record_for, sample,
    settings_card, signed,
};

const HOUR: i64 = 60 * MINUTE;

/// A bot's permission, made at [`FILED`]. The card itself says nothing about its end.
fn permission(deliver_until: i64, ends: Option<i64>) -> SignedCard {
    let payload = canonical(&json!({
        "kind": "grant-payload/v1", "grant_id": "a1".repeat(16), "issuer": "plexus", "decision": "use",
        "computers": ["10".repeat(16)], "expires_at_ms": ends, "replaces": [],
        "rows": [{
            "holder": {"kind": "agent", "agent_id": "lark"},
            "subject": {"kind": "connection", "id": "garden-calendar"},
            "actions": [{"id": "read", "definition_digest": "00".repeat(32), "label": "Read it", "effect": "read"}],
        }],
    }));
    signed(&permission_card(
        &record_for(&payload, FILED, deliver_until),
        &payload,
        &Names::default(),
    ))
}

fn state(card: &SignedCard, choice: &str, ms: i64) -> TimeState {
    let timing = card.timing(choice, at(ms)).unwrap();
    // Whatever isn't open can't be signed either, and the reason is the same.
    let made = card.prepare(choice, by(&Phone::new(7).key()), at(ms));
    match timing.state {
        TimeState::Open => assert!(made.is_ok(), "{made:?}"),
        state => assert_eq!(made.unwrap_err(), CantSign::Time(state)),
    }
    timing.state
}

#[test]
fn the_ends_of_a_permission_are_exact() {
    let delivery = FILED + 10 * MINUTE;
    let card = permission(delivery, None);
    assert_eq!(state(&card, "approve", delivery), TimeState::Open);
    assert_eq!(
        state(&card, "approve", delivery + 1),
        TimeState::DeliveryOver
    );
    let end = FILED + 5 * MINUTE;
    let card = permission(delivery, Some(end));
    assert_eq!(state(&card, "approve", end - 1), TimeState::Open);
    assert_eq!(state(&card, "approve", end), TimeState::PermissionOver);
}

#[test]
fn what_comes_from_the_future_blames_the_clock() {
    let card = permission(FILED + HOUR, None);
    assert_eq!(state(&card, "approve", FILED - 5 * MINUTE), TimeState::Open);
    assert_eq!(
        state(&card, "approve", FILED - 5 * MINUTE - 1),
        TimeState::CheckClock
    );
}

/// A card may wait for days. Being old says nothing about the clock.
#[test]
fn an_old_card_can_still_be_signed() {
    let card = permission(FILED + 7 * 24 * HOUR, None);
    assert_eq!(
        state(&card, "approve", FILED + 6 * 24 * HOUR),
        TimeState::Open
    );
}

#[test]
fn the_choices_of_one_card_end_at_different_times() {
    let sample = sample("grant-card-alternatives-v1/cases.json");
    let mut card = sample["served"]["get"]["reply"]["result"].clone();
    // The card ends with its first part. Without that, each choice has its own end.
    let whole = signed(&card);
    assert_eq!(
        state(&whole, "session", FILED + 5 * MINUTE),
        TimeState::RequestOver
    );
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let card = signed(&card);
    let lasting = "grant:23232323232323232323232323232323";
    assert_eq!(
        state(&card, "once", FILED + 5 * MINUTE - 1),
        TimeState::Open
    );
    assert_eq!(
        state(&card, "once", FILED + 5 * MINUTE),
        TimeState::RequestOver
    );
    assert_eq!(state(&card, lasting, FILED + 5 * MINUTE), TimeState::Open);
    assert_eq!(
        state(&card, lasting, FILED + 11 * MINUTE),
        TimeState::DeliveryOver
    );
    assert_eq!(
        state(&card, "once", FILED - 6 * MINUTE),
        TimeState::CheckClock
    );
}

fn settings() -> SignedCard {
    signed(&settings_card(&json!({
        "plan_digest": "sha256:ab", "base_revision": "7",
        "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
        "changes": [], "replaces_unreadable_settings": {"module_id": "daemon", "message": "It isn't JSON."},
    })))
}

/// **A phone whose clock is wrong by an hour in both directions,** on cards of each kind. With the computer's time that
/// came with the card nothing happens. Without it, a slow clock is noticed always. A fast one is noticed only where the
/// thing ends within the hour, and then it looks like the end. So the page has to say whose clock it is.
#[test]
fn a_phone_whose_clock_is_wrong_by_an_hour() {
    let choice = sample("grant-card-alternatives-v1/cases.json");
    let install = sample("flow-install-grants-v1/two-keys.json");
    let cards: [(&str, SignedCard, &str); 5] = [
        (
            "one permission",
            permission(FILED + 10 * MINUTE, None),
            "approve",
        ),
        (
            "a permission for days",
            permission(FILED + 24 * HOUR, None),
            "approve",
        ),
        (
            "a choice",
            signed(&choice["served"]["get"]["reply"]["result"]),
            "once",
        ),
        (
            "an install",
            signed(&install["routes"]["paired-phone"]["get"]["reply"]["result"]),
            "install",
        ),
        ("settings", settings(), "approve"),
    ];
    let truth = FILED + MINUTE;
    for (name, card, choice) in cards {
        let by = |clock_is_off_by: i64, served: bool| {
            let now = if served {
                // The computer's time came with the card a minute ago, and a clock that nobody can set has counted since.
                Now {
                    ms: FILED + MINUTE,
                    by: Clock::Computer,
                }
            } else {
                Now {
                    ms: truth + clock_is_off_by,
                    by: Clock::Phone,
                }
            };
            let timing = card.timing(choice, now).unwrap();
            assert_eq!(timing.by, now.by);
            timing.state
        };
        for off in [-HOUR, HOUR] {
            assert_eq!(by(off, true), TimeState::Open, "{name}");
        }
        assert_eq!(by(-HOUR, false), TimeState::CheckClock, "{name}");
        let fast = by(HOUR, false);
        match name {
            "a permission for days" => assert_eq!(fast, TimeState::Open),
            "one permission" => assert_eq!(fast, TimeState::DeliveryOver),
            _ => assert_ne!(fast, TimeState::Open, "{name}"),
        }
    }
}

/// The time stands in the envelope and in the statement as it was given, and the end of the access is counted from it.
#[test]
fn the_given_time_is_the_one_that_is_signed() {
    let sample = sample("grant-card-alternatives-v1/cases.json");
    let card = signed(&sample["served"]["get"]["reply"]["result"]);
    let now = FILED + 1_234;
    for (choice, lasts) in [("once", 10 * MINUTE), ("session", 24 * HOUR)] {
        let made = card
            .prepare(choice, bare(&Phone::new(7).key()), at(now))
            .unwrap();
        let envelope: Value = serde_json::from_slice(made.bytes()).unwrap();
        assert_eq!(envelope["issued_at_ms"], now);
        assert_eq!(envelope["grant_expires_at_ms"], now + lasts);
    }
}

#[test]
fn a_senseless_time_signs_nothing_and_breaks_nothing() {
    let mut card = settings_card(&json!({
        "plan_digest": "sha256:ab", "base_revision": "7",
        "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
        "changes": [], "replaces_unreadable_settings": {"module_id": "daemon", "message": "It isn't JSON."},
    }));
    card.as_object_mut().unwrap().remove("createdAtMs");
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let card = signed(&card);
    for ms in [i64::MIN, -1, i64::MAX] {
        let made = card.prepare("approve", by(&Phone::new(7).key()), at(ms));
        assert_eq!(made.unwrap_err(), CantSign::Form, "{ms}");
    }
    let card = permission(FILED + HOUR, None);
    assert_eq!(state(&card, "approve", i64::MIN), TimeState::CheckClock);
    assert_eq!(state(&card, "approve", i64::MAX), TimeState::DeliveryOver);
}
