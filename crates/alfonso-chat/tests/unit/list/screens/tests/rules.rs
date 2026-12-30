//! The other rules, each by its number.

use super::*;
use crate::ask_calls::Standing;
use crate::list::follow::Failure;
use crate::list::making::tests::with_record;
use crate::rows::steps::Thing;

fn talk() -> Vec<Entry> {
    vec![
        simple(person("p", 1, "Go")),
        call("c", 2, "read", json!({"filePath": "/a.rs"})),
        simple(reply("r", 3, "Done.")),
    ]
}

fn keys(desk: &Desk, screen: u64) -> Vec<String> {
    let parts = desk.drawn(screen).shown().making().parts().iter();
    parts.map(|part| part.key.to_string()).collect()
}

fn says(desk: &Desk, screen: u64, key: &str) -> String {
    let parts = desk.drawn(screen).shown().making().parts();
    match parts.get(key).map(|part| &part.what) {
        Some(Thing::Item(item)) => format!("{item:?}"),
        other => panic!("{key} is {other:?}"),
    }
}

#[test]
fn rule_1_screens_that_draw_the_same_share_one() {
    let mut desk = Desk::of(talk());
    desk.shows(1, "a", Level::Activity, Part::End);
    desk.shows(2, "a", Level::Activity, Part::End);
    desk.shows(3, "a", Level::Conversation, Part::End);
    let all = [Screen(1), Screen(2), Screen(3)];
    assert_eq!(desk.passes().changed, all);
    assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)));
    assert!(!std::ptr::eq(desk.drawn(1), desk.drawn(3)));

    // A thought is paced while one of them draws it in full.
    let thought = |id: &str, at| {
        let thought = json!({"text": "Some words that take their time "});
        in_state(entry(id, Kind::Thinking, at, thought), State::Writing)
    };
    desk.changes(vec![thought("t", 4)]);
    assert_eq!(desk.polls().due, None);
    desk.changes(vec![in_state(thought("t", 4), State::Settled)]);
    desk.shows(2, "a", Level::Everything, Part::End);
    desk.polls();
    assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)));
    desk.changes(vec![thought("u", 5)]);
    assert!(desk.polls().due.is_some());
    desk.leaves(2);
    desk.panes.remove(&Screen(2));
    assert_eq!(desk.polls().due, None, "nobody waits for its words");
}

/// The line about the end of a turn and its last call come in one notice, and
/// stand there after one pass.
#[test]
fn rule_2_the_line_at_the_end_and_the_rows_are_of_one_state() {
    let mut entries = talk();
    entries.push(stands("working"));
    let mut desk = Desk::of(entries);
    desk.known().ending = Some(ended("It failed."));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    assert!(desk.drawn(1).works());
    assert!(desk.screens.now(&chat("a")).unwrap().in_turn());

    let last = call("d", 4, "read", json!({"filePath": "/b.rs"}));
    desk.changes(vec![last, stands("stopped-by-an-error")]);
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert!(!desk.drawn(1).works());
    assert_eq!(keys(&desk, 1)[3..], ["d:call", "ended"]);

    // While its last words come in, the Fonso still works, and no line says
    // that it ended.
    desk.changes(vec![stands("working")]);
    desk.polls();
    let words = reply("s", 5, "Some words that take their time to come in.");
    desk.changes(vec![words, stands("stopped-by-an-error")]);
    let mut frames = 0;
    while desk.polls().due.is_some() {
        assert!(desk.drawn(1).works());
        assert!(!keys(&desk, 1).contains(&"ended".to_owned()));
        frames += 1;
    }
    assert!(frames > 3, "{frames}");
    assert!(!desk.drawn(1).works());
    assert_eq!(keys(&desk, 1).last().unwrap(), "ended");
}

/// An account at its limit: the line says until when, and nothing below it says that the Fonso works meanwhile. When the run goes on, it does.
#[test]
fn rule_2_nothing_works_while_the_line_at_the_end_says_that_it_waits() {
    let chat_entry = |run: serde_json::Value| {
        let mut chat = stands("working");
        chat.content["lastRun"] = run;
        chat
    };
    let mut entries = talk();
    entries.push(stands("working"));
    let mut desk = Desk::of(entries);
    desk.known().ending = Some(ended("Paused: the account’s usage limit was reached."));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    assert!(desk.drawn(1).works());

    desk.changes(vec![chat_entry(json!({
        "runId": "r1", "state": "paused", "reason": "account_limit",
        "awaits": {"party": "runner", "reason": "account_limit", "sinceMs": 1, "nextMs": 99_000_000},
    }))]);
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert!(!desk.drawn(1).works());
    // The turn is still open, so whatever asks for that gets the same as before.
    let now = desk.screens.now(&chat("a")).unwrap();
    assert!(now.busy() && now.in_turn());

    desk.changes(vec![stands("working")]);
    desk.polls();
    assert!(desk.drawn(1).works());
}

/// A change of how the chat stands is one for its screens, whatever they draw.
#[test]
fn rule_2_every_screen_of_a_chat_is_told_how_it_stands() {
    let mut desk = Desk::of(history(60));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.goes(2, "a", Level::Everything, "h20");
    desk.polls();
    desk.changes(vec![stands("working")]);
    assert_eq!(desk.polls().changed, [Screen(1), Screen(2)]);
    assert_eq!(desk.polls().changed, []);
}

/// The app doesn't say so when one of these changes: a pass compares them.
#[test]
fn rule_3_what_the_app_knows_beside_a_chat_is_compared() {
    let mut desk = Desk::of(talk());
    desk.changes(vec![stands("stopped-by-an-error")]);
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    desk.known().unsent = vec![unsent("u", "Hurry")];
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert_eq!(keys(&desk, 1).last().unwrap(), "u:person");
    desk.known().ending = Some(ended("It failed."));
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert!(keys(&desk, 1).contains(&"ended".to_owned()));
    let before = says(&desk, 1, "p:person");
    desk.known().setting.now += 24 * 60 * 60 * 1_000;
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert_ne!(says(&desk, 1, "p:person"), before, "it has its day now");
    assert_eq!(desk.polls().changed, []);
}

#[test]
fn a_queue_entry_from_another_device_counts_down_without_new_chat_data() {
    let mut queued = crate::list::making::tests::waiting("q1", "Please check.");
    queued.content.insert(
        "awaits".into(),
        json!({
            "party": "runner", "reason": "account_limit", "sinceMs": 0, "nextMs": 600_000,
            "poolReset": {"accounts": 2, "resetsAtMs": 65_000, "limitWindow": "five_hour"}
        }),
    );
    let mut desk = Desk::of(vec![simple(person("p", 1, "Hello")), queued]);
    desk.known().setting.now = 0;
    desk.shows(1, "a", Level::Everything, Part::End);
    assert_eq!(desk.passes().due, Some(Duration::from_millis(5_001)));
    assert!(says(&desk, 1, "q1:person").contains("Next account reset in 1 min."));
    let before = says(&desk, 1, "p:person");
    desk.now += Duration::from_secs(5);
    desk.known().setting.now = 5_000;
    let early = desk.passes();
    assert!(early.changed.is_empty());
    assert_eq!(early.due, Some(Duration::from_millis(1)));
    desk.now += Duration::from_secs(2);
    desk.known().setting.now = 7_000;
    let due = desk.passes();
    assert_eq!(due.changed, [Screen(1)]);
    assert_eq!(due.due, Some(Duration::from_secs(58)));
    assert!(says(&desk, 1, "q1:person").contains("Next account reset in under a minute."));
    assert_eq!(says(&desk, 1, "p:person"), before);
}

#[test]
fn rule_4_both_ends_and_the_two_parts_left_last_stay_until_the_chat_is_forgotten() {
    let mut desk = Desk::of(history(200));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Conversation, Part::End);
    desk.polls();
    let mut numbers = Vec::new();
    for id in ["h20", "h60", "h100", "h140"] {
        desk.goes(3, "a", Level::Everything, id);
        numbers.push(desk.drawn(3).id);
    }
    let ends = [1, 2].map(|screen| desk.drawn(screen).id);
    let draws = [1, 2, 3].map(|at| desk.screens.draws(Screen(at)).unwrap().clone());
    for screen in [1, 2, 3] {
        desk.leaves(screen);
    }
    let stays = |desk: &Desk| -> BTreeSet<u64> {
        let drawn = desk.screens.chats[&Reading::own(&chat("a"))].drawn.iter();
        drawn.map(|drawn| drawn.id).collect()
    };
    let expected: BTreeSet<u64> = ends.into_iter().chain([numbers[2], numbers[3]]).collect();
    assert_eq!(stays(&desk), expected);
    for (screen, draws) in (1..).zip(draws) {
        desk.returns(screen, draws);
    }
    desk.passes();
    assert_eq!([1, 2].map(|screen| desk.drawn(screen).id), ends);
    assert_eq!(desk.drawn(3).id, numbers[3]);

    // With it goes everything that was made of it.
    desk.panes.clear();
    for screen in [1, 2, 3] {
        desk.leaves(screen);
    }
    for at in 0..5 {
        let name = format!("b{at}");
        desk.has(&name, Computer::new(history(5)));
        desk.shows(4, &name, Level::Everything, Part::End);
        desk.passes();
    }
    assert!(desk.chats.of(&chat("a")).is_none());
    assert!(!desk.screens.chats.contains_key(&Reading::own(&chat("a"))));
    assert!(desk.screens.now(&chat("a")).is_none());
    assert_eq!(desk.screens.chats.len(), 5);
}

#[test]
fn rule_4_a_chat_nobody_has_shown_for_five_minutes_is_drawn_anew() {
    let mut desk = Desk::of(talk());
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let draws = desk.screens.draws(Screen(1)).unwrap().clone();
    let before = keys(&desk, 1);
    let start = desk.now;
    let gone = |desk: &mut Desk, seconds| {
        let now = start + Duration::from_secs(seconds);
        desk.screens.forget_unseen(now)
    };
    assert_eq!(gone(&mut desk, 1_000), [], "a screen shows it");
    desk.leaves(1);
    assert_eq!(gone(&mut desk, 1_000), [], "it was left just now");
    assert_eq!(gone(&mut desk, 1_299), []);
    assert_eq!(gone(&mut desk, 1_300), [Reading::own(&chat("a"))]);
    assert!(
        desk.screens.chats[&Reading::own(&chat("a"))]
            .drawn
            .is_empty()
    );
    assert_eq!(gone(&mut desk, 2_000), [], "it is said once");
    assert!(desk.screens.now(&chat("a")).is_some());

    let more = simple(reply("s", 4, "And more."));
    desk.changes(vec![more]);
    desk.returns(1, draws);
    desk.panes.insert(Screen(1), Pane::new(Level::Everything));
    desk.rests();
    let mut all = before;
    all.push("s:passage".into());
    assert_eq!(keys(&desk, 1), all);
}

/// The chat is forgotten and held again between two passes.
#[test]
fn rule_4_a_chat_that_is_held_anew_is_taken_in_anew() {
    let mut desk = Desk::of(talk());
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let draws = desk.screens.draws(Screen(1)).unwrap().clone();
    for at in 0..6 {
        desk.has(&format!("b{at}"), Computer::new(history(5)));
        desk.shows(1, &format!("b{at}"), Level::Everything, Part::End);
    }
    assert!(desk.chats.of(&chat("a")).is_none());
    let more = simple(reply("s", 4, "And more."));
    desk.a().changes(vec![more, stands("working")], Vec::new());
    desk.returns(1, draws);
    desk.panes.insert(Screen(1), Pane::new(Level::Everything));
    desk.rests();
    assert_eq!(keys(&desk, 1).last().unwrap(), "s:passage");
    assert!(desk.screens.now(&chat("a")).unwrap().in_turn());
}

#[test]
fn rule_6_a_screen_33_changes_behind_isnt_given_all_of_them() {
    let mut desk = Desk::of(talk());
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let mut numbers = vec![desk.drawn(1).number()];
    let mut late = Pane::new(Level::Everything);
    late.takes(desk.drawn(1));
    let mut later = Pane::new(Level::Everything);
    for at in 0..33 {
        let id = format!("d{at}");
        desk.changes(vec![call(&id, 10 + at, "read", json!({"filePath": "/a"}))]);
        desk.polls();
        numbers.push(desk.drawn(1).number());
        if at == 0 {
            later.takes(desk.drawn(1));
        }
    }
    assert!(numbers.is_sorted_by(|a, b| a < b));
    let drawn = desk.drawn(1);
    let (touched, all) = drawn.since(numbers[33]);
    assert!(touched.is_empty() && all);
    let (touched, all) = drawn.since(numbers[1]);
    assert!(all, "32 of them are kept");
    assert_eq!(touched.parts(), 32);
    assert!(!drawn.since(numbers[0]).1);
    // It says so, and both have the right rows afterwards.
    (late.missed, later.missed) = (0, 0);
    late.takes(drawn);
    later.takes(drawn);
    assert_eq!((late.missed, later.missed), (1, 0));
}

/// A number of another [`Drawn`] is never taken for one of its own.
#[test]
fn rule_6_a_screen_that_drew_from_another_part_is_told_that_it_isnt_all() {
    let mut desk = Desk::of(history(80));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.goes(2, "a", Level::Everything, "h20");
    desk.polls();
    let [end, around] = [1, 2].map(|screen| desk.drawn(screen).number());
    assert_ne!(end, around);
    assert!(!desk.drawn(1).since(around).1);
    assert!(!desk.drawn(2).since(end).1);
    // Its rows become those of the other part by what differs.
    let mut pane = Pane::new(Level::Everything);
    pane.takes(desk.drawn(1));
    pane.takes(desk.drawn(2));
    pane.takes(desk.drawn(1));
}

fn asks() -> Entry {
    let filed = json!({"action": "create", "askId": "ask_1"});
    let asks = call("c", 2, "ask", json!({"question": "Ship it?"}));
    simple(with_record(asks, filed))
}

#[test]
fn what_the_app_hears_reaches_every_part_that_has_asked() {
    let looks = |id: &str, at: u32| {
        let mut call = call(id, at, "lookup", json!({"q": "x"}));
        let record = json!({"path": "/a/one.rs"});
        call.content.insert("schemaPin".into(), "pin".into());
        call.content.insert("record".into(), record);
        call
    };
    let send = json!({"agent_id": "agt_ben", "message": "Hello"});
    let entries = vec![
        simple(person("p", 1, "Go")),
        asks(),
        call("s", 3, "peer_send", send),
        looks("l", 4),
    ];
    // On a screen, in a chat that nobody looks at, and for one of two views.
    for (leaves_1, leaves_2) in [(false, false), (true, true), (true, false)] {
        for one_by_one in [true, false] {
            let mut desk = Desk::of(entries.clone());
            desk.shows(1, "a", Level::Activity, Part::End);
            desk.shows(2, "a", Level::Conversation, Part::End);
            desk.polls();
            let draws = [1, 2].map(|at| desk.screens.draws(Screen(at)).unwrap().clone());
            for (screen, leaves) in [(1, leaves_1), (2, leaves_2)] {
                if leaves {
                    desk.leaves(screen);
                }
            }
            desk.polls();
            let app = &mut desk.known().app;
            app.asks.insert("ask_1".into(), Standing::Open);
            app.names.insert("agt_ben".into(), "Ben".into());
            let summary = json!([{"kind": "read", "verb": "Read", "now": "Reading",
                "one": "file", "many": "files", "same": "path",
                "what": {"field": "path", "form": "file_name"}}]);
            app.summaries.insert("pin".into(), summary);
            let news = match one_by_one {
                true => vec![
                    Heard::Of(About::Standing, vec!["ask_1".into(), "ask_2".into()]),
                    Heard::Of(About::Name, vec!["agt_ben".into()]),
                ],
                false => vec![Heard::Any(vec![About::Name, About::Standing])],
            };
            for news in news {
                desk.screens.heard(&Reading::own(&chat("a")), &news);
            }
            let views = Heard::Views(vec!["pin".into()]);
            desk.screens.heard(&Reading::own(&chat("a")), &views);
            desk.screens.heard(&Reading::own(&chat("nobody")), &views);
            let told: Vec<Screen> = [(1, leaves_1), (2, leaves_2)]
                .into_iter()
                .filter(|(_, leaves)| !leaves)
                .map(|(screen, _)| Screen(screen))
                .collect();
            assert_eq!(desk.polls().changed, told);
            for (screen, draws) in [1, 2].into_iter().zip(draws) {
                desk.returns(screen, draws);
            }
            desk.passes();
            assert!(says(&desk, 1, "s:call").contains("Ben"));
            for screen in [1, 2] {
                let Some(Thing::Item(item)) = desk
                    .drawn(screen)
                    .shown()
                    .making()
                    .parts()
                    .get("c:call")
                    .map(|part| part.what.clone())
                else {
                    panic!("a card");
                };
                let Item::Ask(card) = &*item else {
                    panic!("a card");
                };
                assert_eq!(card.open, Some(true), "{screen}");
            }
            let lines = desk.panes[&Screen(1)].list.iter();
            let lines = lines.filter_map(|row| match &row.what {
                steps::What::Line { summary, .. } => Some(summary.phrases.join(", ")),
                _ => None,
            });
            let lines: Vec<String> = lines.collect();
            assert!(lines.iter().any(|line| line.contains("file")), "{lines:?}");
            desk.is_whole(1);
            desk.is_whole(2);
            assert_eq!(desk.polls().changed, []);
        }
    }
}

/// How the chat waits for its next attempt, which the runner says once.
fn waits() -> Entry {
    let mut chat = stands("waits");
    let awaits = &mut chat.content["lastRun"]["awaits"];
    awaits["party"] = json!("runner");
    awaits["sinceMs"] = json!(500);
    awaits["nextMs"] = json!(60_500);
    chat
}

#[test]
fn a_wait_is_counted_from_when_it_came_and_not_from_when_it_is_shown() {
    let mut desk = Desk::of(talk());
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let draws = desk.screens.draws(Screen(1)).unwrap().clone();
    desk.leaves(1);
    desk.unix = 5_000_000;
    desk.changes(vec![waits()]);
    desk.unix = 5_030_000;
    desk.polls();
    desk.returns(1, draws);
    desk.passes();
    let now = desk.screens.now(&chat("a")).unwrap();
    assert_eq!(now.retry_received_at(), Some(5_000_000));
}

/// A watch that fails is drawn, but says nothing about the chat.
#[test]
fn only_an_answer_says_that_the_chat_is_idle() {
    let mut entries = talk();
    entries.push(stands("done"));
    let mut desk = Desk::of(entries);
    desk.unix = 5_000_000;
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.passes();
    let idle = |desk: &Desk| desk.screens.now(&chat("a")).unwrap().idle_observed_at();
    assert_eq!(idle(&desk), Some(5_000_000));
    desk.unix = 6_000_000;
    let mut draws = 0;
    for _ in 0..3 {
        let id = desk.watches.remove(&chat("a")).unwrap();
        let ended = Event::Ended(id, Err(Failure::RouteDead));
        let steps = desk.chats.handle(&chat("a"), ended, desk.clock);
        let wake = steps.iter().filter_map(|step| step.output.wake_at).min();
        draws += steps.iter().filter(|step| step.output.draw).count();
        desk.screens.answered(&steps, desk.unix);
        desk.passes();
        desk.clock = wake.unwrap();
        let steps = desk.chats.handle(&chat("a"), Event::Tick, desk.clock);
        for step in &steps {
            for ask in &step.output.asks {
                desk.watches.insert(chat("a"), ask.id);
            }
        }
    }
    assert!(draws > 0, "a failure is drawn");
    assert_eq!(idle(&desk), Some(5_000_000));
    desk.unix = 7_000_000;
    desk.does(Vec::new());
    let watch = What::Watch {
        view: View::Full,
        entries: 6,
        after: None,
    };
    let opening = desk.a().says(&watch);
    desk.notices("a", &opening);
    desk.passes();
    assert_eq!(idle(&desk), Some(7_000_000));
}

/// An app can hear of a chat before it knows whose it is.
#[test]
fn a_chat_the_app_doesnt_know_yet_is_drawn_once_it_does() {
    let mut desk = Desk::of(talk());
    desk.has("b", Computer::new(talk()));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    let known = desk.known.remove(&chat("b")).unwrap();
    desk.shows(1, "b", Level::Everything, Part::End);
    assert!(desk.screens.of(Screen(1)).is_some(), "until the next pass");
    assert_eq!(desk.passes().changed, [Screen(1)]);
    assert!(
        desk.screens.of(Screen(1)).is_none(),
        "not another chat's rows"
    );
    assert_eq!(desk.polls().changed, []);
    desk.known.insert(chat("b"), known);
    assert_eq!(desk.polls().changed, [Screen(1)]);
    assert_eq!(keys(&desk, 1), ["p:person", "c:call", "r:passage"]);
}

/// What was in sight before a screen went elsewhere doesn't hold it back.
#[test]
fn a_screen_that_goes_somewhere_isnt_held_by_what_it_had_in_sight() {
    let mut desk = Desk::of(history(80));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Everything, Part::End);
    desk.goes(1, "a", Level::Everything, "h20");
    let old = desk.panes[&Screen(2)].sees(desk.drawn(2));
    let end = Desk::draws("a", Level::Everything, Part::End);
    let around = desk.screens.draws(Screen(1)).unwrap().clone();
    let mut old_around = desk.panes[&Screen(1)].sees(desk.drawn(1));
    old_around.view = View::Full;
    assert!(old_around.between.is_some() && !old_around.at_end && old.at_end);
    desk.screens.shows(Screen(1), end);
    desk.screens.sees(Screen(1), &old_around);
    desk.pane(1).top = None;
    let passed = desk.passes();
    assert_eq!((passed.changed, passed.moved), (vec![Screen(1)], vec![]));
    assert!(std::ptr::eq(desk.drawn(1), desk.drawn(2)));
    // An entry that isn't held is nowhere to go to.
    let nobody = Draws {
        part: Part::Around("nobody".into()),
        ..around
    };
    desk.screens.shows(Screen(1), nobody);
    desk.passes();
    assert_eq!(desk.screens.draws(Screen(1)).unwrap().part, Part::End);
}

/// A screen draws the same place in another way, with what it reads in sight.
#[test]
fn another_view_begins_where_the_screen_reads() {
    let mut room = ROOM;
    room.chat.held = 40;
    let mut desk = Desk::new(room);
    desk.has("a", Computer::new(history(200)));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    while desk.polls().moved.is_empty() {
        desk.pane(1).scrolls(-1);
    }
    let mut draws = desk.screens.draws(Screen(1)).unwrap().clone();
    let ids = desk.ids(1);
    draws.view = View::Simple;
    desk.screens.shows(Screen(1), draws);
    desk.panes.insert(Screen(1), Pane::new(Level::Conversation));
    desk.passes();
    assert_eq!(desk.drawn(1).shown().below(), Edge::More);
    let simple = desk.ids(1);
    assert!(!simple.is_empty());
    assert!(simple.iter().all(|id| ids.contains(id)), "{simple:?}");
}

/// A run's transcript can stand over the pane of the very chat the run wrote in.
#[test]
fn two_readings_of_one_chat_each_say_what_they_know() {
    let mut desk = Desk::new(ROOM);
    desk.has("a", Computer::new(history(4)));
    desk.shows(1, "a", Level::Everything, Part::End);
    let by = Reading {
        by: Some("run".into()),
        ..Reading::own(&chat("a"))
    };
    let draws = Draws {
        of: by.clone(),
        ..Desk::draws("a", Level::Everything, Part::End)
    };
    desk.screens.shows(Screen(2), draws);
    let known = || Known {
        setting: setting(),
        app: App::default(),
        unsent: Vec::new(),
        ending: None,
    };
    let (mut own, run) = (known(), known());
    own.unsent = vec![unsent("u", "Only its own pane has this")];
    let beside = |of: &Reading| {
        let known = if of.by.is_some() { &run } else { &own };
        Some(known as &dyn Beside)
    };
    let passed = desk.screens.pass(&desk.chats, beside, desk.now);
    assert_eq!(passed.changed, [Screen(1), Screen(2)]);
    let has_it = |screen| desk.drawn(screen).shown().making().is_unsent("u");
    assert!(has_it(1) && !has_it(2));
    assert!(!std::ptr::eq(desk.drawn(1), desk.drawn(2)));
    // The run's reader goes, and the pane beside it draws on as it was.
    let number = desk.drawn(1).number();
    desk.screens.leaves(Screen(2));
    assert!(desk.screens.is_on_screen(&chat("a")));
    assert_eq!(desk.screens.newest_number(&by), 0);
    desk.screens.pass(&desk.chats, beside, desk.now);
    assert_eq!(desk.drawn(1).number(), number);
}
