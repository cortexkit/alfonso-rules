//! What the line at the chat's end says while a turn goes on: the newest step, or
//! "Thinking" before the first.

use super::words::line_in;
use super::*;
use crate::Language;
use crate::list::making::tests::{App, setting};

fn line(desk: &Desk) -> String {
    line_in(desk, &setting(), &App::default())
}

/// A row of the turn `turn`. Its place is its number.
fn row(id: u32, kind: &str, turn: &str, state: &str, content: Value) -> Value {
    json!({
        "id": format!("e{id}"), "kind": kind, "place": format!("{id:04}"), "rev": id,
        "turn": turn, "state": state, "content": content,
    })
}

/// What the member `running` says of a call, and the call's row has as its content.
fn reads(id: u32, file: &str) -> Value {
    json!({
        "id": format!("e{id}"), "callKey": format!("ck{id}"), "tool": "read",
        "input": {"path": format!("src/{file}")},
    })
}

fn call(id: u32, turn: &str, state: &str, content: &Value) -> Value {
    row(id, "call", turn, state, content.clone())
}

fn thinks(id: u32, turn: &str) -> Value {
    row(id, "thinking", turn, "writing", json!({"text": "Hm"}))
}

/// The chat works in `run`, and `call` is the one it names as running.
fn works_in(run: &str, call: Option<&Value>) -> Value {
    let last_run = json!({"runId": run, "state": "active"});
    with(works(call), "lastRun", last_run)
}

/// The recorded chat at work names a call. Here it names this one, or none.
fn works(call: Option<&Value>) -> Value {
    with(state("working"), "running", json!(call))
}

fn ended(run: &str) -> Value {
    let last_run = json!({"runId": run, "state": "completed"});
    with(state("done"), "lastRun", last_run)
}

/// One chat over many notices of its watch.
struct Watch {
    desk: Desk,
    as_of: u64,
}

impl Watch {
    fn open(content: &Value, entries: &[Value]) -> Self {
        let mut desk = Desk::new();
        desk.tell(content, entries, Some(RECEIVED));
        Self { desk, as_of: 1 }
    }

    /// The watch says that these are new or changed, and says whether anything can
    /// look different.
    fn notice(&mut self, content: Option<&Value>, mut entries: Vec<Value>) -> bool {
        self.as_of += 1;
        entries.extend(content.map(|content| {
            json!({"id": "chat", "kind": "chat", "place": "~~", "simple": true, "content": content})
        }));
        for entry in &mut entries {
            entry["rev"] = json!(self.as_of);
        }
        let notice = json!({
            "log": "one", "asOf": self.as_of, "after": self.as_of - 1, "entries": entries,
        });
        let notice: Answer = serde_json::from_value(notice).unwrap();
        let taken = self.desk.held.noticed(&notice);
        assert_eq!(taken, occipital_chat_list::Taken::Done);
        self.desk.take(Some(RECEIVED))
    }

    #[track_caller]
    fn says(&self, words: &str) {
        assert_eq!(line(&self.desk), words);
    }
}

#[test]
fn the_line_keeps_the_newest_step_until_the_next_one_begins_or_the_run_ends() {
    let (first, second) = (reads(2, "fold.rs"), reads(5, "tally.rs"));
    let mut chat = Watch::open(&works_in("r1", None), &[thinks(1, "r1")]);
    chat.says("Thinking");
    // Its input still comes, so the step hasn't begun.
    chat.notice(None, vec![call(2, "r1", "writing", &first)]);
    chat.says("Thinking");

    let begun = call(2, "r1", "running", &first);
    assert!(chat.notice(Some(&works_in("r1", Some(&first))), vec![begun]));
    chat.says("Reading fold.rs");
    assert!(chat.desk.now.running().is_some());

    let over = call(2, "r1", "settled", &first);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    chat.says("Reading fold.rs");
    assert_eq!(chat.desk.now.running(), None, "it runs no more");
    // Nothing about the line is different while the Fonso thinks and writes.
    assert!(!chat.notice(None, vec![thinks(3, "r1")]));
    let writes = row(4, "passage", "r1", "writing", json!({"text": "I see."}));
    assert!(!chat.notice(None, vec![writes]));
    chat.says("Reading fold.rs");

    let begun = call(5, "r1", "running", &second);
    assert!(chat.notice(Some(&works_in("r1", Some(&second))), vec![begun]));
    chat.says("Reading tally.rs");
    let over = call(5, "r1", "settled", &second);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    chat.says("Reading tally.rs");

    assert!(chat.notice(Some(&ended("r1")), vec![]));
    chat.says("Thinking");
    assert_eq!(chat.desk.now.newest_step(), None);

    let asked = row(6, "person", "r2", "settled", json!({"text": "And now?"}));
    chat.notice(Some(&works_in("r2", None)), vec![asked]);
    chat.says("Thinking");
}

/// The Simple view has no row of it.
#[test]
fn a_step_is_kept_without_its_row() {
    let call = reads(2, "fold.rs");
    let mut desk = Desk::of(&works_in("r1", Some(&call)));
    desk.view = View::Simple;
    desk.tell(&works_in("r1", None), &[], None);
    assert_eq!(line(&desk), "Reading fold.rs");
    // The next run comes without a word of the end of this one.
    assert!(desk.tell(&works_in("r2", None), &[], None));
    assert_eq!(line(&desk), "Thinking");
}

/// A chat works already before it says which run it is in.
#[test]
fn a_step_from_before_the_run_was_told_belongs_to_that_run() {
    let call = reads(2, "fold.rs");
    let busy = |call: Option<&Value>| {
        let mut content = ended("r1");
        content["activity"] = state("working")["activity"].clone();
        match call {
            Some(call) => with(content, "running", call.clone()),
            None => content,
        }
    };
    let mut desk = Desk::of(&busy(None));
    desk.tell(&busy(Some(&call)), &[], None);
    desk.tell(&busy(None), &[], None);
    assert_eq!(line(&desk), "Reading fold.rs");
    desk.tell(&works_in("r2", None), &[], None);
    assert_eq!(line(&desk), "Reading fold.rs");
    desk.tell(&works_in("r3", None), &[], None);
    assert_eq!(line(&desk), "Thinking");
}

/// A chat may name a call as running for longer than the call's run goes on.
#[test]
fn a_call_of_the_run_before_is_no_step_of_the_next_one() {
    let call = reads(2, "fold.rs");
    let mut desk = Desk::of(&works_in("r1", Some(&call)));
    let mut stale = with(ended("r1"), "running", call.clone());
    stale["activity"] = state("working")["activity"].clone();
    desk.tell(&stale, &[], None);
    desk.tell(&works_in("r2", Some(&call)), &[], None);
    desk.tell(&works_in("r2", None), &[], None);
    assert_eq!(line(&desk), "Thinking");
}

#[test]
fn a_chat_opened_in_the_middle_takes_the_newest_call_of_the_turn() {
    let rows = [
        call(1, "r1", "settled", &reads(1, "old.rs")),
        row(2, "person", "r2", "settled", json!({"text": "Go on"})),
        call(3, "r2", "settled", &reads(3, "fold.rs")),
        call(4, "r2", "failed", &reads(4, "tally.rs")),
        thinks(5, "r2"),
    ];
    let mut desk = Desk::new();
    assert!(desk.tell(&works_in("r2", None), &rows, None));
    assert_eq!(line(&desk), "Reading tally.rs");
    assert_eq!(desk.now.running(), None);

    // The Simple view has no rows of calls, whether the list holds them or not.
    let mut desk = Desk::new();
    desk.view = View::Simple;
    desk.tell(&works_in("r2", None), &rows, None);
    assert_eq!(line(&desk), "Thinking");
    // The card of a question is all it has, and other steps can have followed.
    let mut asks = json!({"callKey": "ck3", "tool": "ask", "input": {"question": "Now?"}});
    asks = call(3, "r2", "settled", &asks);
    asks["simple"] = json!(true);
    let mut simple = serde_json::to_value(answer(&works_in("r2", None), &[asks])).unwrap();
    simple["view"] = json!("simple");
    let mut desk = Desk::new();
    desk.view = View::Simple;
    desk.held.opened(&serde_json::from_value(simple).unwrap());
    desk.take(None);
    assert_eq!(line(&desk), "Thinking");

    // The turn before has calls, and this one has none yet.
    let mut desk = Desk::new();
    desk.tell(&works_in("r2", None), &rows[..2], None);
    assert_eq!(line(&desk), "Thinking");

    // Rows that don't name their turn: it begins below the person's message.
    let unnamed = |rows: &[Value]| {
        let mut rows = rows.to_vec();
        for row in &mut rows {
            row.as_object_mut().unwrap().remove("turn");
        }
        let mut desk = Desk::new();
        desk.tell(&works_in("r2", None), &rows, None);
        line(&desk)
    };
    assert_eq!(unnamed(&rows[..2]), "Thinking");
    assert_eq!(unnamed(&rows[..3]), "Reading fold.rs");
}

#[test]
fn a_step_between_two_notices_is_the_newest_one() {
    let first = reads(1, "fold.rs");
    let rows = [call(1, "r1", "running", &first)];
    let mut chat = Watch::open(&works_in("r1", Some(&first)), &rows);
    let over = |id, file| call(id, "r1", "settled", &reads(id, file));
    let news = vec![over(1, "fold.rs"), over(2, "tally.rs")];
    chat.notice(Some(&works_in("r1", None)), news);
    chat.says("Reading tally.rs");
    // It was there while its input came, and is over by the next notice.
    let begins = call(3, "r1", "writing", &reads(3, "list.rs"));
    assert!(!chat.notice(None, vec![begins]));
    assert!(chat.notice(None, vec![over(3, "list.rs")]));
    chat.says("Reading list.rs");
}

#[test]
fn a_late_record_makes_the_words_better_and_never_a_result() {
    let mut app = App::default();
    app.names
        .insert("agent_a1a1a1a1a1a1a1a1".into(), "WREN".into());
    let answers = json!({
        "id": "e1", "callKey": "ck1", "tool": "peer_send",
        "input": {"reply_to_pmid": "pm_1", "message": "Fine."},
    });
    let rows = [call(1, "r1", "running", &answers)];
    let mut chat = Watch::open(&works_in("r1", Some(&answers)), &rows);
    chat.says("Writing to another Fonso");
    let over = call(1, "r1", "settled", &answers);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    let record = json!({"outcome": "success", "toAgent": "agent_a1a1a1a1a1a1a1a1"});
    let recorded = call(1, "r1", "settled", &with(answers, "record", record));
    assert!(chat.notice(None, vec![recorded]));
    chat.says("Writing to another Fonso");
    assert_eq!(line_in(&chat.desk, &setting(), &app), "Writing to WREN");

    // The view's words, too, stay in the running form.
    struct Seen(Value);
    impl CallFacts for Seen {
        fn summary(&self, _: &str) -> Option<&Value> {
            Some(&self.0)
        }
        fn record(&self, _: &str) -> Option<&Value> {
            None
        }
        fn start(&self, _: &str) -> Option<&Value> {
            None
        }
    }
    let seen = Seen(json!([{
        "kind": "read", "verb": "Read", "now": "Reading", "one": "file", "many": "files",
        "what": {"field": "path", "form": "file_name"},
    }]));
    let bare = json!({"id": "e2", "callKey": "ck2", "tool": "read", "schemaPin": "tp1:read:a:1"});
    let begun = call(2, "r1", "running", &bare);
    chat.notice(Some(&works_in("r1", Some(&bare))), vec![begun]);
    chat.says("Reading a file");
    let record = json!({"outcome": "success", "path": "src/fold.rs", "lines": 40});
    let over = call(2, "r1", "settled", &with(bare, "record", record));
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    let now = &chat.desk.now;
    let words = moving_words(now.newest_step(), &now.call_facts(&seen), Language::English);
    assert_eq!(words, "Reading fold.rs");
}

#[test]
fn a_call_that_failed_or_was_declined_keeps_its_words() {
    let read = reads(1, "fold.rs");
    for (state, why) in [("failed", ""), ("unanswered", "denied_by_person")] {
        let rows = [call(1, "r1", "running", &read)];
        let mut chat = Watch::open(&works_in("r1", Some(&read)), &rows);
        let content = with(read.clone(), "unanswered", json!(why));
        let over = call(1, "r1", state, &content);
        chat.notice(Some(&works_in("r1", None)), vec![over]);
        chat.says("Reading fold.rs");
    }
}

/// An answer can begin before the message that it answers has its number. Until then both stand below everything stored, and a number
/// sorts above that.
#[test]
fn a_step_that_gets_its_number_later_doesnt_hide_the_next_one() {
    let (first, second) = (reads(2, "fold.rs"), reads(5, "tally.rs"));
    let mut early = call(2, "r1", "running", &first);
    early["place"] = json!("~001798698153037.00000");
    // Older than each notice of the watch.
    early["rev"] = json!(1);
    let older = row(1, "passage", "r0", "settled", json!({"text": "Done."}));
    let mut chat = Watch::open(&works_in("r1", Some(&first)), &[older, early]);
    chat.says("Reading fold.rs");

    let over = call(2, "r1", "settled", &first);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    chat.says("Reading fold.rs");
    let next = call(5, "r1", "settled", &second);
    chat.notice(None, vec![next]);
    chat.says("Reading tally.rs");
}

/// The chat names the lowest one that runs.
#[test]
fn of_several_calls_at_once_the_one_named_last_stays() {
    let (upper, lower) = (reads(1, "fold.rs"), reads(2, "tally.rs"));
    let rows = [
        call(1, "r1", "running", &upper),
        call(2, "r1", "running", &lower),
    ];
    let mut chat = Watch::open(&works_in("r1", Some(&lower)), &rows);
    chat.says("Reading tally.rs");
    let over = call(2, "r1", "settled", &lower);
    chat.notice(Some(&works_in("r1", Some(&upper))), vec![over]);
    chat.says("Reading fold.rs");
    let over = call(1, "r1", "settled", &upper);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    chat.says("Reading fold.rs");
    // What comes to the other one later makes it no newer step.
    let record = json!({"outcome": "success"});
    let recorded = call(2, "r1", "settled", &with(lower, "record", record));
    assert!(!chat.notice(None, vec![recorded]));
    chat.says("Reading fold.rs");
}

#[test]
fn a_turn_goes_on_after_a_pause_with_the_step_it_had() {
    let read = reads(1, "fold.rs");
    let mut chat = Watch::open(
        &works_in("r1", Some(&read)),
        &[call(1, "r1", "running", &read)],
    );
    let over = call(1, "r1", "settled", &read);
    chat.notice(Some(&works_in("r1", None)), vec![over]);
    let limit = json!({
        "runId": "r1", "state": "paused", "reason": "account_limit", "resumeNotBeforeMs": 90,
    });
    chat.notice(Some(&with(works(None), "lastRun", limit)), vec![]);
    assert!(!chat.desk.now.works());
    assert_eq!(chat.desk.now.newest_step(), None);
    assert!(chat.notice(Some(&works_in("r1", None)), vec![]));
    chat.says("Reading fold.rs");
}

#[test]
fn a_call_that_cant_be_read_is_as_one_that_isnt_named() {
    let read = reads(1, "fold.rs");
    let broken = json!({"id": "e2", "tool": 7});
    let mut chat = Watch::open(&works_in("r1", Some(&broken)), &[]);
    chat.says("Thinking");
    chat.notice(Some(&works_in("r1", Some(&read))), vec![]);
    chat.notice(Some(&works_in("r1", Some(&broken))), vec![]);
    chat.says("Reading fold.rs");
    // Its row can be read, and says that it is the newest step.
    let row = call(2, "r1", "running", &reads(2, "tally.rs"));
    assert!(chat.notice(None, vec![row]));
    chat.says("Reading tally.rs");
    assert_eq!(chat.desk.now.running(), None);
}

/// What the chat says of the last call once none runs: everything but the input.
fn last_call(content: Value, call: &Value) -> Value {
    let mut call = call.clone();
    call.as_object_mut().unwrap().remove("input");
    with(content, "lastCall", call)
}

#[test]
fn a_chat_opened_in_the_middle_takes_the_last_call_that_it_names() {
    let says = with(works_in("r1", None), "activity", json!({"state": "busy"}));
    let writes = json!({"id": "e3", "callKey": "ck3", "tool": "say"});
    let rows = [
        call(1, "r1", "settled", &reads(1, "fold.rs")),
        call(2, "r1", "settled", &reads(2, "tally.rs")),
    ];
    let opened = |content: &Value, rows: &[Value], view| {
        let mut desk = Desk::new();
        desk.view = view;
        desk.tell(content, rows, None);
        line(&desk)
    };
    // The Simple view, too, though it has no row of it.
    for view in [View::Full, View::Simple] {
        let content = last_call(says.clone(), &writes);
        assert_eq!(opened(&content, &rows, view), "Writing to you");
    }
    // What it was given stands on its row.
    let content = last_call(says.clone(), &reads(1, "fold.rs"));
    assert_eq!(opened(&content, &rows, View::Full), "Reading fold.rs");
    assert_eq!(opened(&content, &[], View::Simple), "Reading a file");
    // The rows are left where the chat doesn't know the tool.
    let nameless = json!({"id": "e1", "callKey": "ck1"});
    let content = last_call(says, &nameless);
    let logged = capture(|| {
        assert_eq!(opened(&content, &rows, View::Full), "Reading tally.rs");
        assert_eq!(opened(&content, &[], View::Simple), "Thinking");
    });
    assert_eq!(logged, Vec::<String>::new());
}

#[test]
fn what_was_seen_here_goes_before_what_the_chat_says_was_last() {
    let (seen, other) = (reads(1, "fold.rs"), reads(2, "tally.rs"));
    let mut desk = Desk::of(&works_in("r1", Some(&seen)));
    // It has the input, which the chat doesn't say again.
    desk.tell(&last_call(works_in("r1", None), &seen), &[], None);
    assert_eq!(line(&desk), "Reading fold.rs");
    // Nothing that shows is different when the chat names another one.
    assert!(!desk.tell(&last_call(works_in("r1", None), &other), &[], None));
    assert_eq!(line(&desk), "Reading fold.rs");
    // In the next run, and once this one is over, it counts for nothing.
    let next = json!({"id": "e3", "callKey": "ck3", "tool": "say"});
    desk.tell(&last_call(works_in("r2", None), &next), &[], None);
    assert_eq!(line(&desk), "Writing to you");
    desk.tell(&ended("r2"), &[], None);
    assert_eq!(line(&desk), "Thinking");
}

/// One that is only known from the chat gives way when the chat names a newer one.
#[test]
fn the_chat_can_name_a_newer_last_call_and_say_more_of_it() {
    let writes = json!({"id": "e1", "callKey": "ck1", "tool": "say"});
    let mut desk = Desk::of(&last_call(works_in("r1", None), &writes));
    assert_eq!(line(&desk), "Writing to you");
    let asks = json!({"id": "e2", "callKey": "ck2", "tool": "ask"});
    assert!(desk.tell(&last_call(works_in("r1", None), &asks), &[], None));
    assert_eq!(line(&desk), "Asking a question");
    let filed = with(
        asks,
        "record",
        json!({"action": "create", "askId": "ask_1"}),
    );
    assert!(desk.tell(&last_call(works_in("r1", None), &filed), &[], None));
    assert_eq!(line(&desk), "Asking you");
}

#[test]
fn a_last_call_that_cant_be_read_hides_nothing_and_is_logged_once() {
    let broken = with(works_in("r1", None), "lastCall", json!(7));
    let mut desk = Desk::new();
    let logged = capture(|| {
        desk.tell(&broken, &[], None);
        desk.tell(&with(broken.clone(), "rev", json!(2)), &[], None);
    });
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert!(logged[0].contains("`lastCall`"), "{logged:?}");
    assert!(desk.now.works());
    assert_eq!(line(&desk), "Thinking");
}

/// The recordings of a chat that names its last call. A turn is open in them as
/// long as the chat names one of the two.
#[test]
fn a_recorded_last_call_is_the_step_for_who_watched_and_for_who_comes_then() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut met = 0;
    for set in ["chat-list-played-draft-7", "chat-list-stopped-call-v3"] {
        for file in std::fs::read_dir(root.join(set)).unwrap() {
            let path = file.unwrap().path();
            let chat = std::fs::read_to_string(&path).unwrap();
            let mut chat: Recorded = serde_json::from_str(&chat).unwrap();
            let entries = |answer: &mut Answer| {
                for entry in &mut answer.entries {
                    if entry.kind != Kind::Chat {
                        continue;
                    }
                    let named =
                        ["running", "lastCall"].map(|name| entry.content.contains_key(name));
                    let turn = if named.contains(&true) {
                        works_in("r1", None)
                    } else {
                        ended("r1")
                    };
                    let own = std::mem::take(&mut entry.content);
                    entry.content = turn.as_object().unwrap().clone();
                    entry.content.extend(own);
                }
            };
            entries(&mut chat.opened);
            chat.notices.iter_mut().for_each(entries);

            let mut watched = Desk::new();
            watched.held.opened(&chat.opened);
            watched.take(None);
            for notice in &chat.notices {
                watched.held.noticed(notice);
                watched.take(None);
                let content = &watched.held.chat().unwrap().content;
                let named = |name: &str| content.get(name)?["callKey"].as_str();
                let key = named("running").or(named("lastCall"));
                let step = |desk: &Desk| {
                    let step = desk.now.newest_step();
                    step.map(|step| step.call_key.clone())
                };
                assert_eq!(step(&watched).as_deref(), key, "{}", path.display());
                let content = Value::Object(content.clone());
                assert_eq!(step(&Desk::of(&content)).as_deref(), key);
                met += usize::from(named("lastCall").is_some());
            }
        }
    }
    assert!(met > 12, "{met}");
}

/// The input can come after the call has begun.
#[test]
fn a_running_call_that_gets_its_input_is_a_change() {
    let bare = json!({"callKey": "ck1", "tool": "read"});
    let mut desk = Desk::of(&works_in("r1", Some(&bare)));
    assert_eq!(line(&desk), "Reading a file");
    let whole = with(bare, "arguments", json!("{\"path\":\"src/fold.rs\"}"));
    assert!(desk.tell(&works_in("r1", Some(&whole)), &[], None));
    assert_eq!(line(&desk), "Reading fold.rs");
}
