//! Chats that chance makes up, in which every rule has something to do. After
//! each change the things kept by cuts are held to the ones made anew.

use super::recorded::Dice;
use super::*;

/// One entry at a place of its own. The few names of asks and messages make
/// sure that entries meet.
pub(in crate::list) fn any(at: u32, dice: &mut Dice) -> Entry {
    let (id, other) = (format!("e{at}"), format!("e{}", 1 + dice.below(24)));
    let ask = format!("ask_{}", dice.below(2));
    let words = ["Yes.", "No.", "Later."][dice.below(3)];
    let mut made = match dice.below(12) {
        0 | 1 => person(&id, at, words),
        2 | 3 => say(&id, at, words, Some((&other, "that"))),
        4 | 5 => {
            // One of the last things a stored message holds.
            let mut said = reply(&format!("m{}#{at}", at / 5), at, words);
            let models = json!({"requested": "a", "answered": "b"});
            let step = json!({"modelFallback": models});
            said.content.insert("step".into(), step);
            said.id = id.clone();
            said
        }
        6 => {
            let asks = call(&id, at, "ask", json!({"question": "Ship it?"}));
            match dice.once_in(3) {
                true => asks,
                false => with_record(asks, json!({"action": "create", "askId": ask})),
            }
        }
        7 => {
            let more = json!({"action": "append", "id": ask, "text": words});
            call(&id, at, "ask", more)
        }
        8 => answered(&id, at, &ask, words),
        9 => entry(&id, Kind::Thinking, at, json!({"text": words})),
        10 => {
            let text = ["", words][dice.below(2)];
            entry(&id, Kind::Passage, at, json!({"text": text}))
        }
        _ => call(&id, at, "read", json!({"filePath": "/a.rs"})),
    };
    made.simple = dice.once_in(2);
    model_at_random(&mut made, dice);
    if dice.once_in(6) && made.kind == Kind::Person {
        made.place = format!("~{id}");
        made.state = State::Waiting;
    }
    made
}

pub(in crate::list) fn model_at_random(entry: &mut Entry, dice: &mut Dice) {
    if !matches!(
        entry.kind,
        Kind::Say | Kind::Passage | Kind::Thinking | Kind::Call
    ) || entry.state == State::Writing
    {
        return;
    }
    let model = [None, Some("alpha"), Some("beta"), Some("gamma")][dice.below(4)];
    if let Some(model) = model {
        let step = entry.content.entry("step").or_insert_with(|| json!({}));
        step["model"] = json!({"provider": "test", "model": model});
        if step.get("modelFallback").is_some() {
            // These fallback entries can be interleaved with other replies.
            // Give each stamped one a step of its own.
            entry.message = Some(entry.id.clone());
            step["modelFallback"] =
                json!({"requested": "test/beta", "answered": format!("test/{model}")});
        }
    }
}

#[test]
fn whatever_changes_the_things_are_those_of_the_chat_made_anew() {
    for case in 0..120 {
        let mut dice = Dice::new(case);
        let begins = (1..=24).filter(|_| dice.once_in(2)).collect::<Vec<_>>();
        let begins = begins.into_iter().map(|at| any(at, &mut dice)).collect();
        let mut bench = Bench::of(begins);
        for _ in 0..40 {
            match dice.below(8) {
                0..=3 => {
                    let count = 1 + dice.below(3);
                    let mut new: Vec<Entry> = Vec::new();
                    for _ in 0..count {
                        let one = any(1 + dice.below(24) as u32, &mut dice);
                        if new.iter().all(|other| other.id != one.id) {
                            new.push(one);
                        }
                    }
                    bench.notice(new);
                }
                4 | 5 => {
                    bench.takes_back(&format!("e{}", 1 + dice.below(24)));
                }
                6 => {
                    let ask = format!("ask_{}", dice.below(2));
                    let stands = [Standing::Open, Standing::NotFiled, Standing::Checking];
                    let stands = stands[dice.below(3)].clone();
                    bench.app.asks.insert(ask.clone(), stands);
                    if dice.once_in(2) {
                        bench.heard(About::Standing, &[&ask]);
                    } else {
                        bench.ask_again(&[About::Standing]);
                    }
                }
                _ => {
                    bench.view = [View::Full, View::Simple][dice.below(2)];
                    bench.draw();
                }
            }
        }
    }
}

/// Commands in the background and the calls about them come and go in any
/// order, and each call is named as in the chat made anew.
#[test]
fn whatever_comes_first_a_call_is_named_after_its_command() {
    let any = |at: u32, dice: &mut Dice| {
        let id = format!("e{at}");
        let task = ["t1", "t2", "t3"][dice.below(3)];
        if dice.once_in(2) {
            return in_background(&id, at, task, ["", "Tests", "A build"][dice.below(3)]);
        }
        let tool = ["bash_watch", "bash_status"][dice.below(2)];
        call(&id, at, tool, json!({"taskId": task}))
    };
    let mut named = 0;
    for case in 0..60 {
        let mut dice = Dice::new(case);
        let mut bench = Bench::of(vec![any(1, &mut dice)]);
        for _ in 0..30 {
            let at = 1 + dice.below(12) as u32;
            if dice.once_in(4) {
                bench.takes_back(&format!("e{at}"));
            } else {
                bench.notice(vec![any(at, &mut dice)]);
            }
            named += bench
                .making
                .rows
                .iter()
                .filter(|row| row.stands.command.is_some())
                .count();
        }
    }
    assert!(named > 100, "{named} calls had a command to be named after");
}
