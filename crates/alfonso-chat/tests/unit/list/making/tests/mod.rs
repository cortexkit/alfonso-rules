//! The things kept by cuts held to the ones made anew from what is held,
//! after every change: in recorded chats ([`recorded`]) and in made-up ones
//! ([`made_up`]), for each rule by name ([`rules`]), and by how much is made
//! again for each change ([`costs`]). What each kind of entry becomes is in
//! [`kinds`], the card of a voice call in [`call_record`], and the words that
//! the person stopped a Fonso at in [`stopped`], and a chat over two changes of
//! its harness in [`switched`].

mod call_record;
mod costs;
mod english;
mod kinds;
mod locale;
pub(in crate::list) mod made_up;
mod model_lines;
pub(in crate::list) mod recorded;
mod rules;
mod stopped;
mod switched;

use std::collections::HashMap;

use occipital_chat_list::{Answer, Drawn, Growth, Kind, Stretch, Taken, View};
use serde_json::{Value, json};

use super::*;
use crate::ask_calls::Standing;
use crate::chat_levels::Level;
use crate::clock::Zone;
use crate::context::MessageState;
use crate::list::thing::{SentHere, key};
use crate::rows::items::Party;
use crate::rows::steps::{self, ViewChange};
use crate::rows::tools::AskTo;

/// What the app knows beside the chat.
#[derive(Default, Clone)]
pub(in crate::list) struct App {
    pub names: HashMap<String, String>,
    /// By the ask's id.
    pub asks: HashMap<String, Standing>,
    pub marks: HashMap<String, MessageState>,
    /// By the view's pin.
    pub summaries: HashMap<String, Value>,
    /// By the message's name.
    pub sent: HashMap<String, SentHere>,
    /// By the model's id.
    pub models: HashMap<String, model_names::ModelName>,
    /// The computer that serves the chat, inside a sentence.
    pub computer: Option<String>,
    /// The asks whose calls said that they are over.
    pub over: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

impl Outside for App {
    fn over(&self, ask: &str) {
        self.over.borrow_mut().insert(ask.to_owned());
    }

    fn name(&self, agent: &str) -> Option<String> {
        self.names.get(agent).cloned()
    }

    fn standing(&self, ask: &str) -> Standing {
        self.asks.get(ask).cloned().unwrap_or(Standing::Checking)
    }

    fn mark(&self, message: &str) -> Option<&MessageState> {
        self.marks.get(message)
    }

    fn summary(&self, pin: &str) -> Option<&Value> {
        self.summaries.get(pin)
    }

    fn sent(&self, message: &str) -> Option<SentHere> {
        self.sent.get(message).cloned()
    }

    fn model(&self, id: &str) -> Option<model_names::ModelName> {
        self.models.get(id).cloned()
    }

    fn computer(&self) -> Option<String> {
        self.computer.clone()
    }
}

/// Noon on a day in 2026.
const NOON: i64 = 1_797_249_600_000;

pub(in crate::list) fn setting() -> Setting {
    Setting {
        speaker: "Alma".into(),
        whose: alfonso_chat_facts::transcript::Whose::Fonso,
        waits_for: "Alma".into(),
        takes_back: true,
        withdraws_waiting: false,
        retries_unsent: false,
        addressee: Party::Alfonso {
            name: "Alma".into(),
            id: None,
        },
        ask_to: AskTo::Person,
        ask_cards: true,
        call_cards: true,
        names_commands: true,
        prompts: false,
        chat: Some(("broca".into(), "made-up".into())),
        zone: Zone::Utc,
        language: alfonso_chat_facts::Language::English,
        now: NOON,
    }
}

/// One list on a screen, with its rows at every level of detail, checked
/// after every change.
pub(in crate::list) struct Bench {
    pub held: Held,
    pub app: App,
    pub setting: Setting,
    pub view: View,
    /// How the last turn ended.
    pub ending: Option<Arc<Item>>,
    drawn: Drawn,
    pub making: Making,
    levels: Vec<steps::View>,
    /// What only the change sets keep up to date, one for each level.
    lists: Vec<Vec<steps::Row>>,
    /// Whether each change is checked. A check goes over the whole chat.
    pub checks: bool,
}

impl Bench {
    pub fn new() -> Self {
        let levels = Level::ALL
            .map(|level| steps::View::new(level.view(), alfonso_chat_facts::Language::English));
        Self {
            held: Held::new(),
            app: App::default(),
            setting: setting(),
            view: View::Full,
            ending: None,
            drawn: Drawn::new(),
            making: Making::default(),
            lists: vec![Vec::new(); levels.len()],
            levels: levels.into(),
            checks: true,
        }
    }

    /// A chat that is open and holds these, from the top.
    pub fn of(entries: Vec<Entry>) -> Self {
        let mut bench = Self::new();
        bench.checks = false;
        let mut opened = answer(1);
        opened.stretches = vec![Stretch::default()];
        opened.entries = entries;
        assert_eq!(bench.held.opened(&opened), Taken::Done);
        bench.draw();
        bench.checks = true;
        bench.check(&Touched::default());
        bench
    }

    /// The watch says that these are new or changed.
    pub fn notice(&mut self, entries: Vec<Entry>) -> Touched {
        self.notices(entries, Vec::new())
    }

    pub fn notices(&mut self, entries: Vec<Entry>, growth: Vec<Growth>) -> Touched {
        let after = self.held.resume(View::Full).expect("the chat is open").1;
        let mut notice = answer(after + 1);
        notice.after = Some(after);
        notice.entries = entries;
        for entry in &mut notice.entries {
            entry.rev = after + 1;
        }
        notice.growth = growth;
        assert_eq!(self.held.noticed(&notice), Taken::Done);
        self.draw()
    }

    pub fn takes_back(&mut self, id: &str) -> Touched {
        let mut gone = Entry::new(id, Kind::Other);
        gone.state = State::Withdrawn;
        self.notice(vec![gone])
    }

    /// Draws what is held now.
    pub fn draw(&mut self) -> Touched {
        let runs = self.held.runs(self.view);
        // As for a pane, an ending can come while the list stays as it is.
        let cut = self.drawn.next(&self.held, &runs);
        let before = self.order();
        let seen = seen(&self.held, &self.setting, &self.app);
        let news = whole(cut.as_ref(), self.ending.as_ref());
        let touched = self.making.update(seen, news);
        self.keeps_the_order(&before);
        self.check(&touched);
        touched
    }

    pub fn heard(&mut self, about: About, of: &[&str]) -> Touched {
        let seen = seen(&self.held, &self.setting, &self.app);
        let touched = self.making.heard(seen, about, of);
        self.check(&touched);
        touched
    }

    pub fn ask_again(&mut self, about: &[About]) -> Touched {
        let seen = seen(&self.held, &self.setting, &self.app);
        let touched = self.making.ask_again(seen, about);
        self.check(&touched);
        touched
    }

    /// The makers' views with these pins arrived.
    pub fn viewed(&mut self, pins: &[&str]) -> Touched {
        let seen = seen(&self.held, &self.setting, &self.app);
        let touched = self.making.views(seen, pins.iter().copied());
        self.check(&touched);
        touched
    }

    pub fn set(&mut self) -> Touched {
        let seen = seen(&self.held, &self.setting, &self.app);
        let touched = self.making.set(seen);
        self.check(&touched);
        touched
    }

    /// The parts of a chat that is drawn for the first time, which is right
    /// by definition.
    fn anew(&self) -> (Making, Touched) {
        let mut making = Making::default();
        let runs = self.held.runs(self.view);
        let cut = Drawn::new().next(&self.held, &runs);
        let seen = seen(&self.held, &self.setting, &self.app);
        let ending = self.ending.as_ref();
        let touched = cut.map(|cut| making.update(seen, whole(Some(&cut), ending)));
        (making, touched.unwrap_or_default())
    }

    /// Holds the parts, and the rows at each level, to those made anew.
    fn check(&mut self, touched: &Touched) {
        if !self.checks {
            for (level, list) in self.levels.iter_mut().zip(&mut self.lists) {
                level.update(self.making.parts(), touched);
                *list = level.rows().cloned().collect();
            }
            return;
        }
        let (anew, all) = self.anew();
        same("parts", &parts(&self.making), &parts(&anew));
        let lists = self.levels.iter_mut().zip(&mut self.lists);
        for ((level, list), settings) in lists.zip(Level::ALL) {
            let changes = level.update(self.making.parts(), touched);
            for change in changes.changes {
                apply(list, change);
            }
            let rows: Vec<steps::Row> = level.rows().cloned().collect();
            same("rows by their changes", list, &rows);
            let mut fresh =
                steps::View::new(settings.view(), alfonso_chat_facts::Language::English);
            fresh.update(anew.parts(), &all);
            let fresh: Vec<steps::Row> = fresh.rows().cloned().collect();
            same(&settings.name(crate::Language::English), &rows, &fresh);
        }
    }

    /// The keys of the chat's own parts, from the top. A message that waits
    /// isn't among them: it moves up once it is read.
    fn order(&self) -> Vec<Arc<str>> {
        let waits = |row: &&Row| row.spot.place.starts_with('~');
        let rows = self.making.rows.iter().filter(|row| !waits(row));
        rows.flat_map(|row| row.keys.iter().cloned()).collect()
    }

    fn keeps_the_order(&self, before: &[Arc<str>]) {
        let after = self.order();
        let stays = |a: &[Arc<str>], b: &[Arc<str>]| -> Vec<Arc<str>> {
            let b: BTreeSet<&Arc<str>> = b.iter().collect();
            a.iter().filter(|key| b.contains(key)).cloned().collect()
        };
        assert_eq!(stays(before, &after), stays(&after, before));
    }

    /// The things that show, from the top.
    pub fn things(&self) -> Vec<Thing> {
        let parts = self.making.parts().iter();
        parts.map(|part| part.what.clone()).collect()
    }

    /// The item with this key.
    pub fn item(&self, key: &str) -> Item {
        match self.making.parts().get(key).map(|part| &part.what) {
            Some(Thing::Item(item)) => (**item).clone(),
            other => panic!("{key} is no item but {other:?}"),
        }
    }
}

fn seen<'a>(held: &'a Held, setting: &'a Setting, app: &'a App) -> Seen<'a> {
    Seen {
        held,
        setting,
        outside: app,
    }
}

/// The cut of a list that shows whole.
fn whole<'a>(cut: Option<&'a Cut<'a>>, ending: Option<&'a Arc<Item>>) -> News<'a> {
    News {
        cut,
        ending,
        ..News::default()
    }
}

pub(in crate::list) fn parts(making: &Making) -> Vec<String> {
    let parts = making.parts().iter();
    parts
        .map(|part| {
            format!(
                "{} {:?} {:?} {:?} {:?} {:?}",
                part.key, part.begins_work, part.entry, part.origin, part.stopped, part.what
            )
        })
        .collect()
}

#[track_caller]
pub(in crate::list) fn same<T: PartialEq + std::fmt::Debug>(what: &str, new: &[T], old: &[T]) {
    let at = new.iter().zip(old).take_while(|(a, b)| a == b).count();
    assert!(
        new == old,
        "{what}: {} of them, {} expected; at {at}\n   is {:?}\n  not {:?}",
        new.len(),
        old.len(),
        new.get(at),
        old.get(at)
    );
}

/// Does to a list what a change says, as an app's list does.
pub(in crate::list) fn apply(list: &mut Vec<steps::Row>, change: steps::Change) {
    let find = |list: &[steps::Row], key: &str| {
        let at = list.iter().position(|row| *row.key == *key);
        at.unwrap_or_else(|| panic!("no row {key}"))
    };
    match change {
        steps::Change::Put { row, after, was } => {
            if let Some(was) = was {
                list.remove(find(list, &was));
            }
            let at = after.map_or(0, |after| 1 + find(list, &after));
            list.insert(at, row);
        }
        steps::Change::Replace { row } => {
            let at = find(list, &row.key);
            list[at] = row;
        }
        steps::Change::Remove { key } => {
            list.remove(find(list, &key));
        }
    }
}

pub(in crate::list) fn answer(as_of: u64) -> Answer {
    let mut answer = Answer::default();
    answer.log = "log".into();
    answer.as_of = as_of;
    answer
}

/// An entry with made-up content. `at` is its place in the chat.
pub(in crate::list) fn entry(id: &str, kind: Kind, at: u32, content: Value) -> Entry {
    let mut entry = Entry::new(id, kind);
    entry.rev = 1;
    entry.place = format!("{at:010}.00000");
    entry.message = Some(id.split('#').next().unwrap_or(id).to_owned());
    entry.at_ms = Some(NOON);
    let Value::Object(content) = content else {
        panic!("content is an object");
    };
    entry.content = content;
    entry
}

pub(in crate::list) fn waiting(id: &str, text: &str) -> Entry {
    let mut entry = entry(id, Kind::Person, 0, json!({"text": text}));
    entry.place = format!("~{id}");
    let queued = json!({"acceptedAtMs": NOON, "state": "queued"});
    if let Value::Object(queued) = queued {
        entry.content.extend(queued);
    }
    entry.state = State::Waiting;
    entry.message = None;
    entry
}

pub(in crate::list) fn person(id: &str, at: u32, text: &str) -> Entry {
    entry(id, Kind::Person, at, json!({"text": text}))
}

/// Words of the Fonso's to the person.
pub(in crate::list) fn reply(id: &str, at: u32, text: &str) -> Entry {
    entry(id, Kind::Passage, at, json!({"text": text, "final": true}))
}

/// A message through `say`, which can quote the person.
pub(in crate::list) fn say(id: &str, at: u32, text: &str, quotes: Option<(&str, &str)>) -> Entry {
    let to = quotes
        .map(|(message, words)| json!({"messageId": message, "quote": words, "verified": true}));
    entry(id, Kind::Say, at, json!({"text": text, "replyTo": to}))
}

/// Something that woke the Fonso, as its record says.
pub(in crate::list) fn woken(kind: &str, refs: Value, excerpt: &str) -> Value {
    json!({"text": "<system-reminder>\nInbox: 1 notice.\n</system-reminder>",
        "notice": {"sender": "prefrontal", "deliveredAs": "idle_start"},
        "wake": {"items": [{"kind": kind, "refs": refs, "at": NOON, "excerpt": excerpt,
            "from": null, "to": null}]}})
}

/// The person's answer to an ask.
pub(in crate::list) fn answered(id: &str, at: u32, ask: &str, words: &str) -> Entry {
    let refs = json!({"ask": ask, "question": "Ship it?", "by": "person",
        "answer": {"text": words}});
    entry(id, Kind::AskAnswer, at, woken("ask_answer", refs, words))
}

pub(in crate::list) fn call(id: &str, at: u32, tool: &str, input: Value) -> Entry {
    let content = json!({"tool": tool, "callId": id, "callKey": format!("{id}/key"),
        "input": input, "startedAtMs": NOON, "finishedAtMs": NOON + 1_000});
    entry(id, Kind::Call, at, content)
}

/// The call with what its maker recorded of it. The objects are those that
/// Chat Views serves.
pub(in crate::list) fn with_record(mut call: Entry, record: Value) -> Entry {
    call.content.insert("record".into(), record);
    call
}

/// A command that the Fonso described and left running, once its reply named
/// the task.
pub(in crate::list) fn in_background(id: &str, at: u32, task: &str, name: &str) -> Entry {
    let input = json!({"command": "cargo test", "description": name, "background": true});
    let record = json!({"phase": "background_started", "taskId": task});
    with_record(call(id, at, "bash", input), record)
}

pub(in crate::list) fn in_state(mut entry: Entry, state: State) -> Entry {
    entry.state = state;
    entry
}

pub(in crate::list) fn grown(id: &str, onto: u64, text: &str) -> Growth {
    Growth::new(id, onto + 1, onto, text)
}

#[test]
fn a_view_is_told_what_the_work_does_and_nothing_of_how_a_chat_came() {
    // The Fonso works while a call runs. The views take that from outside
    // the list, as they do for any chat.
    let mut bench = Bench::of(vec![person("p", 1, "Look"), {
        let looks = call("a", 2, "read", json!({"filePath": "/a.rs"}));
        in_state(looks, State::Running)
    }]);
    for level in &mut bench.levels {
        level.set(bench.making.parts(), ViewChange::Working(true));
        let last = level.rows().last().map(|row| &row.what);
        assert!(matches!(last, Some(steps::What::End)), "{last:?}");
    }
    assert!(bench.making.parts().get(&key("a", Kind::Call)).is_some());
}
