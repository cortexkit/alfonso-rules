//! Everything at once: computers, Fonsos that move, a storage, a person, all of them unreliable, with a clock.
//!
//! The world knows what really became of each message. After every single event the rules of [`World::check`] are looked
//! at. In the end the world is well, and each message has arrived or has stopped with a reason.
//!
//! In half of the worlds, the app has had an outbox of its own until now, and brings its messages at one of its starts.
//! In other lives a sender gives its messages to the running outbox instead.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chat_outbox::{
    Action, Address, Answer, Awaits, Brought, Change, ChatShows, Command, ComputerId, Door, Event,
    FonsoId, ForNow, Kept, Letter, Message, MessageId, Millis, NotRun, Offers, Outcome, Place,
    PostState, Request, RequestId, Room, RoomShows, SendAgain, Shows, Standing, State, To, Turned,
    Unsent, WaitingPost, WaitingPosts, Was, Why, Write, bring,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, Random, SECOND, at, busy, cases, id_in, refused, room, to_mila,
    to_the_room,
};

const COMPUTERS: [&str; 2] = ["studio", "laptop"];
const MILA: usize = 0;
const WORKER: usize = 1;
const ROOM: usize = 2;

/// A chat or a room, as it really is.
struct Chat {
    /// What it has taken and what hasn't ended without arriving, in the order in which it was taken.
    log: Vec<Entry>,
    /// What has ended without arriving, with the moment.
    ended: Vec<(MessageId, Millis)>,
    /// What somebody has taken back.
    taken_back: BTreeSet<MessageId>,
    /// Only Mila's changes.
    address: Address,
    is_moving: bool,
    /// Counts the places, so that each is another one.
    moves: usize,
    /// What the chat was given at an earlier place, and has only as something that was said since. So nobody finds it by its id.
    is_nameless: BTreeSet<MessageId>,
}

struct Entry {
    id: MessageId,
    words: usize,
    order: u64,
    taken: Millis,
    /// The chat shows it.
    has_landed: bool,
    /// The list says that nobody knows.
    is_unknown: bool,
}

/// What really became of some words of the person.
#[derive(Default)]
struct Words {
    chat: usize,
    /// All ids under which they went.
    ids: BTreeSet<MessageId>,
    /// When they got in line, as a count.
    order: u64,
    /// They are on the storage, so they mustn't vanish.
    is_kept: bool,
    /// The person has deleted them, or has them back in the field.
    is_given_up: bool,
    /// A try has gone here, and nobody on the phone can know what became of it.
    unsure_at: Option<ComputerId>,
    /// While they were in doubt at an old place, later ones have gone to the new one.
    has_strayed: bool,
    /// When a chat took them last. After thirty days the words may go, whatever became of them.
    taken: Option<Millis>,
    /// They ended without arriving, and for two days nobody looked. The list doesn't say so any more.
    was_dropped: bool,
    /// They are in the field again.
    is_in_the_field: bool,
    /// For a post: whether it's urgent, and which one it answers.
    chosen: (bool, Option<u64>),
    /// They come from the other store, and stood like this there.
    came_as: Option<&'static str>,
    taken_in: bool,
    stopped_outside: bool,
}

/// What a computer remembers of an id.
struct Memory {
    since: Millis,
    params: String,
    answer: String,
}

enum Thing {
    Answer(RequestId, Outcome),
    /// The storage has finished the oldest write.
    Disk,
    TellPlace,
    TellComputer(usize),
    MoveEnds,
}

struct World {
    app: App,
    random: Random,
    coming: Vec<(Millis, Thing)>,
    writes: VecDeque<Write>,
    chats: [Chat; 3],
    is_up: [bool; 2],
    is_paired: [bool; 2],
    memory: BTreeMap<(ComputerId, MessageId), Memory>,
    /// Every id that a chat or a room has ever taken.
    taken: BTreeSet<MessageId>,
    /// The computer looks into its memory before it looks whether the chat is still there.
    remembers_first: bool,
    words: Vec<Words>,
    /// Commands that wait for their answer.
    asked: Vec<(MessageId, Command)>,
    /// Those that wait until a computer has let go of the message.
    wished: Vec<(MessageId, Command)>,
    /// Messages that take a new place in line as soon as that is stored.
    in_line: BTreeMap<MessageId, (usize, u64)>,
    /// Commands whose answer may have got lost with the app, with their moments.
    repeats: Vec<(Millis, Letter)>,
    /// At its next start the app brings the messages of its old outbox.
    changes_over: bool,
    /// The messages that it has brought, and when.
    brought: (Vec<Brought>, Millis),
    /// What the other sender keeps until a successful answer.
    outside: BTreeMap<MessageId, Brought>,
    takes_messages_in: bool,
    count: u64,
    is_well: bool,
    log: Vec<String>,
    seen: BTreeSet<String>,
}

fn text_of(words: usize) -> String {
    format!("words-{words}")
}

fn chosen_in(to: &To) -> (bool, Option<u64>) {
    match to {
        To::Room {
            urgent, answers, ..
        } => (*urgent, *answers),
        To::Fonso { .. } | To::Chat { .. } => (false, None),
    }
}

fn words_in(text: &str) -> usize {
    let number = text.strip_prefix("words-").expect("words of this world");
    number.parse().expect("a number")
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let chat = |computer, session| Chat {
            log: Vec::new(),
            ended: Vec::new(),
            taken_back: BTreeSet::new(),
            address: at(computer, "broca", session),
            is_moving: false,
            moves: 0,
            is_nameless: BTreeSet::new(),
        };
        let remembers_first = random.once_in(2);
        let mut world = Self {
            app: App::new(),
            random,
            coming: Vec::new(),
            writes: VecDeque::new(),
            chats: [
                chat("studio", "ses_mila"),
                chat("laptop", "ses_worker"),
                chat("studio", "a room"),
            ],
            is_up: [false; 2],
            is_paired: [true; 2],
            memory: BTreeMap::new(),
            taken: BTreeSet::new(),
            remembers_first,
            words: Vec::new(),
            asked: Vec::new(),
            wished: Vec::new(),
            in_line: BTreeMap::new(),
            repeats: Vec::new(),
            changes_over: false,
            brought: (Vec::new(), 0),
            outside: BTreeMap::new(),
            takes_messages_in: false,
            count: 0,
            is_well: false,
            log: Vec::new(),
            seen: BTreeSet::new(),
        };
        world.comes(Thing::TellPlace);
        world
    }

    fn now(&self) -> Millis {
        self.app.now.steady
    }

    /// What has happened last, or everything if only one case is run.
    fn story(&self) -> String {
        let is_alone = std::env::var("CHAT_OUTBOX_CASE").is_ok();
        let lines = if is_alone { usize::MAX } else { 60 };
        self.log[self.log.len().saturating_sub(lines)..].join("\n")
    }

    fn number(&mut self) -> u64 {
        self.count += 1;
        self.count
    }

    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && self.random.once_in(once_in)
    }

    fn comes(&mut self, thing: Thing) {
        let delay = if self.is_well {
            20
        } else {
            match self.random.below(10) {
                0..7 => self.random.between(0, 200),
                7..9 => self.random.between(0, 30 * SECOND),
                _ => self.random.between(0, 10 * MINUTE),
            }
        };
        // The library ends each request by itself after a while.
        let most = match thing {
            Thing::Answer(..) => 2 * MINUTE,
            _ => delay,
        };
        self.coming.push((self.now() + delay.min(most), thing));
    }

    fn standing(&self, computer: usize) -> Standing {
        match (self.is_paired[computer], self.is_up[computer]) {
            (false, _) => Standing::NotPaired,
            (true, true) => Standing::Here,
            (true, false) => Standing::Away,
        }
    }

    // ---- The phone.

    fn happens(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now()));
        let actions = self.app.handles(event);
        for action in actions {
            if !matches!(action, Action::Changed(_)) {
                self.log.push(format!("    -> {action:?}"));
            }
            self.act(action);
        }
        self.check();
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Write(write) => {
                self.writes.push_back(write);
                self.comes(Thing::Disk);
            }
            Action::Send(request) => self.serve(&request),
            Action::Reply {
                id,
                command,
                answer,
            } => self.is_answered(&id, command, &answer),
            Action::PlaceIsOld(_) => self.comes(Thing::TellPlace),
            Action::Changed(_) | Action::UnknownCode { .. } => {}
            Action::Unreadable(id) => panic!("{id} can't be read\n{}", self.story()),
            Action::ReadRetry { .. } => panic!("no guarded retry was offered\n{}", self.story()),
            Action::Files(_) | Action::OurMistake { .. } => {
                panic!("no message has files here\n{}", self.story());
            }
        }
    }

    fn is_answered(&mut self, id: &MessageId, command: Command, answer: &Answer) {
        let is_it = |(asked, what): &(MessageId, Command)| asked == id && *what == command;
        if let Some(place) = self.wished.iter().position(is_it) {
            self.wished.remove(place);
            return self.wish_has_ended(id, command, answer);
        }
        let place = self.asked.iter().position(is_it);
        let place = place.unwrap_or_else(|| panic!("nobody has asked\n{}", self.story()));
        self.asked.remove(place);
        let is_done = matches!(answer, Answer::Done(_));
        if command == Command::TakeIn {
            match answer {
                Answer::Done(kept) => {
                    assert!(
                        self.app.disk.contains_key(kept),
                        "Done before storage\n{}",
                        self.story()
                    );
                    self.outside.remove(id);
                }
                Answer::NotStored => {
                    assert!(self.outside.contains_key(id), "{}", self.story());
                    assert!(!self.app.disk.contains_key(id), "{}", self.story());
                    self.seen.insert("TakeIn write failed".to_owned());
                }
                other => panic!("unexpected intake answer: {other:?}\n{}", self.story()),
            }
        }
        if command == Command::Send {
            assert!(
                is_done || *answer == Answer::NotStored,
                "{answer:?}\n{}",
                self.story()
            );
        }
        if !is_done {
            self.in_line.remove(id);
        }
    }

    /// The storage has this write, and the world learns what it's about.
    fn puts(&mut self, write: Write) {
        for change in &write.changes {
            let id = change.id();
            if let Some((words, order)) = self.in_line.remove(id) {
                self.words[words].order = order;
                self.words[words].is_kept = true;
                self.words[words].ids.insert(id.clone());
            }
            if let Change::HandBack { text, to, .. } = change {
                let number = words_in(text);
                assert_eq!(chosen_in(to), self.words[number].chosen, "{}", self.story());
                assert!(!self.is_in_a_chat(number), "{}", self.story());
                let words = &mut self.words[number];
                assert!(
                    !words.is_in_the_field,
                    "it's in the field twice\n{}",
                    self.log.join("\n")
                );
                (words.is_given_up, words.is_in_the_field) = (true, true);
            } else if let Change::Bare { id, .. } = change {
                self.may_lose_its_words(id);
            }
        }
        self.app.puts(write);
    }

    /// Words that the person wanted to have back may only go when the Fonso has them, or when they are deleted.
    fn may_lose_its_words(&mut self, id: &MessageId) {
        if self.is_to_be_deleted(id) || self.is_being_deleted(id) {
            let words = self.words.iter_mut().find(|words| words.ids.contains(id));
            words.expect("somebody has written it").is_given_up = true;
        }
        let step = &self.record(id)["message"]["step"];
        let is_wanted = step["taken"]["wish"]["what"] == "edit"
            || step["stopped"]["is_wanted_back"] == true
            || step["stopped"]["why"] == "taken_back";
        let is_deleted = self.is_being_deleted(id);
        // What was sent again lives on under another id, and its end is in the same write.
        let lives_on = self.asked.contains(&(id.clone(), Command::SendAgain));
        let words = self.words.iter().position(|words| words.ids.contains(id));
        assert!(
            !is_wanted || is_deleted || lives_on || self.is_in_a_chat(words.expect("somebody's")),
            "{id} has lost its words\n{}",
            self.story()
        );
    }

    /// Whether the person has told the app to delete it and hasn't heard yet how that ended.
    fn is_being_deleted(&self, id: &MessageId) -> bool {
        let delete = (id.clone(), Command::Delete);
        self.asked.contains(&delete) || self.wished.contains(&delete)
    }

    /// Whether the storage knows that the person wants to delete a message that a computer has.
    fn is_to_be_deleted(&self, id: &MessageId) -> bool {
        let is_kept = self.app.disk.contains_key(id);
        is_kept && self.record(id)["message"]["step"]["taken"]["wish"]["what"] == "delete"
    }

    /// The person hears what has become of their wish to have a message back.
    fn wish_has_ended(&mut self, id: &MessageId, command: Command, answer: &Answer) {
        self.seen.insert(format!("Wish {}", name(answer)));
        let words = self.words.iter().position(|words| words.ids.contains(id));
        let has_landed = self.chats.iter().flat_map(|chat| &chat.log);
        let mut has_landed = has_landed.filter(|entry| Some(entry.words) == words);
        let has_landed = has_landed.next_back().is_some_and(|entry| entry.has_landed);
        let message = self.app.outbox.message(id);
        let is_right = match (answer, command) {
            (Answer::Done(_), Command::Edit) => {
                let is_stopped = |message: &Message| matches!(message.state, State::Stopped { .. });
                message.is_some_and(is_stopped) && !self.is_in_a_chat(words.expect("somebody's"))
            }
            (Answer::Done(_), _) => message.is_none(),
            (Answer::HasArrived, _) => has_landed,
            (Answer::Gone, _) => message.is_none(),
            (Answer::NotNow, _) => message.is_some_and(|message| message.taking_back.is_some()),
            (Answer::NotTakenBack | Answer::NotStored, _) => message.is_some(),
            _ => false,
        };
        assert!(is_right, "{id}: {answer:?}, {message:?}\n{}", self.story());
    }

    /// The rules that hold at every moment.
    fn check(&mut self) {
        let mut shown = BTreeSet::new();
        for message in self.app.outbox.all_messages() {
            let number = words_in(&message.text);
            let words = &self.words[number];
            let is_in_a_chat = self.is_in_a_chat(number);
            assert!(shown.insert(number), "twice on the page\n{}", self.story());
            let (surely_not, may_have) = match &message.state {
                State::OnItsWay => (!message.has_left_unanswered, false),
                // While a try is under way, nothing is offered, and nobody says anything about this one.
                State::Waiting {
                    may_have_arrived, ..
                } => (
                    !may_have_arrived && message.offers.delete,
                    *may_have_arrived,
                ),
                State::Taken { .. } => {
                    assert!(self.taken.contains(&message.id), "{}", self.story());
                    (false, false)
                }
                State::Stopped { why, .. } => {
                    let may_have = *why == Why::MayHaveArrived;
                    (!may_have, may_have)
                }
            };
            assert!(!may_have || message.has_left_unanswered, "{message:?}");
            let is_taken = matches!(message.state, State::Taken { .. });
            assert!(!is_taken || !message.has_left_unanswered, "{message:?}");
            let surely_not = surely_not || !is_taken && !message.has_left_unanswered;
            assert!(
                !(surely_not && is_in_a_chat),
                "{message:?} has arrived\n{}",
                self.story()
            );
            // Also what an earlier place of the chat had taken, because nobody can be asked about it any more.
            let was_left_behind = self.chats[MILA].moves > 0 && self.taken.contains(&message.id);
            assert!(
                !may_have || words.unsure_at.is_some() || was_left_behind,
                "{message:?} surely hasn't left\n{}",
                self.story()
            );
            // What waits ends some day, and somebody has to look.
            if matches!(message.state, State::OnItsWay | State::Waiting { .. }) {
                let is_looked_after =
                    self.app.outbox.wake_at().is_some() || !self.writes.is_empty();
                assert!(is_looked_after, "it waits for ever\n{}", self.story());
            }
            if message.taking_back.is_some() {
                assert!(matches!(message.state, State::Taken { .. }));
                assert_eq!(message.offers, Offers::default());
                assert!(self.app.outbox.wake_at().is_some(), "{}", self.story());
                self.seen.insert("Taking back".to_owned());
            }
            let name = match &message.state {
                State::OnItsWay => "OnItsWay".to_owned(),
                State::Taken { .. } => "Taken".to_owned(),
                State::Waiting { what, .. } => format!("Waiting {}", name(what)),
                State::Stopped { why, .. } => format!("Stopped {}", name(why)),
            };
            self.seen.insert(name);
        }
        for (number, words) in self.words.iter().enumerate() {
            let in_chats = self.chats.iter().flat_map(|chat| &chat.log);
            let times = in_chats.filter(|entry| entry.words == number).count();
            assert!(times <= 1, "{number} is there twice\n{}", self.story());
            let is_somewhere = shown.contains(&number)
                || times == 1
                || words.is_given_up
                || (words.ids.iter())
                    .any(|id| self.is_to_be_deleted(id) || self.is_being_deleted(id))
                || words.was_dropped
                || words
                    .taken
                    .is_some_and(|taken| self.now() - taken >= 30 * DAY)
                || !words.is_kept && !words.taken_in
                || words.ids.iter().any(|id| {
                    self.outside
                        .get(id)
                        .is_some_and(|message| words_in(&message.text) == number)
                });
            assert!(is_somewhere, "{number} has vanished\n{}", self.story());
        }
        if self.writes.is_empty() {
            assert_eq!(self.asked, [], "a command has no answer\n{}", self.story());
        }
    }

    fn is_in_a_chat(&self, words: usize) -> bool {
        let mut entries = self.chats.iter().flat_map(|chat| &chat.log);
        entries.any(|entry| entry.words == words)
    }

    /// Android ends the app, at any moment.
    fn ends_and_starts(&mut self) {
        if self.chats[MILA].is_moving {
            self.seen.insert("Restart during a move".to_owned());
        }
        // The storage may have got some of the last writes, although nobody has heard of it.
        while !self.writes.is_empty() && self.random.once_in(2) {
            if let Some(write) = self.writes.pop_front() {
                self.puts(write);
            }
        }
        self.writes.clear();
        for message in self.app.outbox.all_messages() {
            // It has stopped, so later ones may have gone. When the storage hasn't heard of the stop, the message goes on
            // after the start, behind them.
            let is_stopped = matches!(message.state, State::Stopped { .. });
            if is_stopped && self.record(&message.id)["message"]["step"]["waiting"].is_object() {
                self.words[words_in(&message.text)].has_strayed = true;
            }
        }
        self.coming
            .retain(|(_, thing)| matches!(thing, Thing::MoveEnds));
        self.asked.clear();
        self.wished.clear();
        self.in_line.clear();
        for (id, record) in &self.app.disk {
            let record = String::from_utf8_lossy(record.bytes());
            let Some(place) = record.find(r#""left":{"door":"#) else {
                continue;
            };
            let computer = COMPUTERS
                .into_iter()
                .min_by_key(|computer| record[place..].find(computer).unwrap_or(usize::MAX));
            let words = self.words.iter_mut().find(|words| words.ids.contains(id));
            let words = words.expect("somebody has written it");
            words.unsure_at = computer.map(ComputerId::new);
        }
        let after = match self.random.below(8) {
            0..4 => self.random.between(0, MINUTE),
            4..7 => self.random.between(0, 3 * HOUR),
            _ => self.random.between(0, 3 * DAY),
        };
        self.log.push(format!("{} the app ends", self.now()));
        self.time_passes(after);
        self.takes_over();
        let is_behind = self.is_set_back();
        let steady = self.now();
        let actions = self.app.starts_again_raw();
        // For the world, time goes on. The app has got a clock that began anew.
        let shift = self.now() - steady;
        for (at, _) in &mut self.coming {
            *at += shift;
        }
        for chat in &mut self.chats {
            for entry in &mut chat.log {
                entry.taken += shift;
            }
            for (_, ended) in &mut chat.ended {
                *ended += shift;
            }
        }
        for taken in self.words.iter_mut().filter_map(|it| it.taken.as_mut()) {
            *taken += shift;
        }
        for memory in self.memory.values_mut() {
            memory.since += shift;
        }
        self.brought.1 += shift;
        self.log.push(format!("{} and starts", self.now()));
        for action in actions {
            self.act(action);
        }
        self.check();
        for computer in 0..COMPUTERS.len() {
            self.comes(Thing::TellComputer(computer));
        }
        if !self.random.once_in(4) {
            self.comes(Thing::TellPlace);
        }
        // The page has never got an answer, so it sends the last commands again.
        for (sent, letter) in std::mem::take(&mut self.repeats) {
            if self.now() - sent - shift < 47 * HOUR && self.random.once_in(2) {
                self.sends(letter);
                if let Some((again, _)) = self.repeats.last_mut() {
                    // The computer counts from the first one.
                    *again = sent + shift;
                }
            }
        }
        // The other store was not told to remove these copies, even if the disk finished the write.
        for message in self.outside.values().cloned().collect::<Vec<_>>() {
            let was_stored = self.app.disk.contains_key(&message.id);
            self.offers_intake(message.clone());
            if was_stored {
                assert!(!self.outside.contains_key(&message.id), "{}", self.story());
                self.seen
                    .insert("TakeIn repeated after commit and restart".to_owned());
            }
        }
        if let Some((behind, is_set_right)) = is_behind {
            self.knows_the_clock(|world| {
                if is_set_right {
                    let after = world.random.between(0, 2 * MINUTE);
                    world.run(after);
                    world.app.now.real += behind;
                    world.happens(Event::Tick);
                }
            });
        }
    }

    /// What is stored of a message.
    fn record(&self, id: &MessageId) -> Value {
        let bytes = self.app.disk[id].bytes();
        serde_json::from_slice(&bytes[1..]).expect("JSON")
    }

    /// Whether a message waits in another store that may have left. The outbox can only take the moment on it as it is. If
    /// somebody sets the clock back meanwhile, the first try looks younger than it is, and nobody could notice.
    fn needs_the_clock(&self) -> bool {
        let mut outside = self.outside.values();
        outside.any(|it| matches!(it.was, Was::MayHaveLeft { .. }))
    }

    /// While the app is closed, somebody sets the clock back, or the phone starts with a clock that is behind. Says by how
    /// much, and whether it's set right soon after the start.
    ///
    /// An app can't notice a clock that is behind by less than the age of its messages. So the world does that only when it's
    /// set right before a computer can have forgotten one.
    fn is_set_back(&mut self) -> Option<(Millis, bool)> {
        if !self.random.once_in(4) || self.needs_the_clock() {
            return None;
        }
        let ages = self.app.disk.keys().filter_map(|id| {
            let until = &self.record(id)["message"]["step"]["waiting"]["left"]["until"];
            let first_at = until["at"].as_i64()? - until["given"].as_i64()?;
            Some(self.app.now.real - first_at)
        });
        let oldest = ages.max().unwrap_or(0);
        let is_set_right = self.random.once_in(2);
        let behind = if is_set_right && oldest < 46 * HOUR && self.random.once_in(2) {
            self.random.between(0, 60 * HOUR)
        } else {
            oldest.max(0) + self.random.between(2 * MINUTE, 1000 * DAY)
        };
        self.log.push(format!("the clock is {behind} behind"));
        self.app.now.real -= behind;
        Some((behind, is_set_right))
    }

    /// The app needs a moment and a storage that works to know after its next start, too, that somebody has set the clock.
    /// Without them the days on its records are wrong, and nothing could tell.
    fn knows_the_clock(&mut self, is_set: impl FnOnce(&mut Self)) {
        self.is_well = true;
        is_set(self);
        self.run(6 * SECOND);
        while !self.writes.is_empty() {
            self.run(MINUTE);
        }
        self.is_well = false;
    }

    /// Time goes by for the computers while no app is there.
    fn time_passes(&mut self, span: Millis) {
        self.app.passes(span);
        loop {
            let now = self.now();
            let due = |(at, _): &(Millis, Thing)| *at <= now;
            let Some(place) = self.coming.iter().position(due) else {
                break;
            };
            if let (_, Thing::MoveEnds) = self.coming.remove(place) {
                self.move_ends();
            }
        }
    }

    // ---- The messages of the other store.

    /// The app is about to start. Once it brings its old messages, and from then on it tries to at each start, as if it
    /// could never mark them in the other store.
    fn takes_over(&mut self) {
        if self.changes_over {
            self.changes_over = false;
            for _ in 0..=self.random.below(8) {
                let chat = self.random.below(3);
                let message = self.any_old_message(chat);
                self.log.push(format!("{} brings {message:?}", self.now()));
                self.brought.0.push(message);
            }
            if self.random.once_in(2) {
                // It ends before anything is stored.
                self.brings();
                let after = self.random.between(0, 3 * HOUR);
                self.time_passes(after);
            }
            let new = self.brings();
            let ids = new.iter().map(|kept| &kept.id);
            assert!(ids.eq(self.brought.0.iter().map(|it| &it.id)));
            let new = new.into_iter().map(|kept| (kept.id, kept.record));
            self.app.disk.extend(new);
            self.brought.1 = self.now();
        }
        // The bare ids stay for 48 hours.
        if self.now() - self.brought.1 < 47 * HOUR {
            assert_eq!(self.brings(), [], "{}", self.story());
        }
    }

    fn brings(&self) -> Vec<Kept> {
        let kept = self.app.disk.iter().map(|(id, record)| Kept {
            id: id.clone(),
            record: record.clone(),
        });
        let kept: Vec<_> = kept.collect();
        bring(&kept, self.brought.0.clone(), self.app.now)
    }

    /// A message as the other store may have it, and what has really become of it.
    fn any_old_message(&mut self, chat: usize) -> Brought {
        let (now, real) = (self.now(), self.app.now.real);
        let number = self.words.len();
        let id = format!("b{number}").as_id();
        let age = self.random.between(0, 60 * HOUR);
        let mut address = self.chats[chat].address.clone();
        // Mila may have lived somewhere else when it left.
        let has_moved = chat == MILA && self.random.once_in(3);
        if has_moved {
            address = at("laptop", "broca", "ses_mila_before");
            self.chats[MILA].moves += 1;
        }
        let door = match chat {
            ROOM => Door::Room(room()),
            _ => Door::Chat(address.clone()),
        };
        let mut said_door = door.clone();
        if self.random.once_in(8) {
            // A mistake of whoever brings it.
            said_door = match chat {
                ROOM => Door::Chat(address.clone()),
                _ => Door::Room(room()),
            };
        }
        let order = self.number();
        self.words.push(Words {
            chat,
            ids: BTreeSet::from([id.clone()]),
            order,
            is_kept: true,
            ..Words::default()
        });
        let (name, was) = match self.random.below(8) {
            0..3 => {
                let refused = self.random.once_in(2).then(|| {
                    let first_at = real + self.random.between(-DAY, HOUR);
                    let named = self.random.between(0, 8 * HOUR);
                    Turned {
                        by: ForNow::AccountLimit,
                        code: "account_limit_exhausted".to_owned(),
                        door: said_door,
                        first_at,
                        not_before: self.random.once_in(2).then_some(first_at + named),
                    }
                });
                let home = Some(address.computer.clone());
                ("NeverLeft", Was::NeverLeft { home, refused })
            }
            3..6 => {
                self.has_perhaps_left(&id, number, &door, age, has_moved);
                let first_at = if self.random.once_in(6) {
                    // Somebody has set the clock back since. A message in another store can be offered for many days, if the
                    // storage fails. Once the clock has passed this moment, nobody could notice any more that it was wrong.
                    let (least, most) = if self.takes_messages_in {
                        (1_000 * DAY, 2_000 * DAY)
                    } else {
                        (2 * MINUTE, 30 * DAY)
                    };
                    real + self.random.between(least, most)
                } else {
                    real - age
                };
                let was = Was::MayHaveLeft {
                    door: said_door,
                    first_at,
                    given: Vec::new(),
                };
                ("MayHaveLeft", was)
            }
            6 => {
                self.has_perhaps_left(&id, number, &door, age, has_moved);
                let was = Was::Stopped {
                    why: Why::MayHaveArrived,
                    code: None,
                    since: real - age,
                    again: self.random.one_of(&[SendAgain::No, SendAgain::SameId]),
                    left: self.random.once_in(2).then_some(said_door),
                };
                ("MayHaveArrived", was)
            }
            _ => {
                let is_final = !has_moved && self.random.once_in(2);
                if is_final {
                    self.chats[chat].ended.push((id.clone(), now - age));
                }
                let pause = self.random.between(-HOUR, 3 * HOUR);
                let was = Was::Stopped {
                    why: Why::NotDelivered(None),
                    code: None,
                    since: real - age,
                    again: if is_final {
                        let not_before = self.random.once_in(2).then_some(real + pause);
                        SendAgain::NewId { not_before }
                    } else {
                        SendAgain::SameId
                    },
                    left: is_final.then_some(said_door),
                };
                ("Stopped", was)
            }
        };
        self.words[number].came_as = Some(name);
        Brought {
            id,
            first_id: None,
            to: self.to(chat),
            text: text_of(number).into(),
            files: Vec::new(),
            written: real - age - self.random.between(0, DAY),
            was,
        }
    }

    /// The other store has sent this message, and nobody has got an answer. Decides what has become of it.
    fn has_perhaps_left(
        &mut self,
        id: &MessageId,
        number: usize,
        door: &Door,
        age: Millis,
        has_moved: bool,
    ) {
        let taken = self.now() - age;
        let Words { chat, order, .. } = self.words[number];
        self.words[number].unsure_at = Some(door.computer().clone());
        for earlier in &mut self.words[..number] {
            // The other store has let it overtake whatever waits in front of it.
            earlier.has_strayed |= earlier.chat == chat;
        }
        let never_ran = self.random.once_in(3);
        if never_ran {
            return;
        }
        let mut answer = format!(r#"{{"eventId":"ev-{id}","state":"sending"}}"#);
        let mut has_arrived = true;
        if chat != ROOM {
            has_arrived = !self.random.once_in(4);
            answer = if has_arrived {
                r#"{"ok":true}"#
            } else {
                r#"{"ok":false,"code":"not_delivered","reason":"withdrawn","terminal":true}"#
            }
            .to_owned();
        }
        let text = text_of(number);
        let params = match door {
            Door::Room(room) => json!({"sendId": id.as_str(), "roomId": room.room, "text": text}),
            Door::Chat(at) if chat == MILA => json!({
                "clientMessageId": id.as_str(), "harness": at.harness, "session": at.session,
                "mode": "steer", "text": text,
            }),
            Door::Chat(at) => json!({
                "clientMessageId": id.as_str(), "harness": at.harness, "session": at.session,
                "text": text,
            }),
        };
        let memory = Memory {
            since: taken,
            params: params.to_string(),
            answer,
        };
        let key = (door.computer().clone(), id.clone());
        self.memory.insert(key, memory);
        if !has_arrived {
            return;
        }
        self.taken.insert(id.clone());
        self.words[number].taken = Some(taken);
        let has_landed = has_moved || self.random.once_in(2);
        self.chats[chat].is_nameless.remove(id);
        self.chats[chat].log.push(Entry {
            id: id.clone(),
            words: number,
            order,
            taken,
            has_landed,
            is_unknown: false,
        });
    }

    // ---- The computers.

    /// The request is on its way. What becomes of it is decided now, and told later or never.
    fn serve(&mut self, request: &Request) {
        if request.operation == "session.chat_take_back" {
            return self.serve_a_wish(request);
        }
        let id = id_in(request);
        let record = &self.app.disk[&id];
        let record = String::from_utf8_lossy(record.bytes()).into_owned();
        assert!(
            record.contains(r#""left":{"door":"#) && record.contains(request.computer.as_str()),
            "it wasn't stored that it leaves: {record}\n{}",
            self.story()
        );
        let index = COMPUTERS
            .into_iter()
            .position(|it| it == request.computer.as_str());
        let index = index.expect("a computer of this world");
        let number = request.number;
        let words = self.words_of(request);
        assert!(
            !self.words[words].stopped_outside,
            "a stopped intake left by itself\n{}",
            self.story()
        );
        if !self.is_up[index] || self.fails(12) {
            return self.comes(Thing::Answer(
                number,
                Outcome::DidNotRun(NotRun::NoConnection),
            ));
        }
        if self.fails(8) {
            return self.comes(Thing::Answer(number, Outcome::DidNotRun(NotRun::NotReady)));
        }
        let gets_lost = self.fails(6);
        if gets_lost {
            self.words[words].unsure_at = Some(request.computer.clone());
        }
        let never_runs = gets_lost && self.random.once_in(2);
        let outcome = if never_runs {
            Outcome::Unknown
        } else {
            self.process(request, &id, words)
        };
        self.log
            .push(format!("    == {outcome:?}, lost: {gets_lost}"));
        if !gets_lost {
            self.comes(Thing::Answer(number, outcome));
        } else if !self.random.once_in(6) {
            self.comes(Thing::Answer(number, Outcome::Unknown));
        }
    }

    /// The person wants to have a message back. What becomes of it is decided now, and told later or never.
    fn serve_a_wish(&mut self, request: &Request) {
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        let id = MessageId::new(params["ids"][0].as_str().expect("an id"));
        let wish = &self.record(&id)["message"]["step"]["taken"]["wish"];
        let deletes = wish["what"] == "delete";
        assert!(wish.is_object(), "the wish isn't stored\n{}", self.story());
        let index = COMPUTERS
            .iter()
            .position(|it| *it == request.computer.as_str());
        let index = index.expect("a computer of this world");
        let number = request.number;
        if !self.is_up[index] || self.fails(8) {
            let why = self
                .random
                .one_of(&[NotRun::NoConnection, NotRun::NotReady]);
            return self.comes(Thing::Answer(number, Outcome::DidNotRun(why)));
        }
        let gets_lost = self.fails(4);
        let outcome = if gets_lost && self.random.once_in(3) {
            Outcome::Unknown
        } else {
            self.gives_back(request, &id, deletes)
        };
        self.log
            .push(format!("    == {outcome:?}, lost: {gets_lost}"));
        if !gets_lost {
            self.comes(Thing::Answer(number, outcome));
        } else if !self.random.once_in(6) {
            self.comes(Thing::Answer(number, Outcome::Unknown));
        }
    }

    fn gives_back(&mut self, request: &Request, id: &MessageId, deletes: bool) -> Outcome {
        let is_its = |chat: &Chat| request.door == Door::Chat(chat.address.clone());
        let Some(place) = self.chats.iter().position(is_its) else {
            return refused("session_held_elsewhere", "");
        };
        if self.chats[place].is_moving {
            return refused("session_moving", "");
        }
        let answers = |gone: bool, stays: &str| {
            let (gone, stays) = if gone {
                (json!([id.as_str()]), json!({}))
            } else {
                (json!([]), json!({ id.as_str(): stays }))
            };
            Outcome::Answered(json!({"result": {"gone": gone, "stays": stays}}).to_string())
        };
        if self.chats[place].taken_back.contains(id) {
            return answers(true, "");
        }
        let says_nothing = self.fails(6);
        let cannot = self.fails(4);
        let why_not = self.random.one_of(&["unavailable", "unsupported"]);
        // In the very moment in which the person wants it, the Fonso can take it.
        if self.fails(6) {
            self.goes_on(place);
        }
        let entries = &self.chats[place].log;
        let entry = entries.iter().find(|entry| entry.id == *id);
        match entry.map(|entry| (entry.has_landed, entry.is_unknown)) {
            Some((true, _)) => return answers(false, "delivered"),
            Some((_, true)) => return answers(false, "unknown"),
            Some(_) if cannot => return answers(false, why_not),
            Some(_) => {}
            None if self.chats[place].ended.iter().any(|(ended, _)| ended == id) => {}
            // It has never had it, or has forgotten it.
            None => return answers(false, "a_later_word"),
        }
        self.lets_go_of(place, id);
        if deletes {
            let words = self.words.iter_mut().find(|words| words.ids.contains(id));
            words.expect("somebody has written it").is_given_up = true;
        }
        // The program was asked, and its answer got lost on that computer. The list says it later.
        answers(!says_nothing, "unknown")
    }

    /// The chat doesn't have this message any more, and refuses it for good.
    fn lets_go_of(&mut self, place: usize, id: &MessageId) {
        let chat = &mut self.chats[place];
        chat.log.retain(|entry| entry.id != *id);
        chat.ended.retain(|(ended, _)| ended != id);
        chat.taken_back.insert(id.clone());
        for ((_, its), memory) in &mut self.memory {
            if its == id {
                memory.answer = r#"{"ok":false,"code":"taken_back","terminal":true}"#.to_owned();
            }
        }
    }

    fn words_of(&self, request: &Request) -> usize {
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        words_in(params["text"].as_str().expect("words"))
    }

    fn process(&mut self, request: &Request, id: &MessageId, words: usize) -> Outcome {
        let chat = self.words[words].chat;
        let is_there = chat != MILA || {
            let session = &self.chats[MILA].address.session;
            let is_the_computer = self.chats[MILA].address.computer == request.computer;
            is_the_computer && request.params.contains(&format!("\"{session}\""))
        };
        let now = self.now();
        let key = (request.computer.clone(), id.clone());
        self.memory
            .retain(|_, memory| now - memory.since < 48 * HOUR);
        if (is_there || self.remembers_first)
            && let Some(memory) = self.memory.get(&key)
        {
            assert_eq!(memory.params, request.params, "another message");
            if self.words[words].came_as.is_some() {
                self.seen.insert("Brought, recognized".to_owned());
            }
            return Outcome::Answered(memory.answer.clone());
        }
        if !is_there {
            return refused("session_held_elsewhere", "");
        }
        if chat == MILA && self.chats[MILA].is_moving {
            return refused("session_moving", "");
        }
        if let Some(outcome) = self.refusal(chat) {
            return outcome;
        }
        let answer = if chat == ROOM {
            format!(r#"{{"eventId":"ev-{id}","roomId":"rm_release","state":"sending"}}"#)
        } else if self.fails(12) {
            let answer = if self.random.once_in(2) {
                r#"{"ok":false,"code":"not_delivered","reason":"spend_check_unavailable","terminal":true}"#
            } else {
                r#"{"ok":false,"code":"not_delivered","reason":"withdrawn","terminal":true}"#
            };
            self.remember(key, request, answer.to_owned());
            return Outcome::Answered(answer.to_owned());
        } else {
            r#"{"ok":true}"#.to_owned()
        };
        self.take(request, id, words, chat);
        self.remember(key, request, answer.clone());
        Outcome::Answered(answer)
    }

    fn remember(&mut self, key: (ComputerId, MessageId), request: &Request, answer: String) {
        let memory = Memory {
            since: self.now(),
            params: request.params.clone(),
            answer,
        };
        self.memory.insert(key, memory);
    }

    fn refusal(&mut self, chat: usize) -> Option<Outcome> {
        if !self.fails(4) {
            return None;
        }
        let wait = match self.random.below(4) {
            0 | 1 => 0,
            2 => self.random.between(0, 2 * MINUTE),
            _ => self.random.between(0, 4 * HOUR),
        };
        Some(match (self.random.below(10), chat) {
            (0..5 | 8 | 9, ROOM) => {
                refused("store_busy", &format!(r#"{{"retry_after_ms":{wait}}}"#))
            }
            (0..5, _) => refused("runner_refused", &busy("account_limit_exhausted", wait)),
            (5, ROOM) => refused("terminal", ""),
            (5, _) => refused("not_found", ""),
            (6, _) => refused("a_later_code", ""),
            (8, _) => refused("spend_check_unavailable", ""),
            (9, _) => refused(
                "runner_refused",
                r#"{"class":"transient","runnerCode":"run_paused","cause":"spend_check"}"#,
            ),
            _ => refused("invalid_request", ""),
        })
    }

    /// A chat or a room takes the message.
    fn take(&mut self, request: &Request, id: &MessageId, words: usize, chat: usize) {
        // Whatever has happened to it, it says what the person has chosen when they sent it.
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        let chosen = (params["urgent"] == true, params["replyToSeq"].as_u64());
        assert_eq!(chosen, self.words[words].chosen, "{}", self.story());
        assert!(!self.words[words].is_in_the_field, "{}", self.story());
        let order = self.words[words].order;
        let has_strayed = self.words[words].has_strayed;
        for entry in &self.chats[chat].log {
            assert!(
                entry.order < order || has_strayed,
                "{} overtakes {words}\n{}",
                entry.words,
                self.story()
            );
        }
        for (number, earlier) in self.words.iter_mut().enumerate() {
            let is_elsewhere = |at: &ComputerId| *at != request.computer;
            // The same computer can also be another chat after two moves.
            if number != words
                && earlier.chat == chat
                && earlier.order < order
                && (earlier.unsure_at.as_ref().is_some_and(is_elsewhere)
                    || earlier.unsure_at.is_some() && self.chats[chat].moves > 0)
            {
                earlier.has_strayed = true;
            }
        }
        let entry = Entry {
            id: id.clone(),
            words,
            order,
            taken: self.now(),
            has_landed: false,
            is_unknown: false,
        };
        self.taken.insert(id.clone());
        self.words[words].taken = Some(self.now());
        self.chats[chat].log.push(entry);
    }

    /// Something happens to the oldest message that waits in a chat.
    fn goes_on(&mut self, chat: usize) {
        let now = self.now();
        let ends = self.fails(4);
        let is_unknown = chat != ROOM && self.fails(8);
        let chat = &mut self.chats[chat];
        let waits = |entry: &Entry| !entry.has_landed && !entry.is_unknown;
        let Some(place) = chat.log.iter().position(waits) else {
            return;
        };
        if ends {
            let entry = chat.log.remove(place);
            chat.ended.push((entry.id, now));
        } else if is_unknown {
            chat.log[place].is_unknown = true;
        } else {
            chat.log[place].has_landed = true;
        }
    }

    /// The app reads a chat, if its computer is there.
    fn is_shown(&mut self, number: usize) {
        let now = self.now();
        let chat = &self.chats[number];
        let computer = COMPUTERS
            .into_iter()
            .position(|it| it == chat.address.computer.as_str());
        if chat.is_moving || !computer.is_some_and(|computer| self.is_up[computer]) {
            return;
        }
        if number != ROOM {
            let is_offered = self.is_well || !self.random.once_in(8);
            let chat = self.chats[number].address.clone();
            self.happens(Event::ChatTakesBack { chat, is_offered });
        }
        // A chat keeps the entry of what it has refused until somebody takes it back.
        let lists_ended = if number == ROOM { 24 * HOUR } else { 90 * DAY };
        let page = if self.is_well {
            1_000
        } else {
            1 + self.random.below(6)
        };
        let is_whole = self.is_well || !self.random.once_in(6);
        for (id, ended) in &self.chats[number].ended {
            let words = self.words.iter_mut().find(|words| words.ids.contains(id));
            if now - ended >= lists_ended
                && let Some(words) = words
            {
                words.was_dropped = true;
            }
        }
        let chat = &self.chats[number];
        let named = |entry: &&Entry| !chat.is_nameless.contains(&entry.id);
        let landed = chat.log.iter().filter(named);
        let landed: Vec<_> = landed.filter(|entry| entry.has_landed).collect();
        let landed = &landed[landed.len().saturating_sub(page)..];
        let real = self.app.now.real - now;
        let oldest = landed.first().map(|entry| entry.taken + real);
        let mut entries: Vec<(MessageId, u8)> = Vec::new();
        for (id, ended) in &chat.ended {
            if now - ended < lists_ended {
                entries.push((id.clone(), 0));
            }
        }
        for entry in (chat.log.iter().filter(named)).filter(|entry| !entry.has_landed) {
            if entry.is_unknown {
                self.words[entry.words].unsure_at = Some(chat.address.computer.clone());
            }
            entries.push((entry.id.clone(), if entry.is_unknown { 1 } else { 2 }));
        }
        if !is_whole {
            entries.truncate(1);
        }
        let event = if number == ROOM {
            let entry = |(id, state): (MessageId, u8)| WaitingPost {
                event: Some(format!("ev-{id}")),
                state: match state {
                    0 => PostState::Rejected {
                        reason: Some("rate_limited".to_owned()),
                    },
                    _ => PostState::Sending { waiting: None },
                },
                id,
            };
            // Another computer of the shared room shows its copy. It knows the ids of the posts, and nothing of what waits here.
            if !self.is_well && self.random.once_in(4) {
                let copy = Event::RoomShows(RoomShows {
                    room: Room {
                        computer: ComputerId::new("laptop"),
                        ..room()
                    },
                    events: landed.iter().map(|it| format!("ev-{}", it.id)).collect(),
                    posts: landed.iter().map(|it| it.id.clone()).collect(),
                    oldest,
                    waiting: None,
                });
                return self.happens(copy);
            }
            Event::RoomShows(RoomShows {
                room: room(),
                events: landed.iter().map(|it| format!("ev-{}", it.id)).collect(),
                posts: Vec::new(),
                oldest,
                waiting: Some(WaitingPosts {
                    is_whole,
                    entries: entries.into_iter().map(entry).collect(),
                }),
            })
        } else {
            let entry = |(id, state): (MessageId, u8)| {
                let shows = match state {
                    0 => Shows::Refused(Unsent {
                        reason: Some("runner_unavailable".to_owned()),
                        ..Unsent::default()
                    }),
                    1 => Shows::Unknown,
                    _ => Shows::Waits {
                        awaits: Some(Awaits::default()),
                    },
                };
                (id, shows)
            };
            let landed = landed.iter().map(|it| (it.id.clone(), Shows::Arrived));
            let mut messages: Vec<(MessageId, Shows)> = landed.collect();
            messages.extend(entries.into_iter().map(entry));
            messages.extend(self.asks_for_the_others(number, &messages));
            Event::ChatShows(ChatShows {
                chat: self.chats[number].address.clone(),
                messages,
            })
        };
        self.happens(event);
    }

    /// The app asks for each message of this chat by its id that went to it, here or at an earlier place, and that it hasn't shown.
    fn asks_for_the_others(
        &self,
        number: usize,
        shown: &[(MessageId, Shows)],
    ) -> Vec<(MessageId, Shows)> {
        let chat = &self.chats[number];
        let messages = self.app.outbox.all_messages().into_iter();
        let is_milas = |to: &To| matches!(to, To::Fonso { fonso, .. } if fonso.as_str() == "mila");
        let others = messages.filter(|message| {
            (message.went_to.as_ref() == Some(&chat.address)
                || number == MILA && message.went_to.is_some() && is_milas(&message.to))
                && shown.iter().all(|(id, _)| *id != message.id)
        });
        let answers = others.map(|message| {
            let id = &message.id;
            let is_it = |entry: &&Entry| entry.id == *id && !chat.is_nameless.contains(id);
            let shows = match chat.log.iter().find(is_it) {
                Some(entry) if entry.has_landed => Shows::Arrived,
                Some(entry) if entry.is_unknown => Shows::Unknown,
                Some(_) => Shows::Waits { awaits: None },
                None if chat.is_nameless.contains(id) => Shows::NeverSeen,
                None if chat.taken_back.contains(id) => Shows::TakenBack,
                None if chat.ended.iter().any(|(ended, _)| ended == id) => {
                    Shows::Refused(Unsent::default())
                }
                None if self.has_given_up(&chat.address.computer, id) => {
                    Shows::Refused(Unsent::default())
                }
                None => Shows::NeverSeen,
            };
            (id.clone(), shows)
        });
        answers.collect()
    }

    /// Whether the computer remembers that it has answered this message with a final no. Then it has seen it.
    fn has_given_up(&self, computer: &ComputerId, id: &MessageId) -> bool {
        let memory = self.memory.get(&(computer.clone(), id.clone()));
        memory.is_some_and(|memory| {
            let is_final = memory.answer.contains(r#""terminal":true"#);
            is_final && self.now() - memory.since < 48 * HOUR
        })
    }

    /// The app asks a chat for a message that never went there, and hears that it was never seen. That means nothing.
    fn asks_the_wrong_chat(&mut self) {
        let chat = at("laptop", "broca", "ses_nobody");
        let messages = self.app.outbox.all_messages().into_iter();
        let messages = messages.map(|message| (message.id.clone(), Shows::NeverSeen));
        let messages: Vec<_> = messages.collect();
        let before = self.app.outbox.all_messages().len();
        self.happens(Event::ChatShows(ChatShows { chat, messages }));
        let after = self.app.outbox.all_messages().len();
        assert_eq!(before, after, "{}", self.story());
    }

    /// Somebody takes back what has ended or still waits, on another device. The app may be closed, and then nobody tells it.
    fn is_taken_back(&mut self, number: usize) {
        let chat = &mut self.chats[number];
        let id = match chat.ended.last() {
            Some((id, _)) => id.clone(),
            None => {
                let waits = |entry: &Entry| !entry.has_landed && !entry.is_unknown;
                let Some(place) = chat.log.iter().position(waits) else {
                    return;
                };
                chat.log[place].id.clone()
            }
        };
        let words = self.words.iter_mut().find(|words| words.ids.contains(&id));
        words.expect("somebody has written it").is_given_up = true;
        self.lets_go_of(number, &id);
    }

    fn move_begins(&mut self) {
        if self.chats[MILA].is_moving {
            return;
        }
        self.chats[MILA].is_moving = true;
        let span = match self.random.below(6) {
            0..3 => self.random.between(SECOND, 5 * MINUTE),
            3 | 4 => self.random.between(MINUTE, 2 * HOUR),
            _ => self.random.between(2 * HOUR, 10 * HOUR),
        };
        if span >= 2 * HOUR {
            self.seen.insert("Move lasting hours".to_owned());
        }
        self.coming.push((self.now() + span, Thing::MoveEnds));
        if self.random.once_in(2) {
            self.comes(Thing::TellPlace);
        }
    }

    fn move_ends(&mut self) {
        let fails = self.random.once_in(5);
        let computer = self.random.one_of(&COMPUTERS);
        let has_new_chat = self.random.once_in(2);
        let knows_the_ids = self.random.once_in(2);
        let chat = &mut self.chats[MILA];
        chat.is_moving = false;
        if fails {
            return;
        }
        // The old runner hands on what it has before it lets go.
        for entry in &mut chat.log {
            entry.has_landed |= !entry.is_unknown;
        }
        chat.ended.clear();
        chat.moves += 1;
        let session = if has_new_chat {
            format!("ses_mila_{}", chat.moves)
        } else {
            chat.address.session.clone()
        };
        chat.address = at(computer, "broca", &session);
        // A chat that comes along as it is keeps its ids. A new one can have only what was said, without them.
        if has_new_chat && !knows_the_ids {
            let ids = chat.log.iter().map(|entry| entry.id.clone());
            chat.is_nameless.extend(ids);
            chat.is_nameless.append(&mut chat.taken_back);
        }
        for words in &mut self.words {
            // What had ended was only listed at the old place.
            let is_in_log = self.chats[MILA]
                .log
                .iter()
                .any(|it| words.ids.contains(&it.id));
            words.was_dropped |= words.chat == MILA && words.is_kept && !is_in_log;
        }
    }

    // ---- The person and the days.

    fn sends(&mut self, letter: Letter) {
        let words = words_in(&letter.text);
        if !self.words[words].is_kept {
            let order = self.number();
            self.in_line.insert(letter.id.clone(), (words, order));
        }
        self.asked.push((letter.id.clone(), Command::Send));
        self.repeats.push((self.now(), letter.clone()));
        self.happens(Event::Send(letter));
    }

    fn offers_intake(&mut self, message: Brought) {
        let words = words_in(&message.text);
        if !self.words[words].is_kept && !self.in_line.contains_key(&message.id) {
            let order = self.number();
            self.in_line.insert(message.id.clone(), (words, order));
        }
        self.asked.push((message.id.clone(), Command::TakeIn));
        self.happens(Event::TakeIn(message));
    }

    fn finds_an_intake(&mut self) {
        if !self.outside.is_empty() && self.random.once_in(3) {
            let at = self.random.below(self.outside.len());
            let message = self
                .outside
                .values()
                .nth(at)
                .expect("an outside copy")
                .clone();
            self.offers_intake(message);
            return;
        }
        // Another sender can finish a message at any moment in the fixed chat.
        let message = self.any_old_message(WORKER);
        let words = words_in(&message.text);
        self.words[words].is_kept = false;
        self.words[words].taken_in = true;
        self.words[words].stopped_outside = matches!(message.was, Was::Stopped { .. });
        self.seen.insert(format!("TakeIn {}", name(&message.was)));
        if self.is_in_a_chat(words) {
            self.seen.insert("TakeIn with earlier delivery".to_owned());
        }
        self.outside.insert(message.id.clone(), message.clone());
        self.offers_intake(message);
    }

    fn to(&self, chat: usize) -> To {
        match chat {
            MILA => to_mila(),
            WORKER => To::Chat {
                chat: self.chats[WORKER].address.clone(),
                mode: None,
            },
            _ => to_the_room(),
        }
    }

    fn writes_something(&mut self) {
        let chat = self.random.below(3);
        let number = self.words.len();
        let id = format!("m{number}").as_id();
        let mut to = self.to(chat);
        if let To::Room {
            urgent, answers, ..
        } = &mut to
        {
            // By the number, so that nothing else of the case depends on it.
            *urgent = number.is_multiple_of(2);
            *answers = (!number.is_multiple_of(3)).then_some(number as u64 + 1);
        }
        self.words.push(Words {
            chat,
            ids: BTreeSet::from([id.clone()]),
            chosen: chosen_in(&to),
            ..Words::default()
        });
        self.sends(Letter {
            id,
            to,
            text: text_of(number).into(),
            files: Vec::new(),
            written: self.app.now.real,
        });
    }

    /// The person does something with a message, whether it's offered or not.
    fn presses(&mut self) {
        let messages = self.app.outbox.all_messages();
        if messages.is_empty() {
            return;
        }
        let message = messages[self.random.below(messages.len())];
        let id = message.id.clone();
        let words = words_in(&message.text);
        // These intakes have no person to send them again, so any request for them would be automatic.
        if self.words[words].stopped_outside {
            return;
        }
        let offers = message.offers;
        if let Some((_, pending)) = self.wished.iter().find(|(asked, _)| *asked == id) {
            // A tap on an older page can ask for the opposite action after the first one was stored.
            if message.taking_back.is_some() && self.random.once_in(4) {
                let (command, event) = if *pending == Command::Edit {
                    (Command::Delete, Event::Delete(id.clone()))
                } else {
                    (Command::Edit, Event::Edit(id.clone()))
                };
                self.wished.push((id, command));
                self.happens(event);
            }
            return;
        }
        if self.asked.iter().any(|(asked, _)| *asked == id) {
            return;
        }
        let is_taken = matches!(message.state, State::Taken { .. });
        // One from before the last start still goes on, and the same command joins it.
        let is_wish = is_taken && (offers.edit || message.taking_back.is_some());
        let presses = if is_wish {
            6 + self.random.below(2)
        } else {
            self.random.below(8)
        };
        let (command, event) = match presses {
            0..3 => (Command::TryNow, Event::TryNow(id.clone())),
            3..6 => {
                let order = self.number();
                let new_id = format!("n{order}").as_id();
                if offers.send_again {
                    self.in_line.insert(id.clone(), (words, order));
                    self.in_line.insert(new_id.clone(), (words, order));
                }
                let id = id.clone();
                (Command::SendAgain, Event::SendAgain { id, new_id })
            }
            6 => (Command::Edit, Event::Edit(id.clone())),
            _ => {
                if offers.delete && !is_taken {
                    self.words[words].is_given_up = true;
                }
                (Command::Delete, Event::Delete(id.clone()))
            }
        };
        if is_wish {
            self.wished.push((id, command));
        } else {
            self.asked.push((id, command));
        }
        self.happens(event);
    }

    fn anything(&mut self) {
        if self.takes_messages_in && self.random.once_in(5) {
            self.finds_an_intake();
            return;
        }
        match self.random.below(24) {
            0..6 => self.writes_something(),
            6..9 => self.presses(),
            9..12 => {
                let computer = self.random.below(2);
                self.is_up[computer] = !self.is_up[computer];
                self.comes(Thing::TellComputer(computer));
            }
            12 => self.move_begins(),
            13 => self.comes(Thing::TellPlace),
            14..17 => {
                let chat = self.random.below(3);
                self.goes_on(chat);
            }
            17..20 => {
                let chat = self.random.below(3);
                self.is_shown(chat);
            }
            20 | 21 => self.ends_and_starts(),
            22 if self.random.once_in(3) => {
                let chat = [MILA, WORKER][self.random.below(2)];
                self.is_taken_back(chat);
            }
            22 if self.random.once_in(4) => {
                let computer = self.random.below(2);
                self.is_paired[computer] = !self.is_paired[computer];
                self.happens(Event::Computer(
                    ComputerId::new(COMPUTERS[computer]),
                    self.standing(computer),
                ));
            }
            22 if self.random.once_in(3) => self.asks_the_wrong_chat(),
            23 => {
                // Somebody sets the clock while the app runs.
                let mut by = self.random.between(-30 * DAY, 30 * DAY);
                if self.needs_the_clock() {
                    by = by.abs();
                }
                self.knows_the_clock(|world| {
                    world.app.now.real += by;
                    world.happens(Event::Tick);
                });
            }
            _ => {}
        }
    }

    fn arrives(&mut self, thing: Thing) {
        match thing {
            Thing::Answer(number, outcome) => self.happens(Event::Ended(number, outcome)),
            Thing::Disk => {
                let Some(write) = self.writes.pop_front() else {
                    return;
                };
                let number = write.number;
                if self.fails(10) {
                    self.happens(Event::NotStored(number));
                } else {
                    self.puts(write);
                    self.happens(Event::Stored(number));
                }
            }
            Thing::TellPlace => {
                let chat = &self.chats[MILA];
                let at = COMPUTERS
                    .iter()
                    .position(|name| *name == chat.address.computer.as_str());
                let place = if chat.is_moving {
                    Place::Moving
                } else if at.is_some_and(|at| !self.is_paired[at]) {
                    Place::OutOfReach
                } else {
                    Place::At(chat.address.clone())
                };
                let place = if self.fails(10) {
                    Place::Unknown
                } else {
                    place
                };
                if place == Place::OutOfReach {
                    self.seen.insert("Out of reach".to_owned());
                }
                self.happens(Event::Fonso(FonsoId::new("mila"), place));
            }
            Thing::TellComputer(computer) => {
                self.happens(Event::Computer(
                    ComputerId::new(COMPUTERS[computer]),
                    self.standing(computer),
                ));
            }
            Thing::MoveEnds => {
                self.move_ends();
                self.comes(Thing::TellPlace);
            }
        }
    }

    /// Lets the time pass with everything that arrives in it.
    fn run(&mut self, span: Millis) {
        let end = self.now() + span;
        loop {
            self.coming.sort_by_key(|(at, _)| *at);
            let arrives = self.coming.first().map(|(at, _)| *at);
            let wakes = self.app.outbox.wake_at();
            let next = arrives.into_iter().chain(wakes).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.app.passes(at - self.now());
            // What has arrived comes first, and the tick last.
            if arrives.is_some_and(|arrives| arrives <= self.now()) {
                let (_, thing) = self.coming.remove(0);
                self.arrives(thing);
            } else {
                self.happens(Event::Tick);
                let wakes = self.app.outbox.wake_at();
                assert!(
                    wakes.is_none_or(|wakes| wakes > self.now()),
                    "it spins\n{}",
                    self.story()
                );
            }
        }
        self.app.passes(end - self.now());
    }

    fn any_time(&mut self) -> Millis {
        match self.random.below(24) {
            0..9 => 0,
            9..15 => self.random.between(0, SECOND),
            15..19 => self.random.between(0, 30 * SECOND),
            19..22 => self.random.between(0, 10 * MINUTE),
            22 => self.random.between(0, 3 * HOUR),
            _ => self.random.between(0, 2 * DAY),
        }
    }

    /// From now on everything works, and after a while there is nothing left to do.
    fn gets_well(&mut self) {
        self.is_well = true;
        self.is_up = [true; 2];
        self.is_paired = [true; 2];
        self.run(3 * HOUR);
        for message in self.outside.values().cloned().collect::<Vec<_>>() {
            self.offers_intake(message);
        }
        self.comes(Thing::TellPlace);
        for computer in 0..COMPUTERS.len() {
            self.comes(Thing::TellComputer(computer));
        }
        self.run(8 * DAY);
        for chat in [MILA, WORKER, ROOM] {
            for _ in 0..100 {
                self.goes_on(chat);
            }
            self.is_shown(chat);
        }
        self.run(HOUR);
        assert!(
            self.outside.is_empty(),
            "the other copy is still needed\n{}",
            self.story()
        );
        for message in self.app.outbox.all_messages() {
            let has_ended = matches!(message.state, State::Stopped { .. } | State::Taken { .. });
            assert!(has_ended, "{message:?}\n{}", self.story());
            assert_eq!(message.taking_back, None, "{}", self.story());
            // Nothing waits any more for a place that its Fonso has left.
            let is_left_behind = matches!(message.state, State::Taken { .. })
                && matches!(message.to, To::Fonso { .. })
                && message.went_to.as_ref() != Some(&self.chats[MILA].address);
            assert!(!is_left_behind, "{message:?}\n{}", self.story());
        }
        assert_eq!(self.wished, [], "{}", self.story());
        assert_eq!(self.app.outbox.left_to_send(), None);
        for (number, words) in self.words.iter().enumerate() {
            if let Some(name) = words.came_as {
                let end = if self.is_in_a_chat(number) {
                    "has arrived"
                } else {
                    "hasn't arrived"
                };
                self.seen.insert(format!("Brought {name}, {end}"));
            }
        }
        // Nothing is left of what has arrived, and of what the chats could list the ids go after sixty days.
        self.run(70 * DAY);
        let stopped = self.app.outbox.all_messages().len();
        assert_eq!(self.app.disk.len(), stopped, "{}", self.story());
        assert_eq!(self.app.outbox.wake_at(), None, "{}", self.story());
    }
}

/// The first word of how something prints.
fn name(what: &impl std::fmt::Debug) -> String {
    let text = format!("{what:?}");
    let end = text.find([' ', '(', '{']).unwrap_or(text.len());
    text[..end].to_owned()
}

#[test]
fn whatever_happens_each_message_arrives_once_or_says_why_not() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("whatever_happens", 1_000, |case| {
        let mut world = World::new(case);
        let mut changes_over = world.random.once_in(2).then(|| world.random.below(20));
        for round in 0..200 {
            // Sometimes the app has messages of its own by then.
            if changes_over.take_if(|at| *at == round).is_some() {
                world.changes_over = true;
                world.ends_and_starts();
            }
            world.anything();
            let time = world.any_time();
            world.run(time);
        }
        world.gets_well();
        let mut all = seen.lock().expect("no other case has failed");
        all.append(&mut world.seen);
    });
    if std::env::var("CHAT_OUTBOX_CASE").is_err() {
        // A rule that never applied would show here.
        let seen = seen.into_inner().expect("no case has failed");
        let expected = [
            "Brought MayHaveArrived, has arrived",
            "Brought MayHaveArrived, hasn't arrived",
            "Brought MayHaveLeft, has arrived",
            "Brought MayHaveLeft, hasn't arrived",
            "Brought NeverLeft, has arrived",
            "Brought NeverLeft, hasn't arrived",
            "Brought Stopped, has arrived",
            "Brought Stopped, hasn't arrived",
            "Brought, recognized",
            "Move lasting hours",
            "OnItsWay",
            "Out of reach",
            "Restart during a move",
            "Stopped ChatNotRunning",
            "Stopped Invalid",
            "Stopped MayHaveArrived",
            "Stopped Moved",
            "Stopped NotDelivered",
            "Stopped NotPaired",
            "Stopped Refused",
            "Stopped RoomEnded",
            "Stopped TakenBack",
            "Stopped TooLong",
            "Stopped Unknown",
            "Taken",
            "Taking back",
            "Waiting Answer",
            "Waiting Computer",
            "Waiting Move",
            "Waiting Place",
            "Waiting Refusal",
            "Waiting Service",
            "Waiting Storage",
            "Wish Done",
            "Wish HasArrived",
            "Wish NotNow",
            "Wish NotStored",
            "Wish NotTakenBack",
        ];
        // A long search also finds what is too rare for the usual one, such as the end of a wish whose message went at that moment.
        let missing: Vec<_> = expected
            .iter()
            .filter(|its| !seen.contains(**its))
            .collect();
        assert!(missing.is_empty(), "never seen: {missing:?}");
    }
}

#[test]
fn taking_in_during_a_random_life_keeps_every_copy_safe_and_answers_once() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("taking_in_during_a_random_life", 200, |case| {
        let mut world = World::new(case);
        world.takes_messages_in = true;
        for _ in 0..200 {
            world.anything();
            let time = world.any_time();
            world.run(time);
        }
        world.gets_well();
        seen.lock()
            .expect("no other case has failed")
            .append(&mut world.seen);
    });
    if std::env::var("CHAT_OUTBOX_CASE").is_err() {
        let seen = seen.into_inner().expect("no case has failed");
        for expected in [
            "TakeIn NeverLeft",
            "TakeIn MayHaveLeft",
            "TakeIn Stopped",
            "TakeIn write failed",
            "TakeIn repeated after commit and restart",
            "TakeIn with earlier delivery",
        ] {
            assert!(seen.contains(expected), "never seen: {expected}");
        }
    }
}
