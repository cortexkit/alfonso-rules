//! The entry `chat` as Chat Views recorded it. The few members that aren't
//! recorded yet have the names and the form they have on a transcript page.

mod step;
mod words;

use super::*;
use crate::clock::Zone;
use crate::log::capture;
use crate::transcript::{NoFacts, moving_words};
use occipital_chat_list::{Answer, View};
use serde_json::json;

const STATES: &str = fixture!("chat-list-draft-6/chat-states.json");
const WAITING: &str = fixture!("chat-list-draft-6/waiting.json");
const RECEIVED: i64 = 10_000;

/// The recorded content of the entry, by the name of the state.
fn state(name: &str) -> Value {
    let states: Value = serde_json::from_str(STATES).unwrap();
    states[name].clone()
}

fn with(mut content: Value, name: &str, value: Value) -> Value {
    content[name] = value;
    content
}

/// The rows of `entries`, and `content` in the entry `chat`, in one answer.
fn answer(content: &Value, entries: &[Value]) -> Answer {
    let mut entries = entries.to_vec();
    entries.push(json!({
        "id": "chat", "kind": "chat", "place": "~~", "rev": 1, "simple": true,
        "content": content,
    }));
    let answer = json!({"log": "one", "asOf": 1, "stretches": [{}], "entries": entries});
    serde_json::from_value(answer).unwrap()
}

/// One chat, and how it stands.
struct Desk {
    held: Held,
    now: Now,
    view: View,
}

impl Desk {
    fn new() -> Self {
        Self {
            held: Held::new(),
            now: Now::new(),
            view: View::Full,
        }
    }

    fn of(content: &Value) -> Self {
        let mut desk = Self::new();
        desk.tell(content, &[], Some(RECEIVED));
        desk
    }

    fn take(&mut self, received: Option<i64>) -> bool {
        let runs = self.held.runs(self.view);
        self.now.take(&self.held, &runs, received)
    }

    /// The watch opens with this.
    fn tell(&mut self, content: &Value, entries: &[Value], received: Option<i64>) -> bool {
        self.held = Held::new();
        self.held.opened(&answer(content, entries));
        self.take(received)
    }

    /// The line at the chat's end that says why the run ended or waits.
    fn line(&self) -> Option<String> {
        let ending = self
            .now
            .ending_run()?
            .ending(RECEIVED, Zone::Utc, crate::Language::English);
        ending.map(|line| line.words)
    }
}

#[test]
fn each_recorded_state_says_what_it_is_named_after() {
    for (name, in_turn, line) in [
        ("done", false, None),
        ("working", true, None),
        (
            "stopped-by-an-error",
            false,
            Some("No answer: the Fonso’s account is at its 5-hour limit."),
        ),
        ("waits", true, Some("Retrying now…")),
        ("takes-in-its-history", false, None),
        ("host-unknown", true, None),
    ] {
        let mut desk = Desk::new();
        let logged = capture(|| {
            desk.tell(&state(name), &[], Some(RECEIVED));
        });
        assert_eq!(logged, Vec::<String>::new(), "{name}");
        assert_eq!(desk.line().as_deref(), line, "{name}");
        let now = &desk.now;
        assert_eq!(now.in_turn(), in_turn, "{name}");
        assert_eq!(now.calls_run(), in_turn, "{name}");
        assert_eq!(now.busy(), in_turn, "{name}");
        assert_eq!(now.intake, name == "takes-in-its-history", "{name}");
        assert_eq!(now.host_unknown, name == "host-unknown", "{name}");
        assert!(now.says(), "{name}");
        let limits = now.attachments.expect("the recording gives the limits");
        assert_eq!((limits.max_files, limits.max_images), (4, 4), "{name}");
        assert_eq!(limits.files_bytes, None, "{name}");
        // The recording names kinds of file (`acceptedModalities`) and no type.
        let takes = now.accepts.as_deref().unwrap();
        let takes = |mime: &str| takes.iter().any(|it| it == mime);
        assert!(takes("image/png") && takes("application/pdf"), "{name}");
        assert!(!takes("text/plain"), "{name}");
        let running = now.running().map(|call| (&*call.call_key, &*call.tool));
        let named = (name == "working").then_some(("ck_run", "bash"));
        assert_eq!(running, named, "{name}");
        assert_eq!(now.last_run.as_ref().unwrap().run_id, "r1", "{name}");
    }
}

#[test]
fn a_picked_model_that_waits_stands_beside_the_one_that_runs() {
    let change = json!({
        "running": {"provider": "one", "model": "small", "variant": "high", "serviceTier": "fast"},
        "from": "next_run",
        "sinceMs": 5,
    });
    let desk = Desk::of(&with(state("working"), "modelChange", change));
    let change = desk.now.model_change.as_ref().unwrap();
    assert_eq!(change.running.model, "small");
    assert_eq!(change.running.service_tier.as_deref(), Some("fast"));
    assert_eq!(change.from, model_change::ModelFrom::NextRun);
    assert_eq!(change.failed, None);
    assert!(Desk::of(&state("working")).now.model_change.is_none());

    // One that can't be read costs nothing else, and is logged.
    let mut desk = Desk::new();
    let logged = capture(|| {
        let broken = with(state("working"), "modelChange", json!({"from": "next_run"}));
        desk.tell(&broken, &[], Some(RECEIVED));
    });
    assert_eq!(logged.len(), 1);
    assert!(desk.now.model_change.is_none() && desk.now.in_turn());
}

#[test]
fn the_recorded_changes_name_the_running_model_the_moment_and_what_went_wrong() {
    use model_change::ModelFrom;
    let recorded = |answer: &str| {
        let answer: Value = serde_json::from_str(answer).unwrap();
        let entries = answer["entries"].as_array().unwrap();
        let chat = entries.iter().find(|entry| entry["kind"] == "chat");
        Desk::of(&chat.unwrap()["content"]).now
    };
    for (answer, running, tier, effort, from) in [
        (
            fixture!("chat-list-model-change-v1/waiting.json"),
            "blue",
            Some("fast"),
            None,
            ModelFrom::NextStep,
        ),
        (
            fixture!("chat-list-model-change-v1/failed.json"),
            "blue",
            Some("fast"),
            None,
            ModelFrom::NextRun,
        ),
        // Only its effort changes.
        (
            fixture!("chat-list-model-change-v1/effort.json"),
            "green",
            None,
            Some("low"),
            ModelFrom::NextRun,
        ),
    ] {
        let now = recorded(answer);
        assert_eq!(now.model.as_ref().unwrap().model, "green");
        let change = now.model_change.as_ref().unwrap();
        assert_eq!(change.running.model, running);
        assert_eq!(change.running.service_tier.as_deref(), tier);
        assert_eq!(change.running.variant.as_deref(), effort);
        assert_eq!(change.from, from);
        let has_failed = answer == fixture!("chat-list-model-change-v1/failed.json");
        assert_eq!(change.failed.is_some(), has_failed);
        let causes = change.failed.iter().flat_map(|failed| &failed.causes);
        assert_eq!(causes.count(), usize::from(has_failed));
    }
    let none = recorded(fixture!("chat-list-model-change-v1/none.json"));
    assert!(none.model_change.is_none() && none.model.is_some());
}

#[test]
fn the_turn_that_a_new_model_would_change_is_the_one_that_runs() {
    use model_change::Turn;
    let turn = |content: &Value| Desk::of(content).now.turn_to_change();
    let running = Some("r1".to_owned());
    assert_eq!(turn(&state("done")), Turn::None);
    let runs = Turn::Running {
        run_id: running.clone(),
    };
    assert_eq!(turn(&state("working")), runs);
    // The chat works already, and its newest run isn't told yet.
    let mut early = state("done");
    early["activity"] = state("working")["activity"].clone();
    assert_eq!(turn(&early), Turn::Running { run_id: None });

    let paused = |run: Value| with(state("working"), "lastRun", run);
    let limit = paused(json!({
        "runId": "r1", "state": "paused", "reason": "account_limit", "resumeNotBeforeMs": 90,
    }));
    let waits = |resets_at_ms| Turn::WaitingForLimit {
        run_id: running.clone(),
        resets_at_ms,
    };
    assert_eq!(turn(&limit), waits(None));
    let named = paused(json!({
        "runId": "r1", "state": "active",
        "awaits": {
            "party": "runner", "reason": "account_limit", "sinceMs": 1, "nextMs": 80,
            "poolReset": {"accounts": 2, "resetsAtMs": 120, "limitWindow": "five_hour"}
        },
    }));
    assert_eq!(turn(&named), waits(None));
    let desk = Desk::of(&named);
    assert_eq!(
        desk.now
            .ending_run()
            .unwrap()
            .account_limit_reset()
            .unwrap()
            .resets_at_ms(),
        120
    );
    let unnamed = paused(json!({"runId": "r1", "state": "paused", "reason": "account_limit"}));
    assert_eq!(turn(&unnamed), waits(None));
    // Another model doesn't help against a limit of the person's own.
    let spending = paused(json!({"runId": "r1", "state": "paused", "reason": "spend_limit"}));
    assert_eq!(turn(&spending), runs);
}

#[test]
fn stop_everything_is_a_separate_choice_from_stopping_the_turn() {
    for (recording, interrupt, all) in [
        (
            fixture!("chat-list-stop-all-v1-pretag/offered.json"),
            true,
            true,
        ),
        (
            fixture!("chat-list-stop-all-v1-pretag/not-offered.json"),
            true,
            false,
        ),
        (
            fixture!("chat-list-stop-all-v1-pretag/not-allowed.json"),
            false,
            false,
        ),
    ] {
        // The recording contains only the chat entry, without a list's log.
        let part: Value = serde_json::from_str(recording).unwrap();
        assert_eq!(part["entries"][0]["kind"], "chat");
        let desk = Desk::of(&part["entries"][0]["content"]);
        let sender = desk.now.sender.as_ref().unwrap();
        assert_eq!((sender.interrupt, sender.stop_all), (interrupt, Some(all)));
    }
}

#[test]
fn a_watch_can_withdraw_guarded_retry_without_closing_the_chat() {
    let opening = fixture!("chat-list-retry-unsent-v2/opening.json");
    let changed = fixture!("chat-list-retry-unsent-v2/changed.json");
    let mut desk = Desk::new();
    desk.held.opened(&serde_json::from_str(opening).unwrap());
    desk.take(Some(RECEIVED));
    assert_eq!(desk.now.sender.as_ref().unwrap().retry_unsent, Some(true));
    desk.held.noticed(&serde_json::from_str(changed).unwrap());
    assert!(desk.take(Some(RECEIVED)));
    let sender = desk.now.sender.as_ref().unwrap();
    assert_eq!(sender.retry_unsent, Some(false));
    assert!(sender.steers());
    // The older sender is a separate opening at revision 4, not a rollback
    // of the current watch, which already delivered revision 5.
    let older = fixture!("chat-list-retry-unsent-v2/older.json");
    let mut desk = Desk::new();
    desk.held.opened(&serde_json::from_str(older).unwrap());
    desk.take(Some(RECEIVED));
    assert_eq!(desk.now.sender.as_ref().unwrap().retry_unsent, None);
}

/// What a chat may do and which model answers, all in one recorded state.
#[test]
fn a_recorded_state_that_names_everything_is_read_whole() {
    let mut desk = Desk::new();
    let logged = capture(|| {
        desk.tell(&state("everything-named"), &[], Some(RECEIVED));
    });
    assert_eq!(logged, Vec::<String>::new());
    let now = &desk.now;
    let sender = Sender {
        interrupt: true,
        stop_all: None,
        modes: vec!["steer".into(), "idle_start".into()],
        promote: false,
        take_back: false,
        retry_unsent: None,
    };
    assert_eq!(now.sender, Some(sender));
    let model = now.model.as_ref().expect("the next message's model");
    assert_eq!(
        (&*model.provider, &*model.model),
        ("anthropic", "claude-opus-5")
    );
    assert_eq!(model.variant.as_deref(), Some("high"));
    assert_eq!(model.service_tier.as_deref(), Some("fast"));
    let round = now
        .fallback
        .as_ref()
        .expect("another model answers for now");
    assert_eq!(round.requested, "anthropic/claude-opus-5");
    assert_eq!(round.answered, "anthropic/claude-opus-4-8");
    let until_ms = 1_800_000_300_000;
    assert_eq!(round.end, fallback::RoundEnd::Idle { until_ms });
    assert_eq!(round.remaining_replies, Some(9));
    let types = ["image/png", "image/jpeg", "application/pdf"];
    assert_eq!(now.accepts, Some(types.map(str::to_owned).to_vec()));
    assert_eq!((now.in_turn(), now.takes_steer()), (false, true));
    assert_eq!((desk.line(), now.stoppable()), (None, None));
}

/// Every member this version reads, in one entry.
fn everything() -> Value {
    let mut content = state("everything-named");
    let waits = state("waits");
    for (name, value) in [
        ("activity", waits["activity"].clone()),
        ("lastRun", waits["lastRun"].clone()),
        ("messageTool", waits["messageTool"].clone()),
        (
            "historyIntake",
            state("takes-in-its-history")["historyIntake"].clone(),
        ),
        ("host", state("host-unknown")["host"].clone()),
        // A call's `start` isn't recorded yet.
        (
            "running",
            json!({
                "id": "m1#1", "callKey": "ck", "tool": "bash", "schemaPin": "tp1:bash:a:1",
                "startedAtMs": 7, "input": {"command": "ls"}, "start": {"n": 1},
            }),
        ),
    ] {
        content[name] = value;
    }
    content
}

#[test]
fn a_member_that_cant_be_read_hides_none_of_the_others_and_is_logged_once() {
    let whole = Desk::of(&everything()).now.facts;
    let mut without = Vec::new();
    for name in [
        "activity",
        "lastRun",
        "sender",
        "model",
        "serviceTier",
        "fallback",
        "acceptedMimeTypes",
        "attachments",
        "messageTool",
        "running",
    ] {
        let broken = with(everything(), name, json!(7));
        let mut desk = Desk::new();
        let logged = capture(|| {
            desk.tell(&broken, &[], Some(RECEIVED));
            // Another change makes the entry be read again.
            let again = with(broken.clone(), "rev", json!(2));
            desk.tell(&again, &[], Some(RECEIVED));
        });
        assert_eq!(logged.len(), 1, "{name}: {logged:?}");
        assert!(logged[0].contains(&format!("`{name}`")), "{logged:?}");
        // It is as if it hadn't been sent.
        let mut unsent = everything();
        unsent.as_object_mut().unwrap().remove(name);
        let unsent = Desk::of(&unsent).now.facts;
        assert_eq!(desk.now.facts, unsent, "{name}");
        assert_ne!(unsent, whole, "{name}");
        without.push(unsent);
    }
    // Each of them took one fact away and no more.
    for (at, facts) in without.iter().enumerate() {
        let same = |others: &dyn Fn(&Facts) -> bool| others(facts);
        let kept = [
            same(&|facts| facts.activity == whole.activity),
            same(&|facts| facts.last_run == whole.last_run),
            same(&|facts| facts.sender == whole.sender),
            same(&|facts| facts.model == whole.model),
            same(&|facts| facts.fallback == whole.fallback),
            same(&|facts| facts.accepts == whole.accepts),
            same(&|facts| facts.attachments == whole.attachments),
            same(&|facts| facts.message_tool == whole.message_tool),
            same(&|facts| facts.runs == whole.runs),
        ];
        let lost = kept.iter().filter(|kept| !**kept).count();
        assert_eq!(lost, 1, "{at}: {kept:?}");
        assert!(facts.intake && facts.host_unknown, "{at}");
    }
}

#[test]
fn what_isnt_sent_is_not_said() {
    let mut nothing = Desk::new();
    assert!(!nothing.take(None), "no entry yet");
    nothing.tell(&json!({}), &[], Some(RECEIVED));
    assert_eq!(nothing.now.facts, Facts::default());
    // A fact that was said before isn't held on to.
    let mut desk = Desk::of(&everything());
    assert!(desk.tell(&json!({"harness": "broca"}), &[], Some(RECEIVED)));
    assert_eq!(desk.now.facts, Facts::default());
    let now = &desk.now;
    assert_eq!((now.sender.as_ref(), now.activity.as_ref()), (None, None));
    assert_eq!((now.accepts.as_ref(), now.attachments), (None, None));
    assert_eq!((desk.line(), now.stoppable()), (None, None));
    assert_eq!((now.running(), now.idle_observed_at()), (None, None));
    // A sender that is said to grant nothing is something else.
    let refused = Desk::of(&json!({"sender": {}, "acceptsAttachments": false}));
    assert_eq!(refused.now.sender, Some(Sender::default()));
    assert_eq!(refused.now.accepts, Some(Vec::new()));
}

/// Whatever the recorded pages say of a chat can be read from the entry, too. The
/// entry's own names for the time of `activity` and the running call's view are
/// given to them here.
#[test]
fn it_reads_every_fact_that_a_recorded_page_has() {
    let fixtures = [
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures")),
        crate::test_support::fixtures(),
    ];
    let mut met: BTreeSet<&str> = BTreeSet::new();
    let mut pages = 0;
    for set in fixtures
        .into_iter()
        .flat_map(|folder| std::fs::read_dir(folder).unwrap().map(Result::unwrap))
    {
        let name = set.file_name();
        if !name.to_string_lossy().starts_with("phone-reader-") {
            continue;
        }
        for file in std::fs::read_dir(set.path()).unwrap().map(Result::unwrap) {
            let path = file.path();
            if path.extension().is_none_or(|kind| kind != "json") {
                continue;
            }
            let body = std::fs::read(&path).unwrap();
            let Ok(mut body) = serde_json::from_slice::<Value>(&body) else {
                continue;
            };
            let mut content = body["result"].take();
            if !content["messages"].is_array() {
                continue;
            }
            if let Some(activity) = content.get_mut("activity") {
                *activity = json!({"state": activity.take(), "atMs": 1});
            }
            if let Some(running) = content.get_mut("running").and_then(Value::as_object_mut)
                && let Some(pin) = running.remove("pin")
            {
                running.insert("schemaPin".into(), pin);
            }
            let desk = Desk::of(&content);
            let now = &desk.now;
            pages += 1;
            for (name, said) in [
                ("activity", now.activity.is_some()),
                ("lastRun", now.last_run.is_some()),
                ("sender", now.sender.is_some()),
                ("model", now.model.is_some()),
                ("fallback", now.fallback.is_some()),
                ("acceptsAttachments", now.accepts.is_some()),
                ("running", now.running().is_some()),
                ("historyIntake", now.intake),
            ] {
                let has = content.get(name).is_some_and(|fact| !fact.is_null());
                assert!(said || !has, "{name} of {}", path.display());
                if said {
                    met.insert(name);
                }
            }
        }
    }
    assert!(pages > 50, "{pages} pages");
    assert_eq!(met.len(), 8, "only {met:?} are in the recorded pages");
}

#[test]
fn a_wait_told_again_goes_on_counting_down() {
    // The recorded wait doesn't name the time of the next attempt.
    let wait = |since: i64, attempt: u32| {
        let mut content = state("waits");
        let awaits = &mut content["lastRun"]["awaits"];
        awaits["sinceMs"] = json!(since);
        awaits["nextMs"] = json!(since + 8_000);
        awaits["attempt"] = json!(attempt);
        content
    };
    let words = |desk: &Desk, now: i64| {
        let run = desk.now.ending_run().unwrap();
        let received = desk.now.retry_received_at().unwrap();
        run.retry_at(received, now, crate::Language::English)
            .unwrap()
            .0
            .words
    };
    let mut desk = Desk::of(&wait(500, 2));
    assert_eq!(words(&desk, RECEIVED), "Retrying in 8 s. Attempt 2.");
    // The same wait, with something else in the entry changed.
    let again = with(wait(500, 2), "messageTool", json!("other"));
    assert!(desk.tell(&again, &[], Some(RECEIVED + 3_000)));
    assert_eq!(desk.now.retry_received_at(), Some(RECEIVED));
    assert_eq!(
        words(&desk, RECEIVED + 3_000),
        "Retrying in 5 s. Attempt 2."
    );
    // The next attempt's wait is another one.
    desk.tell(&wait(9_000, 3), &[], Some(RECEIVED + 9_000));
    assert_eq!(desk.now.retry_received_at(), Some(RECEIVED + 9_000));
    desk.tell(&state("working"), &[], Some(RECEIVED + 20_000));
    assert_eq!(desk.now.retry_received_at(), None);
}

#[test]
fn idle_is_remembered_from_when_the_app_heard_it() {
    let mut desk = Desk::of(&state("working"));
    assert_eq!(desk.now.idle_observed_at(), None);
    desk.tell(&state("done"), &[], Some(20_000));
    assert_eq!(desk.now.idle_observed_at(), Some(20_000));
    // Drawing the chat again is no news of it.
    desk.take(None);
    assert_eq!(desk.now.idle_observed_at(), Some(20_000));
    desk.tell(&state("working"), &[], Some(30_000));
    assert_eq!(desk.now.idle_observed_at(), Some(20_000));
}

#[test]
fn only_a_difference_is_a_change() {
    let mut desk = Desk::of(&state("working"));
    assert!(!desk.take(Some(RECEIVED + 1)));
    let later = with(
        state("working"),
        "activity",
        json!({"atMs": 9, "state": "busy"}),
    );
    assert!(!desk.tell(&later, &[], Some(RECEIVED + 2)));
    assert!(desk.tell(&state("done"), &[], Some(RECEIVED + 3)));
}

fn call(state: Option<&str>) -> Value {
    let mut call = json!({
        "id": "m1#1", "kind": "call", "place": "1", "rev": 1, "turn": "r1",
        "content": {"callKey": "ck", "tool": "bash"},
    });
    if let Some(state) = state {
        call["state"] = json!(state);
    }
    call
}

#[test]
fn a_running_call_is_named_until_its_row_ends() {
    let mut content = with(
        everything(),
        "lastRun",
        json!({"runId": "r1", "state": "active"}),
    );
    for named in ["by its entry", "by its key"] {
        if named == "by its key" {
            content["running"].as_object_mut().unwrap().remove("id");
        }
        let mut desk = Desk::new();
        desk.tell(&content, &[call(Some("running"))], None);
        let running = desk.now.running().expect(named).clone();
        assert_eq!(running.call_key, "ck");
        assert_eq!(running.tool, "bash");
        assert_eq!(running.pin.as_deref(), Some("tp1:bash:a:1"));
        assert_eq!(running.started_at_ms, Some(7));
        for ended in [None, Some("failed"), Some("unanswered")] {
            desk.tell(&content, &[call(ended)], None);
            assert_eq!(desk.now.running(), None, "{named}, {ended:?}");
        }
        // The Simple view has no row of it, so nothing says otherwise.
        desk.view = View::Simple;
        desk.take(None);
        assert_eq!(desk.now.running(), Some(&running), "{named}");
    }
}

#[test]
fn a_running_call_is_worded_from_its_own_records() {
    struct Beside(Value);
    impl CallFacts for Beside {
        fn summary(&self, _: &str) -> Option<&Value> {
            Some(&self.0)
        }
        fn record(&self, _: &str) -> Option<&Value> {
            Some(&self.0)
        }
        fn start(&self, _: &str) -> Option<&Value> {
            Some(&self.0)
        }
    }
    let beside = Beside(json!("beside"));
    let desk = Desk::of(&everything());
    let facts = desk.now.call_facts(&beside);
    assert_eq!(facts.start("ck"), Some(&json!({"n": 1})));
    assert_eq!(facts.start("another"), Some(&json!("beside")));
    assert_eq!(
        facts.record("ck"),
        Some(&json!("beside")),
        "none is sent yet"
    );
    assert_eq!(facts.summary("tp1:bash:a:1"), Some(&json!("beside")));
    let words = moving_words(
        desk.now.newest_step(),
        &desk.now.call_facts(&NoFacts),
        alfonso_chat_facts::Language::English,
    );
    assert_eq!(words, "Running a command");
}

/// The words of the call's own row, though the Simple view holds none of it.
#[test]
fn a_running_call_says_what_it_does_without_a_row() {
    use crate::list::making::tests::{App, setting};
    let mut desk = Desk::new();
    let bash = json!({"command": "cargo test", "description": "Checking the tests"});
    let call = json!({"callKey": "ck", "tool": "bash", "input": bash});
    desk.tell(&with(state("working"), "running", call), &[], None);
    let doing = desk.now.doing(&setting(), &App::default());
    assert_eq!(doing.as_deref(), Some("Checking the tests"));

    let call = json!({"callKey": "ck", "tool": "lookup", "input": {}});
    desk.tell(&with(state("working"), "running", call), &[], None);
    assert_eq!(desk.now.doing(&setting(), &App::default()), None);

    // Until its command or its file comes, a call's row is titled with the
    // tool's name, and "Reading read" says nothing. The tool's view may say more,
    // and else `moving_words` has words for it.
    for tool in ["bash", "read", "edit", "grep"] {
        let call = json!({"callKey": "ck", "tool": tool});
        desk.tell(&with(state("working"), "running", call), &[], None);
        let doing = desk.now.doing(&setting(), &App::default());
        assert_eq!(doing, None, "{tool}");
    }
}

#[test]
fn taking_back_needs_a_waiting_person_entry_and_the_current_senders_offer() {
    let mut recorded: Value =
        serde_json::from_str(fixture!("phone-chat-take-back-v2/01-chat.json")).unwrap();
    let mut message = recorded["entries"][0].take();
    let mut content = recorded["entries"][1]["content"].take();
    let mut desk = Desk::new();
    let mut offered = |content: &Value, message: &Value| {
        desk.tell(content, std::slice::from_ref(message), None);
        assert!(!desk.now.can_take_back(desk.held.entry("chat").unwrap()));
        desk.now.can_take_back(desk.held.entry("c-1").unwrap())
    };
    assert!(offered(&content, &message));
    content["sender"]["promote"] = true.into();
    content["sender"]["takeBack"] = false.into();
    assert!(!offered(&content, &message));
    content["sender"]
        .as_object_mut()
        .unwrap()
        .remove("takeBack");
    assert!(!offered(&content, &message));
    content["sender"]["takeBack"] = true.into();
    message["state"] = "refused".into();
    assert!(!offered(&content, &message));
}

/// No recorded sender may move a message into the running turn (`promote`).
#[test]
fn send_now_is_offered_for_what_waits_with_the_runner() {
    let ids = |sender: Value, held: bool| {
        let mut answer: Value = serde_json::from_str(WAITING).unwrap();
        let mut entry = answer["entries"][0].take();
        if !held {
            entry["content"].as_object_mut().unwrap().remove("held");
        }
        let content = with(state("working"), "sender", sender);
        let mut desk = Desk::new();
        desk.tell(&content, &[entry, call(None)], None);
        let runs = desk.held.runs(View::Full);
        let rows = runs.iter().flat_map(|run| run.entries.iter().copied());
        let ids = desk.now.promotable_ids(rows);
        ids.map(str::to_owned).collect::<Vec<_>>()
    };
    let may = json!({"modes": ["steer"], "promote": true});
    assert_eq!(ids(may.clone(), false), ["c-1"]);
    // As recorded: Chat Views holds it itself while the runner is away.
    assert_eq!(ids(may, true), Vec::<String>::new());
    assert_eq!(
        ids(json!({"modes": ["steer"]}), false),
        Vec::<String>::new()
    );
    assert_eq!(ids(json!({"promote": true}), false), Vec::<String>::new());
}

/* ------------------------------------------- the line and the rows above it */

const CHATS: [(&str, &str); 9] = [
    (
        "antigravity",
        fixture!("chat-list-played-draft-6/antigravity.json"),
    ),
    (
        "anthropic",
        fixture!("chat-list-played-draft-6/anthropic.json"),
    ),
    (
        "claude-code",
        fixture!("chat-list-played-draft-6/claude-code.json"),
    ),
    ("gemini", fixture!("chat-list-played-draft-6/gemini.json")),
    (
        "openai-chat",
        fixture!("chat-list-played-draft-6/openai-chat.json"),
    ),
    (
        "openai-responses",
        fixture!("chat-list-played-draft-6/openai-responses.json"),
    ),
    (
        "openai-responses-no-summary",
        fixture!("chat-list-played-draft-6/openai-responses-no-summary.json"),
    ),
    (
        "opencode2",
        fixture!("chat-list-played-draft-6/opencode2.json"),
    ),
    ("pi", fixture!("chat-list-played-draft-6/pi.json")),
];

#[derive(Deserialize)]
struct Recorded {
    opened: Answer,
    notices: Vec<Answer>,
}

/// Plays a recorded chat, with `content` in its entry `chat` from beginning to
/// end or with what is recorded there, and looks at the chat after every answer.
fn play(recorded: &str, content: Option<&Value>, mut look: impl FnMut(&Desk)) {
    let mut chat: Recorded = serde_json::from_str(recorded).unwrap();
    let is_chat = |entry: &&mut Entry| entry.kind == Kind::Chat;
    let opened = chat.opened.entries.iter_mut().filter(is_chat).count();
    assert_eq!(opened, 1, "every recorded chat opens with the entry");
    if let Some(content) = content {
        let notices = chat.notices.iter_mut().flat_map(|it| &mut it.entries);
        for entry in chat
            .opened
            .entries
            .iter_mut()
            .chain(notices)
            .filter(is_chat)
        {
            entry.content = content.as_object().unwrap().clone();
        }
    }
    let mut desk = Desk::new();
    desk.held.opened(&chat.opened);
    desk.take(Some(RECEIVED));
    look(&desk);
    for notice in &chat.notices {
        desk.held.noticed(notice);
        desk.take(Some(RECEIVED));
        look(&desk);
    }
}

fn goes_on(entry: &Entry) -> bool {
    matches!(entry.state, State::Writing | State::Running)
}

/// These recordings say no more in the entry than which call runs, so nothing
/// else may be said of the chat. The recorded contents are then put into it, also
/// where they don't fit what the rows do at that moment, which is when the rule
/// counts.
#[test]
fn the_line_at_the_end_never_contradicts_the_rows_above_it() {
    let states: Value = serde_json::from_str(STATES).unwrap();
    let (mut held_back, mut said) = (0, 0);
    for (chat, recorded) in CHATS {
        play(recorded, None, |desk| {
            let mut facts = desk.now.facts.clone();
            facts.runs = None;
            assert_eq!(facts, Facts::default(), "{chat}");
            assert_eq!(desk.line(), None, "{chat}");
        });
        for (name, content) in states.as_object().unwrap() {
            play(recorded, Some(content), |desk| {
                let rows = desk.held.runs(View::Full);
                let going = rows
                    .iter()
                    .flat_map(|run| &run.entries)
                    .any(|row| goes_on(row));
                let run = desk.now.last_run.as_ref().unwrap();
                let over = !matches!(run.state.as_str(), "active" | "paused");
                let words = run
                    .ending(RECEIVED, Zone::Utc, crate::Language::English)
                    .map(|line| line.words);
                if going && over {
                    assert_eq!(desk.line(), None, "{chat}, {name}");
                    held_back += usize::from(words.is_some());
                } else {
                    assert_eq!(desk.line(), words, "{chat}, {name}");
                    said += usize::from(words.is_some());
                }
            });
        }
    }
    assert!(held_back > 0 && said > 0, "{held_back}, {said}");
}

/// Where the entry names a call as running, that is the one whose row runs, from
/// the notice in which it begins to the one in which it ends.
#[test]
fn the_recorded_running_call_is_the_one_whose_row_runs() {
    let mut met = Vec::new();
    for (chat, recorded) in CHATS {
        play(recorded, None, |desk| {
            let rows = desk.held.runs(View::Full);
            let mut rows = rows.iter().flat_map(|run| &run.entries);
            let runs = rows.find(|row| row.state == State::Running);
            let key = runs.map(|row| row.content["callKey"].as_str().unwrap());
            let named = desk.now.running();
            assert_eq!(named.map(|call| &*call.call_key), key, "{chat}");
            if let Some((row, call)) = runs.zip(named) {
                assert_eq!(row.content["tool"], *call.tool);
                assert_eq!(row.content["schemaPin"].as_str(), call.pin.as_deref());
                assert_eq!(row.content["startedAtMs"].as_u64(), call.started_at_ms);
                met.push(chat);
            }
        });
    }
    assert_eq!(met, ["claude-code", "opencode2"]);
}

/// Each recorded call is named as running through its whole chat.
#[test]
fn no_call_is_named_as_running_once_its_row_has_ended() {
    let (mut named, mut ended) = (0, 0);
    for (chat, recorded) in CHATS {
        let mut calls = std::collections::BTreeMap::new();
        play(recorded, None, |desk| {
            for run in desk.held.runs(View::Full) {
                for row in run.entries.iter().filter(|row| row.kind == Kind::Call) {
                    let mut call = Value::Object(row.content.clone());
                    call["id"] = json!(row.id);
                    calls.insert(row.id.clone(), call);
                }
            }
        });
        for (id, call) in calls.iter().filter(|(_, call)| call["callKey"].is_string()) {
            let content = with(state("working"), "running", call.clone());
            play(recorded, Some(&content), |desk| {
                let Some(row) = desk.held.entry(id) else {
                    return;
                };
                let running = desk.now.running().is_some();
                assert_eq!(running, goes_on(row), "{chat}, {id}: {:?}", row.state);
                named += usize::from(running);
                ended += usize::from(!running);
            });
        }
    }
    assert!(named > 0 && ended > 0, "{named}, {ended}");
}
