//! The rules that look at more than one entry, on made-up content.

use super::*;

fn stood_in(id: &str, at: u32, text: &str) -> Entry {
    let mut said = reply(id, at, text);
    let models = json!({"requested": "a/first", "answered": "b/second"});
    let step = json!({"modelFallback": models});
    said.content.insert("step".into(), step);
    said
}

fn keys(bench: &Bench) -> Vec<String> {
    let parts = bench.making.parts().iter();
    parts.map(|part| part.key.to_string()).collect()
}

#[test]
fn that_another_model_answered_stands_once_under_the_last_words_of_a_step() {
    let mut bench = Bench::of(vec![person("p", 1, "Why?"), stood_in("m#0", 2, "So.")]);
    assert_eq!(
        keys(&bench),
        ["p:person", "m#0:passage", "m#0:passage:fallback"]
    );

    let looks = call("m#1", 3, "read", json!({"filePath": "/a.rs"}));
    bench.notice(vec![looks, stood_in("m#2", 4, "And so.")]);
    let after = [
        "p:person",
        "m#0:passage",
        "m#1:call",
        "m#2:passage",
        "m#2:passage:fallback",
    ];
    assert_eq!(keys(&bench), after);
    let Item::Line(line) = bench.item("m#2:passage:fallback") else {
        panic!("the note is a line");
    };
    assert_eq!(line.tone, LineTone::Model);
    assert!(line.text.contains("b/second"), "{}", line.text);

    // Another stored message has a note of its own.
    bench.notice(vec![stood_in("n#0", 5, "More.")]);
    let after = [
        "m#2:passage:fallback",
        "n#0:passage",
        "n#0:passage:fallback",
    ];
    assert_eq!(keys(&bench)[4..], after);

    // The last words are taken back, and the note stands under the first.
    bench.takes_back("m#2");
    let after = [
        "p:person",
        "m#0:passage",
        "m#0:passage:fallback",
        "m#1:call",
    ];
    assert_eq!(keys(&bench)[..4], after);
}

/// The person sent it while the runner was away, and then let the Fonso sleep.
/// Its hold ends later and later, so no time is told.
#[test]
fn a_message_for_a_fonso_that_was_put_to_sleep_waits_until_it_wakes() {
    let mut sleeps = waiting("w", "And this");
    let held = json!({"held": {"sinceMs": NOON, "untilMs": NOON + 600_000},
        "awaits": {"party": "person", "reason": "agent_asleep", "sinceMs": NOON}});
    let Value::Object(held) = held else {
        unreachable!()
    };
    sleeps.content.extend(held);
    let bench = Bench::of(vec![person("p", 1, "Hello"), sleeps]);
    let Item::User(user) = bench.item("w:person") else {
        panic!("the person's words");
    };
    let sending = user.sending.expect("it waits");
    assert_eq!(sending.text, "This waits until Alma wakes up.");
}

/// How the one message of a recorded chat stands.
fn recorded_sending(recorded: &str) -> items::Sending {
    let recorded: serde_json::Value = serde_json::from_str(recorded).unwrap();
    let bench = Bench::of(serde_json::from_value(recorded["entries"].clone()).unwrap());
    match bench.item("c-1:person") {
        Item::User(user) => user.sending.expect("it wasn't delivered"),
        item => panic!("{item:?}"),
    }
}

#[test]
fn a_queued_message_can_wait_for_an_account_even_with_no_turn_ahead_of_it() {
    let limit = fixture!("chat-list-account-wait-v1/limit.json");
    let sign_in = fixture!("chat-list-account-wait-v1/sign-in.json");
    let delivered = fixture!("chat-list-account-wait-v1/delivered.json");
    // Independent snapshots: all have the same revision. The runner's test
    // clock starts at 1,000,000 ms, not at the recording's creation time.
    for (recorded, now, expected) in [
        (
            limit,
            1_000_000,
            Some("Waiting for the Fonso’s account. Trying again at 00:33."),
        ),
        (limit, 2_000_000, Some("Waiting for the Fonso’s account.")),
        (
            sign_in,
            1_000_000,
            Some("Waiting for you to sign in to “person@example.invalid”."),
        ),
        (delivered, 1_000_000, None),
    ] {
        let answer: Answer = serde_json::from_str(recorded).unwrap();
        let mut bench = Bench::new();
        bench.setting.now = now;
        assert_eq!(bench.held.opened(&answer), Taken::Done);
        bench.draw();
        let Item::User(user) = bench.item("c-1:person") else {
            panic!("the queued message must keep its row")
        };
        assert_eq!(user.text, "And the hour before that?");
        assert_eq!(user.sending.as_ref().map(|s| s.text.as_str()), expected);
        assert_eq!(
            bench
                .things()
                .iter()
                .filter(|thing| matches!(thing, Thing::Item(item)
            if matches!(item.as_ref(), Item::User(u) if u.text == user.text)))
                .count(),
            1
        );
    }
}

#[test]
fn recorded_refusals_of_queued_messages_do_not_confuse_a_program_with_a_model() {
    for (recorded, reason, choose) in [
        (
            shared_fixture("chat-list-spending-placement-v1/queued.json").as_str(),
            "The spending check was for a different key or cost. Send it again to check the current cost.",
            false,
        ),
        (
            fixture!("chat-list-queued-refusals-v1-pretag/provider-not-signed-in.json"),
            "No key or sign-in is left for this Fonso’s model.",
            true,
        ),
        (
            fixture!("chat-list-queued-refusals-v1-pretag/model-unknown.json"),
            "This Fonso’s model isn’t available any more.",
            true,
        ),
        (
            fixture!("chat-list-queued-refusals-v1-pretag/off.json"),
            "The program for this chat was switched off.",
            false,
        ),
    ] {
        let bench = Bench::of(vec![serde_json::from_str(recorded).unwrap()]);
        let Item::User(user) = bench.item("q1:person") else {
            panic!("the refused message")
        };
        let sending = user.sending.unwrap();
        assert_eq!(sending.reason.as_deref(), Some(reason));
        assert_eq!(
            sending
                .actions
                .iter()
                .any(|a| a.does == Some(items::Does::ChooseModel)),
            choose
        );
    }
}

#[test]
fn a_local_acceptance_time_is_not_proof_of_runner_acceptance() {
    let before: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/refused-files-012/before.json"
    )))
    .unwrap();
    assert_eq!(before["refusal"]["code"], "retry_stale");
    let mut entry = in_state(waiting("first", ""), State::Refused);
    entry.content = before["entries"][0]["content"].as_object().unwrap().clone();
    assert!(entry.content["acceptedAtMs"].is_number());
    assert!(!crate::list::thing::can_retry_refusal(&entry, true));
}

#[test]
fn the_retry_offer_is_for_a_complete_entry_even_without_a_caption() {
    let mut photo = in_state(waiting("photo", ""), State::Refused);
    photo.content.insert("state".into(), json!("unsent"));
    photo
        .content
        .insert("reason".into(), json!("runner_refused"));
    photo.content.insert(
        "parts".into(),
        json!([{
            "type":"file", "filename":"image.jpg", "mime":"image/jpeg", "sha256":"af".repeat(32)
        }]),
    );
    let mut bench = Bench::of(vec![photo.clone()]);
    let retry = |bench: &Bench| {
        let Item::User(user) = bench.item("photo:person") else {
            panic!("missing photo")
        };
        user.sending
            .unwrap()
            .actions
            .iter()
            .any(|a| a.does == Some(items::Does::TryAgain))
    };
    assert!(!retry(&bench));
    bench.setting.retries_unsent = true;
    bench.draw();
    assert!(retry(&bench));
    photo.content.insert("length".into(), json!(124));
    bench.notice(vec![photo.clone()]);
    assert!(!retry(&bench));
    photo.content.remove("length");
    photo.content.insert("state".into(), json!("unknown"));
    bench.notice(vec![photo]);
    assert!(!retry(&bench));
}

#[test]
fn a_recorded_photo_and_a_caption_need_the_complete_retry_offer() {
    let rows: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/refused-files-012/refused.json"
    )))
    .unwrap();
    let entries = rows["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    for row in entries {
        let id = row["id"].as_str().unwrap();
        let mut entry = in_state(waiting(id, ""), State::Refused);
        entry.content = row["content"].as_object().unwrap().clone();
        entry.simple = true;
        assert_eq!(row["state"], "refused");
        for view in [View::Full, View::Simple] {
            let mut bench = Bench::of(vec![entry.clone()]);
            bench.view = view;
            for enabled in [false, true] {
                bench.setting.retries_unsent = enabled;
                bench.draw();
                let Item::User(user) = bench.item(&format!("{id}:person")) else {
                    panic!("missing refusal")
                };
                assert_eq!(user.files.len(), usize::from(id == "photo"));
                let actions = user.sending.unwrap().actions;
                assert_eq!(
                    actions
                        .iter()
                        .any(|a| a.does == Some(items::Does::TryAgain)),
                    enabled
                );
            }
        }
    }
}

#[test]
fn a_refused_row_needs_an_explicit_unsent_state_inside_its_content() {
    let mut entry = in_state(waiting("q1", "Please check."), State::Refused);
    entry.content = json!({
        "text": "Please check.",
        "parts": [{"type": "text", "text": "Please check."}],
        "reason": "error",
        "runnerCode": "account_limit_exhausted"
    })
    .as_object()
    .unwrap()
    .clone();
    entry.simple = true;
    for (state, expected) in [
        (None, false),
        (Some("unsent"), true),
        (Some("unknown"), false),
    ] {
        if let Some(state) = state {
            entry.content.insert("state".into(), json!(state));
        }
        assert_eq!(
            crate::list::thing::can_retry_refusal(&entry, true),
            expected
        );
        for view in [View::Full, View::Simple] {
            let mut bench = Bench::of(vec![entry.clone()]);
            bench.view = view;
            bench.setting.takes_back = true;
            bench.setting.retries_unsent = true;
            bench.draw();
            let Item::User(user) = bench.item("q1:person") else {
                panic!("missing refusal")
            };
            let actions = user.sending.unwrap().actions;
            assert_eq!(
                actions
                    .iter()
                    .any(|a| a.does == Some(items::Does::TryAgain)),
                expected
            );
        }
    }
}

#[test]
fn another_devices_quota_refusal_follows_the_live_retry_offer() {
    for view in [View::Full, View::Simple] {
        let mut entry = in_state(waiting("q1", "Please check."), State::Refused);
        entry.content.insert("state".into(), json!("unsent"));
        entry.simple = true;
        entry
            .content
            .insert("runnerCode".into(), json!("account_limit_exhausted"));
        let mut bench = Bench::of(vec![entry.clone()]);
        bench.view = view;
        let offers = |bench: &Bench, action| {
            let Item::User(user) = bench.item("q1:person") else {
                panic!("missing refusal")
            };
            user.sending
                .unwrap()
                .actions
                .iter()
                .any(|a| a.does == Some(action))
        };
        for enabled in [false, true, false] {
            bench.setting.retries_unsent = enabled;
            bench.draw();
            assert_eq!(offers(&bench, items::Does::TryAgain), enabled);
            assert!(offers(&bench, items::Does::Edit));
            assert!(offers(&bench, items::Does::Delete));
        }
        let mut uncertain = entry.clone();
        uncertain
            .content
            .insert("runnerCode".into(), json!("account_selection_refused"));
        uncertain.content.insert("reason".into(), json!("error"));
        bench.notice(vec![uncertain]);
        assert!(!offers(&bench, items::Does::TryAgain));
        entry.content.insert("endedAtMs".into(), json!({}));
        bench.notice(vec![entry.clone()]);
        assert!(!offers(&bench, items::Does::TryAgain));
        entry.content.remove("runnerCode");
        entry
            .content
            .insert("reason".into(), json!("runner_unavailable"));
        bench.notice(vec![entry.clone()]);
        assert!(!offers(&bench, items::Does::TryAgain));
        bench.setting.retries_unsent = true;
        bench.draw();
        assert!(offers(&bench, items::Does::TryAgain));
        for reason in [
            "host_refused",
            "unknown",
            "send_id_reuse",
            "outcome_unknown",
            "replaced_send_unproven",
            "session_not_backed_up",
            "",
        ] {
            let mut denied = entry.clone();
            denied.content.insert("reason".into(), json!(reason));
            bench.notice(vec![denied]);
            assert!(!offers(&bench, items::Does::TryAgain), "{reason}");
        }
        entry.content.insert(
            "parts".into(),
            json!([{"type":"file","name":"invoice.pdf"}]),
        );
        bench.notice(vec![entry]);
        assert!(!offers(&bench, items::Does::TryAgain));
    }
}

#[test]
fn a_refused_send_shows_only_its_proved_pool_reset_and_keeps_its_actions() {
    let mut entry = in_state(waiting("q1", "Please check."), State::Refused);
    entry.content.extend(
        serde_json::from_value::<serde_json::Map<String, Value>>(json!({
            "runnerCode": "account_limit_exhausted", "reason": "routing_refused",
            "endedAtMs": 0, "retryAfterMs": 600_000,
        }))
        .unwrap(),
    );
    let mut bench = Bench::of(vec![entry.clone()]);
    bench.setting.now = 0;
    let read = |bench: &mut Bench, entry: &Entry| {
        bench.notice(vec![entry.clone()]);
        let Item::User(user) = bench.item("q1:person") else {
            panic!("the refusal lost its row")
        };
        user.sending.unwrap()
    };
    let plain = read(&mut bench, &entry);
    assert_eq!(
        plain.reason.as_deref(),
        Some("This Fonso’s model accounts were at their limit when its turn came.")
    );
    entry.content.insert(
        "poolReset".into(),
        json!({"accounts": 2, "resetsAtMs": 180_000, "limitWindow": "seven_day"}),
    );
    let timed = read(&mut bench, &entry);
    assert_eq!(
        timed.reason.as_deref(),
        Some(
            "This Fonso’s model accounts were at their limit when its turn came. Next account reset in 3 min."
        )
    );
    assert_eq!(timed.actions, plain.actions);
    for snapshot in [Value::Null, json!({"accounts": 2}), json!({"accounts": 1})] {
        entry.content.insert("poolReset".into(), snapshot);
        assert_eq!(read(&mut bench, &entry), plain);
    }
    entry.content.remove("poolReset");
    assert_eq!(read(&mut bench, &entry), plain);
}

#[test]
fn a_recorded_message_waits_for_a_sleeping_fonso_without_a_time() {
    for asleep in [
        fixture!("chat-list-asleep-v1-pretag/asleep.json"),
        fixture!("chat-list-asleep-v1-pretag/an-hour-later.json"),
    ] {
        let sending = recorded_sending(asleep);
        assert_eq!(sending.text, "This waits until Alma wakes up.");
        assert_eq!(sending.reason, None);
    }
    let awake = recorded_sending(fixture!("chat-list-asleep-v1-pretag/awake.json"));
    assert_eq!(awake.text, "Queued: sends when Alma finishes this turn");
}

/// Chat Views holds it for something that can take hours. The row says so on every
/// device, looks as it does for an app that still holds its message itself, and
/// offers nothing that a waiting message doesn't offer otherwise.
#[test]
fn a_recorded_message_held_without_an_end_says_what_it_waits_for() {
    let backup = &shared_fixture("chat-list-holds-v1-pretag/from-the-backup.json");
    let told: serde_json::Value = serde_json::from_str(backup).unwrap();
    let folder = &told["entries"][0]["content"]["awaits"]["path"];
    let its_folder = format!(
        "This chat comes back once its folder is chosen on this computer. It was {}.",
        folder.as_str().unwrap()
    );
    for (recorded, line, reason) in [
        (
            backup.as_str(),
            "Waiting for this chat to come back",
            &*its_folder,
        ),
        (
            &shared_fixture("chat-list-holds-v1-pretag/paused-for-a-sign-in.json"),
            "Waiting for the reply before it",
            "This Fonso\u{2019}s last reply is paused until its sign-in or key works again.",
        ),
        (
            &shared_fixture("chat-list-holds-v1-pretag/paused-at-a-limit.json"),
            "Waiting for the reply before it",
            "This Fonso\u{2019}s last reply is paused until a model account has room.",
        ),
        (
            &shared_fixture("chat-list-holds-v1-pretag/locked-vault.json"),
            "Waiting for the Credential Vault",
            "It\u{2019}s locked or still starting on the Fonso\u{2019}s computer. Your message goes \
             out by itself once it opens.",
        ),
    ] {
        let sending = recorded_sending(recorded);
        assert_eq!(sending.text, line);
        assert_eq!(sending.reason.as_deref(), Some(reason));
        assert_eq!(sending.kind, items::SendingKind::TemporaryRefusal);
        assert!(sending.actions.is_empty() && sending.press.is_none());
    }
    // A cause that is newer than this app says nothing about the wait.
    let recorded = shared_fixture("chat-list-holds-v1-pretag/paused-at-a-limit.json");
    let sending = recorded_sending(&recorded.replace("account_limit", "brand_new"));
    assert_eq!(sending.text, "Sending\u{2026}");
    assert_eq!(sending.reason, None);
    assert_eq!(sending.kind, items::SendingKind::Floating);
}

fn shared_fixture(name: &str) -> String {
    let path = crate::test_support::fixtures().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn a_recorded_message_that_was_kept_too_long_says_what_kept_it() {
    for (recorded, reason) in [
        (
            fixture!("chat-list-kept-ends-v2/nobody-there.json"),
            "This Fonso was restarting and didn\u{2019}t come back in time.",
        ),
        (
            fixture!("chat-list-kept-ends-v2/moving.json"),
            "This Fonso was still moving or changing its program.",
        ),
        (
            fixture!("chat-list-kept-ends-v2/folder-gone.json"),
            "This chat works in /home/mara/meadow, and that folder isn\u{2019}t there any more. Put it back, then send again.",
        ),
    ] {
        let sending = recorded_sending(recorded);
        assert_eq!(sending.text, "Couldn\u{2019}t be sent");
        assert_eq!(sending.reason.as_deref(), Some(reason));
    }
}

#[test]
fn a_waiting_message_stands_last_and_gets_its_place_once() {
    let mut bench = Bench::of(vec![person("p", 1, "Hello"), waiting("w", "And this")]);
    bench.notice(vec![reply("r", 2, "Hello!")]);
    assert_eq!(keys(&bench), ["p:person", "r:passage", "w:person"]);
    let Item::User(user) = bench.item("w:person") else {
        panic!("the person's words");
    };
    let sending = user.sending.expect("it waits");
    assert_eq!(sending.text, "Queued: sends when Alma finishes this turn");

    bench.notice(vec![person("w", 3, "And this"), reply("s", 4, "Yes.")]);
    let after = ["p:person", "r:passage", "w:person", "s:passage"];
    assert_eq!(keys(&bench), after);
    assert!(matches!(bench.item("w:person"), Item::User(user) if user.sending.is_none()));
}

/// A second attempt at a reply has other things under the same ids.
#[test]
fn another_kind_under_an_id_is_another_row() {
    let mut bench = Bench::of(vec![person("p", 1, "Go"), reply("m#0", 2, "First.")]);
    bench.notice(vec![call("m#0", 2, "read", json!({"filePath": "/a"}))]);
    assert_eq!(keys(&bench), ["p:person", "m#0:call"]);
}

/// What a run was told, or a step that only closed its turn.
fn quiet(at: u32) -> Entry {
    let id = format!("q{at}");
    match at % 4 {
        1 => entry(&id, Kind::Instructions, at, json!({"text": "Be brief."})),
        _ => entry(
            &id,
            Kind::Closing,
            at,
            json!({"step": {"completedAtMs": NOON}}),
        ),
    }
}

/// No row, no gap, and no fold that ends at it: at every level the rows are
/// those of the chat without it, wherever it stands and whenever it comes.
#[test]
fn what_a_chat_draws_nothing_for_changes_no_row() {
    let read = |id: &str, at| call(id, at, "read", json!({"filePath": "/a.rs"}));
    let chat = || {
        vec![
            person("p", 2, "Look"),
            entry("t", Kind::Thinking, 4, json!({"text": "Hm."})),
            read("a", 6),
            read("b", 8),
            entry("c", Kind::Passage, 10, json!({"text": "Between calls."})),
            read("d", 12),
            say("s", 14, "Here.", Some(("p", "Look"))),
            read("e", 16),
            stood_in("m#0", 18, "Done."),
            person("o", 20, "Thanks"),
        ]
    };
    let without = Bench::of(chat());
    assert!(
        !parts(&without.making).is_empty(),
        "the original chat was drawn"
    );
    let quiet = || (1..=21).step_by(2).map(quiet);
    // All at once, and into a chat that is already drawn, from either end.
    let whole = Bench::of(chat().into_iter().chain(quiet()).collect());
    let mut down = Bench::of(chat());
    for one in quiet() {
        assert_eq!(down.notice(vec![one]).parts(), 0);
    }
    let mut up = Bench::of(chat());
    for one in quiet().collect::<Vec<_>>().into_iter().rev() {
        assert_eq!(up.notice(vec![one]).parts(), 0);
    }
    for bench in [&whole, &down, &up] {
        same("parts", &parts(&bench.making), &parts(&without.making));
        for (at, level) in Level::ALL.into_iter().enumerate() {
            same(
                &level.name(crate::Language::English),
                &bench.lists[at],
                &without.lists[at],
            );
        }
    }
    // A step is attempted again, and this time it only closes its turn.
    down.notice(vec![entry("e", Kind::Closing, 16, json!({}))]);
    let fewer = chat().into_iter().filter(|entry| entry.id != "e");
    let fewer = Bench::of(fewer.collect());
    same("parts", &parts(&down.making), &parts(&fewer.making));
}

/// Which cards of an ask stand in full, by their entry.
fn cards(bench: &Bench) -> Vec<(String, bool)> {
    let things = bench.things().into_iter();
    let cards = things.filter_map(|thing| match thing {
        Thing::Item(item) => match &*item {
            Item::Ask(card) => Some((card.id.clone(), !card.stub)),
            _ => None,
        },
        Thing::Entry(_) => None,
    });
    cards.collect()
}

#[test]
fn an_asks_card_stands_in_full_once_where_the_newest_of_it_happened() {
    let asks = || call("c", 1, "ask", json!({"question": "Ship it?"}));
    let more = json!({"action": "append", "id": "ask_1", "text": "It is green."});
    let mut bench = Bench::of(vec![asks(), call("d", 2, "ask", more)]);
    let earlier = |bench: &Bench| match bench.item("d:call") {
        Item::AskReply(added) => added.earlier.map(|(_, opens)| opens.ask),
        item => panic!("{item:?}"),
    };
    assert_eq!(cards(&bench), [("c:call".into(), true)]);
    assert_eq!(earlier(&bench), None, "the ask of the call isn't known yet");

    bench.app.asks.insert("ask_1".into(), Standing::Open);
    let filed = json!({"action": "create", "askId": "ask_1"});
    bench.notice(vec![with_record(asks(), filed)]);
    assert_eq!(
        cards(&bench),
        [("c:call".into(), true)],
        "adding to it moves no card"
    );
    assert_eq!(earlier(&bench).as_deref(), Some("ask_1"));

    bench.notice(vec![answered("a", 3, "ask_1", "Yes")]);
    let after = [("c:call".into(), false), ("a:askAnswer".into(), true)];
    assert_eq!(cards(&bench), after);
    let Item::Ask(asked) = bench.item("c:call") else {
        panic!("a card");
    };
    assert_eq!((asked.open, asked.answers.len()), (Some(false), 0));

    // A later answer takes the full card, and gives it back.
    bench.notice(vec![answered("b", 4, "ask_1", "And no")]);
    let full: Vec<bool> = cards(&bench).into_iter().map(|(_, full)| full).collect();
    assert_eq!(full, [false, false, true]);
    bench.takes_back("b");
    assert_eq!(cards(&bench), after);
    // Another ask has a card of its own.
    bench.notice(vec![answered("e", 5, "ask_2", "Fine")]);
    assert_eq!(cards(&bench).last(), Some(&("e:askAnswer".into(), true)));
}

/// The message that brings the answers to several questions only counts
/// them. The ask itself has them.
#[test]
fn the_answers_the_ask_itself_has_go_to_the_card_in_full() {
    use crate::ask_calls::{Closing, Ended};
    let asks = json!({"title": "Two things", "questions": [1, 2]});
    let filed = json!({"action": "create", "askId": "ask_1"});
    let asks = with_record(call("c", 1, "ask", asks), filed);
    let mut answer = answered("a", 2, "ask_1", "");
    let refs = &mut answer.content["wake"]["items"][0]["refs"];
    refs["answer"] = json!({"form": {"answered": 2, "total": 2}});
    let mut bench = Bench::of(vec![asks, answer]);
    let said = |bench: &Bench| match bench.item("a:askAnswer") {
        Item::Ask(card) => (card.answers, card.count),
        item => panic!("{item:?}"),
    };
    let counted = vec![(None, "Answered 2 of 2 questions".to_owned())];
    let count = Some("2 questions".to_owned());
    assert_eq!(said(&bench), (counted, count), "as the card above says");
    let ended = Standing::Ended(Ended::Closed {
        closing: Closing::Answered {
            at: NOON,
            delivered: true,
        },
        answer: Some("- One? [one]: Yes (answered)".into()),
        options: Vec::new(),
        form: true,
        recipient: None,
    });
    bench.app.asks.insert("ask_1".into(), ended);
    bench.heard(About::Standing, &["ask_1"]);
    let whole = vec![(Some("One?".to_owned()), "Yes".to_owned())];
    assert_eq!(said(&bench), (whole, Some("2 questions".into())));
}

#[test]
fn a_quote_shows_only_where_it_says_something() {
    let quote = |bench: &Bench, id: &str| match bench.item(&format!("{id}:say")) {
        Item::Said(said) => said.quote,
        item => panic!("{item:?}"),
    };
    let first = say("r", 2, "Yes.", Some(("p", "Is it?")));
    let mut bench = Bench::of(vec![person("p", 1, "Is it? And is that?"), first]);
    assert_eq!(quote(&bench, "r"), None, "the one answer right under it");

    // A second answer to the same message: both say what they answer.
    bench.notice(vec![say("s", 4, "No.", Some(("p", "is that?")))]);
    assert_eq!(quote(&bench, "r").as_deref(), Some("Is it?"));
    assert_eq!(quote(&bench, "s").as_deref(), Some("is that?"));
    bench.takes_back("s");
    assert_eq!(quote(&bench, "r"), None);

    // Other words of the person's come between.
    bench.notice(vec![say("t", 5, "Yes.", Some(("p", "Is it?")))]);
    bench.takes_back("r");
    assert_eq!(quote(&bench, "t"), None);
    bench.notice(vec![person("q", 3, "Hello?")]);
    assert_eq!(quote(&bench, "t").as_deref(), Some("Is it?"));
    bench.takes_back("q");
    assert_eq!(quote(&bench, "t"), None);
}

/// What the row of a call says beside its title.
fn beside(bench: &Bench, id: &str) -> (String, String) {
    let part = bench.making.parts().get(&key(id, Kind::Call));
    match part.map(|part| &part.what) {
        Some(Thing::Entry(entry)) => match &**entry {
            items::Entry::Call(call) => (call.title.clone(), call.subtitle.clone()),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_call_about_a_command_in_the_background_is_named_after_it() {
    let about = |id: &str, at, tool: &str| call(id, at, tool, json!({"taskId": "bash-2f9"}));
    let wait = in_state(about("wait", 3, "bash_watch"), State::Running);
    let mut bench = Bench::of(vec![person("p", 1, "Test it"), wait]);
    let title = "Wait for a background command";
    let says = |name: &str| (title.to_owned(), name.to_owned());
    assert_eq!(
        beside(&bench, "wait"),
        says("bash-2f9"),
        "nobody named it yet"
    );

    // The call that began it comes with an older part of the chat. The row
    // changes where it stands.
    let before = keys(&bench);
    let begun = in_background("begun", 2, "bash-2f9", "Running the eleven tests");
    let touched = bench.notice(vec![begun]);
    assert_eq!(beside(&bench, "wait"), says("Running the eleven tests"));
    assert_eq!(touched.messages, 1, "the wait isn't made again for it");
    let after = keys(&bench);
    assert_eq!([&before[..1], &before[1..]], [&after[..1], &after[2..]]);

    // Every tool that takes the task's id is named so, and stays so after its end.
    let others = [
        "bash_status",
        "bash_kill",
        "bash_write",
        "mcp__aft__bash_watch",
    ];
    for (at, tool) in (4..).zip(others) {
        bench.notice(vec![about(tool, at, tool)]);
        assert_eq!(beside(&bench, tool).1, "Running the eleven tests", "{tool}");
    }
    bench.notice(vec![about("wait", 3, "bash_watch")]);
    assert_eq!(beside(&bench, "wait"), says("Running the eleven tests"));

    // Another command's task keeps its id, and so does one without a name.
    let other = call("other", 9, "bash_watch", json!({"taskId": "bash-7c1"}));
    let unnamed = in_background("unnamed", 8, "bash-7c1", "");
    bench.notice(vec![unnamed, other]);
    assert_eq!(beside(&bench, "other"), says("bash-7c1"));

    // Without the call that began it, the id is all there is.
    bench.takes_back("begun");
    assert_eq!(beside(&bench, "wait"), says("bash-2f9"));

    bench.notice(vec![in_background(
        "begun",
        2,
        "bash-2f9",
        "Running the tests",
    )]);
    assert_eq!(beside(&bench, "wait"), says("Running the tests"));
    bench.setting.names_commands = false;
    bench.set();
    assert_eq!(
        beside(&bench, "wait"),
        says("bash-2f9"),
        "the app doesn't say it yet"
    );
}

/// A reply whose calls all get their input at once, at its end. Nothing may come in above what stands there.
#[test]
fn a_call_without_its_input_waits_below_one_that_does_not_show_yet() {
    let begun = |id: &str, at: u32, tool: &str| {
        let content = json!({"tool": tool, "callId": id});
        in_state(entry(id, Kind::Call, at, content), State::Writing)
    };
    let given = |id: &str, at: u32, tool: &str, input: serde_json::Value| {
        in_state(call(id, at, tool, input), State::Writing)
    };
    let sends = || {
        given(
            "a",
            2,
            "peer_send",
            json!({"agent": "BEN", "message": "Hi"}),
        )
    };
    let posts = || given("b", 3, "room", json!({"action": "post", "text": "Hi"}));
    let runs = || given("c", 4, "bash", json!({"command": "ls"}));

    let mut bench = Bench::of(vec![person("p", 1, "Go."), begun("a", 2, "peer_send")]);
    bench.notice(vec![begun("b", 3, "room")]);
    bench.notice(vec![begun("c", 4, "bash")]);
    assert_eq!(keys(&bench), ["p:person"]);
    // One after the other, in their order.
    bench.notice(vec![sends()]);
    assert_eq!(keys(&bench), ["p:person", "a:call"]);
    bench.notice(vec![posts()]);
    assert_eq!(keys(&bench), ["p:person", "a:call", "b:call", "c:call"]);
    bench.notice(vec![runs()]);
    assert_eq!(keys(&bench), ["p:person", "a:call", "b:call", "c:call"]);

    // All at once.
    let all = || {
        vec![
            begun("a", 2, "peer_send"),
            begun("b", 3, "room"),
            begun("c", 4, "bash"),
        ]
    };
    let mut bench = Bench::of(all());
    assert_eq!(keys(&bench), [""; 0]);
    bench.notice(vec![sends(), posts(), runs()]);
    assert_eq!(keys(&bench), ["a:call", "b:call", "c:call"]);

    // Whoever has its input shows, and so does what stands above the one that waits.
    let bench = Bench::of(vec![
        begun("a", 2, "bash"),
        begun("b", 3, "room"),
        runs(),
        begun("d", 5, "read"),
    ]);
    assert_eq!(keys(&bench), ["a:call", "c:call"]);

    // The one above is taken back, or ends without an input.
    let mut bench = Bench::of(all());
    bench.takes_back("a");
    assert_eq!(keys(&bench), [""; 0], "the room still hides");
    bench.takes_back("b");
    assert_eq!(keys(&bench), ["c:call"]);
    let mut bench = Bench::of(vec![begun("a", 2, "peer_send"), begun("c", 4, "bash")]);
    bench.notice(vec![in_state(begun("a", 2, "peer_send"), State::Failed)]);
    assert_eq!(keys(&bench), ["a:call", "c:call"]);
}
