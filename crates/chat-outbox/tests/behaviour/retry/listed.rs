//! A refused message of another device, sent again from its entry in the chat. Only the computer has its words and files.

use chat_outbox::{Brought, Letter, SendAgain, Standing, To, Was};

use super::*;
use crate::support::{Random, cases, to_the_room};

/// The entry `first` of the chat, sent again as `replacement`.
fn again() -> Event {
    listed("first", "replacement", quota())
}

fn offered() -> App {
    let mut app = connected();
    assert_eq!(app.does(offer(Some(selected()))), []);
    app
}

/// The request for `again` is out.
fn asked(app: &mut App) -> Request {
    let request = sent(&app.does(again()));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("first", "replacement"));
    request
}

fn back_at_the_chat(app: &mut App) {
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.mila(Place::At(chat())), []);
}

/// Nothing here looks like the message, and nobody gets leave to withdraw its entry.
fn is_hidden(app: &App) {
    assert!(app.outbox.all_messages().is_empty());
    assert!(app.outbox.messages(&to_mila().line()).is_empty());
    assert!(!app.is_there("first") && !app.is_there("replacement"));
    assert_eq!(app.outbox.settled_ids(), []);
    assert!(!app.outbox.is_settled(&"first".as_id()));
}

/// Only the id is kept, in a way that isn't an invitation to withdraw it.
fn is_only_remembered(app: &App) {
    is_hidden(app);
    assert_eq!(app.outbox.retry_pairs().count(), 0);
    assert_eq!(app.disk.len(), 1);
    assert!(stored(app, "first")["guarded_gone"].is_object());
}

fn after_storing(app: &mut App, write: Write) -> Vec<Action> {
    persist(app, write)
        .into_iter()
        .filter(|action| !matches!(action, Action::Changed(_)))
        .collect()
}

fn unsent(reason: &str, runner_code: Option<&str>) -> Unsent {
    Unsent {
        reason: Some(reason.into()),
        runner_code: runner_code.map(str::to_owned),
        ..Unsent::default()
    }
}

#[test]
fn it_stores_and_sends_only_ids_and_never_becomes_a_message() {
    let mut app = offered();
    app.field = Some("untouched draft".into());
    let first = app.handles(again());
    let [Action::Write(first)] = &first[..] else {
        panic!("nothing but the write, so no row changes either: {first:?}");
    };
    assert!(
        matches!(&first.changes[..], [Change::TakeIn { id, files, .. }]
            if *id == "first".as_id() && files.is_empty()),
        "no draft ends: {first:?}"
    );
    is_hidden(&app);
    assert_eq!(
        app.outbox.retry_pairs().collect::<Vec<_>>(),
        [(&chat(), &"first".as_id(), &"replacement".as_id())]
    );
    let second = write(&persist(&mut app, first.clone()));
    let kept = stored(&app, "first")["message"].clone();
    assert_eq!(kept["text"], "");
    assert_eq!(kept["files"], Value::Null);
    let retry = &kept["step"]["retrying"];
    assert_eq!(retry["listed"], true);
    assert_eq!(retry["new_id"], "replacement");
    assert_eq!(retry["dispatch"], "not_yet");
    is_hidden(&app);
    assert!(!app.outbox.is_unsure(&"first".as_id()));

    let request = sent(&persist(&mut app, second));
    assert_eq!(params(&request), only_ids("first", "replacement"));
    assert_eq!(request.first_try, None);
    assert!(app.outbox.may_dispatch_retry(&request, app.now));
    assert!(app.outbox.is_unsure(&"first".as_id()));
    is_hidden(&app);

    let end = write(&app.handles(Event::Ended(
        request.number,
        Outcome::Answered(DESKTOP_REPLY.into()),
    )));
    assert!(matches!(&end.changes[..], [Change::Bare { id, .. }] if *id == "first".as_id()));
    assert_eq!(app.outbox.retry_pairs().count(), 1);
    is_hidden(&app);
    assert_eq!(
        persist(&mut app, end),
        [
            reply("first", done("replacement")),
            read_both("first", "replacement")
        ]
    );
    is_only_remembered(&app);
    assert_eq!(app.field.as_deref(), Some("untouched draft"));

    // The list can be late with the old refusal, and then the same tap must not begin anything.
    shown(&mut app, "first", quota());
    app.starts_again(SECOND);
    back_at_the_chat(&mut app);
    app.does(offer(Some(selected())));
    assert_eq!(app.does(again()), [reply("first", Answer::Gone)]);
    is_only_remembered(&app);
    assert_eq!(app.waits(3 * DAY), []);
    assert!(app.disk.is_empty());
}

/// What the chat has of the original, which this device may see or not.
struct Original {
    text: &'static str,
    files: &'static [&'static str],
}

#[test]
fn files_and_words_are_left_to_the_computer_whatever_the_entry_has() {
    let originals = [
        Original {
            text: "",
            files: &["holiday.heic"],
        },
        Original {
            text: "look at these",
            files: &["one.png", "two.pdf"],
        },
        Original {
            text: " \t words\n\n ",
            files: &[],
        },
    ];
    for original in originals {
        let mut app = connected();
        app.field = Some(format!("a draft, not {}", original.text));
        app.does(offer(Some(green())));
        let request = sent(&app.does(listed("first", "retry", quota())));
        assert_eq!(params(&request), only_ids("first", "retry"));
        // The computer finds the original under its id, whole or not at all.
        let entries = std::collections::BTreeMap::from([("first", &original)]);
        let params = params(&request);
        let id = params["previousClientMessageId"].as_str().expect("an id");
        let found = entries[id];
        let kept = std::str::from_utf8(app.disk[&"first".as_id()].bytes()).expect("UTF-8");
        for file in found.files {
            assert!(!kept.contains(file) && !request.params.contains(file));
        }
        assert!(found.text.is_empty() || !kept.contains(found.text.trim()));
        assert!(!kept.contains("a draft"));
        assert_eq!(
            app.answers(&request, FILE_REPLY),
            [reply("first", done("retry")), read_both("first", "retry")],
            "and no file is ordered, renamed or freed"
        );
        is_only_remembered(&app);
        assert_eq!(
            app.field,
            Some(format!("a draft, not {}", original.text)),
            "the draft is still there"
        );
    }
}

#[test]
fn every_kind_of_refusal_needs_the_offer_of_this_very_chat() {
    let kinds = [
        quota(),
        unsent("runner_unavailable", None),
        unsent("error", Some("catalog_withdrawn")),
        unsent("error", Some("provider_not_signed_in")),
        unsent("routing_refused", Some("account_selection_refused")),
    ];
    for refusal in kinds {
        let mut app = connected();
        let event = listed("first", "replacement", refusal);
        let not_now = [reply("first", Answer::NotNow)];
        assert_eq!(app.does(event.clone()), not_now, "without an offer");
        app.is_here("laptop");
        app.does(Event::RetryOffer {
            chat: laptop(),
            model: Some(selected()),
        });
        assert_eq!(app.does(event.clone()), not_now, "the offer of another");
        app.does(offer(Some(selected())));
        app.does(offer(None));
        assert_eq!(app.does(event.clone()), not_now, "one that is over");
        app.does(offer(Some(selected())));
        app.is_here("studio");
        assert_eq!(app.does(event.clone()), not_now, "one of the last session");
        assert_eq!(app.writes, 0);
        app.does(offer(Some(selected())));
        // Neither a withdrawal nor an ordinary send, whatever the refusal was.
        let request = sent(&app.does(event));
        assert_eq!(request.operation, RETRY_UNSENT);
        assert_eq!(params(&request), only_ids("first", "replacement"));
    }
}

#[test]
fn what_does_not_fit_the_entry_begins_nothing() {
    let refused = [
        Unsent::default(),
        unsent("host_refused", None),
        unsent("error", Some("send_id_reuse")),
        unsent("error", Some("replaced_send_unproven")),
        unsent("start_refused", Some("pre_user_unavailable")),
        unsent("pre_user_unavailable", None),
        unsent("error", Some("account_selection_refused")),
        Unsent {
            runner_code: Some("account_selection_refused".into()),
            ..Unsent::default()
        },
    ];
    let mut app = offered();
    for refusal in refused {
        assert_eq!(
            app.does(listed("first", "replacement", refusal)),
            [reply("first", Answer::NotNow)]
        );
    }
    let to = |to: To, chat: Address| Event::RetryListed {
        to,
        chat,
        id: "first".as_id(),
        new_id: "replacement".as_id(),
        refusal: quota(),
    };
    app.does(Event::RetryOffer {
        chat: studio(),
        model: Some(selected()),
    });
    let elsewhere = To::Chat {
        chat: studio(),
        mode: None,
    };
    for event in [
        to(to_mila(), studio()),
        to(elsewhere, chat()),
        to(to_the_room(), chat()),
    ] {
        assert_eq!(app.does(event), [reply("first", Answer::NotNow)]);
    }
    for (id, new_id, answer) in [
        ("", "replacement", Answer::BadId),
        ("first", "", Answer::BadId),
        ("first", "not good", Answer::BadId),
        ("first", "first", Answer::IdInUse),
    ] {
        assert_eq!(app.does(listed(id, new_id, quota())), [reply(id, answer)]);
    }
    assert_eq!(app.writes, 0);

    // A message of this device goes again as one of this device.
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let before = app.disk.clone();
    assert_eq!(app.does(again()), [reply("first", Answer::NotNow)]);
    assert_eq!(
        app.does(listed("other", "first", quota())),
        [reply("other", Answer::IdInUse)]
    );
    assert_eq!(app.disk, before);
    assert_eq!(app.message("first").text.as_ref(), "hello");
}

#[test]
fn the_pause_of_every_account_refusal_is_kept_to_the_millisecond() {
    for code in [
        "account_limit_exhausted",
        "account_selection_refused",
        "concurrency_full",
    ] {
        let mut app = offered();
        let refusal = Unsent {
            ended_at: Some(app.now.real),
            retry_after: Some(2 * MINUTE),
            // The pool's own date is only shown, and says nothing about the pause.
            account_reset_at_ms: Some(app.now.real + DAY),
            ..unsent("routing_refused", Some(code))
        };
        app.passes(2 * MINUTE - 1);
        let event = listed("first", "replacement", refusal);
        assert_eq!(
            app.does(event.clone()),
            [reply("first", Answer::NotNow)],
            "{code}"
        );
        assert_eq!(app.writes, 0);
        app.passes(1);
        assert_eq!(sent(&app.does(event)).operation, RETRY_UNSENT, "{code}");
    }
}

#[test]
fn the_same_command_joins_the_attempt_at_every_step() {
    let mut app = offered();
    let first = write(&app.handles(again()));
    assert_eq!(app.handles(again()), []);
    let second = write(&persist(&mut app, first));
    assert_eq!(app.handles(again()), []);
    let request = sent(&persist(&mut app, second));
    assert_eq!(app.handles(again()), []);
    let end = write(&app.handles(Event::Ended(
        request.number,
        Outcome::Answered(DESKTOP_REPLY.into()),
    )));
    assert_eq!(app.handles(again()), []);
    let mut expected = vec![reply("first", done("replacement")); 5];
    expected.push(read_both("first", "replacement"));
    assert_eq!(persist(&mut app, end), expected);

    // When the first write fails, each of them hears that, and nothing is left.
    let mut app = offered();
    let first = write(&app.handles(again()));
    assert_eq!(app.handles(again()), []);
    assert_eq!(
        app.handles(Event::NotStored(first.number)),
        vec![reply("first", Answer::NotStored); 2]
    );
    assert_eq!(app.waits(DAY), []);
    is_hidden(&app);
    asked(&mut app);
}

#[test]
fn nothing_else_takes_over_an_attempt_that_is_under_way() {
    let interferes = |app: &mut App| {
        let edit = Event::TakeOver {
            letter: app.letter("first", to_mila()),
            chat: chat(),
        };
        let not_now = |command| replied("first", command, Answer::NotNow);
        for (event, answer) in [
            (
                listed("first", "another", quota()),
                not_now(Command::SendAgain),
            ),
            (
                listed("first", "replacement", unsent("error", None)),
                not_now(Command::SendAgain),
            ),
            (press("first", "another"), not_now(Command::SendAgain)),
            (edit, not_now(Command::Edit)),
            (Event::Edit("first".as_id()), not_now(Command::Edit)),
            (Event::Delete("first".as_id()), not_now(Command::Delete)),
            (Event::TryNow("first".as_id()), not_now(Command::TryNow)),
            (
                listed("other", "replacement", quota()),
                reply("other", Answer::IdInUse),
            ),
            (
                listed("replacement", "other", quota()),
                reply("replacement", Answer::IdInUse),
            ),
        ] {
            let actions = app.handles(event.clone());
            assert_eq!(actions, [answer], "{event:?}");
        }
        for id in ["first", "replacement"] {
            // Not even a letter that looks like the empty words of the record.
            for text in ["", "new words"] {
                let letter = Letter {
                    text: text.into(),
                    ..app.letter(id, to_mila())
                };
                let in_use = replied(id, Command::Send, Answer::IdInUse);
                assert_eq!(app.handles(Event::Send(letter)), [in_use]);
            }
        }
        is_hidden(app);
    };
    let mut app = offered();
    let first = write(&app.handles(again()));
    interferes(&mut app);
    let second = write(&persist(&mut app, first));
    interferes(&mut app);
    let request = sent(&persist(&mut app, second));
    interferes(&mut app);
    app.loses_the_answer(&request);
    interferes(&mut app);
    let repeat = sent(&app.waits(5 * SECOND));
    assert_eq!(repeat.params, request.params);
    let end = write(&app.handles(Event::Ended(
        repeat.number,
        Outcome::Answered(DESKTOP_REPLY.into()),
    )));
    interferes(&mut app);
    assert_eq!(
        persist(&mut app, end),
        [
            reply("first", done("replacement")),
            read_both("first", "replacement")
        ]
    );

    // Another message of this device can't take the reserved id for its own retry.
    let mut app = connected();
    own(&mut app, "mine", "hello");
    app.does(offer(Some(selected())));
    asked(&mut app);
    assert_eq!(
        app.does(press("mine", "replacement")),
        [reply("mine", Answer::IdInUse)]
    );
}

#[test]
fn a_definitive_refusal_forgets_the_reservation_and_only_an_incomplete_original_says_so() {
    for (response, answer) in [
        (INCOMPLETE, Answer::RetryIncomplete),
        (INVALID, Answer::NotNow),
        (r#"{"code":"unsupported"}"#, Answer::NotNow),
        (r#"{"code":"enqueue_not_authorized"}"#, Answer::NotNow),
        (r#"{"code":"client_message_id_conflict"}"#, Answer::NotNow),
    ] {
        let mut app = offered();
        app.field = Some("a draft".into());
        let request = asked(&mut app);
        let end = write(&app.handles(Event::Ended(request.number, wire_refusal(response))));
        assert!(matches!(&end.changes[..], [Change::Forget { id }] if *id == "first".as_id()));
        assert_eq!(persist(&mut app, end), [reply("first", answer)]);
        assert_eq!(app.outbox.retry_pairs().count(), 0);
        is_hidden(&app);
        assert!(app.disk.is_empty(), "only the chat has the message");
        assert!(!app.outbox.is_unsure(&"first".as_id()));
        assert_eq!(app.field.as_deref(), Some("a draft"));
        assert_eq!(app.waits(DAY), []);
        // Both ids are free again, for this message and for any other.
        let request = asked(&mut app);
        app.did_not_run(&request, NotRun::NotOffered);
        let behind = Event::Send(app.letter("replacement", to_mila()));
        assert!(app.does(behind).contains(&replied(
            "replacement",
            Command::Send,
            done("replacement")
        )));
    }
}

#[test]
fn a_lost_claim_keeps_the_old_id_guarded_and_reads_both() {
    for response in [CLAIMED, STALE] {
        let mut app = offered();
        let request = asked(&mut app);
        assert_eq!(
            app.does(Event::Ended(request.number, wire_refusal(response))),
            [
                reply("first", Answer::NotTakenBack),
                read_both("first", "replacement")
            ]
        );
        is_only_remembered(&app);
        for shows in [
            Shows::Refused(quota()),
            Shows::TakenBack,
            Shows::NeverSeen,
            Shows::Arrived,
        ] {
            assert_eq!(app.is_shown_by(chat(), &[("first", shows)]), []);
            is_only_remembered(&app);
        }
        assert_eq!(
            app.does(listed("first", "another", quota())),
            [reply("first", Answer::Gone)]
        );
    }
}

#[test]
fn after_a_lost_answer_no_refusal_settles_it() {
    for refusal in [INCOMPLETE, STALE, CLAIMED, INVALID] {
        let mut app = offered();
        let mut request = asked(&mut app);
        assert_eq!(app.loses_the_answer(&request), []);
        for pause in [5, 10] {
            let repeat = sent(&app.waits(pause * SECOND));
            assert_eq!(repeat.params, request.params);
            let actions = app.does(Event::Ended(repeat.number, wire_refusal(refusal)));
            assert_eq!(actions, [], "{refusal}");
            assert!(app.outbox.is_unsure(&"first".as_id()));
            is_hidden(&app);
            request = repeat;
        }
        // Nor does the list, whatever it shows of the two.
        for shows in [
            Shows::Arrived,
            Shows::TakenBack,
            Shows::NeverSeen,
            Shows::Unknown,
        ] {
            for id in ["first", "replacement"] {
                assert_eq!(app.is_shown_by(chat(), &[(id, shows.clone())]), []);
            }
        }
        let repeat = sent(&app.waits(5 * SECOND));
        assert_eq!(repeat.params, request.params);
        assert_eq!(
            app.answers(&repeat, DUPLICATE_REPLY),
            [],
            "the receipt of another id"
        );
        let repeat = sent(&app.waits(10 * SECOND));
        let receipt = r#"{"clientMessageId":"replacement","duplicate":true,"ok":true}"#;
        assert_eq!(
            app.answers(&repeat, receipt),
            [
                reply("first", done("replacement")),
                read_both("first", "replacement")
            ]
        );
        is_only_remembered(&app);
    }
}

#[test]
fn a_lost_receipt_is_read_back_after_a_restart_with_the_same_ids() {
    let mut app = offered();
    let request = asked(&mut app);
    // The app ends while the request is out.
    assert_eq!(app.starts_again(50 * DAY), []);
    is_hidden(&app);
    assert!(app.outbox.is_unsure(&"first".as_id()));
    assert!(app.outbox.fonsos().contains(&FonsoId::new("mila")));
    back_at_the_chat(&mut app);
    assert_eq!(app.waits(DAY), [], "without a fresh offer nothing leaves");
    assert_eq!(
        app.does(listed("first", "another", quota())),
        [reply("first", Answer::NotNow)],
        "the old id is still taken"
    );
    assert_eq!(app.does(again()), [], "the same tap hears the end of it");
    // The receipt counts, so the model may be another one by now.
    let readback = sent(&app.does(offer(Some(green()))));
    assert_eq!(readback.params, request.params);
    assert!(app.outbox.may_dispatch_retry(&readback, app.now));
    assert_eq!(
        app.does(Event::Ended(readback.number, wire_refusal(INCOMPLETE))),
        [],
        "the first request may have been accepted"
    );
    let readback = sent(&app.waits(5 * SECOND));
    assert_eq!(readback.params, request.params);
    let receipt = r#"{"clientMessageId":"replacement","duplicate":true,"ok":true}"#;
    assert_eq!(
        app.answers(&readback, receipt),
        [
            reply("first", done("replacement")),
            read_both("first", "replacement")
        ]
    );
    is_only_remembered(&app);
}

#[test]
fn an_attempt_that_could_not_leave_yet_goes_on_after_a_restart() {
    let mut app = offered();
    let first = write(&app.handles(again()));
    app.puts(first);
    assert_eq!(app.starts_again(SECOND), []);
    is_hidden(&app);
    assert!(!app.outbox.is_unsure(&"first".as_id()));
    back_at_the_chat(&mut app);
    let request = sent(&app.does(offer(Some(selected()))));
    assert_eq!(params(&request), only_ids("first", "replacement"));
    // Nothing has left before, so here the refusal is definitive. Nobody waits for the answer to the tap any more.
    assert_eq!(
        app.does(Event::Ended(request.number, wire_refusal(INCOMPLETE))),
        []
    );
    assert!(app.disk.is_empty());

    // With another model than at the tap, it doesn't leave, and the entry can be sent again as it is.
    let mut app = offered();
    let first = write(&app.handles(again()));
    app.puts(first);
    app.starts_again(SECOND);
    back_at_the_chat(&mut app);
    assert_eq!(app.does(offer(Some(green()))), []);
    assert!(app.disk.is_empty());
    asked(&mut app);
}

#[test]
fn a_storage_that_fails_at_any_step_neither_answers_nor_forgets() {
    // Before the request may leave.
    let mut app = offered();
    let first = write(&app.handles(again()));
    let second = write(&persist(&mut app, first));
    let not_stored = app.handles(Event::NotStored(second.number));
    assert_eq!(not_stored, [], "nothing leaves");
    is_hidden(&app);
    assert_eq!(
        stored(&app, "first")["message"]["step"]["retrying"]["dispatch"],
        "not_yet"
    );
    let request = sent(&app.waits(5 * SECOND));
    assert_eq!(params(&request), only_ids("first", "replacement"));

    // Before the end of it is known to be kept.
    for (outcome, answer) in [
        (Outcome::Answered(DESKTOP_REPLY.into()), done("replacement")),
        (wire_refusal(CLAIMED), Answer::NotTakenBack),
        (wire_refusal(INCOMPLETE), Answer::RetryIncomplete),
    ] {
        let is_forgotten = answer == Answer::RetryIncomplete;
        let mut app = offered();
        let request = asked(&mut app);
        let before = app.disk.clone();
        app.disk_fails = true;
        assert_eq!(
            app.does(Event::Ended(request.number, outcome.clone())),
            [],
            "nobody hears what isn't stored"
        );
        is_hidden(&app);
        assert_eq!(app.disk, before);
        assert_eq!(
            app.does(listed("first", "another", quota())),
            [reply("first", Answer::NotNow)],
            "both ids stay reserved"
        );
        assert_eq!(
            app.does(listed("other", "replacement", quota())),
            [reply("other", Answer::IdInUse)]
        );
        app.disk_fails = false;
        let mut expected = vec![reply("first", answer.clone())];
        if !is_forgotten {
            expected.push(read_both("first", "replacement"));
        }
        assert_eq!(app.waits(5 * SECOND), expected);
        if is_forgotten {
            assert!(app.disk.is_empty());
        } else {
            is_only_remembered(&app);
        }

        // The same, but the app ends before the storage works again. Then only the same request can tell.
        let mut app = offered();
        let request = asked(&mut app);
        app.disk_fails = true;
        app.does(Event::Ended(request.number, outcome));
        app.disk_fails = false;
        assert_eq!(app.starts_again(SECOND), []);
        back_at_the_chat(&mut app);
        let readback = sent(&app.does(offer(Some(selected()))));
        assert_eq!(readback.params, request.params);
    }
}

#[test]
fn a_message_of_this_device_waits_behind_it_until_the_end_is_stored() {
    let mut app = offered();
    let request = asked(&mut app);
    app.has_waiting("behind");
    assert_eq!(app.loses_the_answer(&request), []);
    assert_eq!(app.starts_again(SECOND), []);
    back_at_the_chat(&mut app);
    assert_eq!(app.waits(30 * SECOND), [], "also after a restart");
    assert_eq!(app.outbox.all_messages().len(), 1, "only this device's");

    for (outcome, end) in [
        (
            Outcome::Answered(DESKTOP_REPLY.into()),
            vec![
                reply("first", done("replacement")),
                read_both("first", "replacement"),
            ],
        ),
        (
            wire_refusal(INCOMPLETE),
            vec![reply("first", Answer::RetryIncomplete)],
        ),
    ] {
        let mut app = offered();
        let request = asked(&mut app);
        app.has_waiting("behind");
        let stored = write(&app.handles(Event::Ended(request.number, outcome)));
        let actions = after_storing(&mut app, stored);
        // The answers come first, and then the write by which the next one may leave.
        assert_eq!(actions[1..=end.len()], end);
        let Action::Write(next) = &actions[0] else {
            panic!("{actions:?}");
        };
        let ordinary = sent(&after_storing(&mut app, next.clone()));
        assert_eq!(ordinary.operation, ENQUEUE);
        assert_eq!(params(&ordinary)["clientMessageId"], "behind");
    }
}

#[test]
fn an_answer_that_comes_after_its_time_changes_nothing() {
    let mut app = offered();
    let late = asked(&mut app);
    assert_eq!(app.waits(5 * MINUTE), []);
    assert!(!app.outbox.may_dispatch_retry(&late, app.now));
    let repeat = sent(&app.waits(5 * SECOND));
    assert_eq!(repeat.params, late.params);
    for outcome in [
        Outcome::Answered(DESKTOP_REPLY.into()),
        wire_refusal(INCOMPLETE),
    ] {
        assert_eq!(app.does(Event::Ended(late.number, outcome)), []);
    }
    assert!(app.outbox.may_dispatch_retry(&repeat, app.now));
    assert_eq!(app.answers(&repeat, DESKTOP_REPLY).len(), 2);
    assert_eq!(app.answers(&repeat, DESKTOP_REPLY), []);
    is_only_remembered(&app);
}

#[test]
fn an_offer_that_ends_before_the_request_leaves_ends_the_attempt() {
    // Between the two writes.
    let mut app = offered();
    let first = write(&app.handles(again()));
    let second = write(&persist(&mut app, first));
    assert_eq!(app.does(offer(None)), []);
    let end = write(&persist(&mut app, second));
    assert_eq!(persist(&mut app, end), [reply("first", Answer::NotNow)]);
    assert!(app.disk.is_empty());

    // While the request waits for the connection. The Fonso can have moved as well.
    let moved = || Event::Fonso(FonsoId::new("mila"), Place::At(laptop()));
    let new_session = || Event::Computer(chat().computer, Standing::Here);
    for event in [offer(None), offer(Some(green())), moved(), new_session()] {
        let mut app = offered();
        let queued = asked(&mut app);
        assert_eq!(app.does(event), []);
        assert!(!app.outbox.may_dispatch_retry(&queued, app.now));
        assert_eq!(
            app.did_not_run(&queued, NotRun::NotOffered),
            [reply("first", Answer::NotNow)]
        );
        assert!(app.disk.is_empty());
        is_hidden(&app);
    }

    // One that may have left isn't tried in the chat at the new place, and isn't given up either.
    let mut app = offered();
    let request = asked(&mut app);
    app.loses_the_answer(&request);
    app.is_here("laptop");
    app.mila(Place::At(laptop()));
    app.does(Event::RetryOffer {
        chat: laptop(),
        model: Some(selected()),
    });
    assert_eq!(app.waits(DAY), []);
    let readback = sent(&app.does(offer(Some(selected()))));
    assert_eq!(readback.door, request.door);
    assert_eq!(readback.params, request.params);
}

/// Everything that a chat can say of the entry that isn't the refusal of [`again`].
fn contrary() -> Vec<Shows> {
    vec![
        Shows::Unknown,
        Shows::NeverSeen,
        Shows::Arrived,
        Shows::TakenBack,
        Shows::Waits { awaits: None },
        Shows::Other,
        Shows::Refused(unsent("start_refused", Some("pre_user_unavailable"))),
        Shows::Refused(unsent("error", Some("catalog_withdrawn"))),
    ]
}

#[test]
fn news_against_the_entry_ends_a_retry_that_has_not_left() {
    let not_now = [reply("first", Answer::NotNow)];
    for shows in contrary() {
        let event = Event::ChatShows(chat_outbox::ChatShows {
            chat: chat(),
            messages: vec![("first".as_id(), shows.clone())],
        });
        let news = |app: &mut App| app.handles(event.clone());
        // While the first write is under way.
        let mut app = offered();
        let first = write(&app.handles(again()));
        assert_eq!(news(&mut app), []);
        let end = write(&persist(&mut app, first));
        assert!(matches!(&end.changes[..], [Change::Forget { .. }]));
        assert_eq!(persist(&mut app, end), not_now, "{shows:?}");
        assert!(app.disk.is_empty());

        // While "it may have left" is being written. The same refusal once more doesn't revive it.
        let mut app = offered();
        let first = write(&app.handles(again()));
        let second = write(&persist(&mut app, first));
        assert_eq!(news(&mut app), []);
        shown(&mut app, "first", quota());
        let end = write(&persist(&mut app, second));
        assert_eq!(persist(&mut app, end), not_now, "{shows:?}");

        // While the request waits for the connection, or after it surely didn't run.
        for why in [NotRun::NotOffered, NotRun::NoConnection] {
            let mut app = offered();
            let queued = asked(&mut app);
            assert_eq!(news(&mut app), []);
            assert!(!app.outbox.may_dispatch_retry(&queued, app.now));
            assert_eq!(app.did_not_run(&queued, why), not_now, "{shows:?}");
            assert!(app.disk.is_empty());
        }
        let mut app = offered();
        let queued = asked(&mut app);
        assert_eq!(app.did_not_run(&queued, NotRun::NotReady), []);
        let end = write(&news(&mut app));
        assert_eq!(persist(&mut app, end), not_now, "{shows:?}");

        // After a restart, before anything has left. Nobody waits for the answer any more.
        let mut app = offered();
        let first = write(&app.handles(again()));
        app.puts(first);
        app.starts_again(SECOND);
        back_at_the_chat(&mut app);
        assert_eq!(app.is_shown_by(chat(), &[("first", shows)]), []);
        assert!(app.disk.is_empty());
        assert_eq!(app.does(offer(Some(selected()))), []);
        is_hidden(&app);
    }
}

#[test]
fn news_about_the_entry_proves_nothing_once_the_request_may_have_left() {
    let accepted = [
        reply("first", done("replacement")),
        read_both("first", "replacement"),
    ];
    for shows in contrary() {
        // It has left, and the answer is still to come.
        let mut app = offered();
        let request = asked(&mut app);
        assert_eq!(app.is_shown_by(chat(), &[("first", shows.clone())]), []);
        assert!(app.outbox.is_unsure(&"first".as_id()));
        assert_eq!(app.answers(&request, DESKTOP_REPLY), accepted, "{shows:?}");

        // Its answer is lost, before or after the news.
        for is_lost_first in [false, true] {
            let mut app = offered();
            let request = asked(&mut app);
            if is_lost_first {
                app.loses_the_answer(&request);
            }
            assert_eq!(app.is_shown_by(chat(), &[("first", shows.clone())]), []);
            if !is_lost_first {
                app.loses_the_answer(&request);
            }
            let repeat = sent(&app.waits(5 * SECOND));
            assert_eq!(repeat.params, request.params);
            assert!(app.outbox.may_dispatch_retry(&repeat, app.now));
            assert_eq!(app.answers(&repeat, DESKTOP_REPLY), accepted, "{shows:?}");
        }

        // The app ends before the answer.
        let mut app = offered();
        let request = asked(&mut app);
        app.starts_again(SECOND);
        back_at_the_chat(&mut app);
        assert_eq!(app.is_shown_by(chat(), &[("first", shows)]), []);
        let readback = sent(&app.does(offer(Some(selected()))));
        assert_eq!(readback.params, request.params);
    }
}

#[test]
fn only_news_of_the_same_chat_ends_a_retry_and_the_same_refusal_does_not() {
    let mut app = offered();
    let queued = asked(&mut app);
    for shows in contrary() {
        assert_eq!(app.is_shown_by(laptop(), &[("first", shows)]), []);
    }
    let newer_date = Unsent {
        account_reset_at_ms: Some(app.now.real + DAY),
        ..quota()
    };
    shown(&mut app, "first", newer_date);
    assert!(app.outbox.may_dispatch_retry(&queued, app.now));
}

#[test]
fn setting_the_clock_neither_repeats_nor_ends_it() {
    for by in [-3 * DAY, 3 * DAY] {
        let mut app = offered();
        let request = asked(&mut app);
        app.now.real += by;
        assert_eq!(app.does(Event::Opened), []);
        assert!(app.outbox.may_dispatch_retry(&request, app.now));
        app.loses_the_answer(&request);
        assert_eq!(sent(&app.waits(5 * SECOND)).params, request.params);
        app.starts_again(-by);
        is_hidden(&app);
        back_at_the_chat(&mut app);
        let readback = sent(&app.does(offer(Some(selected()))));
        assert_eq!(readback.params, request.params);
    }
}

#[test]
fn words_from_another_store_under_the_reserved_id_are_not_lost() {
    let mut app = offered();
    let first = write(&app.handles(again()));
    let brought = Brought {
        id: "first".as_id(),
        first_id: None,
        to: to_mila(),
        text: "only here".into(),
        files: Vec::new(),
        written: app.now.real,
        was: Was::Stopped {
            why: chat_outbox::Why::TooLong,
            code: None,
            again: SendAgain::SameId,
            left: None,
            since: app.now.real,
        },
    };
    let taken_in = write(&app.handles(Event::TakeIn(brought.clone())));
    // The app finds what it has for the message, such as its files, by the id under which it has brought it.
    assert!(
        matches!(&taken_in.changes[..], [Change::TakeIn { id, brought, .. }]
        if *id == "first-p1".as_id() && *brought == "first".as_id())
    );
    let actions = persist(&mut app, taken_in);
    let [Action::Reply { answer, .. }, Action::Changed(_)] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(*answer, done("first-p1"));
    assert_eq!(app.message("first-p1").text.as_ref(), "only here");
    let again = replied("first", Command::TakeIn, done("first-p1"));
    assert_eq!(app.does(Event::TakeIn(brought)), [again]);
    let second = write(&persist(&mut app, first));
    let request = sent(&persist(&mut app, second));
    assert_eq!(params(&request), only_ids("first", "replacement"));
}

/// Answers get lost, the app ends, the storage fails and offers come and go. The computer takes the message once at most,
/// under the one new id, and this device never asks for anything else.
#[test]
fn whatever_happens_the_computer_takes_it_once_at_most() {
    cases("whatever_happens_the_computer_takes", 3_000, |seed| {
        let mut random = Random::new(seed);
        let mut app = offered();
        let is_incomplete = random.once_in(3);
        let (mut taken, mut answers) = (0, Vec::new());
        let mut open = app.does(again());
        for step in 0..150 {
            let is_calm = step > 80;
            app.disk_fails = !is_calm && random.once_in(5);
            if step == 81 {
                open.extend(app.does(offer(Some(selected()))));
            }
            for action in std::mem::take(&mut open) {
                match action {
                    Action::Reply { id, answer, .. } => {
                        assert_eq!(id, "first".as_id());
                        answers.push(answer);
                    }
                    Action::ReadRetry { .. } => {}
                    Action::Send(request) => {
                        assert_eq!(request.operation, RETRY_UNSENT);
                        assert_eq!(params(&request), only_ids("first", "replacement"));
                        let runs = is_calm || !random.once_in(3);
                        let outcome = if !runs {
                            Outcome::DidNotRun(NotRun::NotReady)
                        } else if is_incomplete {
                            wire_refusal(INCOMPLETE)
                        } else {
                            let duplicate = taken > 0;
                            taken = 1;
                            let body = json!({"ok": true, "clientMessageId": "replacement",
                                "duplicate": duplicate, "held": !duplicate});
                            Outcome::Answered(body.to_string())
                        };
                        let is_lost = !is_calm && random.once_in(3);
                        let outcome = if is_lost { Outcome::Unknown } else { outcome };
                        open.extend(app.does(Event::Ended(request.number, outcome)));
                    }
                    other => panic!("{other:?}"),
                }
            }
            is_hidden(&app);
            match random.below(if is_calm { 1 } else { 4 }) {
                0 => open.extend(app.waits(MINUTE)),
                1 => {
                    open = app.starts_again(SECOND);
                    open.extend(app.mila(Place::At(chat())));
                    open.extend(app.is_here("studio"));
                    open.extend(app.does(offer(Some(selected()))));
                }
                2 => open.extend(app.does(offer(None))),
                _ => open.extend(app.does(offer(Some(selected())))),
            }
        }
        let is_accepted = answers.contains(&done("replacement"));
        assert!(!is_accepted || taken == 1, "{answers:?}");
        let fits = |answer: &Answer| match answer {
            Answer::Done(_) => taken == 1,
            Answer::RetryIncomplete => is_incomplete,
            // Nothing can have been taken when the person hears that nothing has happened.
            Answer::NotStored | Answer::NotNow => taken == 0,
            _ => false,
        };
        assert!(
            answers.len() <= 1 && answers.iter().all(fits),
            "{answers:?}"
        );
        let is_pending = app.outbox.is_unsure(&"first".as_id());
        assert!(is_pending || open.is_empty(), "{open:?}");
        if taken == 1 {
            assert!(!is_pending, "it goes on until it has the receipt");
            is_only_remembered(&app);
        } else {
            assert!(is_pending || app.disk.is_empty());
        }
    });
}
