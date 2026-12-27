//! One test or more for each of the rules about many chats, by its number. What
//! answers them is in [`service`].

mod service;

use super::*;
use crate::list::follow::{Ask, AskId, Failure, Need, What};
use crate::list::shared::View;
use service::{Dice, Service, bytes};
use std::collections::{BTreeMap, BTreeSet};

const ROOM: Room = Room {
    watched: 3,
    held: 5,
    chat: Limits {
        read: 10,
        ahead: 5,
        held: 1_000,
    },
};

fn chat(name: &str) -> Key {
    ("pi".into(), name.into())
}

/// An app that keeps count of the watches, and answers each at once.
struct App {
    chats: Chats,
    service: Service,
    watches: HashMap<Key, AskId>,
    /// The questions of the last call.
    asked: Vec<(Key, Ask)>,
    now: Millis,
}

impl App {
    fn new(room: Room) -> Self {
        Self {
            chats: Chats::new(room),
            service: Service::with(100),
            watches: HashMap::new(),
            asked: Vec::new(),
            now: 0,
        }
    }

    fn does(&mut self, steps: Vec<Step>) {
        let mut asked = self.follows(steps);
        self.asked.clone_from(&asked);
        while let Some((chat, ask)) = asked.pop() {
            let answer = bytes(&self.service.says(&ask.what));
            let event = match ask.what {
                What::Watch { .. } => Event::Notice(ask.id, answer),
                What::Read { .. } => Event::Answer(ask.id, Ok(answer)),
            };
            let steps = self.chats.handle(&chat, event, self.now);
            asked.extend(self.follows(steps));
        }
    }

    fn follows(&mut self, steps: Vec<Step>) -> Vec<(Key, Ask)> {
        let mut asked = Vec::new();
        for Step { chat, output } in steps {
            if let Some(id) = self.watches.get(&chat)
                && output.drop.contains(id)
            {
                self.watches.remove(&chat);
            }
            for ask in output.asks {
                if matches!(ask.what, What::Watch { .. }) {
                    let before = self.watches.insert(chat.clone(), ask.id);
                    assert_eq!(before, None, "two watches for {chat:?}");
                }
                asked.push((chat.clone(), ask));
            }
        }
        asked
    }

    fn shows(&mut self, screen: u64, name: &str) {
        let sees = Sees {
            view: View::Full,
            at_end: true,
            between: None,
        };
        let steps = self
            .chats
            .show(Screen(screen), &chat(name), sees, || None, self.now);
        self.does(steps);
    }

    fn leaves(&mut self, screen: u64) {
        let steps = self.chats.leave(Screen(screen), self.now);
        self.does(steps);
    }

    fn ends(&mut self, name: &str, failure: Failure) {
        let id = self.watches.remove(&chat(name)).expect("it has a watch");
        let event = Event::Ended(id, Err(failure));
        let steps = self.chats.handle(&chat(name), event, self.now);
        self.does(steps);
    }

    fn watched(&self) -> String {
        let names: BTreeSet<&str> = self.watches.keys().map(|(_, name)| &**name).collect();
        names.into_iter().collect::<Vec<_>>().join(" ")
    }

    fn drawn(&self, name: &str) -> usize {
        let chat = self.chats.of(&chat(name)).expect("it's held");
        let runs = chat.held().runs(View::Full);
        runs.iter().map(|run| run.entries.len()).sum()
    }
}

#[test]
fn rule_1_the_chats_left_last_keep_their_watch() {
    let mut app = App::new(ROOM);
    for name in ["a", "b", "c", "d"] {
        app.shows(1, name);
    }
    assert_eq!(app.watched(), "b c d");
    // Back and forth between them, nothing is opened and nothing closed.
    let before = app.watches.clone();
    for name in ["c", "d", "b", "c"] {
        app.shows(1, name);
        assert!(app.asked.is_empty());
    }
    assert_eq!(app.watches, before);
    app.shows(1, "a");
    assert_eq!(app.watched(), "a b c", "d was left before them");
    app.leaves(1);
    assert_eq!(app.watched(), "a b c");
}

#[test]
fn rule_1_every_chat_on_a_screen_has_a_watch() {
    let mut app = App::new(Room { watched: 1, ..ROOM });
    for (screen, name) in [(1, "a"), (2, "b"), (3, "c"), (4, "a")] {
        app.shows(screen, name);
    }
    assert_eq!(app.watched(), "a b c");
    app.leaves(1);
    assert_eq!(app.watched(), "a b c", "the fourth screen shows a");
    app.leaves(2);
    assert_eq!(app.watched(), "a c");
}

#[test]
fn rule_2_a_chat_without_a_watch_stands_there_at_once() {
    let mut app = App::new(Room { watched: 1, ..ROOM });
    app.shows(1, "a");
    app.shows(1, "b");
    assert_eq!(app.watched(), "b");
    assert_eq!(app.drawn("a"), 10);
    let n = app.service.n;
    app.service.adds();
    app.shows(1, "a");
    let (_, ask) = &app.asked[0];
    assert_eq!(ask.need, Need::OnScreen);
    assert!(matches!(&ask.what, What::Watch { after: Some((_, after)), .. } if *after == n));
    assert_eq!(app.drawn("a"), 11, "and it is brought up to date");
}

/// A chat's kept copy stands there before anything is read, and its watch goes
/// on from there.
#[test]
fn rule_2_a_kept_copy_stands_there_at_once() {
    let mut before = App::new(ROOM);
    before.shows(1, "a");
    let kept = before.chats.of(&chat("a")).expect("it's held");
    let kept = Held::from_kept(&kept.keep(200, usize::MAX));
    assert!(kept.is_some());

    let mut app = App::new(ROOM);
    let sees = Sees {
        view: View::Full,
        at_end: true,
        between: None,
    };
    let steps = app
        .chats
        .show(Screen(1), &chat("a"), sees, || kept, app.now);
    assert_eq!(app.drawn("a"), 10);
    let mut asks = steps.iter().flat_map(|step| &step.output.asks);
    let goes_on = |ask: &Ask| {
        matches!(
            &ask.what,
            What::Watch {
                after: Some((_, 100)),
                ..
            }
        )
    };
    assert!(asks.any(goes_on));
}

#[test]
fn rule_3_the_chat_left_longest_ago_is_forgotten() {
    let mut app = App::new(Room { held: 2, ..ROOM });
    app.shows(1, "a");
    for name in ["b", "c", "d"] {
        app.shows(2, name);
    }
    let holds = |app: &App| {
        let names = ["a", "b", "c", "d"].into_iter();
        let held = names.filter(|name| app.chats.of(&chat(name)).is_some());
        held.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(holds(&app), "a d", "a is on a screen");
    assert_eq!(app.watched(), "a d", "the others' watches are closed");
    // Its kept copy is asked for again, and that of a held one isn't.
    let sees = || Sees {
        view: View::Full,
        at_end: true,
        between: None,
    };
    let mut asked = false;
    let kept = || {
        asked = true;
        None
    };
    app.chats.show(Screen(2), &chat("b"), sees(), kept, 0);
    assert!(asked);
    let kept = || panic!("it's held");
    app.chats.show(Screen(2), &chat("a"), sees(), kept, 0);
}

#[test]
fn rule_4_a_resting_app_has_no_watch_and_no_failure() {
    let mut app = App::new(ROOM);
    for name in ["a", "b"] {
        app.shows(1, name);
    }
    let watch = app.watches[&chat("b")];
    let steps = app.chats.rest(true, 0);
    assert!(steps.iter().all(|step| step.output.wake_at.is_none()));
    app.does(steps);
    assert_eq!(app.watched(), "");
    for _ in 0..3 {
        let event = Event::Ended(watch, Err(Failure::RouteDead));
        let steps = app.chats.handle(&chat("b"), event, 0);
        app.does(steps);
    }
    app.shows(1, "c");
    app.leaves(1);
    app.shows(1, "b");
    assert_eq!(app.watched(), "", "it still rests");
    let trouble = app.chats.of(&chat("b")).and_then(Follow::trouble);
    assert_eq!(trouble, None);

    let steps = app.chats.rest(false, 0);
    app.does(steps);
    assert_eq!(app.watched(), "a b c");
    let first: Vec<&str> = app.asked.iter().map(|((_, name), _)| &**name).collect();
    assert_eq!(first, ["b", "c", "a"], "the one on the screen goes first");
}

#[test]
fn a_scroll_step_touches_no_other_chat() {
    let mut app = App::new(ROOM);
    for name in ["a", "b", "c"] {
        app.shows(1, name);
    }
    let sees = Sees {
        view: View::Full,
        at_end: false,
        between: Some(("e98".into(), "e99".into())),
    };
    let steps = app
        .chats
        .show(Screen(1), &chat("c"), sees, || panic!("it's held"), 0);
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].chat, chat("c"));
    assert!(steps[0].output.asks.is_empty());
}

#[test]
fn a_connection_that_comes_back_opens_all_watches() {
    let mut app = App::new(ROOM);
    for name in ["a", "b"] {
        app.shows(1, name);
    }
    let steps = app.chats.connection(false, 0);
    app.does(steps);
    assert_eq!(app.watched(), "");
    app.shows(1, "c");
    assert_eq!(app.watched(), "", "a new chat hears of it, too");
    let steps = app.chats.connection(true, 0);
    app.does(steps);
    assert_eq!(app.watched(), "a b c");
}

#[test]
fn the_way_to_one_chat_can_go_alone() {
    let mut app = App::new(ROOM);
    for name in ["a", "b"] {
        app.shows(1, name);
    }
    let steps = app
        .chats
        .handle(&chat("b"), Event::Connection(false), app.now);
    app.does(steps);
    assert_eq!(app.watched(), "a");
    // It is still the one on the screen, and gets its watch back.
    let steps = app
        .chats
        .handle(&chat("b"), Event::Connection(true), app.now);
    app.does(steps);
    assert_eq!(app.watched(), "a b");
}

#[test]
fn a_chat_that_no_app_may_read_leaves_its_watch_to_another() {
    let mut app = App::new(Room { watched: 2, ..ROOM });
    for name in ["a", "b", "c"] {
        app.shows(1, name);
    }
    assert_eq!(app.watched(), "b c");
    let failure = Failure::Refused {
        code: "chat_not_readable".into(),
        message: "no".into(),
        detail: None,
    };
    app.ends("c", failure);
    assert_eq!(app.watched(), "a b");
    let is_refused = |app: &App| {
        let follow = app.chats.of(&chat("c"));
        follow.is_some_and(|follow| follow.refused().is_some())
    };
    app.shows(1, "b");
    app.shows(1, "a");
    assert!(is_refused(&app));
    assert_eq!(app.watched(), "a b");
    // Opened again, it is asked again.
    app.shows(1, "c");
    assert!(!is_refused(&app));
    assert_eq!(app.watched(), "a c");
}

/// Whatever the person does, the right chats have a watch.
#[test]
fn rules_1_and_3_hold_after_any_steps() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    for seed in 0..200 {
        let mut dice = Dice::new(seed);
        let room = Room {
            watched: dice.below(5),
            held: dice.below(6),
            ..ROOM
        };
        let mut app = App::new(room);
        app.service = Service::with(3);
        let mut shown: BTreeMap<u64, &str> = BTreeMap::new();
        // The one left last stands last.
        let mut left: Vec<&str> = Vec::new();
        for _ in 0..60 {
            let screen = dice.below(3) as u64;
            let goes_to = (!dice.once_in(3)).then(|| names[dice.below(names.len())]);
            let stays = shown.get(&screen).copied() == goes_to;
            if let Some(before) = shown.remove(&screen).filter(|_| !stays) {
                left.retain(|name| *name != before);
                left.push(before);
            }
            match goes_to {
                Some(name) => {
                    shown.insert(screen, name);
                    app.shows(screen, name);
                }
                None => app.leaves(screen),
            }
            let on: BTreeSet<&str> = shown.values().copied().collect();
            let others = left.iter().rev().filter(|name| !on.contains(*name));
            let holds = room.held.saturating_sub(on.len());
            let watches = room.watched.saturating_sub(on.len());
            let held: Vec<&str> = others.copied().take(holds).collect();
            let mut watched = on.clone();
            watched.extend(held.iter().take(watches));
            let watched: Vec<&str> = watched.into_iter().collect();
            assert_eq!(app.watched(), watched.join(" "));
            assert_eq!(app.chats.by.len(), on.len() + held.len());
            left.retain(|name| held.contains(name) || on.contains(name));
        }
    }
}

#[test]
fn rule_5_a_chat_nobody_shows_is_cut_after_five_minutes() {
    let mut app = App::new(ROOM);
    app.shows(1, "a");
    app.shows(2, "b");
    // The person reads "a" up to somewhere, and goes on to "c".
    let mut first = 90;
    while first > 40 {
        first -= 5;
        let sees = Sees {
            view: View::Full,
            at_end: false,
            between: Some((format!("e{first}"), format!("e{}", first + 4))),
        };
        let steps = app
            .chats
            .show(Screen(1), &chat("a"), sees, || None, app.now);
        app.does(steps);
    }
    let whole = app.drawn("a");
    assert!(whole > 50, "{whole} entries were read");
    app.shows(1, "c");

    app.now += UNSEEN - 1;
    assert!(app.chats.cut_unseen(app.now).is_empty(), "not yet");
    assert_eq!(app.drawn("a"), whole);
    app.now += 1;
    let steps = app.chats.cut_unseen(app.now);
    app.does(steps);
    let rests = app.drawn("a");
    // What is needed stays, even if it's a little more than was asked for: an
    // answer's worth at the end, and the five entries that were on the screen
    // with those kept ready on each side of them.
    let needed = ROOM.chat.read as usize + 5 + 2 * ROOM.chat.ahead;
    assert!(
        rests <= needed.max(at_rest(ROOM.chat)),
        "{rests} entries stay"
    );
    let held = app.chats.of(&chat("a")).expect("it's held").held();
    let names: Vec<String> = held
        .runs(View::Full)
        .iter()
        .flat_map(|run| run.entries.iter().map(|entry| entry.id.clone()))
        .collect();
    for name in ["e40", "e44"] {
        assert!(names.iter().any(|it| it == name), "{name} was read last");
    }
    assert!(app.watched().contains('a'), "it still hears what is new");

    // It isn't looked at again in each poll, and what a screen shows stays.
    assert!(app.chats.cut_unseen(app.now).is_empty());
    app.now += UNSEEN;
    let again: Vec<Key> = (app.chats.cut_unseen(app.now).into_iter())
        .map(|step| step.chat)
        .collect();
    assert_eq!(again, [chat("a")], "\"b\" and \"c\" are on a screen");
}
