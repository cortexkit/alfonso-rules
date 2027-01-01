//! What follows from the separate answers.

use mail_page::{facts::*, wire};
use serde_json::{Value, json};

use crate::recorded::{apple_reply, gmail, registry};

const MIRA: &str = "agent_0123456789abcdef";
const CEDAR: &str = "agent_1123456789abcdef";
const BIRCH: &str = "01010101010101010101010101010101";

struct Known;

impl Names for Known {
    fn computer(&self, id: &str) -> Computer {
        Computer {
            id: id.into(),
            name: if id == BIRCH { "Birch" } else { "Oak" }.into(),
            mark: None,
            here: false,
        }
    }

    fn fonso(&self, id: &str) -> Fonso {
        Fonso {
            id: id.into(),
            name: if id == MIRA { "Mira" } else { "Cedar" }.into(),
        }
    }
}

fn birch() -> Computer {
    Known.computer(BIRCH)
}

fn oak() -> Computer {
    Known.computer("oak")
}

fn decode<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, wire::Error> {
    wire::decode(value.to_string().as_bytes())
}

fn refused(body: &Value) -> Refusal {
    refusal(&decode::<Value>(body).unwrap_err(), &oak(), &Known)
}

fn listed(reply: &Value, on: &Computer) -> Addresses {
    Addresses {
        rows: addresses(decode(reply).unwrap(), on).rows,
    }
}

fn why(all: &Addresses, at: usize) -> Option<WhyNot> {
    all.why_not(&all.rows[at], MIRA, Some(&birch()))
}

fn mailbox(source: Source) -> Mailbox {
    Mailbox {
        address: "billing@example.com".into(),
        source,
        computer: birch(),
    }
}

fn saved(pending: bool) -> SavedAssignment {
    SavedAssignment {
        key: Revision {
            assignment_id: "00000000000000000000000000000004".into(),
            revision: "7".into(),
        },
        mailbox: mailbox(Source::Gmail),
        rule: Rule::default(),
        pending,
    }
}

#[test]
fn two_accounts_with_one_address_can_only_be_taken_if_they_can_be_told_apart() {
    let twice = listed(&apple_reply("addresses", "duplicate-address"), &birch());
    assert_eq!(twice.rows.len(), 2);
    for at in 0..2 {
        assert!(matches!(
            why(&twice, at),
            Some(WhyNot::Source(Availability::Twice { accounts })) if accounts == ["Office", "Office"]
        ));
        let target = Target::New(twice.rows[at].clone());
        assert!(request(MIRA, &target, &Wish::Rule(Rule::default())).is_none());
    }
    let renamed = listed(&apple_reply("addresses", "renamed-account"), &birch());
    for (at, row) in renamed.rows.iter().enumerate() {
        assert_eq!(why(&renamed, at), None);
        assert_eq!(renamed.same_address_account(row), row.account_name.as_ref());
    }
    let two = listed(&apple_reply("addresses", "two-accounts"), &birch());
    assert!(
        two.rows
            .iter()
            .all(|row| two.same_address_account(row).is_none())
    );
}

#[test]
fn only_an_address_on_the_fonsos_own_computer_can_be_taken() {
    let reply = gmail("source-addresses");
    let here = listed(&reply, &birch());
    assert_eq!(why(&here, 0), None);
    let there = listed(&reply, &oak());
    assert_eq!(
        there.why_not(&there.rows[0], MIRA, Some(&birch())),
        Some(WhyNot::Elsewhere { home: birch() })
    );
    for all in [&here, &there] {
        assert_eq!(
            all.why_not(&all.rows[0], MIRA, None),
            Some(WhyNot::HomeUnknown)
        );
    }
    // The same account of Gmail is on both, so it isn't only on the other one.
    let mut both = Addresses {
        rows: [here.rows.clone(), there.rows.clone()].concat(),
    };
    both.sort();
    let other = both
        .rows
        .iter()
        .position(|row| row.mailbox.computer == oak())
        .unwrap();
    assert_eq!(why(&both, other), Some(WhyNot::UseHome(birch())));
    // Nobody is sent to one that can't be taken either.
    for row in &mut both.rows {
        row.availability = Availability::Unknown;
    }
    assert_eq!(why(&both, other), Some(WhyNot::Elsewhere { home: birch() }));
    let mut apple = Addresses {
        rows: [
            listed(&apple_reply("addresses", "two-accounts"), &birch()).rows,
            listed(&apple_reply("addresses", "two-accounts"), &oak()).rows,
        ]
        .concat(),
    };
    apple.sort();
    for at in 0..apple.rows.len() {
        let is_home = apple.rows[at].mailbox.computer == birch();
        assert_eq!(why(&apple, at).is_none(), is_home, "two programs Mail");
    }
}

#[test]
fn the_list_has_gmail_before_apple_mail_and_finds_any_part_of_an_address() {
    let mut all = Addresses {
        rows: [
            listed(&apple_reply("addresses", "two-accounts"), &birch()).rows,
            listed(&gmail("source-addresses"), &birch()).rows,
        ]
        .concat(),
    };
    all.sort();
    let found: Vec<_> = all
        .rows
        .iter()
        .filter(|row| is_match(&row.mailbox.address, " bIL "))
        .map(|row| row.mailbox.source)
        .collect();
    assert_eq!(found, [Source::Gmail, Source::AppleMail]);
}

/// Apple Mail can hold an account whose name and address it can't read. It mustn't take the readable ones out of the list.
#[test]
fn an_unreadable_account_leaves_the_others_in_the_list() {
    let whole = apple_reply("addresses", "two-accounts");
    let read = |extra: Value| {
        let mut answer = whole.clone();
        answer["result"]["addresses"]
            .as_array_mut()
            .unwrap()
            .push(extra);
        addresses(decode(&answer).unwrap(), &birch())
    };
    let unreadable =
        json!({"address_id": "a".repeat(64), "can_assign": false, "reason": "not_readable"});
    let mut empty = unreadable.clone();
    empty["address"] = json!("");
    empty["account_name"] = json!("");
    for row in [unreadable, empty] {
        let shown = read(row);
        assert_eq!(shown.rows.len(), 2);
        assert!(shown.is_incomplete);
    }
    let twin = whole["result"]["addresses"][0].clone();
    assert_eq!(read(twin).rows.len(), 1, "two rows with one id");
    let named = apple_reply("addresses", "unreadable-account");
    let shown = addresses(decode(&named).unwrap(), &birch());
    assert_eq!(shown.rows[0].availability, Availability::NotReadable);
}

#[test]
fn an_unknown_reason_or_a_contradiction_never_makes_an_address_free() {
    let row = |can: Value, reason: Value| {
        let reply = json!({"result": {"source": "gmail", "addresses": [{"address_id": "a",
            "address": "billing@example.com", "account_name": "", "can_assign": can, "reason": reason}]}});
        addresses(decode(&reply).unwrap(), &birch()).rows
    };
    for (can, reason) in [
        (json!(false), json!("a_new_reason")),
        (json!(false), Value::Null),
        (json!(true), json!("a_new_reason")),
        (json!(true), json!("mail_closed")),
        // It says twice and not which.
        (json!(false), json!("twice")),
    ] {
        let rows = row(can.clone(), reason.clone());
        assert_eq!(
            rows[0].availability,
            Availability::Unknown,
            "{can} {reason}"
        );
    }
    assert!(row(Value::Null, Value::Null).is_empty());
}

#[test]
fn who_has_an_address_counts_only_from_a_whole_and_current_list() {
    let mut reply = registry("assignments-read")["reply"].clone();
    let result = reply["result"].as_object_mut().unwrap();
    result.remove("agent_id");
    result["assignments"][0]["normalized_address"] = json!("billing+uk@example.com");
    result["assignments"][0]["agent_id"] = json!(CEDAR);
    let read = |reply: &Value| owners(decode(reply).unwrap(), &Known);
    let all = read(&reply).unwrap();
    assert_eq!(all["billing+uk@example.com"].fonso.name, "Cedar");
    for (pointer, value) in [
        ("/result/sync_state", json!("stale")),
        ("/result/sync_state", json!("a_new_state")),
        (
            "/result/assignments/0/normalized_address",
            json!("other@example.com"),
        ),
        ("/result/assignments/0/state", json!("a_new_state")),
        ("/result/assignments/0/assignment_id", json!("")),
    ] {
        let mut other = reply.clone();
        *other.pointer_mut(pointer).unwrap() = value.clone();
        assert!(read(&other).is_none(), "{pointer} {value}");
    }
}

#[test]
fn a_list_that_isnt_current_or_whole_is_none() {
    let reply = registry("assignments-read")["reply"].clone();
    let read = |reply: &Value| assignments(MIRA, decode(reply).ok()?, &Known);
    let all = read(&reply).unwrap();
    assert_eq!(all.rows[0].mailbox.address, "billing+uk@example.com");
    assert!(all.limit.active && all.limit.waiting.is_empty());
    for (pointer, value) in [
        ("/result/sync_state", json!("offline")),
        ("/result/sync_state", json!("a_new_state")),
        ("/result/agent_id", json!(CEDAR)),
        ("/result/assignments/0/agent_id", json!(CEDAR)),
        ("/result/assignments/0/state", json!("a_new_state")),
        ("/result/assignments/0/module_id", json!("plexus")),
        ("/result/assignments/0/source", json!("a_new_source")),
        ("/result/assignments/0/rule", json!({"body": "x"})),
        ("/result/assignments/0/rule", json!({"from": []})),
        ("/result/assignments/0/revision", json!("two")),
        ("/result/limit", Value::Null),
    ] {
        let mut other = reply.clone();
        *other.pointer_mut(pointer).unwrap() = value.clone();
        assert!(read(&other).is_none(), "{pointer} {value}");
    }
    let waiting = registry("assignments-read-plexus-too-old")["reply"].clone();
    let all = assignments("agent_2123456789abcdef", decode(&waiting).unwrap(), &Known).unwrap();
    assert!(all.rows[0].pending);
    assert_eq!(all.limit.waiting.len(), 1, "each computer once");
    assert_eq!(all.limit.waiting[0].for_what, WaitingFor::Update);
}

#[test]
fn rows_keep_their_places_when_an_answer_reorders_them() {
    let row = |id: &str| {
        let mut row = saved(false);
        row.key.assignment_id = id.into();
        row
    };
    let list = |ids: &[&str]| Assignments {
        rows: ids.iter().map(|id| row(id)).collect(),
        ..Default::default()
    };
    let now = list(&["b", "d", "c", "a"]).in_places_of(&list(&["a", "gone", "b"]));
    let ids: Vec<_> = now
        .rows
        .iter()
        .map(|row| row.key.assignment_id.as_str())
        .collect();
    assert_eq!(ids, ["a", "b", "d", "c"]);
}

#[test]
fn a_problem_never_stands_behind_a_milder_one() {
    let missed = Status::Missed(Gap {
        id: "old-gap".into(),
        span: None,
    });
    let limited = Status::LimitReached { resumes: None };
    let mut check = Check {
        key: saved(false).key,
        last_checked: Some(5),
        checks_less_often: false,
        problems: vec![
            missed.clone(),
            limited.clone(),
            Status::ClockWrong,
            Status::TooOld,
        ],
    };
    fn state(pending: bool, looked: Looked<'_>) -> Option<Status> {
        saved(pending).join(looked, true).state
    }
    assert_eq!(state(true, Looked::Said(&check)), Some(Status::TooOld));
    for expected in [Status::TooOld, Status::ClockWrong, limited, missed.clone()] {
        assert_eq!(state(false, Looked::Said(&check)), Some(expected));
        check.problems.pop();
    }
    check.problems = vec![Status::MailClosed, missed.clone()];
    assert_eq!(state(true, Looked::Said(&check)), Some(Status::Pending));
    assert_eq!(check.gap().unwrap().id, "old-gap", "it's still there");
    assert_eq!(state(true, Looked::NotAnswering), Some(Status::Pending));
    assert_eq!(
        state(false, Looked::NotAnswering),
        Some(Status::NotAnswering)
    );
    assert_eq!(state(false, Looked::TooOld), Some(Status::TooOld));
    assert_eq!(state(false, Looked::Failed), Some(Status::Unknown));
    // Nobody has said anything yet, which isn't the same as fine.
    assert_eq!(state(false, Looked::Asked), None);
    check.problems.clear();
    assert_eq!(state(false, Looked::Said(&check)), Some(Status::Unknown));
    // Another state of the assignment.
    check.problems = vec![Status::Ok];
    check.key.revision = "6".into();
    let row = saved(false).join(Looked::Said(&check), true);
    assert_eq!((row.state, row.last_checked), (Some(Status::Unknown), None));
    // What was kept says nothing about a limit.
    assert_eq!(saved(true).join(Looked::NotAnswering, false).state, None);
}

#[test]
fn gmails_recorded_states_become_one_problem() {
    let states = |file: &str, source| {
        let value = decode::<wire::SourceState>(&gmail(file)).unwrap();
        check(&saved(false).key, value, &mailbox(source), &Known)
            .unwrap()
            .problems
    };
    let credential = "oauth:google-workspace:work";
    let again = |on| {
        Status::SignInNeeded(SignIn::Again {
            on,
            credential: credential.into(),
        })
    };
    for (file, expected) in [
        ("state-ok", vec![Status::Ok]),
        ("state-starting", vec![Status::Starting]),
        ("state-clock-wrong", vec![Status::ClockWrong]),
        ("state-sign-in-here", vec![again(birch())]),
        (
            "state-sign-in-removed",
            vec![Status::SignInNeeded(SignIn::Removed)],
        ),
        // These say less than this version needs, so nobody claims anything.
        ("state-permission-missing", vec![Status::Unknown]),
        ("state-sign-in-elsewhere", vec![Status::Unknown]),
    ] {
        assert_eq!(states(file, Source::Gmail), expected, "{file}");
    }
    assert!(matches!(
        states("state-limit-reached", Source::Gmail)[..],
        [Status::LimitReached { resumes: Some(_) }]
    ));
    assert!(matches!(
        &states("state-gap", Source::Gmail)[..],
        [Status::Ok, Status::Missed(gap)] if gap.id == "opaque-9" && gap.span.is_some()
    ));
    // Mail signs in by itself, so nothing about a sign-in helps there.
    assert_eq!(
        states("state-sign-in-removed", Source::AppleMail),
        [Status::SignInNeeded(SignIn::Removed)]
    );
    assert_eq!(
        states("state-limit-reached", Source::AppleMail),
        [Status::Unknown]
    );
    // The sign-in can be on another computer than the one that looks.
    let mut elsewhere = gmail("state-sign-in-here");
    elsewhere["result"]["state"]["home_computer_id"] = json!("oak");
    let read = check(
        &saved(false).key,
        decode(&elsewhere).unwrap(),
        &mailbox(Source::Gmail),
        &Known,
    );
    assert_eq!(read.unwrap().problems, [again(oak())]);
}

#[test]
fn apple_mails_recorded_states_keep_the_warning_behind_a_closed_mail() {
    let key = Revision {
        assignment_id: "first-assignment".into(),
        revision: "2".into(),
    };
    let read = |case: &str| {
        check(
            &key,
            decode(&apple_reply("state", case)).unwrap(),
            &mailbox(Source::AppleMail),
            &Known,
        )
        .unwrap()
    };
    assert_eq!(read("ready").problems, [Status::Ok]);
    let gap = Status::Missed(Gap {
        id: "mg-AAAAAAAAAAAAAAAAAAAAAQ".into(),
        span: None,
    });
    assert_eq!(read("gap").problems, [Status::Ok, gap.clone()]);
    assert_eq!(
        read("mail-closed-with-gap").problems,
        [Status::MailClosed, gap]
    );
    for (wire_state, expected) in [
        (Some("not_requested"), Some(PermissionState::NotRequested)),
        (Some("denied"), Some(PermissionState::Denied)),
        (None, None),
        (Some("new_state"), None),
    ] {
        let mut reply = apple_reply("state", "ready");
        reply["result"]["state"] =
            json!({"code": "permission_missing", "permission": "automation"});
        if let Some(value) = wire_state {
            reply["result"]["state"]["permission_state"] = json!(value);
        }
        let read = check(
            &key,
            decode(&reply).unwrap(),
            &mailbox(Source::AppleMail),
            &Known,
        );
        assert_eq!(
            read.unwrap().problems,
            [Status::PermissionMissing(expected)]
        );
    }
}

#[test]
fn a_check_of_another_state_or_with_a_strange_warning_is_none() {
    let read = |change: &dyn Fn(&mut Value)| {
        let mut reply = gmail("state-gap");
        change(&mut reply["result"]);
        let value = decode::<wire::SourceState>(&reply).ok()?;
        check(&saved(false).key, value, &mailbox(Source::Gmail), &Known)
    };
    assert!(read(&|_| {}).is_some());
    assert!(read(&|one| one["revision"] = json!("8")).is_none());
    assert!(read(&|one| one["assignment_id"] = json!("x")).is_none());
    assert!(read(&|one| one["gap"]["revision"] = json!("6")).is_none());
    assert!(read(&|one| one["gap"]["gap_id"] = json!("")).is_none());
    assert!(
        read(&|one| {
            one.as_object_mut().unwrap().remove("last_checked_ms");
        })
        .is_none()
    );
    let unknown = read(&|one| one["state"] = json!({"code": "a_new_code"})).unwrap();
    assert_eq!(unknown.problems[0], Status::Unknown);
    // It says that mail was missed, and the warning itself is gone.
    let without = read(&|one| {
        one["state"] = json!({"code": "may_have_missed"});
        one.as_object_mut().unwrap().remove("gap");
    });
    assert_eq!(without.unwrap().problems, [Status::Unknown]);
}

#[test]
fn what_happens_at_the_computer_is_only_offered_on_it() {
    let states = [
        (Status::MailClosed, Some(Action::OpenMail)),
        (Status::PermissionMissing(None), Some(Action::AskMacOs)),
        (
            Status::PermissionMissing(Some(PermissionState::Denied)),
            Some(Action::OpenMacSettings),
        ),
        (
            Status::SignInNeeded(SignIn::Removed),
            Some(Action::OpenMail),
        ),
        (Status::ClockWrong, None),
    ];
    for (state, action) in states {
        let mut row = saved(false).join(Looked::Asked, true);
        row.mailbox.source = Source::AppleMail;
        row.state = Some(state);
        assert_eq!(row.action(), None, "a phone is never that computer");
        row.mailbox.computer.here = true;
        assert_eq!(row.action(), action);
    }
}

#[test]
fn a_refusal_says_what_is_known_and_no_more() {
    for (file, expected) in [
        (
            "prepare-address-taken",
            Refusal::AddressTaken {
                owner: Known.fonso(CEDAR),
            },
        ),
        ("prepare-too-old", Refusal::TooOld(birch())),
        ("prepare-refused-direct", Refusal::Other),
        ("assignments-read-refused-direct", Refusal::Other),
        ("commit-refused-direct", Refusal::Other),
        ("result-refused-direct", Refusal::Other),
    ] {
        assert_eq!(refused(&registry(file)["reply"]), expected, "{file}");
    }
    let body = |code: &str, detail: Value| json!({"error": {"code": code, "message": "Don't show this", "detail": detail}});
    let on_birch = json!({"computer_id": BIRCH});
    for (code, expected) in [
        ("review_ended", Refusal::Expired),
        ("not_verified", Refusal::Other),
        ("too_many", Refusal::TooMany(32)),
        ("not_an_address", Refusal::NotAnAddress),
        ("subject_too_long", Refusal::SubjectTooLong(256)),
        ("computer_unreachable", Refusal::Unreachable(birch())),
        ("a_new_refusal", Refusal::Other),
    ] {
        assert_eq!(refused(&body(code, on_birch.clone())), expected, "{code}");
    }
    // Without a computer, the one that was asked can't reach the others.
    assert_eq!(
        refused(&body("computer_unreachable", json!({}))),
        Refusal::CantReachOthers(oak())
    );
    assert_eq!(
        refused(&body("a_new_refusal", json!({"retryable": true}))),
        Refusal::CantReachOthers(oak())
    );
    assert_eq!(
        refused(&body("review_ended", json!({"retryable": true}))),
        Refusal::Expired
    );
}

#[test]
fn only_a_proof_says_what_became_of_a_change() {
    let read = |reply: &Value| outcome(decode(reply), &oak(), &Known);
    for (file, expected) in [
        ("commit-active", Outcome::Done),
        ("commit-pending", Outcome::Done),
        ("result-done", Outcome::Done),
        ("result-not-done", Outcome::NotDone(Some(Refusal::Changed))),
        ("result-unknown", Outcome::Unknown),
        // A phone never lifts the limit, so that isn't what became of its change.
        ("result-lift-limit-done", Outcome::Unknown),
    ] {
        assert_eq!(read(&registry(file)["reply"]), expected, "{file}");
    }
    assert_eq!(read(&json!("unreadable")), Outcome::Unknown);
    let body = |code: &str, detail: Value| json!({"error": {"code": code, "message": "", "detail": detail}});
    for (code, detail) in [
        ("computer_unreachable", json!({})),
        ("computer_unreachable", json!({"computer_id": BIRCH})),
        ("source_unavailable", json!({"retryable": true})),
        ("changed_since_review", json!({"retryable": true})),
        ("a_new_refusal", json!({})),
    ] {
        assert_eq!(read(&body(code, detail)), Outcome::Unknown, "{code}");
    }
    assert_eq!(
        read(&json!({"result": {"status": "a_new_status"}})),
        Outcome::Unknown
    );
    let mut active = registry("commit-active")["reply"].clone();
    active["result"]["state"] = json!("a_new_state");
    assert_eq!(read(&active), Outcome::Unknown);
}

#[test]
fn a_person_is_only_blamed_for_the_check_if_they_declined_or_let_it_pass() {
    for (cause, reason, expected) in [
        (None, None, Refusal::Other),
        (Some("operator_summary_invalid"), None, Refusal::Other),
        (
            Some("operator_presence_unavailable"),
            Some("queue_wait"),
            Refusal::Other,
        ),
        (
            Some("operator_presence_unavailable"),
            Some("timeout"),
            Refusal::NotVerified,
        ),
        (
            Some("operator_declined"),
            Some("caller_cancelled"),
            Refusal::Other,
        ),
        (
            Some("operator_declined"),
            Some("person"),
            Refusal::NotVerified,
        ),
        (
            Some("operator_confirmation_declined"),
            None,
            Refusal::NotVerified,
        ),
        (Some("a_new_cause"), None, Refusal::Other),
    ] {
        for reply in [
            json!({"result":{"status":"not_done", "code":"not_verified", "cause":cause, "detail":{"reason":reason}}}),
            json!({"error":{"code":"not_verified", "message":"Don't show this", "cause":cause, "detail":{"reason":reason}}}),
        ] {
            assert_eq!(
                outcome(decode(&reply), &oak(), &Known),
                Outcome::NotDone(Some(expected.clone())),
                "{reply}"
            );
        }
    }
    let reply = json!({"error":{"code":"operator_summary_invalid", "message":"Don't show this"}});
    assert_eq!(
        outcome(decode(&reply), &oak(), &Known),
        Outcome::NotDone(Some(Refusal::Other))
    );
}

/// What the page asks for and what it accepts as the review of that, with the recorded pairs.
#[test]
fn a_review_counts_only_for_exactly_the_change_that_was_asked_for() {
    for (file, limit, direction, verifies) in [
        ("prepare-assign", 2, Direction::Neither, true),
        ("prepare-move", 2, Direction::Neither, true),
        ("prepare-narrow-edit", 0, Direction::Narrower, false),
        ("prepare-wide-edit", 0, Direction::Wider, true),
        ("prepare-unassign", 0, Direction::Neither, false),
    ] {
        let recording = registry(file);
        let params = &recording["request"]["params"];
        let wanted: wire::Prepare = serde_json::from_value(params.clone()).unwrap();
        let change = &params["change"];
        let rule = || -> Rule {
            let from = change["rule"]["from"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            Rule {
                from: from
                    .iter()
                    .map(|one| one.as_str().unwrap().into())
                    .collect(),
                subject: change["rule"]["subject_contains"].as_str().map(Into::into),
            }
        };
        let (target, wish) = if change["address_id"].is_string() {
            let reply = json!({"result": {"source": "gmail", "addresses": [{"address_id": change["address_id"],
                "address": "billing@example.com", "account_name": "Accounts", "can_assign": true}]}});
            let mut row = listed(&reply, &birch()).rows.remove(0);
            let previous = &recording["reply"]["result"]["previous"];
            row.owner = previous.is_object().then(|| Owner {
                fonso: Known.fonso(previous["agent_id"].as_str().unwrap()),
                assignment: Revision {
                    assignment_id: previous["assignment_id"].as_str().unwrap().into(),
                    revision: previous["revision"].as_str().unwrap().into(),
                },
            });
            (Target::New(row), Wish::Rule(rule()))
        } else {
            let mut held = registry("assignments-read")["reply"].clone();
            held["result"]["assignments"][0]["revision"] = change["expected_revision"].clone();
            if file == "prepare-narrow-edit" {
                // Before that edit, all new mail counted.
                held["result"]["assignments"][0]["rule"] = json!({"all_new": true});
            }
            let all = assignments(MIRA, decode(&held).unwrap(), &Known).unwrap();
            let wish = if change["kind"] == "unassign" {
                Wish::Unassign
            } else {
                Wish::Rule(rule())
            };
            (Target::Existing(all.rows[0].clone()), wish)
        };
        let agent = params["agent_id"].as_str().unwrap();
        let asked = request(agent, &target, &wish).unwrap();
        assert_eq!(asked, wanted, "{file}");
        let read = |reply: &Value| review(&asked, &target, decode(reply).unwrap(), &Known);
        let reply = &recording["reply"];
        let prepared = read(reply).unwrap();
        assert_eq!(prepared.verifies, verifies, "{file}");
        assert_eq!(prepared.direction, direction, "{file}");
        assert_eq!(
            prepared.limit.map_or(0, |limit| limit.to.len()),
            limit,
            "{file}"
        );
        for (member, value) in [
            ("address", json!("different@example.org")),
            ("agent_id", json!("another-agent")),
            ("review_id", json!("")),
            ("digest", json!("")),
            ("change_kind", json!("a_new_kind")),
            ("change", json!({"kind": "lift_limit"})),
            (
                "previous",
                json!({"agent_id": "x", "assignment_id": "y", "revision": "1"}),
            ),
        ] {
            let mut wrong = reply.clone();
            wrong["result"][member] = value;
            assert_eq!(read(&wrong), Err(Refusal::Changed), "{file} {member}");
        }
        let mut unchecked = reply.clone();
        unchecked["result"]["needs_presence"] = json!(false);
        assert_eq!(read(&unchecked).is_err(), verifies, "{file}");
        let mut strange = reply.clone();
        strange["result"]["rule_change"] = json!("a_new_word");
        strange["result"]["needs_presence"] = json!(true);
        assert_eq!(
            read(&strange).unwrap().direction,
            Direction::Wider,
            "{file}"
        );
    }
}
