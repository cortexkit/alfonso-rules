use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chat_outbox::{
    Action, Address, Answer, Change, ChatShows, Command, Event, Found, Letter, Line, MessageId,
    Now, Outbox, Outcome, Request, Shows, Standing, To,
};
use chat_own::{Call, Own};
use serde_json::{Value, json};

use super::support::{Feed, WAITS, answer, chat, id, ids, ids_in};

const READ: &str = "session.chat_read";
const BACK: &str = "session.chat_take_back";

struct Random(u64);

impl Random {
    fn pick(&mut self, choices: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 32) as usize) % choices
    }
}

#[derive(Default, Debug)]
struct Seen {
    edit: u32,
    handed_back: u32,
    delete: u32,
    deleted: u32,
    again: u32,
    renamed: usize,
    second: u32,
    loses: u32,
    session: u32,
    log: u32,
    reads: u32,
    cleanup: u32,
    others: u32,
    overlap: u32,
}

struct World {
    random: Random,
    now: Now,
    chat: Address,
    outbox: Outbox,
    own: Own,
    computer: BTreeMap<MessageId, Shows>,
    log: u64,
    version: u64,
    watch: Feed,
    connected: bool,
    requests: VecDeque<(Request, Outcome)>,
    calls: [Option<(Call, Outcome)>; 2],
    abandoned: Vec<Call>,
    next_id: u64,
    originals: BTreeSet<String>,
    origins: BTreeMap<MessageId, String>,
    deleted: BTreeSet<String>,
    drafts: BTreeSet<String>,
    seen: Seen,
}

impl World {
    fn new(seed: u64) -> Self {
        let now = Now {
            steady: 0,
            real: 1_800_000_000_000,
        };
        let chat = chat();
        let (outbox, actions) = Outbox::start(
            Found {
                kept: vec![],
                follow: true,
            },
            now,
        );
        assert!(actions.is_empty());
        let mut world = Self {
            random: Random(seed),
            now,
            own: Own::new(chat.clone()),
            chat,
            outbox,
            computer: BTreeMap::new(),
            log: 0,
            version: 1,
            watch: Feed::default(),
            connected: true,
            requests: VecDeque::new(),
            calls: [None, None],
            abandoned: Vec::new(),
            next_id: 0,
            originals: BTreeSet::new(),
            origins: BTreeMap::new(),
            deleted: BTreeSet::new(),
            drafts: BTreeSet::new(),
            seen: Seen::default(),
        };
        world.event(Event::Computer(world.chat.computer.clone(), Standing::Here));
        world.watch();
        world
    }

    fn event(&mut self, event: Event) {
        let mut actions = VecDeque::from(self.outbox.handle(event, self.now));
        while let Some(action) = actions.pop_front() {
            match action {
                Action::Write(write) => {
                    for change in write.changes {
                        if let Change::HandBack { id, text, .. } = change {
                            assert_eq!(&*text, self.origins[&id]);
                            assert!(self.drafts.insert(text.to_string()), "two drafts of {text}");
                            self.seen.handed_back += 1;
                        }
                    }
                    actions.extend(self.outbox.handle(Event::Stored(write.number), self.now));
                }
                Action::Send(request) => {
                    assert!(self.connected);
                    let result = if request.operation == BACK {
                        self.take_back(&ids_in(&request.params))
                    } else {
                        assert_eq!(request.operation, "session.enqueue_user_message");
                        let params: Value = serde_json::from_str(&request.params).unwrap();
                        let name = id(params["clientMessageId"].as_str().unwrap());
                        assert_eq!(params["text"], self.origins[&name]);
                        if !self.computer.contains_key(&name) {
                            let shows = if self.random.pick(3) == 0 {
                                Shows::Refused(Default::default())
                            } else {
                                WAITS
                            };
                            self.put(name.clone(), shows);
                        }
                        let body = match self.computer[&name] {
                            Shows::TakenBack => {
                                r#"{"ok":false,"code":"taken_back","terminal":true}"#
                            }
                            Shows::Refused(_) => {
                                r#"{"ok":false,"code":"not_delivered","reason":"handover_failed","terminal":true}"#
                            }
                            _ => r#"{"ok":true}"#,
                        };
                        Outcome::Answered(body.into())
                    };
                    self.requests.push_back((request, result));
                }
                Action::Reply {
                    id,
                    command: Command::Delete,
                    answer: Answer::Done(_),
                    ..
                } => {
                    self.deleted.insert(self.origins[&id].clone());
                    self.seen.deleted += 1;
                }
                _ => {}
            }
        }
    }

    fn put(&mut self, id: MessageId, shows: Shows) {
        self.version += 1;
        self.computer.insert(id, shows);
    }

    fn take_back(&mut self, ids: &[MessageId]) -> Outcome {
        let mut gone = Vec::new();
        let mut stays = BTreeMap::new();
        for name in ids {
            if self.computer.get(name) == Some(&Shows::Arrived) {
                stays.insert(name.as_str(), "delivered");
            } else {
                self.put(name.clone(), Shows::TakenBack);
                gone.push(name.as_str());
            }
        }
        Outcome::Answered(json!({"result": {"gone": gone, "stays": stays}}).to_string())
    }

    fn watch(&mut self) {
        self.watch.end = Some((format!("log-{}", self.log), self.version));
        self.watch.entries.clone_from(&self.computer);
    }

    fn fresh_id(&mut self, prefix: &str) -> MessageId {
        self.next_id += 1;
        id(&format!("{prefix}-{}", self.next_id))
    }

    fn write_message(&mut self, second: bool) {
        let name = self.fresh_id(if second { "other" } else { "own" });
        let text = format!("note-{}", self.next_id);
        self.origins.insert(name.clone(), text.clone());
        self.originals.insert(text.clone());
        if second {
            self.seen.second += 1;
            self.put(name, WAITS);
        } else {
            self.event(Event::Send(Letter {
                id: name,
                text: text.into(),
                files: Vec::new(),
                written: self.now.real,
                to: To::Chat {
                    chat: self.chat.clone(),
                    mode: None,
                },
            }));
        }
    }

    fn read_by_id(&self, names: &[MessageId]) -> Outcome {
        let mut entries = Vec::new();
        let mut missing = Vec::new();
        for name in names {
            let Some(shows) = self.computer.get(name) else {
                missing.push(name.as_str());
                continue;
            };
            let state = match shows {
                Shows::Arrived => "settled",
                Shows::Waits { .. } => "waiting",
                Shows::Refused(_) => "refused",
                Shows::TakenBack => "withdrawn",
                _ => panic!("unexpected server state: {shows:?}"),
            };
            entries.push(json!({"id":name.as_str(), "kind":"person", "rev":1, "place":"p", "state":state, "content":{}}));
        }
        answer(
            &format!("log-{}", self.log),
            self.version,
            &entries,
            &missing,
        )
    }

    fn reconcile(&mut self) {
        if self.connected {
            let heard = self.own.list_shows(&self.watch);
            if let Some(is_offered) = heard.gives_back {
                self.event(Event::ChatTakesBack {
                    chat: self.chat.clone(),
                    is_offered,
                });
            }
            if !heard.news.is_empty() {
                self.event(Event::ChatShows(ChatShows {
                    chat: self.chat.clone(),
                    messages: heard.news,
                }));
            }
        }
        let messages: Vec<_> = self
            .outbox
            .messages(&Line::Chat(self.chat.clone()))
            .into_iter()
            .cloned()
            .collect();
        self.seen.renamed += self
            .own
            .outbox_has(&messages, &self.outbox.settled_ids(), Some(&self.watch))
            .len();
        if !self.connected {
            return;
        }

        for call in self.own.asks(&self.watch, self.now.steady) {
            let names = ids(&call);
            assert!(!names.is_empty() && names.len() <= 100);
            let (lane, outcome) = if call.operation == READ {
                self.seen.reads += 1;
                (0, self.read_by_id(&names))
            } else {
                assert_eq!(call.operation, BACK);
                let waits = names
                    .iter()
                    .all(|id| self.watch.entries.get(id) == Some(&WAITS));
                let refused = names.iter().all(|id| {
                    matches!(
                        self.watch.entries.get(id),
                        Some(Shows::Refused(_) | Shows::Unknown)
                    )
                });
                assert!(waits ^ refused, "one kind of delete per call");
                if waits {
                    self.seen.others += 1;
                } else {
                    self.seen.cleanup += 1;
                }
                (usize::from(waits), self.take_back(&names))
            };
            assert!(
                self.calls[lane].replace((call, outcome)).is_none(),
                "a second call in lane {lane}"
            );
        }
        if self.calls.iter().all(Option::is_some) {
            self.seen.overlap += 1;
        }
    }

    fn end_request(&mut self, lost: bool) {
        if let Some((request, outcome)) = self.requests.pop_front() {
            self.seen.loses += u32::from(lost);
            self.event(Event::Ended(
                request.number,
                if lost { Outcome::Unknown } else { outcome },
            ));
        }
    }

    fn end_call(&mut self, lane: usize, lost: bool) {
        if let Some((call, outcome)) = self.calls[lane].take() {
            self.seen.loses += u32::from(lost);
            let outcome = if lost { Outcome::Unknown } else { outcome };
            self.own.has_ended(call.number, &outcome, self.now.steady);
        }
    }

    fn session(&mut self) {
        self.seen.session += 1;
        self.connected = !self.connected;
        self.own.is_new_session();
        self.abandoned.extend(
            self.calls
                .iter_mut()
                .filter_map(|call| call.take().map(|(call, _)| call)),
        );
        let standing = if self.connected {
            Standing::Here
        } else {
            Standing::Away
        };
        self.event(Event::Computer(self.chat.computer.clone(), standing));
        if self.connected {
            self.own.is_opened();
            self.watch.end = None;
            self.watch.entries.clear();
        } else {
            while !self.requests.is_empty() {
                self.end_request(true);
            }
        }
    }

    fn command(&mut self, command: Command) {
        let messages = self.outbox.messages(&Line::Chat(self.chat.clone()));
        let others: Vec<_> = self
            .watch
            .entries
            .iter()
            .filter(|(id, shows)| {
                matches!(shows, Shows::Waits { .. } | Shows::Refused(_))
                    && self.outbox.message(id).is_none()
            })
            .map(|(id, _)| id.clone())
            .collect();
        let pick = self.random.pick(messages.len() + others.len() + 1);
        if let Some(message) = messages.get(pick) {
            let name = message.id.clone();
            match command {
                Command::Edit => {
                    self.seen.edit += 1;
                    self.event(Event::Edit(name));
                }
                Command::Delete => {
                    self.seen.delete += 1;
                    self.event(Event::Delete(name));
                }
                Command::SendAgain => {
                    self.seen.again += 1;
                    let new_id = self.fresh_id("retry");
                    self.origins
                        .insert(new_id.clone(), self.origins[&name].clone());
                    self.event(Event::SendAgain { id: name, new_id });
                }
                _ => panic!("unexpected command"),
            }
        } else if let Some(other) = others
            .get(pick - messages.len())
            .filter(|_| command == Command::Delete)
        {
            self.deleted.insert(self.origins[other].clone());
            self.seen.delete += 1;
            self.own.deletes_other(other, &self.watch, self.now.steady);
        }
    }

    fn another_turn(&mut self) {
        let waits: Vec<_> = self
            .computer
            .iter()
            .filter(|(_, shows)| **shows == WAITS)
            .map(|(id, _)| id.clone())
            .collect();
        if let Some(name) = waits.get(self.random.pick(waits.len() + 1)) {
            let shows = match self.random.pick(3) {
                0 => Shows::Arrived,
                1 => Shows::Refused(Default::default()),
                _ => {
                    self.deleted.insert(self.origins[name].clone());
                    Shows::TakenBack
                }
            };
            self.put(name.clone(), shows);
        }
    }

    fn advance(&mut self, elapsed: i64) {
        self.now.steady += elapsed;
        self.now.real += elapsed;
        self.event(Event::Tick);
        self.own.tick(self.now.steady);
    }

    fn step(&mut self) {
        let lose = self.random.pick(3) == 0;
        match self.random.pick(16) {
            0 => self.write_message(false),
            1 => self.write_message(true),
            2 => self.session(),
            3 if self.connected => {
                self.seen.log += 1;
                self.log += 1;
                self.watch.end = None;
                self.watch.entries.clear();
                self.own.is_opened();
            }
            4 => self.command(Command::Edit),
            5 => self.command(Command::Delete),
            6 => self.command(Command::SendAgain),
            7 => self.another_turn(),
            8 | 9 if self.connected => self.watch(),
            10 => self.end_request(lose),
            11 => self.end_call(0, lose),
            12 => self.end_call(1, lose),
            13 => {
                if let Some(call) = self.abandoned.pop() {
                    self.own
                        .has_ended(call.number, &Outcome::Unknown, self.now.steady);
                }
            }
            _ => self.advance(1_000),
        }
        self.reconcile();
    }

    fn finish(&mut self, seed: u64) {
        if !self.connected {
            self.session();
        }
        // Let retries and the final watch arrive, but don't add new messages or new taps.
        for _ in 0..20 {
            self.end_call(0, false);
            self.end_call(1, false);
            while !self.requests.is_empty() {
                self.end_request(false);
            }
            self.advance(61_000);
            self.watch();
            self.reconcile();
        }
        assert!(
            self.calls.iter().all(Option::is_none),
            "unsettled call in life {seed}"
        );
        assert!(
            self.requests.is_empty(),
            "unsettled outbox request in life {seed}"
        );
        let hidden = self.own.hidden(Some(&self.watch), true);
        assert!(hidden.is_empty(), "still hidden in life {seed}: {hidden:?}");
        let messages = self.outbox.messages(&Line::Chat(self.chat.clone()));
        let mut visible = BTreeMap::<&str, usize>::new();
        for message in &messages {
            *visible.entry(&message.text).or_default() += 1;
        }
        for (name, shows) in &self.computer {
            if *shows != Shows::TakenBack && !messages.iter().any(|message| message.id == *name) {
                *visible.entry(&self.origins[name]).or_default() += 1;
            }
        }
        for text in &self.drafts {
            *visible.entry(text).or_default() += 1;
        }
        for original in &self.originals {
            let count = visible.get(original.as_str()).copied().unwrap_or(0);
            assert!(
                count == 1 || count == 0 && self.deleted.contains(original),
                "life {seed}: {original} has {count} places and was deleted: {}",
                self.deleted.contains(original)
            );
        }
    }
}

#[test]
fn random_lives_keep_every_message_once_and_never_overlap_calls_in_the_same_lane() {
    let mut total = Seen::default();
    for seed in 1..=96 {
        let mut world = World::new(seed);
        for _ in 0..240 {
            world.step();
        }
        world.finish(seed);
        let seen = world.seen;
        total.edit += seen.edit;
        total.handed_back += seen.handed_back;
        total.delete += seen.delete;
        total.deleted += seen.deleted;
        total.again += seen.again;
        total.renamed += seen.renamed;
        total.second += seen.second;
        total.loses += seen.loses;
        total.session += seen.session;
        total.log += seen.log;
        total.reads += seen.reads;
        total.cleanup += seen.cleanup;
        total.others += seen.others;
        total.overlap += seen.overlap;
    }
    let counts = [
        total.edit,
        total.handed_back,
        total.delete,
        total.deleted,
        total.again,
        total.second,
        total.loses,
        total.session,
        total.log,
        total.reads,
        total.cleanup,
        total.others,
        total.overlap,
    ];
    assert!(
        total.renamed > 0 && counts.into_iter().all(|count| count > 0),
        "missing coverage: {total:?}"
    );
}
