//! Chats that chance makes up, looked at after each change. What the rules
//! say is held at every step by [`Pane::looks`].

use super::*;
use crate::list::making::About;
use crate::list::making::tests::made_up::{any, model_at_random};
use crate::list::sample::Sample;

const PIECES: [&str; 10] = [
    "word ",
    "häl",
    "ften ",
    "日本語の文章",
    "👩‍🚀 ",
    "[a",
    "](b",
    ") ",
    "**",
    "\n",
];

/// The computer's side of a chat, and what goes on in it.
struct World {
    dice: Dice,
    pane: Pane,
    /// Every entry with its latest version, as the computer has them.
    has: std::collections::BTreeMap<String, Entry>,
    /// The place the next entry gets.
    next: u32,
    sent: u32,
    /// How many messages stood alone on a page of which nothing was held.
    lonely: usize,
}

/// The entries that [`any`] makes stand at these places, and what is written
/// after that stands below them.
const EARLY: u32 = 24;

impl World {
    fn new(case: u64) -> Self {
        let mut dice = Dice::new(case);
        let mut has = std::collections::BTreeMap::new();
        for at in 1..=EARLY {
            if dice.once_in(2) {
                let one = any(at, &mut dice);
                has.insert(one.id.clone(), one);
            }
        }
        let pane = Pane::of(has.values().cloned().collect());
        Self {
            dice,
            pane,
            has,
            next: EARLY + 1,
            sent: 0,
            lonely: 0,
        }
    }

    fn tells(&mut self, entries: Vec<Entry>) {
        for entry in &entries {
            match entry.is_withdrawn() {
                true => self.has.remove(&entry.id),
                false => self.has.insert(entry.id.clone(), entry.clone()),
            };
        }
        self.pane.hears(entries, Vec::new());
    }

    /// Something new at the end of the chat.
    fn begins(&mut self) -> Entry {
        let at = self.next;
        self.next += 1;
        let id = format!("n{at}");
        let mut new = match self.dice.below(8) {
            0 | 1 => call(&id, at, "read", json!({"filePath": "/a.rs"})),
            2 => {
                let ask = format!("ask_{}", self.dice.below(2));
                answered(&id, at, &ask, "Yes.")
            }
            3 => {
                let quoted = format!("e{}", 1 + self.dice.below(EARLY as usize));
                say(&id, at, "That one.", Some((&quoted, "that")))
            }
            4 => {
                let thought = entry(&id, Kind::Thinking, at, json!({"text": ""}));
                in_state(thought, State::Writing)
            }
            5 => reply(&id, at, "It came in one piece, with some words in it."),
            6 => entry(&id, Kind::Passage, at, json!({"text": "Between calls."})),
            _ => writes(&id, at, ""),
        };
        if matches!(new.kind, Kind::Passage) && self.dice.once_in(2) {
            let models = json!({"requested": "a", "answered": "b"});
            let step = json!({"modelFallback": models});
            new.content.insert("step".into(), step);
            new.message = Some(format!("m{}", at / 4));
        }
        new.simple = self.dice.once_in(2);
        model_at_random(&mut new, &mut self.dice);
        new
    }

    /// Of the entries with this state one by chance.
    fn one_that(&mut self, is: impl Fn(&Entry) -> bool) -> Option<Entry> {
        let fits: Vec<&Entry> = self.has.values().filter(|entry| is(entry)).collect();
        let at = self.dice.below(fits.len());
        fits.get(at).map(|entry| (*entry).clone())
    }

    /// A message on its way: it is sent, taken, read, refused or withdrawn.
    fn sends(&mut self) {
        let mut news = match self.dice.below(6) {
            0 | 1 => {
                self.sent += 1;
                let id = format!("u{}", self.sent);
                self.pane.unsent.push(unsent(&id, "On its way"));
                return;
            }
            2 => {
                let at = self.dice.below(self.pane.unsent.len());
                let Some(one) = self.pane.unsent.get(at) else {
                    return;
                };
                match self.dice.once_in(4) {
                    true => withdrawn(&one.id),
                    false => waiting(&one.id, "On its way"),
                }
            }
            3 => {
                // The outbox lets go of what the list has.
                let arrived = &self.pane.arrived;
                self.pane.unsent.retain(|one| !arrived.contains(&one.id));
                return;
            }
            _ => {
                let Some(waits) = self.one_that(|entry| entry.state == State::Waiting) else {
                    return;
                };
                match self.dice.below(4) {
                    0 => withdrawn(&waits.id),
                    1 => in_state(waits, State::Refused),
                    _ if waits.id.starts_with('u') => {
                        self.next += 1;
                        person(&waits.id, self.next - 1, "On its way")
                    }
                    _ => return,
                }
            }
        };
        // The person's messages are part of the conversation.
        news.simple = true;
        self.tells(vec![news]);
    }

    /// The app only read the conversation so far, and the person goes over to the
    /// whole list. Its watch is opened after that.
    fn goes_over(&mut self) {
        let last = self.pane.held.resume(View::Full).unwrap().1;
        // The outbox has heard of what was withdrawn.
        let held = &self.pane.held;
        self.pane.unsent.retain(|one| !held.is_withdrawn(&one.id));
        let all: Vec<Entry> = self.has.values().cloned().collect();
        let simple = all.iter().filter(|entry| entry.simple).cloned().collect();
        self.pane.held = Held::new();
        self.pane.around = None;
        self.pane.goes_over(View::Simple);
        self.pane.opens_in(View::Simple, last + 10, None, simple);
        self.pane.looks();
        self.pane.goes_over(View::Full);
        self.pane.looks();
        self.lonely += self.pane.keys().len();
        self.pane.opens_in(View::Full, last + 20, None, all);
    }

    /// A part of the chat is let go or read.
    fn pages(&mut self) {
        let place = |at: usize| Some(format!("{at:010}.00000"));
        let from = self.dice.below(self.next as usize);
        let before = from + 1 + self.dice.below(8);
        // The newest entries are never let go.
        if self.dice.once_in(2) {
            if before < self.next as usize {
                let gone = Stretch::new(place(from), place(before));
                self.pane.held.let_go(&gone);
                self.pane.changed();
            }
            return;
        }
        let (from, before) = match self.dice.once_in(3) {
            true => (None, None),
            false => (place(from), place(before)),
        };
        let stretch = Stretch::new(from.clone(), before.clone());
        let there = self
            .has
            .values()
            .filter(|entry| stretch.covers(&entry.place));
        let mut there: Vec<Entry> = there.cloned().collect();
        let as_of = self.pane.held.resume(View::Full).unwrap().1;
        for entry in &mut there {
            // The pane may hold these very versions.
            let held = self.pane.held.entry(&entry.id);
            entry.rev = held.map_or(as_of, |held| held.rev);
        }
        self.pane.reads(from.as_deref(), before.as_deref(), there);
    }

    /// Older messages can't be read from now on, or can be again.
    fn has_older(&mut self) {
        let mut chat = entry("chat", Kind::Chat, 0, json!({}));
        chat.place = "~~".into();
        chat.message = None;
        chat.simple = true;
        let says = match self.dice.below(5) {
            0 => None,
            1 | 2 => Some(json!({"cause": "sealed_history_not_requested", "sealedThrough": 20})),
            3 => Some(json!({"cause": "unknown", "sealedThrough": 20})),
            _ => Some(json!("later")),
        };
        if let Some(says) = says {
            chat.content.insert("olderUnavailable".into(), says);
        }
        self.tells(vec![chat]);
    }

    fn turns(&mut self) {
        match self.dice.below(27) {
            0..=4 => {
                let count = 1 + self.dice.below(3);
                let new = (0..count).map(|_| self.begins()).collect();
                self.tells(new);
            }
            5..=9 => {
                let writes = self.one_that(|entry| entry.state == State::Writing);
                let Some(mut writes) = writes else {
                    return;
                };
                let more = PIECES[self.dice.below(PIECES.len())];
                let text = format!("{}{more}", writes.text().unwrap_or_default());
                writes.content.insert("text".into(), text.into());
                let held = self.pane.held.entry(&writes.id).map(|held| held.rev);
                let Some(onto) = held.filter(|_| self.dice.once_in(2)) else {
                    self.tells(vec![writes]);
                    return;
                };
                let rev = self.pane.held.resume(View::Full).unwrap().1 + 1;
                let growth = Growth::new(writes.id.as_str(), rev, onto, more);
                self.has.insert(writes.id.clone(), writes);
                self.pane.hears(Vec::new(), vec![growth]);
            }
            10..=12 => {
                let is_open = |entry: &Entry| entry.state == State::Writing;
                if let Some(ends) = self.one_that(is_open) {
                    self.tells(vec![in_state(ends, State::Settled)]);
                }
            }
            13 => {
                let at = 1 + self.dice.below(EARLY as usize) as u32;
                let other = any(at, &mut self.dice);
                self.tells(vec![other]);
            }
            14 => {
                if let Some(gone) = self.one_that(|_| true) {
                    self.tells(vec![withdrawn(&gone.id)]);
                }
            }
            15..=17 => self.sends(),
            18 => self.pages(),
            19 => {
                let ask = format!("ask_{}", self.dice.below(2));
                let stands = crate::ask_calls::Standing::Open;
                self.pane.app.asks.insert(ask.clone(), stands);
                self.pane.hears_of(&ask);
            }
            20 => {
                self.pane.shown.leave();
                self.pane.now += FRAME * self.dice.below(60) as u32;
                assert_eq!(self.pane.looks().due, None);
                self.pane.is_whole();
            }
            21 => {
                let around = self.one_that(|_| true).filter(|_| self.dice.once_in(2));
                self.pane.around = around.map(|entry| entry.id);
            }
            22 if self.dice.once_in(2) => {
                self.pane.view = [View::Full, View::Simple][self.dice.below(2)];
            }
            22 => self.pane.thinking = self.dice.once_in(2),
            23 => {
                let ends = self.dice.once_in(2);
                self.pane.ending = ends.then(|| {
                    // The view's bottom spacer already has the key `end`.
                    Arc::new(Item::Line(line(
                        "run-ending:sample".into(),
                        LineTone::Stopped,
                        "You stopped it.".into(),
                    )))
                });
            }
            24 => self.goes_over(),
            25 => self.has_older(),
            _ => self.pane.now += Duration::from_millis(600),
        }
    }
}

impl Pane {
    /// The app read how this ask stands.
    fn hears_of(&mut self, ask: &str) {
        let seen = Seen {
            held: &self.held,
            setting: &self.setting,
            outside: &self.app,
        };
        // It is made from the list as it was at the last look.
        let touched = self.shown.making_mut().heard(seen, About::Standing, &[ask]);
        self.checks(&touched);
    }
}

#[test]
fn whatever_happens_in_a_chat_a_pane_draws_what_the_rules_say() {
    let (mut waited, mut behind, mut apart, mut lonely) = (0, 0, 0, 0);
    let (mut model_changes, mut older) = (0, 0);
    for case in 0..100 {
        let mut world = World::new(case);
        for _ in 0..80 {
            world.turns();
            if world.pane.around_is_gone() {
                world.pane.around = None;
            }
            waited += usize::from(world.pane.looks().due.is_some());
            model_changes += world.pane.check_model_lines();
            let stretch = world.pane.stretch();
            let held: usize = stretch.iter().map(|run| run.entries.len()).sum();
            behind += usize::from(world.pane.shows().len() < held);
            older += usize::from(world.pane.older().is_some());
            apart += usize::from(world.pane.shown.below() == Edge::More);
            let frames = [0, 0, 1, 3, 10][world.dice.below(5)];
            world.pane.plays(frames);
            model_changes += world.pane.check_model_lines();
        }
        // Everything ends, and the pane stands at the end of a whole chat.
        let open = world
            .has
            .values()
            .filter(|entry| entry.state == State::Writing);
        let ends = open.map(|entry| in_state(entry.clone(), State::Settled));
        let ends = ends.collect();
        world.tells(ends);
        world.pane.around = None;
        world.pane.looks();
        world.pane.plays(ALL);
        assert_eq!(world.pane.shown.pace.front(), None, "case {case}");
        world.pane.is_whole();
        lonely += world.lonely;
    }
    let often = waited > 500 && behind > 500 && apart > 100 && lonely > 100;
    assert!(often, "{waited} {behind} {apart} {lonely}");
    assert!(older > 500, "only {older} looks had a line above the list");
    assert!(model_changes > 100, "only {model_changes} model changes");
}

#[test]
fn skipped_ordinals_in_one_stretch_keep_the_models_comparable() {
    let noted = |mut entry: Entry, ordinal, model| {
        entry.ordinal = Some(ordinal);
        entry.content.insert(
            "step".into(),
            json!({"model": {"provider": "test", "model": model}}),
        );
        entry
    };
    let pane = Pane::of(vec![
        noted(call("first#0", 2, "read", json!({})), 2, "alpha"),
        noted(call("second#0", 4, "read", json!({})), 4, "beta"),
        noted(reply("last#0", 6, "Done."), 6, "beta"),
    ]);
    let (_, _, rows) = pane
        .levels
        .iter()
        .find(|(level, _, _)| *level == Level::Everything)
        .unwrap();
    let changes: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, row)| {
            let steps::What::Item(item) = &row.what else {
                return None;
            };
            match &**item {
                Item::Line(line) if line.tone == LineTone::Model && line.models.is_none() => {
                    Some((
                        line.id.as_str(),
                        line.text.as_str(),
                        rows[i + 1].key.as_ref(),
                    ))
                }
                _ => None,
            }
        })
        .collect();
    assert_eq!(
        changes,
        [("model-change:second", "Now Beta", "second#0:call")]
    );
}

#[test]
fn a_page_gap_prevents_comparison_until_the_stretches_meet() {
    let reply = |id, model| {
        json!({"messageId": id, "role": "assistant", "replyMethod": "text",
        "model": {"provider": "test", "model": model}, "parts": [{"type": "text", "text": "A reply."}]})
    };
    let page = Sample::checked(&json!({"messages": [
        reply("first", "alpha"),
        {"messageId": "question", "role": "user", "parts": [{"type": "text", "text": "Go on."}]},
        reply("last", "beta"),
    ]}));
    let entries = page.opening().entries;
    let older = entries
        .iter()
        .find(|entry| entry.message.as_deref() == Some("first"))
        .unwrap();
    let middle = entries
        .iter()
        .find(|entry| entry.message.as_deref() == Some("question"))
        .unwrap();
    let newest = entries
        .iter()
        .find(|entry| entry.message.as_deref() == Some("last"))
        .unwrap();
    let mut pane = Pane::new();
    pane.opens(Some("0000000003"), vec![newest.clone()]);
    pane.looks();
    pane.reads(None, Some("0000000002"), vec![older.clone()]);
    pane.looks();
    assert_eq!(pane.check_model_lines(), 0);

    pane.reads(Some("0000000002"), Some("0000000003"), vec![middle.clone()]);
    pane.looks();
    assert_eq!(
        pane.keys(),
        [
            "first#k0:passage",
            "question:person",
            "model-change:last",
            "last#k0:passage"
        ]
    );
    pane.opens(Some("0000000003"), vec![newest.clone()]);
    pane.looks();
    assert_eq!(pane.check_model_lines(), 1);
    assert_eq!(pane.keys()[2], "model-change:last");
}

impl Pane {
    /// Walk the visible stretch from the top, resetting at an unknown reply.
    /// The generated catalog ids have three known display names.
    fn check_model_lines(&self) -> usize {
        let shown = self.shows();
        let mut expected = Vec::new();
        let mut last = None;
        let mut last_step = None;
        for entry in &shown {
            if !matches!(
                entry.kind,
                Kind::Say | Kind::Passage | Kind::Thinking | Kind::Call
            ) {
                continue;
            }
            if matches!(entry.kind, Kind::Passage | Kind::Thinking)
                && entry.text().unwrap_or_default().trim().is_empty()
            {
                continue;
            }
            let step = entry.message.as_deref().unwrap();
            if last_step == Some(step) {
                continue;
            }
            last_step = Some(step);
            let meta = entry.content.get("step");
            let recorded = meta.and_then(|meta| meta["model"]["model"].as_str());
            let name = match recorded {
                None => None,
                Some(_)
                    if meta
                        .is_some_and(|meta| meta["modelFallback"]["requested"] == "test/beta") =>
                {
                    Some("Now Beta")
                }
                Some("alpha") => Some("Now Alpha"),
                Some("beta") => Some("Now Beta"),
                Some("gamma") => Some("Now Gamma"),
                Some(other) => panic!("unexpected model in the generated chat: {other}"),
            };
            if let Some(name) = name
                && last.is_some_and(|before| before != name)
            {
                expected.push((
                    format!("model-change:{step}"),
                    name,
                    Some(entry.id.as_str()),
                ));
            }
            last = name;
        }
        let mut parts = self.shown.making().parts().iter().peekable();
        let mut actual = Vec::new();
        while let Some(part) = parts.next() {
            if let Thing::Item(item) = &part.what
                && let Item::Line(line) = &**item
                && line.tone == LineTone::Model
                && line.models.is_none()
            {
                actual.push((
                    line.id.clone(),
                    line.text.as_str(),
                    parts.peek().and_then(|next| next.entry.as_deref()),
                ));
            }
        }
        same("model changes in the visible stretch", &actual, &expected);
        expected.len()
    }

    /// The rules in the test know a pane's place only by its entry.
    fn around_is_gone(&self) -> bool {
        let around = self.around.as_ref();
        around.is_some_and(|id| self.held.entry(id).is_none())
    }
}
