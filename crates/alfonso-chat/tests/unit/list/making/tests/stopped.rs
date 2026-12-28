//! The words that the person stopped the Fonso at: the recorded chat of
//! `fixtures/chat-list-stopped-v2` on two devices, and made-up ones.

use super::*;

const SAYS: &str = "Stopped. The model didn’t get this part of the reply.";

/// What shows, by its key, with a mark before the words that no model gets.
fn keys(bench: &Bench) -> Vec<String> {
    let parts = bench.making.parts().iter();
    let key = |part: &steps::Part| match part.stopped {
        true => format!("stopped {}", part.key),
        false => part.key.to_string(),
    };
    parts.map(key).collect()
}

fn thought(state: State) -> Entry {
    let thought = entry("m#0", Kind::Thinking, 2, json!({"text": "Hm."}));
    in_state(thought, state)
}

/// Words that don't say whether they are final, as while they are written.
fn words(state: State) -> Entry {
    let words = entry("m#1", Kind::Passage, 3, json!({"text": "The second"}));
    in_state(words, state)
}

/// Holds the words with this key to standing by themselves at every level of
/// detail, marked, with the line right under them.
fn stands_at_every_level(bench: &Bench, key: &str) {
    for (level, list) in Level::ALL.into_iter().zip(&bench.lists) {
        let at = list.iter().position(|row| &*row.key == key);
        let at = at.unwrap_or_else(|| panic!("{key} at {}", level.name(crate::Language::English)));
        assert!(list[at].stopped && list[at].stretch.is_none());
        assert_eq!(*list[at + 1].key, *format!("{key}:stopped"));
        assert!(!list[at + 1].stopped);
    }
}

/// A recording's answers, by what happened when they came.
type Told = HashMap<String, Vec<Answer>>;

fn hears(told: &Told, bench: &mut Bench, step: &str) {
    for answer in &told[step] {
        let took = match answer.after {
            Some(_) => bench.held.noticed(answer),
            None => bench.held.opened(answer),
        };
        assert_eq!(took, Taken::Done, "{step}");
        bench.draw();
    }
}

#[test]
fn recorded_words_stay_until_the_chat_goes_on() {
    let told = fixture!("chat-list-stopped-v2/stopped.json");
    let told: Told = serde_json::from_str(told).unwrap();
    let hears = |bench: &mut Bench, step: &str| hears(&told, bench, step);
    let stopped = [
        "m1:person",
        "m2#k0:passage",
        "m3:person",
        "m4#k0:passage",
        "stopped m5-cut#k0:passage",
        "m5-cut#k0:passage:stopped",
    ];
    let goes_on = [
        "m1:person",
        "m2#k0:passage",
        "m3:person",
        "m4#k0:passage",
        "m5:person",
        "m6#k0:passage",
    ];

    let mut first = Bench::new();
    hears(&mut first, "opened");
    hears(&mut first, "written");
    assert!(keys(&first).iter().all(|key| !key.contains("stopped")));
    hears(&mut first, "stopped");
    let mut second = Bench::new();
    hears(&mut second, "secondDeviceOpened");
    for bench in [&first, &second] {
        assert_eq!(keys(bench), stopped);
        let Item::Said(said) = bench.item("m5-cut#k0:passage") else {
            panic!("the words");
        };
        assert_eq!(said.markdown, "The second part is");
        let Item::Line(line) = bench.item("m5-cut#k0:passage:stopped") else {
            panic!("the line");
        };
        assert_eq!((&*line.text, line.tone), (SAYS, LineTone::Quiet));
        stands_at_every_level(bench, "m5-cut#k0:passage");
    }

    hears(&mut first, "goesOn");
    hears(&mut second, "goesOnOnTheSecondDevice");
    for bench in [&first, &second] {
        assert_eq!(keys(bench), goes_on);
    }
}

/// What people stop most often: the Fonso's message to them.
#[test]
fn a_recorded_message_to_the_person_stays_as_it_was_stopped() {
    let told = fixture!("chat-list-stopped-v2/say.json");
    let told: Told = serde_json::from_str(told).unwrap();
    let mut bench = Bench::new();
    hears(&told, &mut bench, "opened");
    let before = keys(&bench);
    hears(&told, &mut bench, "written");
    let writing = [
        before.as_slice(),
        &["m4:person", "g1.9#0:say"].map(String::from),
    ]
    .concat();
    assert_eq!(keys(&bench), writing);

    hears(&told, &mut bench, "stopped");
    let stopped = ["m4:person", "stopped g1.9#0:say", "g1.9#0:say:stopped"];
    let stopped = [before.as_slice(), &stopped.map(String::from)].concat();
    assert_eq!(keys(&bench), stopped);
    let Item::Said(said) = bench.item("g1.9#0:say") else {
        panic!("the message");
    };
    assert_eq!(said.markdown, "One, two, three, fo");
    stands_at_every_level(&bench, "g1.9#0:say");

    hears(&told, &mut bench, "goesOn");
    let goes_on = ["m4:person", "m5:person"].map(String::from);
    assert_eq!(keys(&bench), [before.as_slice(), &goes_on].concat());
}

/// Plays a recorded chat and gives how each of its calls stands at the end: its
/// key, whether it failed, and the words at its row's end. A call that got no
/// answer is no failure at any moment, neither while the turn runs nor once it
/// is stored, although an error for the model stands beside it.
fn how_calls_ended(recorded: &str, unanswered: &[&str]) -> Vec<(bool, Option<String>)> {
    #[derive(serde::Deserialize)]
    struct Recorded {
        opened: Answer,
        notices: Vec<Answer>,
    }
    let told: Recorded = serde_json::from_str(recorded).unwrap();
    let calls = |bench: &Bench| -> Vec<(String, bool, Option<String>)> {
        let parts = bench.making.parts().iter();
        let calls = parts.filter_map(|part| match &part.what {
            Thing::Entry(entry) => {
                let items::Entry::Call(call) = &**entry else {
                    return None;
                };
                let says = match &call.trailing {
                    Some(items::Trailing::Text(note)) => Some(note.text.clone()),
                    _ => None,
                };
                Some((part.key.to_string(), call.failed, says))
            }
            Thing::Item(_) => None,
        });
        calls.collect()
    };
    let mut bench = Bench::new();
    assert_eq!(bench.held.opened(&told.opened), Taken::Done);
    bench.draw();
    let no_dividers = |bench: &Bench| {
        assert!(
            bench
                .making
                .things()
                .all(|thing| super::model_lines::divider(thing).is_none())
        );
    };
    no_dividers(&bench);
    for notice in &told.notices {
        assert_eq!(bench.held.noticed(notice), Taken::Done);
        bench.draw();
        no_dividers(&bench);
        for (key, failed, _) in calls(&bench) {
            let answered = !unanswered.iter().any(|call| key.contains(call));
            assert!(answered || !failed, "{key} failed at {:?}", notice.as_of);
        }
    }
    let calls = calls(&bench).into_iter();
    calls.map(|(_, failed, says)| (failed, says)).collect()
}

fn says(words: &str) -> Option<String> {
    Some(words.to_owned())
}

#[test]
fn only_a_call_that_answered_with_an_error_failed() {
    let told = fixture!("chat-list-stopped-call-v2/claude-code.json");
    assert_eq!(
        how_calls_ended(told, &["step_two", "held"]),
        [
            (false, None),
            (true, says("Failed")),
            (false, None),
            (false, says("Not run")),
            (false, says("Stopped")),
        ]
    );
}

/// Three calls at once: the read had ended when the person stopped the turn,
/// the command and the `say` had not.
#[test]
fn calls_at_once_end_each_in_its_own_way_when_the_turn_is_stopped() {
    let told = fixture!("chat-list-stopped-call-v2/model-runner.json");
    let ends = how_calls_ended(told, &[".8#1", ".8#3"]);
    assert_eq!(ends[..2], [(false, says("Stopped")), (false, None)]);
}

#[test]
fn the_line_stands_once_under_the_last_of_them() {
    let asks = person("p", 1, "Go");
    let mut bench = Bench::of(vec![asks, thought(State::Settled), words(State::Writing)]);
    assert_eq!(keys(&bench), ["p:person", "m#0:thinking", "m#1:passage"]);
    bench.notice(vec![thought(State::Stopped), words(State::Stopped)]);
    let both = [
        "p:person",
        "stopped m#0:thinking",
        "stopped m#1:passage",
        "m#1:passage:stopped",
    ];
    assert_eq!(keys(&bench), both);
    stands_at_every_level(&bench, "m#1:passage");

    bench.takes_back("m#1");
    let one = ["p:person", "stopped m#0:thinking", "m#0:thinking:stopped"];
    assert_eq!(keys(&bench), one);
    bench.takes_back("m#0");
    assert_eq!(keys(&bench), ["p:person"]);
}

/// Here the Fonso was stopped in what it said through `say`.
#[test]
fn a_message_that_waits_stands_under_the_line() {
    let said = say("s", 2, "Half of", Some(("p", "Go")));
    let said = in_state(said, State::Stopped);
    let waits = waiting("w", "Another way");
    let bench = Bench::of(vec![person("p", 1, "Go"), said, waits]);
    let keys = keys(&bench);
    let all = ["p:person", "stopped s:say", "s:say:stopped", "w:person"];
    assert_eq!(keys, all);
    stands_at_every_level(&bench, "s:say");
}

/// The turn that the person stopped says so itself at the chat's end. Where the
/// words it was stopped at show, their line has said it already.
#[test]
fn a_stop_is_told_once() {
    let ends = |cancelled: bool, words: &str| {
        let mut line = line("run-ending:r1".into(), LineTone::Stopped, words.into());
        line.cancelled = cancelled;
        Some(Arc::new(Item::Line(line)))
    };
    let mut bench = Bench::of(vec![person("p", 1, "Go"), words(State::Writing)]);
    // Both arrive at once.
    bench.ending = ends(true, "The reply was stopped before it finished.");
    bench.notice(vec![words(State::Stopped)]);
    let told = ["p:person", "stopped m#1:passage", "m#1:passage:stopped"];
    assert_eq!(keys(&bench), told);

    // Any other ending has something of its own to say.
    bench.ending = ends(false, "The reply was interrupted before it finished.");
    bench.draw();
    let both = [told.as_slice(), &["run-ending:r1"]].concat();
    assert_eq!(keys(&bench), both);

    // Without the words nothing else says it.
    bench.ending = ends(true, "The reply was stopped before it finished.");
    bench.takes_back("m#1");
    assert_eq!(keys(&bench), ["p:person", "run-ending:r1"]);
}

/// The person stopped it before a word had come.
#[test]
fn nothing_is_said_of_words_that_never_came() {
    let mut empty = words(State::Stopped);
    empty.content.insert("text".into(), "".into());
    let bench = Bench::of(vec![person("p", 1, "Go"), empty]);
    assert_eq!(keys(&bench), ["p:person"]);
}
