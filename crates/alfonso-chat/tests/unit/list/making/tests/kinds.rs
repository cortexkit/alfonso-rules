//! What each kind of entry becomes. The content of every entry here is made
//! up, with the names of the recorded ones. Not recorded yet, so made up in
//! their names as well: `replyTo` and `media`, a file of a reply, a refused
//! message, `length`, a call's `start`, and a step that only closed its turn.
//! The records are in the shape in which Chat Views serves them.

use super::recorded::Dice;
use super::*;
use crate::ask_calls::{Closing, Ended, Recipient};
const CANT_SHOW: &str = "This version of Alfonso can’t show this.";
use crate::opens::Opens;
use crate::rows::items::{Delivery, Mark, Sending, SendingKind, Trailing};
use crate::transcript::{LastRun, Naming};

/// The one thing that an entry becomes.
fn alone(entry: Entry) -> Item {
    let bench = Bench::of(vec![entry]);
    match bench.things().as_slice() {
        [Thing::Item(item)] => (**item).clone(),
        other => panic!("{other:?}"),
    }
}

fn line_of(entry: Entry) -> items::Line {
    match alone(entry) {
        Item::Line(line) => line,
        item => panic!("{item:?}"),
    }
}

fn row_of(entry: Entry) -> items::Entry {
    let bench = Bench::of(vec![entry]);
    match bench.things().as_slice() {
        [Thing::Entry(entry)] => (**entry).clone(),
        other => panic!("{other:?}"),
    }
}

/// The one row of an arrival's card, and how it reached the Fonso.
fn arrived(content: Value) -> (items::Arrival, Option<Delivery>) {
    let Item::Arrivals(mut card) = alone(entry("a", Kind::Arrival, 1, content)) else {
        panic!("a card");
    };
    assert_eq!(card.rows.len(), 1);
    (card.rows.remove(0), card.delivery)
}

#[test]
fn mail_notice_uses_only_the_number_and_address_even_among_other_arrivals() {
    let delivery = |count: Value, address: &str| {
        let refs = json!({"family":"other", "title":"Not the subject", "about":{
            "kind":"mail", "address":address, "count":count, "reference":"private-reference"}});
        let mut content = woken("notice", refs, "private instruction");
        content["text"] = json!("private instruction");
        content
    };
    for (count, address, expected) in [
        (
            json!(1),
            "billing@example.com",
            "1 new mail to \u{2066}billing@example.com\u{2069}",
        ),
        (
            json!(3),
            "billing@example.com",
            "3 new mails to \u{2066}billing@example.com\u{2069}",
        ),
        (json!(1), "1", "1 new mail to \u{2066}1\u{2069}"),
        (json!(0), "test", "New mail"),
        (json!(10000), "test", "New mail"),
        (json!(1.5), "test", "New mail"),
        (json!("2"), "test", "New mail"),
        (Value::Null, "test", "New mail"),
        (json!(1), "", "New mail"),
        (json!(1), "a b", "New mail"),
        (json!(1), "a\u{007f}", "New mail"),
        (json!(1), "aé", "New mail"),
        (json!(1), "a\u{202e}b", "New mail"),
    ] {
        let (row, _) = arrived(delivery(count, address));
        assert_eq!(row.from, Party::Mark(Mark::Mail, None));
        assert_eq!(row.text, expected);
        assert!(row.subject.is_none() && row.lead.is_none() && !row.time.is_empty());
        assert!(row.reading.body.is_none() && row.reading.woke.is_none());
        assert!(!format!("{row:?}").contains("private"));
    }
    let mut group = delivery(json!(9999), &"a".repeat(100));
    group["wake"]["items"].as_array_mut().unwrap().push(json!({"kind":"notice", "refs":{"family":"mail_notice", "title":"Other"},"at":NOON,"excerpt":"Visible"}));
    let Item::Arrivals(card) = alone(entry("both", Kind::Arrival, 1, group)) else {
        panic!("a group")
    };
    assert_eq!(card.rows.len(), 2);
    assert!(card.rows[0].text.contains(&"a".repeat(100)));
    assert_eq!(card.rows[1].text, "Visible");
    assert!(card.rows[1].reading.body.is_some());
    assert!(!format!("{card:?}").contains("private"));
    assert_eq!(
        arrived(delivery(json!(1), &"a".repeat(101))).0.text,
        "New mail"
    );
}

/// A run's transcript shows what the model was told before the first message, as it
/// shows what a module asked of it. No other chat does.
#[test]
fn the_instructions_of_a_run_show_in_its_transcript_alone() {
    use crate::rows::items::PromptFrom;

    let told = |content: Value| entry("m1", Kind::Instructions, 1, content);
    let brief = || told(json!({"text": "Be brief."}));
    assert!(Bench::of(vec![brief()]).things().is_empty());
    let in_a_run = |entry: Entry| {
        let mut bench = Bench::of(vec![entry]);
        bench.setting.prompts = true;
        bench.set();
        match bench.things().as_slice() {
            [Thing::Item(item)] => match &**item {
                Item::Prompt(prompt) => prompt.clone(),
                item => panic!("{item:?}"),
            },
            other => panic!("{other:?}"),
        }
    };
    let prompt = in_a_run(brief());
    assert_eq!(prompt.from, PromptFrom::System);
    assert_eq!((&*prompt.excerpt, prompt.more), ("Be brief.", false));
    // The list has the beginning of long ones, so there is more to open.
    assert!(in_a_run(told(json!({"text": "Be brief.", "length": 4000}))).more);
}

#[test]
fn what_this_version_does_not_know_is_a_line_and_never_a_gap() {
    let unknown = [
        entry("a", Kind::Other, 1, json!({"text": "?"})),
        in_state(person("a", 1, "Hello"), State::Other),
        in_state(call("a", 1, "read", json!({})), State::Other),
        entry("a", Kind::Empty, 1, json!({"reason": "eclipse"})),
        // Known kinds without what they are made of.
        entry("a", Kind::Call, 1, json!({})),
        entry("a", Kind::Arrival, 1, json!({"wake": 7})),
        entry("a", Kind::AskAnswer, 1, json!({"wake": {"items": 1}})),
        person("a", 1, ""),
    ];
    for entry in unknown {
        let shown = format!("{entry:?}");
        let line = line_of(entry);
        assert_eq!(
            (line.text.as_str(), line.tone),
            (CANT_SHOW, LineTone::Quiet),
            "{shown}"
        );
    }

    // One that can't be decoded at all still has its place in the chat.
    let body = json!({"log": "log", "asOf": 1, "stretches": [{}], "entries": [
        {"id": "a", "rev": 1, "place": "1", "kind": "person", "content": {"text": "One"}},
        {"id": "b", "rev": 1, "place": "2", "kind": "hologram"},
        {"id": "c", "rev": 1, "place": "3", "kind": 12},
    ]});
    let answer: Answer = serde_json::from_value(body).unwrap();
    let mut bench = Bench::new();
    bench.held.opened(&answer);
    bench.draw();
    assert_eq!(bench.things().len(), 3);
}

/// The library runs inside apps, where a panic ends the app.
#[test]
fn no_content_a_service_can_send_ends_the_app() {
    let kinds = [
        Kind::Person,
        Kind::HandOff,
        Kind::AskAnswer,
        Kind::Arrival,
        Kind::Say,
        Kind::Passage,
        Kind::Thinking,
        Kind::Call,
        Kind::File,
        Kind::Empty,
        Kind::Unreadable,
        Kind::Closing,
        Kind::Instructions,
        Kind::Other,
    ];
    let states = [
        State::Settled,
        State::Waiting,
        State::Refused,
        State::Writing,
        State::Running,
        State::Failed,
        State::Unanswered,
        State::Other,
    ];
    let odd = [
        json!(null),
        json!(-1),
        json!(i64::MIN),
        json!(u64::MAX),
        json!("\u{e9}> \u{2014} : ("),
        json!([[], {}, "a"]),
        json!({"items": [{}], "by": 1}),
        json!([{"type": "file", "byteCount": -1}, {"type": "injected", "host": 1}]),
    ];
    let names = [
        "text",
        "parts",
        "files",
        "step",
        "tool",
        "input",
        "arguments",
        "startedAtMs",
        "finishedAtMs",
        "ask",
        "wake",
        "notice",
        "noticeRecord",
        "sentBy",
        "speaksFor",
        "replyTo",
        "media",
        "richUi",
        "final",
        "reason",
        "held",
        "awaits",
        "length",
        "unanswered",
        "callKey",
        "schemaPin",
        "byteCount",
        "record",
        "start",
    ];
    let mut dice = Dice::new(7);
    for _ in 0..4_000 {
        let tools = ["read", "ask", "peer_send", "bash", ""];
        let action = ["append", "create", ""][dice.below(3)];
        let tool = tools[dice.below(5)];
        let mut content = json!({"tool": tool, "text": "Words", "input": {"action": action}});
        for _ in 0..dice.below(5) {
            let name = names[dice.below(names.len())];
            content[name] = odd[dice.below(odd.len())].clone();
        }
        let kind = kinds[dice.below(kinds.len())];
        let mut entry = entry("a", kind, 1, content);
        entry.state = states[dice.below(states.len())];
        entry.at_ms = [None, Some(i64::MIN), Some(i64::MAX), Some(NOON)][dice.below(4)];
        let made = thing::thing(&entry, None, &setting(), &App::default());
        assert!(made.things.len() < 4);
    }
}

/// A message another app sent, as `fixtures/chat-list-vault-wait-v1` has it.
#[test]
fn a_message_that_waits_for_the_vault_says_so_and_so_does_its_end() {
    let told = fixture!("chat-list-vault-wait-v1/vault-wait.json");
    let told: HashMap<String, Answer> = serde_json::from_str(told).unwrap();
    let stands = |step: &str| {
        let sent = told[step]
            .entries
            .iter()
            .find(|entry| entry.id == "c-first");
        let Item::User(message) = alone(sent.unwrap().clone()) else {
            panic!("{step} is no message");
        };
        let sending = message.sending.unwrap();
        (sending.kind, sending.text, sending.reason)
    };
    let (kind, words, reason) = stands("waiting");
    assert_eq!((kind, reason), (SendingKind::Floating, None));
    assert_eq!(
        words,
        "The Credential Vault on the Fonso\u{2019}s computer can\u{2019}t be reached right now. \
         Your message will start when it\u{2019}s back."
    );
    let (kind, words, reason) = stands("refused");
    assert_eq!(
        (kind, words.as_str()),
        (SendingKind::Failed, "Couldn\u{2019}t be sent")
    );
    assert_eq!(
        reason.as_deref(),
        Some("The Credential Vault on the Fonso\u{2019}s computer couldn\u{2019}t be reached.")
    );
}

/// Messages that installed modules changed before the model got them, as
/// `fixtures/chat-list-changed-by-v1` has them in both views.
#[test]
fn a_message_says_which_modules_changed_it() {
    for told in [
        fixture!("chat-list-changed-by-v1/full.json"),
        fixture!("chat-list-changed-by-v1/simple.json"),
    ] {
        let told: Answer = serde_json::from_str(told).unwrap();
        let mut bench = Bench::new();
        bench.view = told.view;
        assert_eq!(bench.held.opened(&told), Taken::Done);
        bench.draw();
        assert!(
            bench
                .making
                .things()
                .all(|thing| super::model_lines::divider(thing).is_none())
        );
        let mut changed = Vec::new();
        for entry in told.entries {
            if entry.kind == Kind::Person {
                let id = entry.id.clone();
                let Item::User(message) = alone(entry) else {
                    panic!("{id} is no message");
                };
                changed.push((
                    id,
                    crate::words::changed_by(&message.changed_by, crate::Language::English),
                ));
            }
        }
        let says = |id: &str, words: Option<&str>| (id.to_owned(), words.map(str::to_owned));
        assert_eq!(
            changed,
            [
                says("app-one", Some("Changed by hide-phones")),
                says("app-two", Some("Changed by hide-phones and translate")),
                says("app-none", None),
            ]
        );
    }
}

#[test]
fn a_step_without_anything_to_show_says_why() {
    let empty = |step: Value| line_of(entry("a", Kind::Empty, 1, json!({"step": step})));
    let refused = empty(
        json!({"error": {"name": "APIError", "message": "Overloaded",
        "statusCode": 400}}),
    );
    assert_eq!(
        refused.text,
        "The model\u{2019}s provider refused this request (400)."
    );
    assert_eq!(refused.said.unwrap().text, "Overloaded");
    let unsaved = empty(json!({"runnerEntry": {"code": "host_stored_no_reply"}}));
    assert_eq!(unsaved.text, "No reply saved");
    assert_eq!(unsaved.tone, LineTone::Quiet, "nothing failed");
    let nothing = empty(json!({}));
    assert_eq!(
        (nothing.text.as_str(), nothing.tone),
        ("Failed, no reply", LineTone::Failed)
    );
    let unread = line_of(entry("a", Kind::Unreadable, 1, json!({})));
    assert_eq!(unread.text, "This part of the chat can\u{2019}t be read.");
}

#[test]
fn spend_check_in_the_chat_distinguishes_waiting_refused_and_delivered_words() {
    let raw = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../chat-facts/fixtures/spend-check-wait-v1/queued.json"
    ));
    let opened: Answer = serde_json::from_str(raw).unwrap();
    let mut bench = Bench::new();
    let mut waiting = opened
        .entries
        .iter()
        .find(|entry| entry.id == "c-1")
        .unwrap()
        .clone();
    bench.setting.now = 1_797_940_800_000;
    bench.setting.zone = crate::clock::Zone::Utc;
    assert_eq!(bench.held.opened(&opened), Taken::Done);
    bench.draw();
    let things = bench.things();
    let queued = things
        .iter()
        .find_map(|thing| {
            let Thing::Item(item) = thing else {
                return None;
            };
            let Item::User(user) = item.as_ref() else {
                return None;
            };
            user.sending.as_ref()
        })
        .unwrap();
    assert_eq!(queued.kind, SendingKind::Floating);
    assert_eq!(
        queued.text,
        "Waiting: your spending can’t be checked right now. It gives up at 12:01."
    );

    waiting.content.remove("awaits");
    waiting
        .content
        .insert("reason".into(), "spend_check_unavailable".into());
    let mut entry = in_state(waiting.clone(), State::Refused);
    entry.content.insert("state".into(), json!("unsent"));
    let mut list = Bench::of(vec![entry]);
    list.setting.retries_unsent = true;
    list.draw();
    let Item::User(refused) = list.item("c-1:person") else {
        panic!("the refused message should stay visible");
    };
    let refused = refused.sending.unwrap();
    assert_eq!(refused.kind, SendingKind::Failed);
    assert_eq!(
        refused.text,
        "Your spending couldn’t be checked, so this wasn’t sent."
    );
    assert!(
        refused
            .actions
            .iter()
            .any(|action| action.label == "Send again")
    );

    let Item::User(delivered) = alone(in_state(waiting, State::Settled)) else {
        panic!("the delivered message should stay visible");
    };
    assert!(delivered.sending.is_none());
    let run = serde_json::from_value(json!({
        "runId": "r1", "state": "error",
        "error": {"class": "transient", "providerCode": "spend_check_unavailable"},
    }))
    .unwrap();
    let line = crate::rows::ending::run_ending(
        &run,
        bench.setting.now,
        bench.setting.zone,
        "this computer",
        crate::Language::English,
    )
    .unwrap();
    assert_eq!(line.tone, LineTone::Stopped);
    assert_eq!(line.text, "Stopped: your spending couldn’t be checked.");
    assert!(line.actions.is_empty());
}

/// The app makes the line at the chat's end. When it has the name later than the
/// chat, the line that stands there says it from then on.
#[test]
fn a_chat_paused_at_the_limit_of_a_sign_in_names_it_once_the_app_has_the_name() {
    let run: LastRun = serde_json::from_value(json!({
        "runId": "r1", "state": "paused", "reason": "spend_limit",
        "spendLimit": {
            "scope": "sign_in", "id": "apikey:openai:second", "period": "day",
            "limitNanos": 1_000_000_000, "spentNanos": 1_000_000_000, "heldNanos": 0,
            "resetsAtMs": NOON + 60 * 60_000,
        },
    }))
    .unwrap();
    let mut bench = Bench::of(vec![person("p", 1, "Hello")]);
    let mut shows = |name: Option<&str>| {
        let line = crate::rows::ending::run_ending_saved(
            &run,
            bench.setting.now,
            bench.setting.zone,
            "this computer",
            Naming::default(),
            &|id| {
                name.filter(|_| id == "apikey:openai:second")
                    .map(str::to_owned)
            },
            bench.setting.language,
        );
        bench.ending = line.map(|line| Arc::new(Item::Line(line)));
        bench.draw();
        match bench.item("run-ending:r1") {
            Item::Line(line) => {
                assert_eq!(line.tone, LineTone::Waiting);
                line.text
            }
            item => panic!("{item:?}"),
        }
    };
    let rest = " $1.00 counted today. It resumes when there’s room under the limit. \
                The limit resets in 1 h, at 13:00.";
    let unnamed = shows(None);
    assert_eq!(
        unnamed,
        format!("Paused: the Fonso’s sign-in reached its $1.00 daily spending limit.{rest}")
    );
    assert_eq!(
        shows(Some("Second key")),
        format!("Paused: the sign-in “Second key” reached its $1.00 daily spending limit.{rest}")
    );
    assert_eq!(shows(Some("  ")), unnamed);
}

/// The message `c-1` of a recorded chat, as its row shows how it stands.
fn how_c1_stands(recorded: &str) -> Sending {
    let opened: Answer = serde_json::from_str(recorded).unwrap();
    let mut entries = opened.entries.into_iter();
    let Item::User(user) = alone(entries.find(|entry| entry.id == "c-1").unwrap()) else {
        panic!("a message of the person");
    };
    user.sending.expect("it isn't in the chat yet")
}

macro_rules! recorded {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../chat-facts/fixtures/",
            $file
        ))
    };
}

#[test]
fn a_message_that_waited_for_earlier_spending_says_so_and_never_names_a_limit() {
    let waits = how_c1_stands(recorded!("chat-list-spending-unsettled-v1/queued.json"));
    assert_eq!(waits.kind, SendingKind::Floating);
    assert_eq!(
        waits.text,
        "Waiting: earlier spending is still being added up."
    );
    let ended = how_c1_stands(recorded!("chat-list-spending-unsettled-v1/unsent.json"));
    assert_eq!(ended.kind, SendingKind::Failed);
    assert_eq!(
        ended.text,
        "Your spending couldn’t be checked, so this wasn’t sent."
    );
}

#[test]
fn a_message_whose_folder_is_gone_names_the_folder_if_the_computer_did() {
    let named = how_c1_stands(recorded!("chat-list-folder-gone-v2/queued.json"));
    assert_eq!(
        named.reason.unwrap(),
        "This chat works in /example/project-moved, and that folder isn’t there any more. Put it back, then send again."
    );
    let without = how_c1_stands(recorded!("chat-list-folder-gone-v2/without-path.json"));
    assert_eq!(
        without.reason.unwrap(),
        "This chat’s folder isn’t there any more. Put it back, then send again."
    );
}

#[test]
fn a_persons_message_shows_its_quote_its_files_and_how_it_stands() {
    let mut sent = person("p", 1, "> You said\n> this\n\nReally?");
    sent.content.insert(
        "parts".into(),
        json!([
            {"type": "text", "text": "Really?"},
            {"type": "file", "filename": "a.png", "mime": "image/png", "sha256": "d1",
                "width": 640, "height": 480},
            {"type": "file", "mime": "image/png"},
        ]),
    );
    let Item::User(user) = alone(sent) else {
        panic!("the person's bubble");
    };
    assert_eq!(user.quote.as_deref(), Some("You said this"));
    assert_eq!(user.text, "Really?");
    assert_eq!(
        (user.files[0].width, user.files[0].height),
        (Some(640), Some(480))
    );
    let picture = user.files[1].picture.clone();
    assert_eq!(
        picture,
        Some(items::FilePicture::SentPosition("p".into(), 1))
    );

    let stands = |state, reason: &str| {
        let mut sent = in_state(waiting("p", "Hello"), state);
        sent.content.insert("reason".into(), reason.into());
        match alone(sent) {
            Item::User(user) => user.sending.unwrap(),
            item => panic!("{item:?}"),
        }
    };
    let unsure = stands(State::Unknown, "");
    assert_eq!(unsure.text, "May not have arrived");
    let refused = stands(State::Refused, "hold_expired");
    assert_eq!(refused.kind, SendingKind::Failed);
    assert_eq!(
        refused.reason.as_deref(),
        Some("It waited too long to be delivered.")
    );
    let mut full = in_state(waiting("p", "Hello"), State::Refused);
    let code = "account_limit_exhausted";
    full.content.insert("runnerCode".into(), code.into());
    let Item::User(user) = alone(full) else {
        panic!("the person's bubble");
    };
    assert_eq!(
        user.sending.unwrap().reason.as_deref(),
        Some("This Fonso\u{2019}s model accounts were at their limit when its turn came.")
    );
    let mut unchecked = in_state(waiting("p", "Hello"), State::Refused);
    let code = "pre_user_unavailable";
    unchecked.content.insert("runnerCode".into(), code.into());
    let Item::User(user) = alone(unchecked) else {
        panic!("the person's bubble");
    };
    let sending = user.sending.unwrap();
    assert!(
        !sending
            .actions
            .iter()
            .any(|a| a.does == Some(items::Does::TryAgain))
    );
    assert_eq!(
        sending.reason.as_deref(),
        Some("A part of CortexKit couldn\u{2019}t check your message.")
    );
    let mut changed = in_state(waiting("p", "Hello"), State::Refused);
    changed
        .content
        .insert("runnerCode".into(), "account_selection_final".into());
    changed
        .content
        .insert("cause".into(), "spending_placement_changed".into());
    let Item::User(user) = alone(changed) else {
        panic!("the person's bubble")
    };
    let refused = user.sending.unwrap();
    assert_eq!(refused.kind, SendingKind::Failed);
    assert_eq!(
        refused.reason.as_deref(),
        Some(
            "The spending check was for a different key or cost. Send it again to check the current cost."
        )
    );
    // The person didn't allow the cost. The code stands in another member when
    // the message waited in line and never had a turn.
    for member in ["runnerCode", "reason"] {
        let mut declined = in_state(waiting("p", "Hello"), State::Refused);
        let content = &mut declined.content;
        content.insert("state".into(), "unsent".into());
        content.insert(member.into(), "spend_limit_reached".into());
        content.insert("detail".into(), json!({"limit": {"reason": "declined"}}));
        assert!(
            crate::list::thing::can_retry_refusal(&declined, true),
            "a new request has a card of its own"
        );
        let Item::User(user) = alone(declined) else {
            panic!("the person's bubble")
        };
        let sending = user.sending.unwrap();
        assert_eq!(sending.kind, SendingKind::Failed);
        assert_eq!(
            sending.reason.as_deref(),
            Some("You didn\u{2019}t allow what this message costs, so it wasn\u{2019}t sent.")
        );
    }
    // The Fonso's model can't answer any more: another can be chosen here.
    // Even when the entry gives only the code, the choice is available.
    for (code, words) in [
        (
            "provider_not_signed_in",
            "No key or sign-in is left for this Fonso\u{2019}s model.",
        ),
        (
            "model_unknown",
            "This Fonso\u{2019}s model isn\u{2019}t available any more.",
        ),
    ] {
        let mut gone = in_state(waiting("p", "Hello"), State::Refused);
        gone.content.insert("runnerCode".into(), code.into());
        let Item::User(user) = alone(gone) else {
            panic!("the person's bubble");
        };
        let sending = user.sending.unwrap();
        assert_eq!(sending.reason.as_deref(), Some(words));
        let choice = sending
            .actions
            .iter()
            .find(|action| action.does == Some(items::Does::ChooseModel))
            .expect("another model can be chosen");
        assert_eq!(choice.label, "Choose a model\u{2026}");
    }
    // The words stay, whatever the reason.
    let refused = stands(State::Refused, "eclipse");
    assert_eq!(
        (refused.text.as_str(), refused.reason),
        ("Couldn\u{2019}t be sent", None)
    );
}

/// No Fonso has a quick session, so its words don't name one.
#[test]
fn a_refused_message_of_a_quick_session_names_no_fonso() {
    let mut gone = in_state(waiting("p", "Hello"), State::Refused);
    gone.content
        .insert("runnerCode".into(), "provider_not_signed_in".into());
    let mut bench = Bench::of(vec![gone]);
    bench.setting.whose = alfonso_chat_facts::transcript::Whose::Session;
    bench.set();
    let Item::User(user) = bench.item("p:person") else {
        panic!("the person's bubble");
    };
    assert_eq!(
        user.sending.unwrap().reason.as_deref(),
        Some("No key or sign-in is left for this session\u{2019}s model.")
    );
}

/// The entry names the model that is gone. What the model and the chat's computer are
/// called can come later than the entry, and then its row is made again.
#[test]
fn a_message_whose_model_is_gone_names_it_once_the_app_has_the_names() {
    let mut gone = in_state(waiting("p", "Hello"), State::Refused);
    gone.content
        .insert("runnerCode".into(), "model_unknown".into());
    let detail = json!({"provider": "anthropic", "model": "claude-opus-5-6"});
    gone.content.insert("detail".into(), detail);
    let mut bench = Bench::of(vec![gone]);
    let reason = |bench: &Bench| match bench.item("p:person") {
        Item::User(user) => user.sending.unwrap().reason.unwrap(),
        item => panic!("{item:?}"),
    };
    assert_eq!(
        reason(&bench),
        "Claude Opus 5.6 isn\u{2019}t available any more."
    );

    bench.app.computer = Some("Studio".into());
    assert_eq!(bench.ask_again(&[About::Computer]).messages, 1);
    assert_eq!(
        reason(&bench),
        "Claude Opus 5.6 isn\u{2019}t available on Studio any more."
    );

    let held = crate::model_names::ModelName {
        name: "Claude Opus 5.6 (preview)".into(),
        provider: None,
        variant: None,
    };
    let id = "anthropic/claude-opus-5-6".to_owned();
    bench.app.models.insert(id, held);
    assert_eq!(bench.ask_again(&[About::Model]).messages, 1);
    assert_eq!(
        reason(&bench),
        "Claude Opus 5.6 (preview) isn\u{2019}t available on Studio any more."
    );

    // The runner's other end is about the provider.
    let mut gone = in_state(waiting("p", "Hello"), State::Refused);
    gone.content
        .insert("runnerCode".into(), "provider_not_signed_in".into());
    let detail = json!({"provider": "anthropic", "model": "claude-opus-5-6"});
    gone.content.insert("detail".into(), detail);
    bench.notice(vec![gone]);
    assert_eq!(
        reason(&bench),
        "No key or sign-in for Anthropic is left on Studio."
    );
}

#[test]
fn a_waiting_message_only_edits_where_the_original_is_held() {
    use crate::list::thing::Withdrawal;
    use items::Does::{DeleteWaiting, EditWaiting, SendNow};
    let mut bench = Bench::of(Vec::new());
    bench.setting.withdraws_waiting = true;
    bench.notice(vec![waiting("p", "Hello")]);
    let standing = |bench: &Bench| match bench.item("p:person") {
        Item::User(user) => user.sending.unwrap(),
        item => panic!("{item:?}"),
    };
    let buttons = |bench: &Bench| {
        standing(bench)
            .actions
            .iter()
            .filter_map(|a| a.does)
            .collect::<Vec<_>>()
    };
    assert_eq!(buttons(&bench), [DeleteWaiting]);
    let mut local = standing(&bench);
    local.actions = vec![items::Action {
        label: "Send now".into(),
        does: Some(SendNow),
    }];
    bench.app.sent.insert(
        "p".into(),
        SentHere {
            standing: Some(local),
            ..SentHere::default()
        },
    );
    bench.heard(About::Sent, &["p"]);
    assert_eq!(buttons(&bench), [SendNow, EditWaiting, DeleteWaiting]);
    for state in [
        Withdrawal::Asking,
        Withdrawal::Checking,
        Withdrawal::Delivered,
        Withdrawal::Removed,
    ] {
        bench.app.sent.get_mut("p").unwrap().withdrawal = Some(state);
        bench.heard(About::Sent, &["p"]);
        let line = standing(&bench);
        assert!(line.actions.is_empty() && line.press.is_none());
    }
    bench.app.sent.get_mut("p").unwrap().withdrawal = Some(Withdrawal::Unavailable);
    bench.heard(About::Sent, &["p"]);
    assert_eq!(buttons(&bench), [SendNow, EditWaiting, DeleteWaiting]);
}

/// What the app that sent a message says of it stands in the place of the
/// entry's own words, with what the person can do. From another device only a
/// refused one can be sent again or deleted, and one whose deletion failed only
/// deleted: its words may have gone again before that.
#[test]
fn a_message_stands_as_the_app_that_sent_it_says() {
    let sending = |bench: &Bench| match bench.item("p:person") {
        Item::User(user) => user.sending.unwrap(),
        item => panic!("{item:?}"),
    };
    let does = |sending: &items::Sending| {
        let actions = sending.actions.iter().filter_map(|action| action.does);
        actions.collect::<Vec<_>>()
    };
    let mut bench = Bench::of(vec![waiting("p", "Hello")]);
    assert_eq!(does(&sending(&bench)), []);

    let moving = items::Sending {
        kind: SendingKind::Floating,
        text: "Moving into this turn\u{2026}".into(),
        reason: None,
        actions: vec![items::Action {
            label: "Send now".into(),
            does: Some(items::Does::SendNow),
        }],
        press: None,
        tip: None,
    };
    let here = SentHere {
        standing: Some(moving.clone()),
        ..SentHere::default()
    };
    bench.app.sent.insert("p".into(), here);
    let touched = bench.heard(About::Sent, &["p"]);
    assert_eq!(touched.messages, 1);
    assert_eq!(sending(&bench), moving);

    bench.app.sent.clear();
    let mut unsent = in_state(waiting("p", "Hello"), State::Refused);
    unsent.content.insert("state".into(), json!("unsent"));
    unsent
        .content
        .insert("reason".into(), json!("runner_unavailable"));
    bench.setting.retries_unsent = true;
    bench.notice(vec![unsent]);
    let refused = sending(&bench);
    assert_eq!(refused.text, "Couldn\u{2019}t be sent");
    assert_eq!(
        does(&refused),
        [
            items::Does::TryAgain,
            items::Does::Edit,
            items::Does::Delete
        ]
    );

    // Its picture is on the device that sent it. Edited here, only the words
    // would go out, and the picture would be gone with the refused message.
    let mut with_picture = in_state(waiting("p", "Print this"), State::Refused);
    with_picture.content.insert("state".into(), json!("unsent"));
    with_picture
        .content
        .insert("reason".into(), json!("runner_unavailable"));
    let picture =
        json!({"type": "file", "name": "ramp.jpg", "mime": "image/jpeg", "sha256": "a".repeat(64)});
    let words = json!({"type": "text", "text": "Print this"});
    for (parts, expected) in [
        (
            json!([words, picture]),
            vec![items::Does::TryAgain, items::Does::Delete],
        ),
        (
            json!([words]),
            vec![
                items::Does::TryAgain,
                items::Does::Edit,
                items::Does::Delete,
            ],
        ),
        (json!("later"), vec![items::Does::Delete]),
    ] {
        with_picture.content.insert("parts".into(), parts.clone());
        bench.notice(vec![with_picture.clone()]);
        assert_eq!(does(&sending(&bench)), expected, "{parts}");
    }

    // The chat holds only the beginning of a very long one. Sent again or edited
    // like that, the rest of the words would be gone with the refused message.
    let mut long = in_state(waiting("p", "Hello"), State::Refused);
    long.content.insert("length".into(), 200_000.into());
    bench.notice(vec![long]);
    assert_eq!(does(&sending(&bench)), [items::Does::Delete]);

    bench.notice(vec![in_state(waiting("p", "Hello"), State::Refused)]);
    let here = SentHere {
        not_deleted: Some("no connection".into()),
        ..SentHere::default()
    };
    bench.app.sent.insert("p".into(), here);
    bench.heard(About::Sent, &["p"]);
    let refused = sending(&bench);
    assert_eq!(refused.text, "Not deleted: no connection");
    assert_eq!(does(&refused), [items::Does::Delete]);
}

/// The app has the picture that the person sends. While the message waits, its
/// entry knows only the picture's name, and drawn from that the picture would go
/// and come back. Once the Fonso has the message, its entry names the picture.
#[test]
fn a_picture_shows_from_the_press_on_send_until_it_is_stored() {
    let files = |bench: &Bench| match bench.item("p:person") {
        Item::User(user) => user.files,
        item => panic!("{item:?}"),
    };
    let part = |digest: Option<&str>| {
        json!([{"type": "text", "text": "Look"},
            {"type": "file", "filename": "a.png", "mime": "image/png", "sha256": digest}])
    };
    let sent = |state, digest| {
        let mut sent = in_state(waiting("p", "Look"), state);
        sent.content.insert("parts".into(), part(digest));
        sent
    };
    let mut bench = Bench::of(vec![sent(State::Waiting, None)]);
    let named = files(&bench);
    assert_eq!(
        (named[0].name.as_str(), &named[0].picture),
        ("a.png", &None)
    );

    let mine = items::MessageFile {
        picture: Some(items::FilePicture::Held(7)),
        ..named[0].clone()
    };
    let here = SentHere {
        files: vec![mine.clone()],
        ..SentHere::default()
    };
    bench.app.sent.insert("p".into(), here);
    bench.heard(About::Sent, &["p"]);
    assert_eq!(files(&bench), std::slice::from_ref(&mine));
    for state in [State::Refused, State::Unknown] {
        bench.notice(vec![sent(state, None)]);
        assert_eq!(files(&bench), std::slice::from_ref(&mine), "{state:?}");
    }

    let mut read = sent(State::Settled, Some("d1"));
    read.message = Some("m".into());
    bench.notice(vec![read]);
    let stored = Some(items::FilePicture::Stored("d1".into()));
    assert_eq!(files(&bench)[0].picture, stored);
}

#[test]
fn the_name_of_an_entry_is_read_from_its_rows_key() {
    use crate::list::thing::entry_of;
    let kinds = [
        Kind::Person,
        Kind::HandOff,
        Kind::AskAnswer,
        Kind::Arrival,
        Kind::Say,
        Kind::Passage,
        Kind::Thinking,
        Kind::Call,
        Kind::File,
        Kind::Empty,
        Kind::Unreadable,
        Kind::Closing,
        Kind::Instructions,
        Kind::Chat,
        Kind::Other,
    ];
    for kind in kinds {
        assert_eq!(entry_of(&key("m:1#2", kind)), "m:1#2", "{kind:?}");
    }
    assert_eq!(entry_of("run-ending:r1"), "run-ending:r1");
}

#[test]
fn words_are_said_to_the_person_only_when_they_are_final() {
    let said = |content: Value| alone(entry("m#0", Kind::Passage, 1, content));
    let item = said(json!({"text": " Looking.\n"}));
    assert!(matches!(item, Item::Commentary { text, .. } if text == "Looking."));
    let item = said(json!({"text": " Done.\n", "final": true}));
    assert!(matches!(item, Item::Said(said) if said.markdown == "Done." && said.rich.is_none()));

    // The reader of tagged replies draws a callout when the line of its
    // opening tag has ended.
    let rich = json!({"dialect": "d", "catalogDigest": "c"});
    let words = json!({"text": "<callout>\n", "final": true, "richUi": rich});
    let mut writing = entry("m#0", Kind::Passage, 1, words);
    writing.state = State::Writing;
    let Item::Said(said) = alone(writing) else {
        panic!("words to the person");
    };
    assert_eq!(said.markdown, "<callout>\n");
    assert!(matches!(said.rich, Some((_, true))));

    // Words that are being written can begin with the number that Magic Context
    // gave them, as can those of a reply that was stopped.
    for state in [State::Writing, State::Stopped] {
        let words = |text| {
            let words = entry("m#0", Kind::Passage, 1, json!({"text": text}));
            Bench::of(vec![in_state(words, state)])
        };
        for start in ["§", "§574", "§57481§ "] {
            assert!(words(start).things().is_empty(), "{start}");
        }
        let text = match words("§57481§ The entry").item("m#0:passage") {
            Item::Commentary { text, .. } => text,
            Item::Said(said) => said.markdown,
            item => panic!("{item:?}"),
        };
        assert_eq!(text, "The entry");
    }

    // Nothing stands there before the first word.
    let bench = Bench::of(vec![entry("m#0", Kind::Passage, 1, json!({"text": ""}))]);
    assert!(bench.things().is_empty());
}

#[test]
fn a_say_has_its_files_and_change_sets_under_it() {
    let mut said = say("m#1", 1, "Here.", None);
    said.content.insert(
        "media".into(),
        json!([
            {"kind": "image", "artifact": "art_1", "width": 10, "height": 20, "byteCount": 2_000},
            {"kind": "diff", "repo": {"name": "app"}, "commit": "abc", "added": 3},
            {"kind": 5},
            {"kind": "link", "url": "https://example.com"},
        ]),
    );
    let bench = Bench::of(vec![said, person("p", 2, "Thanks")]);
    let keys: Vec<&str> = bench.making.parts().iter().map(|part| &*part.key).collect();
    assert_eq!(
        keys,
        ["m#1:say", "m#1:say:media:1", "m#1:say:media", "p:person"]
    );
    let Item::Media { items, .. } = bench.item("m#1:say:media") else {
        panic!("what is sent");
    };
    let kinds: Vec<&str> = items.iter().map(|sent| &*sent.media.kind).collect();
    assert_eq!(kinds, ["image", "link"]);
    assert_eq!(items[0].note.as_deref(), Some("2 KB"));
    assert_eq!(items[0].message.as_deref(), Some("m"));
}

#[test]
fn a_quote_the_fonso_made_up_never_shows() {
    let to = json!({"messageId": "p", "quote": "I love it", "verified": false});
    let said = entry("m", Kind::Say, 1, json!({"text": "Good.", "replyTo": to}));
    assert!(matches!(alone(said), Item::Said(said) if said.quote.is_none()));
}

#[test]
fn a_file_of_a_reply_stands_by_its_name_and_size() {
    let content = json!({"filename": "chart.png", "mime": "image/png", "byteCount": 512,
        "sha256": "d1"});
    let Item::Media { items, .. } = alone(entry("m#2", Kind::File, 1, content)) else {
        panic!("a file");
    };
    assert_eq!(items[0].media.name.as_deref(), Some("chart.png"));
    assert_eq!(items[0].note.as_deref(), Some("512 B"));
}

#[test]
fn a_call_says_how_it_went() {
    let trailing = |state, more: Value| {
        let mut call = in_state(call("c", 1, "read", json!({"filePath": "/a.rs"})), state);
        if let Value::Object(more) = more {
            call.content.extend(more);
        }
        match row_of(call) {
            items::Entry::Call(call) => call,
            other => panic!("{other:?}"),
        }
    };
    let done = trailing(State::Settled, json!({}));
    assert_eq!((done.took.as_str(), done.failed), ("1.0 s", false));
    assert_eq!(done.trailing, None);
    assert!(done.doing.is_none(), "it runs no more");
    let runs = trailing(State::Running, json!({"finishedAtMs": null}));
    assert_eq!(runs.trailing, Some(Trailing::Running { elapsed: None }));
    assert_eq!(runs.doing.unwrap().words, "Reading a.rs");
    let failed = trailing(State::Failed, json!({}));
    assert!(failed.failed);
    let says = |call: items::Call| match call.trailing {
        Some(Trailing::Text(note)) => note.text,
        other => panic!("{other:?}"),
    };
    assert_eq!(says(failed), "Failed");
    let denied = json!({"unanswered": "denied_by_person"});
    assert_eq!(
        says(trailing(State::Unanswered, denied)),
        "Denied by person"
    );
    assert_eq!(says(trailing(State::Unanswered, json!({}))), "No answer");
    // Stopped by the person: an error stands beside it for the model, and it is
    // no failure here. While it was live its runner may have said it otherwise.
    for why in ["cancelled", "interrupted"] {
        let stopped = json!({"unanswered": why, "isError": true});
        let stopped = trailing(State::Unanswered, stopped);
        assert!(!stopped.failed, "{why}");
        assert_eq!(says(stopped), "Stopped");
    }
}

/// A call that can still become a card is never a row of work first.
#[test]
fn a_call_that_may_become_a_card_waits_for_its_input() {
    for tool in ["ask", "peer_send", "room"] {
        let content = json!({"tool": tool, "callId": "c"});
        let begun = in_state(entry("c", Kind::Call, 1, content.clone()), State::Writing);
        assert!(Bench::of(vec![begun]).things().is_empty(), "{tool}");
        // Without any input to come it is a row after all.
        row_of(in_state(entry("c", Kind::Call, 1, content), State::Failed));
    }
}

#[test]
fn a_message_to_another_fonso_names_whom_it_went_to() {
    let to = |bench: &Bench| match bench.item("c:call") {
        Item::Message(sent) => sent.to.map(|to| match to {
            Party::Alfonso { name, .. } => name,
            to => panic!("{to:?}"),
        }),
        item => panic!("{item:?}"),
    };
    let named = |name: &str| Some(name.to_owned());
    let sends = |input| Bench::of(vec![call("c", 1, "peer_send", input)]);
    assert_eq!(
        to(&sends(json!({"agent": "BEN", "message": "Hi"}))),
        named("BEN")
    );
    assert_eq!(
        to(&sends(json!({"external": "x", "message": "Hi"}))),
        named("Another session")
    );

    // An answer names nobody, and the record of its call does. Until that is
    // there, and until the app knows the name, the card says nobody.
    let opens = |bench: &Bench| match bench.item("c:call") {
        Item::Message(sent) => sent.reading.opens.clone(),
        item => panic!("{item:?}"),
    };
    let reply = json!({"reply_to_pmid": "pm_1", "message": "Hi"});
    let mut answers = sends(reply.clone());
    assert_eq!((to(&answers), opens(&answers)), (None, Opens::Words));
    let record = json!({"durationMs": 281, "messageId": "pm_2", "outcome": "success",
        "state": "sent", "toAgent": "agt_1"});
    let sent = with_record(call("c", 1, "peer_send", reply.clone()), record);
    answers.notice(vec![sent]);
    assert_eq!((to(&answers), opens(&answers)), (None, Opens::Words));
    answers.app.names.insert("agt_1".into(), "Ben".into());
    answers.heard(About::Name, &["agt_1"]);
    assert_eq!(to(&answers), named("Ben"));
    let conversation = Opens::Sent {
        to: Some("Ben".into()),
        message: Some("pm_2".into()),
    };
    assert_eq!(opens(&answers), conversation);

    // One that was turned away reached nobody.
    let refused = json!({"durationMs": 0, "outcome": "error", "reason": "refused"});
    let refused = with_record(call("c", 1, "peer_send", reply), refused);
    let refused = Bench::of(vec![in_state(refused, State::Failed)]);
    assert_eq!((to(&refused), opens(&refused)), (None, Opens::Words));
}

#[test]
fn an_ask_is_a_card_and_one_that_was_not_filed_a_row() {
    let asks = || call("c", 1, "ask", json!({"question": "Ship it?"}));
    let mut bench = Bench::of(vec![asks()]);
    let card = |bench: &Bench| match bench.item("c:call") {
        Item::Ask(card) => card,
        item => panic!("{item:?}"),
    };
    assert_eq!(
        (card(&bench).stands.as_str(), card(&bench).open),
        ("Asked", None)
    );

    let form = "- Ship it? [ship]: Yes (answered)\n- When? [when]: Now (answered)";
    let ended = Standing::Ended(Ended::Closed {
        closing: Closing::Answered {
            at: NOON,
            delivered: true,
        },
        answer: Some(form.into()),
        options: Vec::new(),
        form: true,
        recipient: None,
    });
    let filed = |record| with_record(asks(), record);
    let record = json!({"action": "create", "askId": "ask_1", "durationMs": 40,
        "outcome": "success"});
    bench.notice(vec![filed(record)]);
    assert_eq!(card(&bench).stands, "Asked", "the ask isn't read yet");
    bench.app.asks.insert("ask_1".into(), ended);
    bench.heard(About::Standing, &["ask_1"]);
    let answered = card(&bench);
    assert_eq!(answered.answers.len(), 2);
    assert_eq!(answered.answers[1], (Some("When?".into()), "Now".into()));
    assert_eq!(answered.opens.unwrap().ask, "ask_1");

    let failed = row_of(in_state(asks(), State::Failed));
    assert!(matches!(failed, items::Entry::Call(call) if call.failed));
    // The call is over and its record names no ask.
    let nothing = row_of(filed(json!({"action": "create", "outcome": "error"})));
    assert!(matches!(nothing, items::Entry::Call(call) if !call.failed));

    // How many questions a form has, where the input was cut short.
    let form = json!({"action": "create", "askId": "ask_1", "formQuestions": 3});
    let Item::Ask(form) = alone(filed(form)) else {
        panic!("a card");
    };
    assert_eq!(form.count.as_deref(), Some("3 questions"));
}

/// The Fonso that the samples' question went to.
fn ada() -> Recipient {
    Recipient {
        agent: Some("agent_bbbbbbbb".into()),
        name: Some("Ada".into()),
    }
}

/// Agent Coordination's own records of a call whose question went to the Fonso
/// that the asking one reports to, with how `ask.get` says that it stands.
#[test]
fn a_question_to_another_fonso_says_who_has_it() {
    let record = |text| -> Value { serde_json::from_str(text).unwrap() };
    let open = record(fixture!("ask-recipient-v1/record-open.json"));
    let done = record(fixture!("ask-recipient-v1/record-completed.json"));
    let input = json!({"question": "Should I continue?", "options": ["Continue", "Wait"]});
    let asks = with_record(call("c", 1, "ask", input), open);
    let mut bench = Bench::of(vec![asks.clone()]);
    let card = |bench: &Bench| match bench.item("c:call") {
        Item::Ask(card) => card,
        item => panic!("{item:?}"),
    };
    // Nothing is read yet, and the fleet doesn't know the Fonso of the record.
    let first = card(&bench);
    assert_eq!(
        (
            first.heading(crate::Language::English).as_str(),
            first.stands.as_str(),
            first.open
        ),
        ("Asked another Fonso", "", None)
    );

    bench
        .app
        .asks
        .insert("ask_hire".into(), Standing::With(ada()));
    bench.heard(About::Standing, &["ask_hire"]);
    let with = card(&bench);
    assert_eq!(with.heading(crate::Language::English), "Asked Ada");
    assert_eq!(with.stands, "Waits for Ada");
    assert_eq!(with.open, Some(false), "it doesn't wait for the person");
    assert_eq!(with.opens.unwrap().outcome, crate::ask_calls::WITH_FONSO);
    assert!(bench.app.over.borrow().is_empty());

    // The person gave Ada another name, which the ask's record doesn't have.
    let fleet = &mut bench.app.names;
    fleet.insert("agent_bbbbbbbb".into(), "Adele".into());
    bench.heard(About::Name, &["agent_bbbbbbbb"]);
    let renamed = card(&bench);
    assert_eq!(renamed.heading(crate::Language::English), "Asked Adele");
    assert_eq!(renamed.stands, "Waits for Adele");

    // The record's end says that what was read of the ask is out of date.
    let mut ended = asks;
    ended.content.insert("completion".into(), done);
    bench.notice(vec![ended]);
    assert!(bench.app.over.borrow().contains("ask_hire"));
    let answered = |recipient| {
        Standing::Ended(Ended::Closed {
            closing: Closing::Answered {
                at: NOON,
                delivered: false,
            },
            answer: Some("Continue".into()),
            options: vec!["Continue".into(), "Wait".into()],
            form: false,
            recipient,
        })
    };
    let by_ada = answered(Some(ada()));
    bench.app.asks.insert("ask_hire".into(), by_ada);
    bench.heard(About::Standing, &["ask_hire"]);
    let by_ada = card(&bench);
    assert_eq!(by_ada.heading(crate::Language::English), "Asked Adele");
    assert_eq!(
        by_ada.answers,
        [(None, "Adele answered \u{b7} Continue".into())]
    );
    // What a press opens has the answer alone.
    assert_eq!(by_ada.opens.unwrap().answer.as_deref(), Some("Continue"));

    // Ada passed it on, and the person answered: a question to the person, though
    // the call's record still names Ada.
    bench.app.asks.insert("ask_hire".into(), Standing::Open);
    bench.heard(About::Standing, &["ask_hire"]);
    let passed_on = card(&bench);
    assert_eq!(passed_on.heading(crate::Language::English), "Asks you");
    assert_eq!(passed_on.stands, "Waiting for your answer");
    assert_eq!(passed_on.open, Some(true));
    bench.app.asks.insert("ask_hire".into(), answered(None));
    bench.heard(About::Standing, &["ask_hire"]);
    let by_person = card(&bench);
    assert_eq!(by_person.heading(crate::Language::English), "Asked you");
    assert_eq!(by_person.answers, [(None, "Continue".into())]);
}

/// A service that doesn't say who has the question leaves every word as it was.
#[test]
fn an_older_service_leaves_the_card_as_it_was() {
    let record = json!({"action": "create", "askId": "ask_hire", "outcome": "success"});
    let asks = with_record(call("c", 1, "ask", json!({"question": "Go on?"})), record);
    let mut bench = Bench::of(vec![asks]);
    let card = |bench: &Bench| match bench.item("c:call") {
        Item::Ask(card) => card,
        item => panic!("{item:?}"),
    };
    assert_eq!(
        (
            card(&bench).heading(crate::Language::English),
            card(&bench).stands
        ),
        ("Asks you".into(), "Asked".into())
    );
    bench
        .app
        .asks
        .insert("ask_hire".into(), Standing::Ended(Ended::Pruned));
    bench.heard(About::Standing, &["ask_hire"]);
    let pruned = card(&bench);
    assert_eq!(
        (pruned.heading(crate::Language::English), pruned.stands),
        ("Asked you".into(), "Closed".into())
    );
    assert_eq!((pruned.opens, pruned.recipient), (None, None));
}

/// A stretch's line words a call from its records, which its entry has, and
/// from the view of its maker, which the app has.
#[test]
fn the_words_of_a_stretch_come_from_the_records_on_its_entries() {
    let looks = |id: &str, at, more: Value| {
        let mut call = call(id, at, "lookup", json!({"q": "x"}));
        call.content.insert("schemaPin".into(), "pin".into());
        if let Value::Object(more) = more {
            call.content.extend(more);
        }
        call
    };
    let one = json!({"path": "/a/one.rs"});
    let mut bench = Bench::of(vec![
        looks("c", 1, json!({"record": one})),
        looks("d", 2, json!({"start": one})),
        reply("r", 3, "Done."),
    ]);
    let line = |bench: &Bench| {
        let rows = bench.lists.iter().flatten();
        let mut lines = rows.filter_map(|row| match &row.what {
            steps::What::Line { summary, .. } => Some(summary.phrases.join(", ")),
            _ => None,
        });
        lines.next().expect("some level folds the calls")
    };
    assert!(!line(&bench).contains("file"), "{}", line(&bench));

    let summary = json!([{"kind": "read", "verb": "Read", "now": "Reading", "one": "file",
        "many": "files", "same": "path", "what": {"field": "path", "form": "file_name"}}]);
    bench.app.summaries.insert("pin".into(), summary);
    bench.viewed(&["pin"]);
    assert_eq!(line(&bench), "Read 1 file", "both read the same one");

    // Only the record is new: the row's own words stay, the line's don't.
    let both = json!({"start": one, "record": {"path": "/a/two.rs"}});
    let touched = bench.notice(vec![looks("d", 2, both)]);
    assert_eq!((touched.messages, touched.parts()), (1, 1));
    assert_eq!(line(&bench), "Read 2 files");
}

#[test]
fn a_hand_off_shows_the_persons_words_and_never_the_text_around_them() {
    let framed = "The person said on a call: do X. Act on it.";
    let record = json!({"sender": "colliculus", "view": "nv1:colliculus:hand_off:1",
        "data": {"said": "Do X, please."}});
    let content = json!({"text": framed, "noticeRecord": record});
    let Item::User(user) = alone(entry("h", Kind::HandOff, 1, content)) else {
        panic!("the person's bubble");
    };
    assert_eq!(user.text, "Do X, please.");
    assert_eq!(user.about.unwrap().label, "Said on a call");
    let line = line_of(entry("h", Kind::HandOff, 1, json!({"text": framed})));
    assert_eq!(line.text, "From your call");
}

#[test]
fn an_arrival_is_read_from_its_record() {
    let mut peer = woken("peer_message", json!({"id": "pm_1"}), "Can you\nlook?");
    let from = json!({"agent_id": "agt_1", "display_name": "Ben"});
    peer["wake"]["items"][0]["from"] = from;
    let (row, delivery) = arrived(peer);
    assert!(matches!(&row.from, Party::Alfonso { name, .. } if name == "Ben"));
    assert_eq!(row.text, "Can you look?");
    assert_eq!(delivery, Some(Delivery::Woken("12:00".into())));
    assert_eq!(row.reading.woke.as_deref(), Some("Woke Alma at 12:00"));

    let posts = json!({"room": "rm_1", "first_seq": 4, "last_seq": 6});
    let mut room = woken("room_post", posts, "BEN: It is out.");
    room["text"] = "Inbox\n## #release (rm_1), 3 posts\nBEN: It is out.".into();
    let (row, _) = arrived(room);
    assert_eq!(row.from, Party::Mark(Mark::Rooms, None));
    assert_eq!(row.subject.as_deref(), Some("#release"));
    assert_eq!(
        (row.lead.as_deref(), row.text.as_str()),
        (Some("3 posts"), "It is out.")
    );

    let refs = json!({"task": "bg_1", "run": null, "item": null});
    let (row, _) = arrived(woken("work_result", refs, "Tidy up \u{2014} finished"));
    assert_eq!(
        (row.subject.as_deref(), row.text.as_str()),
        (Some("Tidy up"), "Finished")
    );

    let refs = json!({"anything": 1});
    let (row, _) = arrived(woken("eclipse", refs, "It got dark."));
    assert_eq!(row.text, "It got dark.", "a kind of arrival that is new");
}

#[test]
fn worker_result_card_uses_the_work_lifecycle_words() {
    for (state, expected) in [
        ("error", "Failed"),
        ("interrupt", "Stopped"),
        ("finished", "Finished"),
    ] {
        let refs = json!({"task": "bg_1", "run": null, "item": null});
        let (row, _) = arrived(woken("work_result", refs, &format!("Tidy up — {state}")));
        assert_eq!(
            (row.subject.as_deref(), row.text.as_str()),
            (Some("Tidy up"), expected)
        );
    }
}

#[test]
fn a_finished_command_is_a_card_with_its_exit_code() {
    let content = json!({"notice": {"sender": "aft", "deliveredAs": "tool_result"}, "noticeRecord": {
        "sender": "aft", "view": "nv1:aft:bash_finished:1", "data": {
            "task_id": "bash-1", "command": "cargo test", "description": "Running the tests",
            "status": "exited", "exit_code": 1, "duration_ms": 65_000}}});
    let (row, delivery) = arrived(content);
    assert_eq!(row.from, Party::Mark(Mark::Command, None));
    assert_eq!(row.subject.as_deref(), Some("Ended"));
    assert!(
        row.text.starts_with("Running the tests \u{b7} "),
        "{}",
        row.text
    );
    assert_eq!(row.ended.unwrap().text, "Exit 1");
    assert!(matches!(delivery, Some(Delivery::WithResult(_))));

    // A record of another module than the sender isn't shown as the sender's.
    let content = json!({"notice": {"sender": "magic-context"}, "text": "Hello", "noticeRecord": {
        "sender": "aft", "view": "nv1:aft:bash_finished:1", "data": {"task_id": "bash-1",
            "command": "cargo test"}}});
    assert_eq!(arrived(content).0.text, "Hello");
}

/// A call is written over several seconds, its tool's name first. What it does isn't known until its input is here.
#[test]
fn a_call_supposes_nothing_before_its_input_is_there() {
    let row = |tool: &str, state: State, input: Option<Value>| {
        let mut content = json!({"tool": tool, "callKey": "c", "schemaPin": "a"});
        if let Some(input) = input {
            content["input"] = input;
        }
        let items::Entry::Call(call) = row_of(in_state(entry("c", Kind::Call, 1, content), state))
        else {
            panic!("a row of the work")
        };
        call
    };
    for (tool, title) in [
        ("bash", "Command…"),
        ("board", "Board…"),
        ("work", "Worker…"),
        ("search", "Search…"),
        ("edit", "File change…"),
        ("ctx_memory", "Memory…"),
        // It only does one thing.
        ("bash_status", "Check a background command"),
        ("ctx_reduce", "Stamp old outputs"),
        ("a_tool_nobody_knows", "a_tool_nobody_knows"),
    ] {
        for state in [State::Writing, State::Running] {
            let row = row(tool, state, None);
            assert_eq!((row.title.as_str(), row.subtitle.as_str()), (title, ""));
            assert!(!row.mono);
            assert!(
                row.pinned.is_none(),
                "a view would take it for an empty input"
            );
            assert!(!matches!(row.trailing, Some(Trailing::Text(_))), "{tool}");
        }
    }
    // Its input is so long that the list never has it. The view can say what it did.
    let long = row("bash", State::Settled, None);
    assert_eq!((long.title.as_str(), long.mono), ("Command", false));
    assert!(long.pinned.is_some());

    let board = row("board", State::Running, Some(json!({"verb": "show"})));
    assert_eq!(board.title, "Read the board");
}

/// The chat may not move when the record comes, a moment or half a minute after the notice.
#[test]
fn a_notice_stands_where_its_record_will_stand() {
    let recorded = fixture!("chat-list-awaits-record-v1/awaits-record.json");
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let card = |entry: &Value| {
        let one: Entry = serde_json::from_value(entry.clone()).unwrap();
        let Item::Arrivals(card) = alone(one) else {
            panic!("a card of its own, not a line of the work")
        };
        card
    };
    let looks = |entry: &Value| {
        let card = card(entry);
        let [row] = card.rows.as_slice() else {
            panic!("one row")
        };
        let lines = (
            row.subject.is_some(),
            row.lead.is_some(),
            row.text.is_empty(),
        );
        (
            card.id.clone(),
            row.id.clone(),
            card.delivery.clone(),
            lines,
        )
    };
    for at in 0..2 {
        let before = &recorded["notices"][at];
        let after = &recorded["withTheirRecords"][at];
        assert_eq!(looks(before), looks(after));
        let row = &card(before).rows[0];
        assert_eq!(row.subject.as_deref(), Some("Agent Foundational Toolkit"));
        assert_eq!(row.text, "Sent a notice");

        // None came: nothing moves, and the notice's own words can be read behind it.
        let mut never = before.clone();
        never["content"]["awaitsRecord"] = false.into();
        assert_eq!(looks(&never), looks(before));
        let never = &recorded["withoutRecords"][at];
        assert_eq!(card(never).rows[0].text, row.text);
        let Some(crate::words::Body::Text(words)) = &card(never).rows[0].reading.body else {
            panic!("its words")
        };
        assert!(words.text.ends_with("command ended."), "{}", words.text);
    }
}

#[test]
fn a_modules_own_line_stands_with_the_call_it_came_with() {
    let content = json!({"notice": {"sender": "magic-context", "deliveredAs": "tool_result"},
        "text": "<system-reminder>\nHalf full.\nMore.\n</system-reminder>"});
    let ride = row_of(entry("n", Kind::Arrival, 1, content.clone()));
    let items::Entry::Notice(notice) = ride else {
        panic!("a line of the work");
    };
    assert_eq!(notice.text, "Half full.");
    assert_eq!(&*notice.whole, "Half full.\nMore.");
    // Under a call it is part of the same block of work.
    let looks = call("c", 1, "read", json!({"filePath": "/a"}));
    let bench = Bench::of(vec![looks, entry("n", Kind::Arrival, 2, content)]);
    let begins: Vec<bool> = bench
        .making
        .parts()
        .iter()
        .map(|part| part.begins_work)
        .collect();
    assert_eq!(begins, [true, false]);
}

#[test]
fn what_the_host_program_wrote_is_said_in_the_apps_words() {
    let part = json!({"type": "injected", "text": "[Request interrupted]", "host": true,
        "hostCode": "interrupted"});
    let content = json!({"text": "[Request interrupted]", "parts": [part]});
    let line = line_of(entry("n", Kind::Arrival, 1, content));
    assert_eq!(line.text, "You stopped the previous reply.");
}

#[test]
fn another_fonsos_words_that_a_module_carries_are_a_message_of_its() {
    let content = json!({"text": "Please look.", "speaksFor": {"agentId": "agt_1"}});
    let mut bench = Bench::of(vec![entry("n", Kind::Arrival, 1, content)]);
    bench.app.names.insert("agt_1".into(), "Ben".into());
    bench.heard(About::Name, &["agt_1"]);
    let Item::Message(sent) = bench.item("n:arrival") else {
        panic!("a message");
    };
    assert!(matches!(sent.from, Party::Alfonso { name, .. } if name == "Ben"));
}

#[test]
fn what_a_module_asks_of_a_run_is_an_entry_of_its_own() {
    let content = json!({"text": "Sum it up.\n\nIn full.", "sentBy": {"module": "basal"}});
    let mut bench = Bench::of(vec![entry("n", Kind::Arrival, 1, content)]);
    assert!(matches!(bench.item("n:arrival"), Item::Arrivals(_)));
    bench.setting.prompts = true;
    bench.set();
    let Item::Prompt(prompt) = bench.item("n:arrival") else {
        panic!("a prompt");
    };
    assert_eq!(&*prompt.whole, "Sum it up.\n\nIn full.");
}

#[test]
fn an_answer_is_the_asks_card_or_else_the_persons_words() {
    let Item::Ask(card) = alone(answered("a", 1, "ask_1", "Yes, today")) else {
        panic!("a card");
    };
    assert_eq!((card.question.as_str(), card.stub), ("Ship it?", false));
    assert_eq!(card.answers, [(None, "Yes, today".to_owned())]);
    assert_eq!(card.opens.unwrap().ask, "ask_1");

    let words = entry("a", Kind::AskAnswer, 1, json!({"text": "Yes, today"}));
    assert!(matches!(alone(words), Item::User(user) if user.text == "Yes, today"));

    // More came with it, and all of it stands.
    let mut both = answered("a", 1, "ask_1", "Yes, today");
    let other = json!({"kind": "sidekick_answer", "refs": {"id": "sk_1"}, "at": NOON,
        "excerpt": "Found it."});
    let items = &mut both.content["wake"]["items"];
    items.as_array_mut().unwrap().push(other);
    let bench = Bench::of(vec![both]);
    let Item::Arrivals(rest) = bench.item("a:askAnswer:more") else {
        panic!("a card of what else arrived");
    };
    assert_eq!(
        (rest.rows.len(), rest.rows[0].text.as_str()),
        (1, "Found it.")
    );
    assert!(matches!(bench.item("a:askAnswer"), Item::Ask(_)));
}

/// Of long words an entry holds only the beginning, and the row says so.
#[test]
fn words_that_go_on_after_what_is_held_say_how_long_they_are() {
    let long = |length: u64| {
        let mut said = reply("r", 1, "It begins");
        said.content.insert("length".into(), length.into());
        said
    };
    let mut bench = Bench::of(vec![long(9)]);
    let key = "r:passage";
    assert_eq!(bench.making.whole(key), None, "nine bytes are all of it");
    // The words that are held stay as they are, and the row is drawn again.
    let touched = bench.notice(vec![long(200_000)]);
    assert_eq!(bench.making.whole(key), Some(200_000));
    assert_eq!(touched.parts(), 1);
    bench.takes_back("r");
    assert_eq!(bench.making.whole(key), None);
}
