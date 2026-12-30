//! State and order traces over frozen, invented service vectors and additional synthetic inputs.

use phone_restore::{
    Bytes, Causes, End, Notice, Order, PartState, Phase, READ, Restore, Source, State, TODO_SET,
    TaskKey, WATCH,
};
use serde_json::{Value, json};

const A: &[u8] = br#"{"todo":{"run":"a","rows":[{"id":"shared","done":false,"code":"sample"}]}}"#;
const B: &[u8] = br#"{"todo":{"run":"b","rows":[{"id":"shared","done":false,"code":"sample"}]}}"#;

fn read_order(orders: Vec<Order>, stopped: bool) -> u64 {
    match (orders.as_slice(), stopped) {
        ([Order::Read { number }], false) | ([Order::Stop, Order::Read { number }], true) => {
            *number
        }
        _ => panic!("expected one read (after stop: {stopped}): {orders:?}"),
    }
}

fn watch_order(orders: Vec<Order>) -> u64 {
    let [Order::Watch { number }] = orders.as_slice() else {
        panic!("expected one watch: {orders:?}")
    };
    *number
}

fn start(status: &[u8]) -> (Restore, u64) {
    let mut rules = Restore::default();
    let watch = watch_order(rules.connection(Some(Source::Watch), false, true, true));
    rules.frame(watch, status);
    (rules, watch)
}

fn key(rules: &Restore) -> TaskKey {
    rules.card().unwrap().todo[0].key.clone().unwrap()
}

fn tick(rules: &mut Restore, done: bool) -> u64 {
    let current = key(rules);
    let Some(Order::Tick {
        number,
        key,
        done: ordered,
    }) = rules.tick(current.clone(), done)
    else {
        panic!("expected a tick")
    };
    assert_eq!((key, ordered), (current, done));
    number
}

fn outcome(rules: &Restore) -> (Option<bool>, bool) {
    let card = rules.card().unwrap();
    (card.todo[0].done, card.todo[0].pending)
}

#[test]
fn frozen_status_cases_and_only_the_paired_operations() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/restore-status-v1.json")).unwrap();
    let case = |name| cases.iter().find(|case| case["case"] == name).unwrap();
    let catalog: Vec<_> = cases
        .iter()
        .filter_map(|case| case.get("operation"))
        .cloned()
        .collect();
    assert_eq!(
        catalog,
        [
            json!({"kind":"query", "name":READ}),
            json!({"kind":"mutate", "name":TODO_SET}),
            json!({"kind":"query", "delivery":"watch", "name":WATCH}),
        ]
    );

    let mut rules = Restore::default();
    let mut number = read_order(
        rules.connection(Some(Source::Read), false, true, true),
        false,
    );
    for name in ["empty", "running", "partial-with-todo", "done"] {
        let row = case(name);
        assert_eq!(row["request"], json!({"method":READ, "params":{}}));
        let response = json!({"result":row["response"]}).to_string();
        assert_eq!(rules.answered(number, Some(response.as_bytes()), 0), None);
        match name {
            "empty" => assert_eq!(rules.card(), None),
            "running" => {
                let card = rules.card().unwrap();
                assert!(card.todo.is_empty());
                let run = card.run.unwrap();
                // The card and parts sheet describe the same run.
                assert_eq!(
                    (run.state, run.phase, run.alive),
                    (Some(State::Running), Some(Phase::Prepare), Some(true))
                );
                assert_eq!(run.lost_name.as_deref(), Some("Fern Study"));
                assert_eq!(run.backup_made_at_ms, None);
                assert_eq!(
                    run.bytes,
                    Some(Bytes {
                        done: 262_144,
                        total: 1_048_576
                    })
                );
                assert_eq!(run.parts[0].bytes, run.bytes);
                assert_eq!(run.parts[0].state, Some(PartState::Preparing));
                assert_eq!(run.parts[1].state, Some(PartState::Waiting));
                assert_eq!(run.causes, None);
            }
            "partial-with-todo" => {
                let card = rules.card().unwrap();
                let run = card.run.unwrap();
                // The partial outcome includes the lost computer's removal and the causes.
                assert_eq!(
                    (run.state, run.changed, run.lost_removed),
                    (Some(State::Partial), Some(true), Some(true))
                );
                assert_eq!(run.bytes, None);
                assert_eq!(
                    run.parts[0].bytes,
                    Some(Bytes {
                        done: 1_048_576,
                        total: 1_048_576
                    })
                );
                assert_eq!(run.parts[0].state, Some(PartState::Held));
                assert_eq!(run.parts[1].state, Some(PartState::Back));
                let run_causes: Value =
                    serde_json::from_str(run.causes.as_ref().unwrap().json()).unwrap();
                let part_causes: Value =
                    serde_json::from_str(run.parts[0].causes.as_ref().unwrap().json()).unwrap();
                assert_eq!(run_causes, row["response"]["run"]["causes"]);
                assert_eq!(part_causes, row["response"]["run"]["modules"][0]["causes"]);
                assert_eq!(card.todo_run, run.id);
                assert_eq!(card.todo[0].key.as_ref().unwrap().id(), "todo_1");
            }
            "done" => {
                // History does not draw an outcome above the checklist.
                let card = rules.card().unwrap();
                assert!(card.run.is_none());
                assert_eq!(card.todo[0].done, Some(false));
                let cause: Value =
                    serde_json::from_str(card.todo[0].cause.as_ref().unwrap().json()).unwrap();
                assert_eq!(
                    cause,
                    json!([{"code":"switch_on", "group":"settings", "module":"example", "values":{"count":3}}])
                );
            }
            _ => panic!("unexpected case"),
        }
        if name != "done" {
            number = read_order(rules.reread(), false);
        }
    }

    for (name, want) in [("tick", true), ("untick", false)] {
        let row = case(name);
        let Some(Order::Tick { number, key, done }) = rules.tick(key(&rules), want) else {
            panic!("missing {name}")
        };
        assert_eq!(
            row["request"],
            json!({"method":TODO_SET, "params":{"id":key.id(), "done":done}})
        );
        assert_eq!(row["response"], json!({}));
        assert_eq!(outcome(&rules), (Some(want), true));
        let read = read_order(rules.tapped(number, End::Done), false);
        let mut status = case("done")["response"].clone();
        status["todo"]["rows"][0]["done"] = json!(want);
        assert_eq!(
            rules.answered(read, Some(status.to_string().as_bytes()), 0),
            None
        );
        assert_eq!(outcome(&rules), (Some(want), false));
    }

    let refused = case("refused");
    assert_eq!(refused["error"]["code"], "todo_not_found");
    assert!(Causes::of_detail(refused["error"]["detail"].to_string().as_bytes()).is_none());
    let status = br#"{"todo":{"run":"a","rows":[{"id":"todo_unknown","done":false}]}}"#;
    let read = read_order(rules.reread(), false);
    rules.answered(read, Some(status), 0);
    let Some(Order::Tick { number, key, done }) = rules.tick(key(&rules), true) else {
        panic!("missing refused tick")
    };
    assert_eq!(
        refused["request"],
        json!({"method":TODO_SET,"params":{"id":key.id(),"done":done}})
    );
    let read = read_order(rules.tapped(number, End::Stale), false);
    assert_eq!(outcome(&rules), (Some(false), false));
    rules.answered(read, Some(br#"{"recent":[]}"#), 0);
    assert_eq!(rules.card(), None);
}

#[test]
fn a_lost_or_unreadable_first_read_does_not_leave_the_page_empty() {
    for bad in [
        None,
        Some(b"{".as_slice()),
        Some(b"{}"),
        Some(br#"{"todo":42}"#),
    ] {
        let mut rules = Restore::default();
        let first = read_order(
            rules.connection(Some(Source::Read), false, true, true),
            false,
        );
        assert_eq!(rules.answered(first, bad, 20), None);
        assert_eq!(rules.wake_at(), Some(5_020));
        assert_eq!(rules.wake(5_019), None);
        let Some(Order::Read { number }) = rules.wake(5_020) else {
            panic!("lost first reading")
        };
        assert_ne!(number, first);
        assert_eq!(rules.answered(first, Some(B), 5_021), None);
        assert_eq!(rules.answered(number, Some(A), 5_022), None);
        assert_eq!(rules.card().unwrap().todo_run.as_deref(), Some("a"));
        assert_eq!(rules.wake_at(), None);
    }
}

#[test]
fn numbered_watch_ignores_a_stopped_watch_and_consumes_ends_once() {
    let (mut rules, a) = start(A);
    let orders = rules.connection(Some(Source::Watch), false, true, true);
    let [Order::Stop, Order::Watch { number: b }] = orders.as_slice() else {
        panic!("{orders:?}")
    };
    assert_ne!(a, *b);
    rules.frame(*b, B);
    let task = tick(&mut rules, true);
    assert_eq!(rules.answered(a, Some(A), 0), None);
    rules.frame(a, A);
    rules.watch_ended(a, 0);
    assert_eq!(rules.wake_at(), None);
    assert_eq!(rules.card().unwrap().todo_run.as_deref(), Some("b"));
    assert_eq!(outcome(&rules), (Some(true), true));
    rules.watch_ended(*b, 100);
    rules.watch_ended(*b, 300);
    rules.frame(*b, A);
    assert_eq!(rules.wake_at(), Some(5_100));
    assert_eq!(rules.wake(5_099), None);
    let c = watch_order(rules.wake(5_100).into_iter().collect());
    assert_ne!(c, *b);
    rules.frame(c, B);
    assert_eq!(outcome(&rules), (Some(true), true));
    read_order(rules.tapped(task, End::Done), true);
}

#[test]
fn numbered_reads_ignore_stopped_and_duplicate_answers_with_a_tick_pending() {
    let (mut rules, watch) = start(A);
    let task = tick(&mut rules, true);
    let a = read_order(rules.tapped(task, End::MayHaveRun), true);
    let b = read_order(rules.reread(), true);
    assert_ne!(a, b);
    assert_eq!(rules.answered(a, Some(B), 0), None);
    rules.frame(a, B);
    rules.frame(watch, B);
    rules.frame(b, B); // Even the current number cannot deliver a watch frame to a read.
    rules.watch_ended(a, 0);
    rules.watch_ended(watch, 0);
    rules.watch_ended(b, 0);
    assert_eq!(rules.card().unwrap().todo_run.as_deref(), Some("a"));
    assert_eq!(outcome(&rules), (Some(true), true));
    assert_eq!(rules.notice(), (Some(Notice::MayHaveRun), None));
    assert_eq!(rules.wake_at(), None);
    assert!(rules.tapped(task, End::Refused(None)).is_empty());
    let restarted = watch_order(rules.answered(b, Some(A), 0).into_iter().collect());
    assert_ne!(b, restarted);
    assert_eq!(rules.answered(b, Some(B), 0), None);
    assert_eq!(outcome(&rules), (Some(false), false));
    assert_eq!(rules.notice(), (None, None));
    assert_eq!(rules.card().unwrap().todo_run.as_deref(), Some("a"));
}

#[test]
fn checklist_and_run_keep_separate_identities_even_when_one_is_missing() {
    let (mut rules, watch) = start(br#"{"run":{"run":"a","state":"done","lost":{"name":"Saved computer"},"backup_made_at_ms":9},"todo":{"run":"b","rows":[{"id":"shared","done":false}]}}"#);
    let card = rules.card().unwrap();
    let run = card.run.unwrap();
    assert_eq!(run.id.as_deref(), Some("a"));
    assert_eq!(run.state, Some(State::Done));
    assert_eq!(run.lost_name.as_deref(), Some("Saved computer"));
    assert_eq!(run.backup_made_at_ms, Some(9));
    assert_eq!(card.todo_run.as_deref(), Some("b"));
    let b = key(&rules);
    rules.frame(
        watch,
        br#"{"run":{"state":"running"},"todo":{"run":"b","rows":[{"id":"shared","done":false}]}}"#,
    );
    assert_eq!(rules.card().unwrap().run.unwrap().id, None);
    assert_eq!(key(&rules), b);
    rules.frame(
        watch,
        br#"{"run":{"run":"a","state":"running"},"todo":{"rows":[{"id":"shared","done":false}]}}"#,
    );
    let card = rules.card().unwrap();
    assert_eq!(card.run.unwrap().id.as_deref(), Some("a"));
    assert_eq!(card.todo_run, None);
    assert_eq!(card.todo[0].key, None);
    assert_eq!(rules.tick(b, true), None);
}

#[test]
fn a_failed_untick_falls_back_to_the_completed_list_not_the_old_row() {
    let (mut rules, _) = start(A);
    let first = tick(&mut rules, true);
    let read = read_order(rules.tapped(first, End::Done), true);
    let undo = tick(&mut rules, false);
    let completed = br#"{"recent":[],"run":{"run":"a","state":"done"}}"#;
    watch_order(
        rules
            .answered(read, Some(completed), 0)
            .into_iter()
            .collect(),
    );
    assert_eq!(outcome(&rules), (Some(false), true));
    let read = read_order(rules.tapped(undo, End::NotSent), true);
    assert_eq!(outcome(&rules), (Some(true), false));
    assert_eq!(rules.notice().0, Some(Notice::NotSent));
    watch_order(
        rules
            .answered(read, Some(completed), 1)
            .into_iter()
            .collect(),
    );
    assert_eq!(outcome(&rules), (Some(true), false));
}

#[test]
fn a_delayed_tick_cannot_leave_for_a_reused_row() {
    let (mut rules, watch) = start(A);
    let number = tick(&mut rules, true);
    assert!(rules.may_dispatch(number));
    rules.connection(Some(Source::Watch), false, false, false);
    let row = rules.card().unwrap().todo.remove(0);
    assert_eq!(row.id.as_deref(), Some("shared"));
    assert!(row.key.is_none());
    assert!(!rules.may_dispatch(number));
    rules.connection(Some(Source::Watch), false, true, false);
    rules.frame(watch, B);
    rules.frame(watch, A);
    assert!(!rules.may_dispatch(number));
    let current = tick(&mut rules, true);
    assert!(rules.may_dispatch(current));
    rules.tapped(current, End::MayHaveRun);
    assert!(!rules.may_dispatch(current));
}

#[test]
fn replacement_retires_old_ticks_and_notices_without_blocking_readback() {
    let (mut rules, watch) = start(A);
    let old = key(&rules);
    let no_answer = tick(&mut rules, true);
    let refused = tick(&mut rules, false);
    assert!(rules.tapped(refused, End::Refused(None)).is_empty());
    assert_eq!(rules.notice(), (Some(Notice::Refused), None));
    rules.frame(watch, B);
    assert_eq!(rules.notice(), (None, None));
    assert_ne!(key(&rules), old);
    assert_eq!(rules.tick(old, true), None);
    let b = tick(&mut rules, true);
    let read = read_order(rules.tapped(b, End::Done), true);
    assert!(rules.tapped(no_answer, End::MayHaveRun).is_empty());
    let saved = br#"{"todo":{"run":"b","rows":[{"id":"shared","done":true}]}}"#;
    watch_order(rules.answered(read, Some(saved), 0).into_iter().collect());
    assert_eq!(outcome(&rules), (Some(true), false));
    assert_eq!(rules.notice(), (None, None));
}

#[test]
fn lost_session_keeps_rows_read_only_until_a_valid_snapshot_and_reads_back_late_reply() {
    let (mut rules, watch) = start(A);
    let a = key(&rules);
    let sent = tick(&mut rules, true);
    assert_eq!(rules.connection(None, false, false, true), [Order::Stop]);
    assert_eq!(rules.card().unwrap().todo[0].key, None);
    assert_eq!(rules.tick(a.clone(), false), None);
    assert!(rules.tapped(sent, End::MayHaveRun).is_empty());
    let read = read_order(
        rules.connection(Some(Source::Watch), false, true, true),
        false,
    );
    rules.frame(watch, A);
    assert_eq!(rules.card().unwrap().todo[0].key, None);
    assert_eq!(rules.tick(a.clone(), false), None);
    assert_eq!(rules.answered(read, Some(b"{}"), 0), None);
    assert_eq!(rules.card().unwrap().todo[0].key, None);
    let Some(Order::Read { number }) = rules.wake(5_000) else {
        panic!("reread lost")
    };
    watch_order(rules.answered(number, Some(A), 5_000).into_iter().collect());
    assert_eq!(key(&rules), a);
    assert_eq!(outcome(&rules), (Some(false), false));
    assert_eq!(rules.notice(), (None, None));
}

#[test]
fn ambiguous_ids_and_missing_checklist_identity_cannot_order_writes() {
    let (mut rules, watch) = start(A);
    let old = key(&rules);
    for (status, count) in [
        (
            br#"{"todo":{"run":"a","rows":[{"id":"shared"},{"id":"shared"}]}}"#.as_slice(),
            2,
        ),
        (
            br#"{"todo":{"run":"a","rows":[{"id":"shared"},{"id":"other","id":"shared"},{}]}}"#,
            3,
        ),
        (
            br#"{"todo":{"run":"","rows":[{"id":"shared"},{"code":"other"}]}}"#,
            2,
        ),
        (br#"{"todo":{"rows":[{"id":"shared"}]}}"#, 1),
    ] {
        rules.frame(watch, status);
        let rows = rules.card().unwrap().todo;
        assert_eq!(rows.len(), count);
        assert!(rows.iter().all(|row| row.key.is_none()));
        assert_eq!(rules.tick(old.clone(), true), None);
    }
    rules.frame(watch, A);
    assert!(
        rules
            .connection(Some(Source::Watch), false, false, false)
            .is_empty()
    );
    assert_eq!(rules.card().unwrap().todo[0].key, None);
    assert_eq!(rules.tick(old, true), None);
    assert_eq!(rules.connection(None, true, false, false), [Order::Stop]);
    assert_eq!(rules.card(), None);
}

#[test]
fn unreadable_checklist_keeps_an_uncertain_tick_due_and_read_only() {
    for bad in [
        br#"{"recent":[],"todo":42}"#.as_slice(),
        br#"{"todo":42}"#,
        br#"{"recent":[],"todo":null}"#,
        br#"{"recent":[],"todo":{},"todo":{"run":"a","rows":[]}}"#,
        br#"{"recent":[],"todo":{"run":"a","rows":false}}"#,
        br#"{"recent":[],"todo":{"run":"a","rows":[],"rows":[]}}"#,
        br#"{"recent":[],"todo":{"run":"a"}}"#,
        br#"{"recent":[],"todo":{"run":"a","run":"b","rows":[]}}"#,
        br#"{"recent":[],"run":false}"#,
    ] {
        let (mut rules, _) = start(A);
        let old = key(&rules);
        let sent = tick(&mut rules, true);
        let read = read_order(rules.tapped(sent, End::MayHaveRun), true);
        assert_eq!(rules.answered(read, Some(bad), 10), None, "{bad:?}");
        assert_eq!(outcome(&rules), (Some(true), true), "{bad:?}");
        assert_eq!(rules.card().unwrap().todo[0].key, None);
        assert_eq!(rules.tick(old, false), None);
        assert_eq!(rules.notice(), (Some(Notice::MayHaveRun), None));
        assert_eq!(rules.wake_at(), Some(5_010));
        let Some(Order::Read { number }) = rules.wake(5_010) else {
            panic!("reread lost")
        };
        assert_ne!(number, read);
        watch_order(rules.answered(number, Some(A), 5_010).into_iter().collect());
        assert_eq!(outcome(&rules), (Some(false), false));
    }
}

#[test]
fn unreadable_members_do_not_hide_readable_neighbors() {
    let (mut rules, watch) = start(br#"{"run":{"run":"r","state":"running"},"todo":{"run":"a","rows":[{"id":"shared","done":false}]}}"#);
    rules.frame(
        watch,
        br#"{"run":{"run":"s","state":"expired"},"todo":{"run":"a","rows":false}}"#,
    );
    let card = rules.card().unwrap();
    assert_eq!(card.run.unwrap().state, Some(State::Expired));
    assert_eq!(
        (card.todo[0].done, card.todo[0].key.as_ref()),
        (Some(false), None)
    );
    rules.frame(watch, br#"{"run":{},"run":{"run":"r","state":"done"},"todo":{"run":"b","rows":[{"id":"shared","done":true}]}}"#);
    let card = rules.card().unwrap();
    assert_eq!(card.run.unwrap().id.as_deref(), Some("s"));
    assert_eq!(card.todo_run.as_deref(), Some("b"));
    assert_eq!(card.todo[0].done, Some(true));
    assert!(card.todo[0].key.is_some());
    let before = rules.card();
    rules.frame(watch, b"{}");
    assert_eq!(rules.card(), before);
}

#[test]
fn unreadable_rows_are_skipped_but_never_confirm_an_uncertain_tick() {
    let (mut rules, _) = start(A);
    let sent = tick(&mut rules, true);
    let read = read_order(rules.tapped(sent, End::MayHaveRun), true);
    let status = br#"{"todo":{"run":"a","rows":[42,{"id":"other","done":false},{"id":"shared","done":42}]}}"#;
    assert_eq!(rules.answered(read, Some(status), 0), None);
    let card = rules.card().unwrap();
    assert_eq!(card.todo.len(), 2);
    assert_eq!(card.todo[0].key.as_ref().unwrap().id(), "other");
    assert!(!card.todo[0].pending);
    assert_eq!(
        (card.todo[1].done, card.todo[1].pending),
        (Some(true), true)
    );
    let read = read_order(rules.reread(), false);
    let status = br#"{"todo":{"run":"a","rows":[null,{"id":"other","done":false}]}}"#;
    assert_eq!(rules.answered(read, Some(status), 0), None);
    assert_eq!(rules.notice(), (Some(Notice::MayHaveRun), None));
    assert_eq!(rules.card().unwrap().todo.len(), 1);
    let read = read_order(rules.reread(), false);
    watch_order(rules.answered(read, Some(A), 0).into_iter().collect());
    assert_eq!(outcome(&rules), (Some(false), false));
}

#[test]
fn real_empty_status_or_explicit_empty_rows_finishes_the_list_only_in_this_opening() {
    for finish in [
        br#"{"recent":[]}"#.as_slice(),
        br#"{"todo":{"run":"a","rows":[]}}"#,
    ] {
        let (mut rules, _) = start(A);
        let sent = tick(&mut rules, true);
        let read = read_order(rules.tapped(sent, End::MayHaveRun), true);
        watch_order(rules.answered(read, Some(finish), 0).into_iter().collect());
        assert_eq!(outcome(&rules), (Some(true), false));
        assert_eq!(rules.card().unwrap().todo[0].key, None);
        assert_eq!(rules.notice(), (None, None));
        assert_eq!(rules.wake_at(), None);
        let (next_opening, _) = start(finish);
        assert_eq!(next_opening.card(), None);
    }
}

#[test]
fn omitted_checklist_with_a_different_current_run_is_retired_not_completed() {
    let (mut rules, watch) = start(A);
    let sent = tick(&mut rules, true);
    rules.frame(watch, br#"{"run":{"run":"b","state":"running"}}"#);
    let card = rules.card().unwrap();
    assert_eq!(card.run.unwrap().id.as_deref(), Some("b"));
    assert!(card.todo.is_empty());
    assert_eq!(card.todo_run, None);
    assert!(rules.tapped(sent, End::Done).is_empty());
    assert_eq!(rules.notice(), (None, None));
}

#[test]
fn history_does_not_supply_a_run_in_any_position() {
    let history = br#"{"recent":[{"run":"older","state":"stopped"},{"run":"a","state":"done","lost":{"name":"Saved computer"}}]}"#;
    let (fresh, _) = start(history);
    assert_eq!(fresh.card(), None);
    let (rules, _) = start(br#"{"recent":[{"run":"older","state":"stopped"},{"run":"a","state":"done","lost":{"name":"Saved computer"}}],"todo":{"run":"a","rows":[{"id":"shared","done":false}]}}"#);
    let card = rules.card().unwrap();
    assert_eq!(card.run, None);
    assert_eq!(card.todo_run.as_deref(), Some("a"));
    assert_eq!(card.todo[0].done, Some(false));
    assert!(card.todo[0].key.is_some());
}

#[test]
fn interleaved_ticks_keep_latest_intent_and_refuse_without_replaying() {
    let status = br#"{"todo":{"run":"a","rows":[{"id":"pair","code":"pair_phone","done":true},{"id":"wake","code":"wake_agents","done":false},{"id":"automation","code":"restore_automations_paused","module":"basal","values":{"count":3},"started":false,"done":false}]}}"#;
    let (mut rules, watch) = start(status);
    let card = rules.card().unwrap();
    assert!(card.run.is_none());
    assert_eq!(
        card.todo.iter().map(|task| task.done).collect::<Vec<_>>(),
        [Some(true), Some(false), Some(false)]
    );
    let cause: Value = serde_json::from_str(card.todo[2].cause.as_ref().unwrap().json()).unwrap();
    assert_eq!(
        cause,
        json!([{"group":"other","code":"restore_automations_paused","module":"basal","values":{"count":3},"started":false}])
    );
    let wake = card.todo[1].key.clone().unwrap();
    let automation = card.todo[2].key.clone().unwrap();
    let Some(Order::Tick {
        number: earlier, ..
    }) = rules.tick(wake.clone(), true)
    else {
        panic!("expected a tick")
    };
    let Some(Order::Tick { number: later, .. }) = rules.tick(wake.clone(), false) else {
        panic!("expected an untick")
    };
    let Some(Order::Tick { number: other, .. }) = rules.tick(automation, true) else {
        panic!("expected a second row's tick")
    };
    assert_eq!(rules.tick(wake, false), None);
    let why = Causes::of_json(r#"[{"group":"settings","code":"not_ready"}]"#).unwrap();
    assert!(
        rules
            .tapped(other, End::Refused(Some(why.clone())))
            .is_empty()
    );
    assert_eq!(rules.notice(), (Some(Notice::Refused), Some(why)));
    assert_eq!(rules.card().unwrap().todo[2].done, Some(false));
    assert!(!rules.card().unwrap().todo[2].pending);
    assert!(rules.tapped(later, End::Done).is_empty());
    rules.frame(watch, status);
    assert_eq!(rules.card().unwrap().todo[1].done, Some(false));
    assert!(rules.card().unwrap().todo[1].pending);
    let read = read_order(rules.tapped(earlier, End::NotSent), true);
    assert_eq!(rules.notice().0, Some(Notice::Refused));
    assert!(rules.tapped(later, End::MayHaveRun).is_empty());
    watch_order(rules.answered(read, Some(status), 0).into_iter().collect());
    assert!(rules.card().unwrap().todo.iter().all(|row| !row.pending));
}

#[test]
fn definitely_not_sent_rolls_back_without_an_uncertainty_notice() {
    let (mut rules, _) = start(A);
    let sent = tick(&mut rules, true);
    let read = read_order(rules.tapped(sent, End::NotSent), true);
    assert_eq!(outcome(&rules), (Some(false), false));
    assert_eq!(rules.notice(), (Some(Notice::NotSent), None));
    assert!(rules.tapped(sent, End::MayHaveRun).is_empty());
    watch_order(rules.answered(read, Some(A), 0).into_iter().collect());
}

#[test]
fn unknown_words_keep_adjacent_facts_and_progress_is_monotone_within_one_run() {
    let (mut rules, watch) = start(br#"{"run":{"run":"a","state":"suspended","step":{"phase":"compare"},"modules":[null,{"module":"sample","state":"skipped","done_bytes":false,"total_bytes":60},{}]}}"#);
    let run = rules.card().unwrap().run.unwrap();
    assert_eq!(
        (run.state, run.phase, run.alive),
        (Some(State::Other), Some(Phase::Other), None)
    );
    assert_eq!(run.parts[0].state, Some(PartState::Other));
    assert_eq!(run.parts[0].id.as_deref(), Some("sample"));
    assert_eq!(run.parts[0].bytes, None);
    assert_eq!(run.parts[1].id, None);
    for (id, done, expected) in [("a", 8, 8), ("a", 2, 8), ("b", 1, 1)] {
        let status = json!({"run":{"run":id,"step":{"phase":"prepare"},
            "modules":[{"done_bytes":done,"total_bytes":10},{}]}})
        .to_string();
        rules.frame(watch, status.as_bytes());
        let run = rules.card().unwrap().run.unwrap();
        assert_eq!(run.parts[0].bytes, Some(Bytes { done, total: 10 }));
        assert_eq!(
            run.bytes,
            Some(Bytes {
                done: expected,
                total: 10
            })
        );
    }
}

#[test]
fn half_a_cause_list_is_no_cause() {
    let (rules, _) = start(br#"{"run":{"causes":[{"code":"sample"},null],"modules":[{"causes":[{"code":"sample"},"bad"]}]}}"#);
    let run = rules.card().unwrap().run.unwrap();
    assert_eq!(run.causes, None);
    assert_eq!(run.parts[0].causes, None);
}

#[test]
fn backup_day_comes_only_from_the_additive_run_member() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/synthetic-backup-day.json")).unwrap();
    for case in cases {
        let (rules, _) = start(case["status"].to_string().as_bytes());
        assert_eq!(
            rules.card().unwrap().run.unwrap().backup_made_at_ms,
            case["expected"].as_i64(),
            "{}",
            case["case"]
        );
    }
}
