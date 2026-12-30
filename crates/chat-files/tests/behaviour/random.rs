//! Everything at once: a person who writes with photos and files, the outbox, the files, a storage and two computers, all
//! of them unreliable, with a clock.
//!
//! The world knows what really became of each file. After every single event the rules of [`World::check`] are looked at. In
//! the end the world is well. Then each message has gone at most once and with exactly its files, byte for byte, nothing
//! has gone that the person had deleted before, and every file in the app's folder has its line and every line its file.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chat_files::{Call, CallId, File, Files, Kept, Limits, OwnerId};
use chat_files_fakes::{Chat, Computers, Takes, digest};
use chat_outbox::{
    Address, Answer, ChatShows, Command, ComputerId, FileId, FileOrder, FilesSay, FonsoId, Found,
    Letter, MessageId, Millis, NotRun, Outbox, Outcome, Place, Request, RequestId, Shows, Standing,
    State, To, Unsent, Why,
};
use serde_json::Value;

use crate::support::{DAY, HOUR, KIB, MINUTE, Random, SECOND, cases};

const COMPUTERS: [&str; 2] = ["studio", "laptop"];
const MILA: usize = 0;
const WORKER: usize = 1;
/// The world's time nought, as the time of day.
const REAL: Millis = 1_800_000_000_000;

/// Whom a line in `message_files` belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Of {
    Draft,
    Message(MessageId),
}

#[derive(Clone, Debug)]
struct Line {
    of: Of,
    file: File,
    record: Option<chat_files::Record>,
}

/// A write that the storage hasn't finished.
enum Write {
    Outbox(chat_outbox::Write),
    Files(chat_files::Write),
}

/// What a person has written, and what really became of it.
#[derive(Default)]
struct Words {
    text: String,
    chat: usize,
    /// Its files, in their order.
    files: Vec<FileId>,
    ids: BTreeSet<MessageId>,
    is_kept: bool,
    /// The person has deleted the message or has it back in the field.
    is_given_up: bool,
    /// A try has gone here, and nobody on the phone can know what became of it.
    is_unsure: bool,
    taken: Option<Millis>,
    was_dropped: bool,
}

/// A message in a chat.
struct Entry {
    id: MessageId,
    words: usize,
    has_landed: bool,
    ends_because: Option<&'static str>,
}

struct Ended {
    id: MessageId,
    reason: &'static str,
}

enum Thing {
    Sent(RequestId, Outcome),
    Called(CallId, Outcome),
    /// The answer was lost, and the computer does it only now.
    RunsLate(Call, Vec<u8>),
    Disk,
    MadeSmaller(File, Option<u64>),
    TellPlace,
    TellComputer(usize),
    TellLimits(usize),
    MoveEnds,
}

struct World {
    random: Random,
    now: Millis,
    /// The phone's steady clock began here.
    began: Millis,
    outbox: Outbox,
    files: Files,

    // The storage.
    records: BTreeMap<MessageId, chat_outbox::Record>,
    lines: Vec<Line>,
    /// The files in the app's folder, with the moment at which each came there.
    folder: BTreeMap<String, (Vec<u8>, Millis)>,
    writes: VecDeque<Write>,

    // Everything else.
    computers: Computers,
    chats: [Chat; 2],
    /// Until then the phone isn't paired with the computer that Mila has moved to.
    mila_is_away_until: Millis,
    logs: [Vec<Entry>; 2],
    ended: [Vec<Ended>; 2],
    is_up: [bool; 2],
    coming: Vec<(Millis, Thing)>,
    words: Vec<Words>,
    /// What each file has to be when it arrives: its bytes as the line names them.
    contents: BTreeMap<FileId, Vec<u8>>,
    /// The upload of each file that the phone knows of for sure, and that nothing has made useless.
    known: BTreeMap<FileId, String>,
    /// So often a piece of an upload was lost since it got further, by the upload's id.
    lost: BTreeMap<String, u32>,
    /// The uploads that a computer has refused for good, so that it's right to begin anew.
    refused: BTreeSet<String>,
    asked: Vec<(MessageId, Command)>,
    count: u64,
    is_well: bool,
    /// Everything works, except that answers to `upload.finish` get lost.
    loses_only_the_end: bool,
    log: Vec<String>,
    seen: BTreeSet<String>,
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let takes = [(); 2].map(|()| takes(&mut random));
        let [mila, worker] = takes;
        let chat = |computer: &str, session: &str, takes, folder| Chat {
            address: Address {
                computer: ComputerId::new(computer),
                harness: "broca".to_owned(),
                session: session.to_owned(),
            },
            is_moving: false,
            takes,
            folder,
            may_write: true,
        };
        // One service remembers for two days and another for a month. Neither may be relied on for longer.
        let remembers = if random.once_in(2) { 2 * DAY } else { 30 * DAY };
        let computers = Computers::new(remembers, 200 * KIB);
        let found = Found {
            kept: Vec::new(),
            follow: true,
        };
        let clocks = chat_outbox::Now {
            steady: 0,
            real: REAL,
        };
        let mut world = Self {
            random,
            now: 0,
            began: 0,
            outbox: Outbox::start(found, clocks).0,
            files: Files::start(Vec::new(), 0),
            records: BTreeMap::new(),
            lines: Vec::new(),
            folder: BTreeMap::new(),
            writes: VecDeque::new(),
            computers,
            chats: [
                chat("studio", "ses_mila", mila, 1),
                chat("studio", "ses_worker", worker, 2),
            ],
            mila_is_away_until: 0,
            logs: [Vec::new(), Vec::new()],
            ended: [Vec::new(), Vec::new()],
            is_up: [false; 2],
            coming: Vec::new(),
            words: Vec::new(),
            contents: BTreeMap::new(),
            known: BTreeMap::new(),
            lost: BTreeMap::new(),
            refused: BTreeSet::new(),
            asked: Vec::new(),
            count: 0,
            is_well: false,
            loses_only_the_end: false,
            log: Vec::new(),
            seen: BTreeSet::new(),
        };
        world.comes(Thing::TellPlace);
        world
    }

    /// What has happened last, or everything if only one case is run.
    fn story(&self) -> String {
        let is_alone = std::env::var("PHONE_FILES_CASE").is_ok();
        let lines = if is_alone { usize::MAX } else { 60 };
        self.log[self.log.len().saturating_sub(lines)..].join("\n")
    }

    fn number(&mut self) -> u64 {
        self.count += 1;
        self.count
    }

    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && !self.loses_only_the_end && self.random.once_in(once_in)
    }

    fn delay(&mut self) -> Millis {
        if self.is_well {
            return 20;
        }
        match self.random.below(12) {
            0..9 => self.random.between(0, 200),
            9..11 => self.random.between(0, 30 * SECOND),
            _ => self.random.between(0, 10 * MINUTE),
        }
    }

    fn comes(&mut self, thing: Thing) {
        let delay = self.delay();
        let delay = match thing {
            // The library ends each call by itself after a while.
            Thing::Sent(..) | Thing::Called(..) => delay.min(2 * MINUTE),
            _ => delay,
        };
        self.coming.push((self.now + delay, thing));
    }

    // ---- The loop that joins the outbox and the files.

    fn tell_outbox(&mut self, event: chat_outbox::Event) {
        self.log.push(format!("{} {event:?}", self.now));
        let now = chat_outbox::Now {
            steady: self.now - self.began,
            real: REAL + self.now,
        };
        let actions = self.outbox.handle(event, now);
        self.act_for_the_outbox(actions);
    }

    fn act_for_the_outbox(&mut self, actions: Vec<chat_outbox::Action>) {
        use chat_outbox::{Action, Change};
        for action in actions {
            if !matches!(action, Action::Changed(_)) {
                self.log.push(format!("    -> {action:?}"));
            }
            match action {
                Action::Write(write) => {
                    let mut begins = Vec::new();
                    for change in &write.changes {
                        if let Change::Begin {
                            id,
                            files,
                            from: None,
                            ..
                        } = change
                        {
                            begins.push((id.clone(), files.clone()));
                        }
                    }
                    self.writes.push_back(Write::Outbox(write));
                    self.comes(Thing::Disk);
                    for (id, files) in begins {
                        let files = files.iter().map(|id| self.line(id).file.clone());
                        let has = chat_files::Event::Has {
                            owner: id.into(),
                            files: files.collect(),
                        };
                        self.tell_files(has);
                    }
                }
                Action::Send(request) => self.serve_message(&request),
                Action::Reply {
                    id,
                    command,
                    answer,
                } => self.is_answered(&id, command, &answer),
                Action::Files(order) => {
                    if let FileOrder::Bring { wanted, .. } = &order {
                        let is_known = |id: &String| {
                            let upload = self.computers.uploads.get(id);
                            let is_there = upload.is_some_and(|upload| upload.to == wanted.to);
                            is_there && !wanted.spent.contains(id)
                        };
                        // In another chat an upload is worth nothing, also when the Fonso comes back.
                        self.known
                            .retain(|file, id| !wanted.files.contains(file) || is_known(id));
                    }
                    self.tell_files(order.into());
                }
                Action::PlaceIsOld(_) => self.comes(Thing::TellPlace),
                Action::Changed(_) => {}
                Action::ReadRetry { .. } => {
                    panic!("this world never offers a guarded retry\n{}", self.story())
                }
                Action::UnknownCode { code, .. } | Action::OurMistake { code, .. } => {
                    panic!("{code} is no code of this world\n{}", self.story());
                }
                Action::Unreadable(id) => panic!("{id} can't be read\n{}", self.story()),
            }
        }
    }

    fn tell_files(&mut self, event: chat_files::Event) {
        self.log.push(format!("{} files: {event:?}", self.now));
        let actions = self.files.handle(event, self.now - self.began);
        self.act_for_the_files(actions);
    }

    fn act_for_the_files(&mut self, actions: Vec<chat_files::Action>) {
        use chat_files::Action;
        for action in actions {
            if !matches!(action, Action::Progress(_)) {
                self.log.push(format!("    -> files: {action:?}"));
            }
            match action {
                Action::Write(write) => {
                    self.writes.push_back(Write::Files(write));
                    self.comes(Thing::Disk);
                }
                Action::Call(call) => self.serve_call(call),
                Action::MakeSmaller {
                    file, max_bytes, ..
                } => {
                    self.seen.insert("made smaller".to_owned());
                    self.comes(Thing::MadeSmaller(file, max_bytes));
                }
                Action::Say { owner, to, says } => {
                    let name = match &says {
                        FilesSay::Ready(_) => "ready".to_owned(),
                        FilesSay::Stopped { why, .. } => format!("stopped {}", name(why)),
                        FilesSay::Refused { .. } => "heard".to_owned(),
                    };
                    // In this world nobody deletes a file behind the app's back.
                    assert!(!name.contains("NotOnThis"), "{owner}\n{}", self.story());
                    self.seen.insert(name);
                    let id = MessageId::new(owner.as_str());
                    self.tell_outbox(chat_outbox::Event::Files { id, to, says });
                }
                Action::PhotosSay { owner, .. } => panic!("{owner} is no answer"),
                Action::Progress(owner) => {
                    if let Some(progress) = self.files.progress(&owner) {
                        assert!(progress.percent <= 100 && progress.number <= progress.of);
                    }
                }
            }
        }
    }

    fn is_answered(&mut self, id: &MessageId, command: Command, answer: &Answer) {
        let place = self
            .asked
            .iter()
            .position(|(asked, what)| asked == id && *what == command);
        let place = place.unwrap_or_else(|| panic!("nobody has asked\n{}", self.story()));
        self.asked.remove(place);
        if command == Command::Send {
            let is_good = matches!(answer, Answer::Done(_) | Answer::NotStored);
            assert!(is_good, "{answer:?}\n{}", self.story());
        }
    }

    // ---- The storage.

    fn line(&self, id: &FileId) -> &Line {
        let line = self.lines.iter().find(|line| line.file.id == *id);
        line.unwrap_or_else(|| panic!("{id} has no line\n{}", self.story()))
    }

    fn number_of(&self, id: &MessageId) -> usize {
        let words = self.words.iter().position(|words| words.ids.contains(id));
        words.unwrap_or_else(|| panic!("nobody has written {id}\n{}", self.story()))
    }

    /// Everything of this message goes, and its files with it.
    fn forget_files(&mut self, id: &MessageId) {
        let of = Of::Message(id.clone());
        let (gone, stay) = std::mem::take(&mut self.lines)
            .into_iter()
            .partition(|line| line.of == of);
        self.lines = stay;
        for line in gone {
            // Nothing may be thrown away before the message stands in the chat, or the person has given it up.
            let number = self.number_of(id);
            let words = &self.words[number];
            let is_in_a_chat = self.is_in_a_chat(number);
            let is_old = words
                .taken
                .is_some_and(|taken| self.now - taken >= 30 * DAY);
            assert!(
                is_in_a_chat || words.is_given_up || words.was_dropped || is_old,
                "{line:?} is thrown away too early\n{}",
                self.story()
            );
            self.folder.remove(&line.file.stored_as);
        }
    }

    fn puts_for_the_outbox(&mut self, write: chat_outbox::Write) {
        use chat_outbox::Change;
        for change in write.changes {
            match change {
                Change::Begin {
                    id,
                    record,
                    files,
                    from,
                } => {
                    self.records.insert(id.clone(), record);
                    let of = match &from {
                        Some(old) => {
                            let number = self.number_of(old);
                            self.words[number].ids.insert(id.clone());
                            Of::Message(old.clone())
                        }
                        None => {
                            let number = self.number_of(&id);
                            self.words[number].is_kept = true;
                            Of::Draft
                        }
                    };
                    for file in &files {
                        let line = self.lines.iter_mut().find(|line| line.file.id == *file);
                        let line = line.expect("a line");
                        assert_eq!(line.of, of);
                        line.of = Of::Message(id.clone());
                    }
                    let is_left = self.lines.iter().any(|line| line.of == of);
                    assert!(from.is_none() || !is_left, "all of them change");
                }
                Change::TakeIn { id, .. } => {
                    panic!("{id} comes from outside, and nobody here does that")
                }
                Change::Keep { id, record } => {
                    self.records.insert(id, record);
                }
                Change::Bare { id, record } => {
                    self.records.insert(id.clone(), record);
                    let is_deleted = self.asked.contains(&(id.clone(), Command::Delete));
                    let number = self.number_of(&id);
                    self.words[number].is_given_up |= is_deleted;
                    self.forget_files(&id);
                }
                Change::HandBack { id, record, .. } => {
                    self.records.insert(id.clone(), record);
                    let number = self.number_of(&id);
                    self.words[number].is_given_up = true;
                    for line in &mut self.lines {
                        if line.of == Of::Message(id.clone()) {
                            line.of = Of::Draft;
                            line.record = None;
                            self.known.remove(&line.file.id);
                        }
                    }
                }
                Change::Forget { id } => {
                    self.records.remove(&id);
                    self.forget_files(&id);
                }
            }
        }
    }

    fn puts_for_the_files(&mut self, write: chat_files::Write) {
        use chat_files::Change;
        for change in write.changes {
            let (id, made, record) = match change {
                Change::Upload { file, record } => (file, None, record),
                Change::Replaced { file, record } => (file.id.clone(), Some(file), record),
            };
            let is_it = |line: &&mut Line| line.file.id == id && line.of != Of::Draft;
            let Some(line) = self.lines.iter_mut().find(is_it) else {
                continue;
            };
            let json: Value = serde_json::from_slice(&record.bytes()[1..]).expect("JSON");
            match json["upload"]["id"].as_str() {
                Some(upload) => self.known.insert(id.clone(), upload.to_owned()),
                None if made.is_some() => self.known.remove(&id),
                None => None,
            };
            line.record = Some(record);
            if let Some(made) = made {
                let (bytes, _) = &self.folder[&made.stored_as];
                self.contents.insert(id, bytes.clone());
                self.folder.remove(&line.file.stored_as);
                line.file = made;
            }
        }
    }

    fn disk(&mut self) {
        let fails = self.fails(12);
        match self.writes.pop_front() {
            None => {}
            Some(Write::Outbox(write)) => {
                let number = write.number;
                if fails {
                    return self.tell_outbox(chat_outbox::Event::NotStored(number));
                }
                self.puts_for_the_outbox(write);
                self.tell_outbox(chat_outbox::Event::Stored(number));
            }
            Some(Write::Files(write)) => {
                let number = write.number;
                if fails {
                    return self.tell_files(chat_files::Event::NotStored(number));
                }
                self.puts_for_the_files(write);
                self.tell_files(chat_files::Event::Stored(number));
            }
        }
    }

    // ---- The rules that hold at every moment.

    fn is_in_a_chat(&self, words: usize) -> bool {
        self.logs.iter().flatten().any(|entry| entry.words == words)
    }

    fn check(&mut self) {
        let mut shown = BTreeSet::new();
        for message in self.outbox.all_messages() {
            let number = self.number_of(&message.id);
            assert!(shown.insert(number), "twice on the page\n{}", self.story());
            assert_eq!(message.files, self.words[number].files);
            if let State::Stopped { why, .. } = &message.state {
                self.seen.insert(format!("message {}", name(why)));
                let is_there = self.is_in_a_chat(number);
                assert!(
                    *why == Why::MayHaveArrived || !is_there,
                    "{message:?} has arrived\n{}",
                    self.story()
                );
                assert!(
                    *why != Why::MayHaveArrived || self.words[number].is_unsure,
                    "{message:?} surely hasn't left\n{}",
                    self.story()
                );
            }
        }
        for (number, words) in self.words.iter().enumerate() {
            let is_somewhere = shown.contains(&number)
                || self.is_in_a_chat(number)
                || words.is_given_up
                || words.was_dropped
                || words
                    .taken
                    .is_some_and(|taken| self.now - taken >= 30 * DAY)
                || !words.is_kept;
            assert!(is_somewhere, "{number} has vanished\n{}", self.story());
        }
        // No line without its file. A file without a line can only be a new one, or wait for the next start.
        for line in &self.lines {
            let (bytes, _) = self.folder.get(&line.file.stored_as).unwrap_or_else(|| {
                panic!("{line:?} has no file\n{}", self.story());
            });
            assert_eq!(bytes.len() as u64, line.file.size);
        }
        if self.writes.is_empty() {
            assert_eq!(self.asked, [], "a command has no answer\n{}", self.story());
        }
    }

    // ---- The app's end.

    fn ends_and_starts(&mut self) {
        // The storage may have got some of the last writes, although nobody has heard of it.
        while !self.writes.is_empty() && self.random.once_in(2) {
            match self.writes.pop_front() {
                Some(Write::Outbox(write)) => self.puts_for_the_outbox(write),
                Some(Write::Files(write)) => self.puts_for_the_files(write),
                None => {}
            }
        }
        self.writes.clear();
        self.asked.clear();
        // A photo that is being made smaller may lie there half, and nobody knows of it.
        self.coming
            .retain(|(_, thing)| matches!(thing, Thing::MoveEnds | Thing::RunsLate(..)));
        for (id, record) in &self.records {
            let record = String::from_utf8_lossy(record.bytes());
            if record.contains(r#""left":{"door":"#) {
                let words = self.words.iter_mut().find(|words| words.ids.contains(id));
                words.expect("somebody has written it").is_unsure = true;
            }
        }
        let after = match self.random.below(8) {
            _ if self.loses_only_the_end => self.random.between(0, MINUTE),
            0..4 => self.random.between(0, MINUTE),
            4..7 => self.random.between(0, 3 * HOUR),
            _ => self.random.between(0, 3 * DAY),
        };
        self.log.push(format!("{} the app ends", self.now));
        self.now += after;
        self.starts();
        for computer in 0..COMPUTERS.len() {
            self.comes(Thing::TellComputer(computer));
        }
        if !self.random.once_in(4) {
            self.comes(Thing::TellPlace);
        }
    }

    fn starts(&mut self) {
        self.log.push(format!("{} the app starts", self.now));
        self.began = self.now - 7 * SECOND;
        self.sweep();
        let kept = self.lines.iter().filter_map(|line| match &line.of {
            Of::Draft => None,
            Of::Message(id) => Some(Kept {
                owner: OwnerId::from(id.clone()),
                file: line.file.clone(),
                record: line.record.clone(),
            }),
        });
        self.files = Files::start(kept.collect(), 7 * SECOND);
        let kept = self.records.iter().map(|(id, record)| chat_outbox::Kept {
            id: id.clone(),
            record: record.clone(),
        });
        let found = Found {
            kept: kept.collect(),
            follow: true,
        };
        let now = chat_outbox::Now {
            steady: 7 * SECOND,
            real: REAL + self.now,
        };
        let (outbox, actions) = Outbox::start(found, now);
        self.outbox = outbox;
        self.act_for_the_outbox(actions);
        self.check();
    }

    /// Files without a line go when they're older than an hour, because the app copies first and tells afterwards.
    fn sweep(&mut self) {
        let named: BTreeSet<_> = self.lines.iter().map(|line| &line.file.stored_as).collect();
        let now = self.now;
        let seen = &mut self.seen;
        self.folder.retain(|name, (_, since)| {
            let stays = named.contains(name) || now - *since <= HOUR;
            if !stays {
                seen.insert("swept".to_owned());
            }
            stays
        });
    }

    // ---- The computers.

    /// The number of the computer that this goes to.
    fn index(computer: &ComputerId) -> usize {
        let mut all = COMPUTERS.into_iter();
        all.position(|it| it == computer.as_str())
            .expect("a computer of this world")
    }

    fn serve_message(&mut self, request: &Request) {
        let asks: Value = serde_json::from_str(&request.params).expect("JSON");
        let id = MessageId::new(asks["clientMessageId"].as_str().expect("an id"));
        let number = self.number_of(&id);
        assert!(
            !self.words[number].is_given_up,
            "it was deleted\n{}",
            self.story()
        );
        let index = Self::index(&request.computer);
        if !self.is_up[index] || self.fails(12) {
            let outcome = Outcome::DidNotRun(NotRun::NoConnection);
            return self.comes(Thing::Sent(request.number, outcome));
        }
        let gets_lost = self.fails(5);
        self.words[number].is_unsure |= gets_lost;
        let outcome = if gets_lost && self.random.once_in(2) {
            Outcome::Unknown
        } else if self.fails(10) {
            self.seen.insert("account limit".to_owned());
            crate::support::refused(
                "runner_refused",
                &serde_json::json!({
                    "class": "transient", "runnerCode": "account_limit_exhausted",
                    "retryAfterMs": self.random.between(0, 30 * HOUR),
                }),
            )
        } else {
            self.take(&asks, &id, number, request.computer.as_str())
        };
        self.log
            .push(format!("    == {outcome:?}, lost: {gets_lost}"));
        if !gets_lost {
            self.comes(Thing::Sent(request.number, outcome));
        } else if !self.random.once_in(6) {
            self.comes(Thing::Sent(request.number, Outcome::Unknown));
        }
    }

    fn take(&mut self, asks: &Value, id: &MessageId, number: usize, computer: &str) -> Outcome {
        let chat = self.words[number].chat;
        let finds_out_late = self.fails(3);
        let times = (self.now, finds_out_late);
        let story = std::mem::take(&mut self.log);
        let taken = self
            .computers
            .message(&self.chats[chat], &self.chats, computer, asks, times);
        self.log = story;
        let (taken, outcome) = match taken {
            Ok(taken) => taken,
            Err(outcome) => return outcome,
        };
        assert!(
            !self.is_in_a_chat(number),
            "{number} is there twice\n{}",
            self.story()
        );
        self.arrives_with_its_files(number, &taken.text, &taken.parts);
        self.words[number].taken = Some(self.now);
        self.logs[chat].push(Entry {
            id: id.clone(),
            words: number,
            has_landed: false,
            ends_because: taken.ends_because,
        });
        outcome
    }

    /// The heart of it: the words, and each file once, in their order, byte for byte.
    fn arrives_with_its_files(&mut self, number: usize, text: &str, parts: &[Vec<u8>]) {
        const BEFORE_A_PATH: &str = "Uploaded file: ";
        let words = &self.words[number];
        let (mut paths, mut lines) = (Vec::new(), Vec::new());
        for line in text.lines() {
            match line.strip_prefix(BEFORE_A_PATH) {
                Some(path) => paths.push(&self.computers.projects[path]),
                None => lines.push(line),
            }
        }
        assert_eq!(lines.join("\n").trim_end(), words.text, "{}", self.story());
        self.seen.insert(match (parts.len(), paths.len()) {
            (0, 0) => "sent without files".to_owned(),
            (_, 0) => "sent to the model".to_owned(),
            (0, _) => "sent with paths".to_owned(),
            _ => "sent with both".to_owned(),
        });
        let (mut parts, mut paths) = (parts.iter().peekable(), paths.into_iter().peekable());
        for file in &words.files {
            let expected = &self.contents[file];
            let is_there = parts.next_if(|bytes| *bytes == expected).is_some()
                || paths.next_if(|bytes| *bytes == expected).is_some();
            assert!(
                is_there,
                "{file} isn't what the person chose\n{}",
                self.story()
            );
        }
        let is_more = parts.next().is_some() || paths.next().is_some();
        assert!(!is_more, "a file that nobody chose\n{}", self.story());
    }

    fn serve_call(&mut self, call: Call) {
        self.tell_files(chat_files::Event::Leaves(call.number));
        let bytes = match &call.piece {
            None => Vec::new(),
            Some(piece) => {
                let (from, to) = (
                    piece.offset as usize,
                    (piece.offset + piece.length) as usize,
                );
                let file = self.folder.get(&piece.stored_as);
                let Some(bytes) = file.and_then(|(bytes, _)| bytes.get(from..to)) else {
                    self.seen.insert("not readable".to_owned());
                    return self.tell_files(chat_files::Event::NotReadable(call.number));
                };
                bytes.to_vec()
            }
        };
        let index = Self::index(&call.computer);
        if !self.is_up[index] || self.fails(12) {
            let outcome = Outcome::DidNotRun(NotRun::NoConnection);
            return self.comes(Thing::Called(call.number, outcome));
        }
        if self.fails(12) {
            let outcome = Outcome::DidNotRun(NotRun::NotReady);
            return self.comes(Thing::Called(call.number, outcome));
        }
        let number = call.number;
        if self.loses_only_the_end
            && !self.is_well
            && call.operation == "upload.finish"
            && self.random.once_in(2)
        {
            self.run_call(&call, &bytes);
            self.seen.insert("the end got lost".to_owned());
            return self.comes(Thing::Called(number, Outcome::Unknown));
        }
        if !self.fails(6) {
            let upload = upload_in(&call).unwrap_or_default();
            let before = self.there(&upload);
            let outcome = self.run_call(&call, &bytes);
            let for_good = [
                "upload_unknown",
                "upload_expired",
                "upload_not_yours",
                "checksum_mismatch",
                "chunk_mismatch",
                "destination_unsafe",
            ];
            if matches!(&outcome, Outcome::Refused { code, .. } if for_good.contains(&&code[..])) {
                self.refused.insert(upload.clone());
            }
            if self.there(&upload) > before && self.lost.contains_key(&upload) {
                // The phone hears that it got further. The entry stays, because something can still come late.
                self.lost.insert(upload, 0);
            }
            return self.comes(Thing::Called(number, outcome));
        }
        if let (Some(_), Some(upload)) = (&call.piece, upload_in(&call)) {
            *self.lost.entry(upload).or_default() += 1;
        }
        match self.random.below(3) {
            0 => {}
            1 => {
                self.run_call(&call, &bytes);
            }
            _ => self.comes(Thing::RunsLate(call, bytes)),
        }
        if !self.random.once_in(6) {
            self.comes(Thing::Called(number, Outcome::Unknown));
        }
    }

    fn run_call(&mut self, call: &Call, bytes: &[u8]) -> Outcome {
        let asks: Value = serde_json::from_str(&call.params).expect("JSON");
        let computer = call.computer.as_str();
        let now = self.now;
        if self.fails(15) && call.operation != "upload.chunk" {
            self.computers
                .seen
                .insert("provider_unavailable".to_owned());
            return crate::support::refused("provider_unavailable", &Value::Null);
        }
        if self.fails(60) && matches!(call.operation, "upload.begin" | "upload.finish") {
            self.computers.seen.insert("disk_floor".to_owned());
            return crate::support::refused("disk_floor", &Value::Null);
        }
        let upload = upload_in(call).unwrap_or_default();
        let chats = &self.chats;
        let outcome = match call.operation {
            "upload.begin" => {
                self.is_no_second_upload(&asks, computer);
                let session = asks["session"].as_str().expect("a chat");
                let chat = usize::from(session == "ses_worker");
                self.computers
                    .begin(&self.chats[chat], computer, &asks, now)
            }
            "upload.chunk" => {
                let offset = asks["offset"].as_u64().expect("a number");
                let before = self.there(&upload);
                let is_known = !self.lost.contains_key(&upload);
                if let Some(before) = before.filter(|_| is_known) {
                    assert_eq!(offset, before, "it's there already\n{}", self.story());
                }
                let piece = (offset, bytes);
                let outcome = self.computers.piece(&upload, computer, chats, piece, now);
                if self.fails(40)
                    && let Some(upload) = self.computers.uploads.get_mut(&upload)
                    && !upload.is_sealed()
                    && let Some(byte) = upload.bytes.last_mut()
                {
                    // Something on the way or on the disk has changed it.
                    *byte ^= 1;
                }
                outcome
            }
            "upload.status" => self.computers.status(&upload, computer, chats, now),
            "upload.finish" => self.computers.finish(&upload, computer, chats, now),
            "upload.place" => self.computers.place(&upload, computer, chats, now),
            "upload.abort" => self.computers.abort(&upload),
            other => panic!("{other} is no operation"),
        };
        self.log.push(format!("    == {outcome:?}"));
        outcome
    }

    fn there(&self, upload: &str) -> Option<u64> {
        let upload = self.computers.uploads.get(upload)?;
        Some(upload.bytes.len() as u64)
    }

    /// Nothing begins anew that is there already and that the phone knows of.
    fn is_no_second_upload(&self, asks: &Value, computer: &str) {
        let sha256 = asks["sha256"].as_str().expect("a digest");
        let is_it = |line: &&Line| asks["name"] == line.file.name.as_str();
        let Some(line) = self.lines.iter().find(is_it) else {
            return;
        };
        let Some((id, upload)) = self
            .known
            .get(&line.file.id)
            .and_then(|id| Some((id, self.computers.uploads.get(id)?)))
        else {
            return;
        };
        let content = &self.contents[&line.file.id];
        let is_good = upload.to.computer.as_str() == computer
            && asks["session"] == upload.to.session.as_str()
            && asks["harness"] == upload.to.harness.as_str()
            && self.chats.iter().any(|chat| chat.address == upload.to)
            && upload.device == self.computers.device
            && upload.sha256 == sha256
            && content.starts_with(&upload.bytes)
            && upload.sent_with.is_none();
        let has_got_no_further = self.lost.get(id).is_some_and(|times| *times >= 2);
        assert!(
            !is_good || has_got_no_further || self.refused.contains(id),
            "{id} is there already\n{}",
            self.story()
        );
    }

    /// Something happens to the oldest message that waits in a chat.
    fn goes_on(&mut self, chat: usize) {
        let ends = self.fails(4);
        let log = &mut self.logs[chat];
        let Some(place) = log.iter().position(|entry| !entry.has_landed) else {
            return;
        };
        let because = log[place].ends_because;
        if ends || because.is_some() {
            let entry = log.remove(place);
            let reason = because.unwrap_or("runner_unavailable");
            self.seen.insert(format!("unsent {reason}"));
            self.ended[chat].push(Ended {
                id: entry.id,
                reason,
            });
        } else {
            log[place].has_landed = true;
        }
    }

    /// The app reads a chat, if its computer is there.
    fn is_shown(&mut self, number: usize) {
        let chat = self.chats[number].clone();
        if chat.is_moving || !self.is_up[Self::index(&chat.address.computer)] {
            return;
        }
        let ended = self.ended[number].iter().map(|ended| {
            let unsent = Unsent {
                reason: Some(ended.reason.to_owned()),
                ..Unsent::default()
            };
            (ended.id.clone(), Shows::Refused(unsent))
        });
        let taken = self.logs[number].iter().map(|entry| {
            let shows = match entry.has_landed {
                true => Shows::Arrived,
                false => Shows::Waits { awaits: None },
            };
            (entry.id.clone(), shows)
        });
        let mut messages: Vec<_> = ended.chain(taken).collect();
        if self.fails(6) {
            // The phone holds only a part of the chat.
            messages.truncate(1);
        }
        let shows = ChatShows {
            chat: chat.address,
            messages,
        };
        self.tell_outbox(chat_outbox::Event::ChatShows(shows));
    }

    fn move_begins(&mut self) {
        if self.chats[MILA].is_moving {
            return;
        }
        self.chats[MILA].is_moving = true;
        let span = self.random.between(SECOND, 20 * MINUTE);
        self.coming.push((self.now + span, Thing::MoveEnds));
        if self.random.once_in(2) {
            self.comes(Thing::TellPlace);
        }
    }

    /// Mila lives on another computer now, or runs in another program on the same one, or has a new chat there.
    fn move_ends(&mut self) {
        let takes = takes(&mut self.random);
        let folder = self.number() + 10;
        let mut is_away = false;
        let chat = &mut self.chats[MILA];
        chat.is_moving = false;
        match self.random.below(4) {
            0 => return,
            1 => {
                let other = usize::from(chat.address.computer.as_str() == COMPUTERS[0]);
                chat.address.computer = ComputerId::new(COMPUTERS[other]);
                is_away = self.random.once_in(3);
            }
            2 => {
                let is_broca = chat.address.harness == "broca";
                let other = if is_broca { "opencode2" } else { "broca" };
                other.clone_into(&mut chat.address.harness);
            }
            _ => chat.address.session = format!("ses_mila_{folder}"),
        }
        chat.takes = takes;
        chat.folder = folder;
        // Nobody has paired the phone with that computer yet, so what waits for her stops when the phone hears of it.
        if is_away {
            let span = self.random.between(MINUTE, HOUR);
            self.mila_is_away_until = self.now + span;
            self.comes(Thing::TellPlace);
            self.coming.push((self.now + span, Thing::TellPlace));
        }
        // The old program hands on what it has before it lets go.
        for entry in &mut self.logs[MILA] {
            entry.has_landed = true;
        }
        for ended in self.ended[MILA].drain(..) {
            let words = self.words.iter_mut().find(|it| it.ids.contains(&ended.id));
            words.expect("somebody has written it").was_dropped = true;
        }
    }

    // ---- The person and the days.

    /// The app copies a file into its folder and tells of it afterwards.
    fn attaches(&mut self) -> FileId {
        let number = self.number();
        let size = match self.random.below(8) {
            0 => 0,
            1..4 => self.random.below(5_000) as u64,
            4..7 => self.random.below(200 * KIB as usize) as u64,
            _ => self.random.below(600 * KIB as usize) as u64,
        };
        let is_photo = !self.random.once_in(3);
        let ending = if is_photo { "jpg" } else { "txt" };
        let bytes = content(number, size);
        let file = File {
            id: FileId::new(format!("f{number}")),
            stored_as: format!("f{number}.{ending}"),
            name: format!("file {number}.{ending}"),
            mime: if is_photo { "image/jpeg" } else { "text/plain" }.to_owned(),
            size,
            sha256: digest(&bytes),
            long_side: is_photo.then_some(2560),
        };
        self.folder
            .insert(file.stored_as.clone(), (bytes.clone(), self.now));
        let id = file.id.clone();
        if !self.random.once_in(20) {
            self.contents.insert(id.clone(), bytes);
            self.lines.push(Line {
                of: Of::Draft,
                file,
                record: None,
            });
        }
        id
    }

    fn writes_something(&mut self) {
        // What stands in the field already goes along.
        for _ in 0..self.random.below(3) {
            self.attaches();
        }
        let busy: BTreeSet<_> = self
            .words
            .iter()
            .filter(|words| !words.is_kept)
            .flat_map(|words| words.files.clone())
            .collect();
        let drafts = self.lines.iter().filter(|line| line.of == Of::Draft);
        let files: Vec<_> = drafts
            .map(|line| line.file.id.clone())
            .filter(|id| !busy.contains(id))
            .take(4)
            .collect();
        let number = self.words.len();
        let text = if !files.is_empty() && self.random.once_in(3) {
            String::new()
        } else {
            format!("words {number}")
        };
        let id = MessageId::new(format!("m{number}"));
        self.words.push(Words {
            text,
            chat: self.random.below(2),
            files,
            ids: BTreeSet::from([id.clone()]),
            ..Words::default()
        });
        self.sends(number, id);
    }

    fn sends(&mut self, number: usize, id: MessageId) {
        let words = &self.words[number];
        let to = match words.chat {
            MILA => To::Fonso {
                fonso: FonsoId::new("mila"),
                mode: None,
            },
            _ => To::Chat {
                chat: self.chats[WORKER].address.clone(),
                mode: None,
            },
        };
        let letter = Letter {
            id: id.clone(),
            to,
            text: words.text.as_str().into(),
            files: words.files.clone(),
            written: REAL + self.now,
        };
        self.asked.push((id, Command::Send));
        self.tell_outbox(chat_outbox::Event::Send(letter));
    }

    /// The page has never got an answer to its last command, so it sends it again.
    fn sends_once_more(&mut self) {
        let waits: Vec<_> = (0..self.words.len())
            .filter(|number| !self.words[*number].is_kept)
            .collect();
        for number in waits {
            let id = MessageId::new(format!("m{number}"));
            let is_asked = self.asked.iter().any(|(asked, _)| *asked == id);
            if !is_asked && !self.words[number].is_given_up {
                self.sends(number, id);
            }
        }
    }

    /// The person does something with a message, whether it's offered or not.
    fn presses(&mut self) {
        let messages = self.outbox.all_messages();
        if messages.is_empty() {
            return;
        }
        let message = messages[self.random.below(messages.len())];
        let id = message.id.clone();
        if self.asked.iter().any(|(asked, _)| *asked == id) {
            return;
        }
        let (command, event) = match self.random.below(8) {
            0..2 => (Command::TryNow, chat_outbox::Event::TryNow(id.clone())),
            2..6 => {
                let new = self.number();
                let new_id = MessageId::new(format!("n{new}"));
                let id = id.clone();
                (
                    Command::SendAgain,
                    chat_outbox::Event::SendAgain { id, new_id },
                )
            }
            6 => (Command::Edit, chat_outbox::Event::Edit(id.clone())),
            _ => (Command::Delete, chat_outbox::Event::Delete(id.clone())),
        };
        self.asked.push((id.clone(), command));
        self.tell_outbox(event);
    }

    fn anything(&mut self) {
        match self.random.below(26) {
            0..5 => self.writes_something(),
            5..8 => self.presses(),
            8..12 => {
                let computer = self.random.below(2);
                self.is_up[computer] = !self.is_up[computer];
                self.comes(Thing::TellComputer(computer));
            }
            12 | 13 => self.move_begins(),
            14 if self.random.once_in(2) => self.comes(Thing::TellPlace),
            14 => {
                let chat = self.random.below(2);
                self.comes(Thing::TellLimits(chat));
            }
            15..17 => {
                let chat = self.random.below(2);
                self.goes_on(chat);
            }
            17..19 => {
                let chat = self.random.below(2);
                self.is_shown(chat);
            }
            19..22 => self.ends_and_starts(),
            22 => self.sends_once_more(),
            23 => {
                let chat = self.random.below(2);
                match self.random.below(4) {
                    0 => self.chats[chat].folder = self.count + 1_000_000,
                    1 => self.chats[chat].takes = takes(&mut self.random),
                    _ => self.chats[chat].may_write = !self.chats[chat].may_write,
                }
            }
            24 if self.random.once_in(4) => {
                // The phone is paired anew.
                self.computers.device += 1;
            }
            _ => {}
        }
        self.check();
    }

    fn arrives(&mut self, thing: Thing) {
        match thing {
            Thing::Sent(number, outcome) => {
                self.tell_outbox(chat_outbox::Event::Ended(number, outcome));
            }
            Thing::Called(number, outcome) => {
                self.tell_files(chat_files::Event::Ended(number, outcome));
            }
            Thing::RunsLate(call, bytes) => {
                self.seen.insert("ran late".to_owned());
                if call.operation == "upload.begin" {
                    // Nobody will ever hear of this one.
                    return;
                }
                self.run_call(&call, &bytes);
            }
            Thing::Disk => self.disk(),
            Thing::MadeSmaller(file, max_bytes) => self.is_made_smaller(file, max_bytes),
            Thing::TellPlace => {
                let chat = &self.chats[MILA];
                let place = if chat.is_moving {
                    Place::Moving
                } else if self.now < self.mila_is_away_until {
                    Place::OutOfReach
                } else {
                    Place::At(chat.address.clone())
                };
                let mila = FonsoId::new("mila");
                self.tell_outbox(chat_outbox::Event::Fonso(mila, place));
            }
            Thing::TellComputer(computer) => {
                let id = ComputerId::new(COMPUTERS[computer]);
                let standing = if self.is_up[computer] {
                    Standing::Here
                } else {
                    Standing::Away
                };
                self.tell_files(chat_files::Event::Computer(id.clone(), standing));
                if self.fails(4) {
                    let max_bytes = self.random.between(1, 300 * KIB as Millis) as u64;
                    let computer = id.clone();
                    self.tell_files(chat_files::Event::Carries {
                        computer,
                        max_bytes: max_bytes.max(2 * KIB),
                    });
                }
                self.tell_outbox(chat_outbox::Event::Computer(id, standing));
            }
            Thing::TellLimits(chat) => {
                let few = self.fails(2);
                let limits = Limits {
                    photos: if few { 1 } else { 4 },
                    ..Limits::default()
                };
                let chat = self.chats[chat].address.clone();
                self.tell_files(chat_files::Event::Takes { chat, limits });
            }
            Thing::MoveEnds => {
                self.move_ends();
                self.comes(Thing::TellPlace);
            }
        }
        self.check();
    }

    fn is_made_smaller(&mut self, file: File, max_bytes: Option<u64>) {
        let id = file.id.clone();
        let made = (!self.fails(5)).then(|| {
            let number = self.number();
            let size = max_bytes.unwrap_or(file.size) / 2;
            let bytes = content(number, size);
            let made = File {
                stored_as: format!("{id}-{number}.jpg"),
                size,
                sha256: digest(&bytes),
                long_side: Some(1280),
                ..file
            };
            self.folder
                .insert(made.stored_as.clone(), (bytes, self.now));
            made
        });
        self.tell_files(chat_files::Event::Smaller { file: id, made });
    }

    /// Lets the time pass with everything that arrives in it.
    fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            self.coming.sort_by_key(|(at, _)| *at);
            let arrives = self.coming.first().map(|(at, _)| *at);
            let wakes = [self.outbox.wake_at(), self.files.wake_at()];
            let wakes = wakes.into_iter().flatten().min();
            let wakes = wakes.map(|at| at + self.began);
            let next = arrives.into_iter().chain(wakes).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.now = self.now.max(at);
            // What has arrived comes first, and the tick last.
            if arrives.is_some_and(|arrives| arrives <= self.now) {
                let (_, thing) = self.coming.remove(0);
                self.arrives(thing);
                continue;
            }
            self.tell_files(chat_files::Event::Tick);
            self.tell_outbox(chat_outbox::Event::Tick);
            self.check();
            let wakes = [self.outbox.wake_at(), self.files.wake_at()];
            let now = self.now - self.began;
            assert!(
                wakes.into_iter().flatten().all(|at| at > now),
                "it spins\n{}",
                self.story()
            );
        }
        self.now = end;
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
        self.mila_is_away_until = 0;
        for chat in &mut self.chats {
            chat.may_write = true;
        }
        self.run(3 * HOUR);
        self.comes(Thing::TellPlace);
        for computer in 0..COMPUTERS.len() {
            self.comes(Thing::TellComputer(computer));
        }
        self.run(8 * DAY);
        for chat in [MILA, WORKER] {
            for _ in 0..100 {
                self.goes_on(chat);
            }
            self.is_shown(chat);
        }
        self.run(HOUR);
        for message in self.outbox.all_messages() {
            let has_ended = matches!(message.state, State::Stopped { .. } | State::Taken { .. });
            assert!(has_ended, "{message:?}\n{}", self.story());
        }
        assert_eq!(self.outbox.left_to_send(), None);
        // Nothing is left of what has arrived. The outbox keeps the bare id of a message that its chat lists as undelivered for 60 days.
        self.run(70 * DAY);
        assert_eq!(self.outbox.wake_at(), None, "{}", self.story());
        assert_eq!(self.files.wake_at(), None, "{}", self.story());
        self.starts();
        self.each_line_has_its_file_and_each_file_its_line();
    }

    fn each_line_has_its_file_and_each_file_its_line(&self) {
        let messages: BTreeSet<_> = self
            .outbox
            .all_messages()
            .into_iter()
            .map(|message| message.id.clone())
            .collect();
        for line in &self.lines {
            if let Of::Message(id) = &line.of {
                assert!(messages.contains(id), "{line:?}\n{}", self.story());
            }
            let (bytes, _) = &self.folder[&line.file.stored_as];
            assert!(*bytes == self.contents[&line.file.id], "{}", self.story());
        }
        let named: BTreeSet<_> = self.lines.iter().map(|line| &line.file.stored_as).collect();
        let there: BTreeSet<_> = self.folder.keys().collect();
        assert_eq!(named, there, "{}", self.story());
    }
}

fn takes(random: &mut Random) -> Takes {
    Takes {
        files: !random.once_in(3),
        files_alone: random.once_in(2),
        is_known: random.once_in(2),
        photo: random.once_in(3).then_some(40 * KIB),
    }
}

/// The bytes of a file. Each file has others.
fn content(number: u64, size: u64) -> Vec<u8> {
    let mut random = Random::new(number);
    let mut bytes = Vec::with_capacity(size as usize + 8);
    while (bytes.len() as u64) < size {
        bytes.extend_from_slice(&random.number().to_le_bytes());
    }
    bytes.truncate(size as usize);
    bytes
}

fn upload_in(call: &Call) -> Option<String> {
    let asks: Value = serde_json::from_str(&call.params).ok()?;
    Some(asks.get("upload_id")?.as_str()?.to_owned())
}

/// The first word of how something prints.
fn name(what: &impl std::fmt::Debug) -> String {
    let text = format!("{what:?}");
    let ends: &[char] = if text.starts_with("File(") {
        &[' ', '{', ')']
    } else {
        &[' ', '{', '(']
    };
    let end = text.find(ends).unwrap_or(text.len());
    text[..end].to_owned()
}

/// What has to come up in so many random worlds. A rule that never applied would show here.
const SEEN: [&str; 41] = [
    "aborted",
    "account limit",
    "checksum_mismatch",
    "chunk_mismatch",
    "destination_unsafe",
    "disk_floor",
    "duplicate",
    "files_need_text",
    "heard",
    "made smaller",
    "media_too_large",
    "media_unsupported",
    "message File(Damaged",
    "message File(FolderChanged",
    "message File(NoSpace",
    "message File(NotPermitted",
    "message File(TooMany",
    "message MayHaveArrived",
    "message Moved",
    "message NotDelivered",
    "message Refused",
    "message TooLong",
    "not_permitted",
    "project_folder_changed",
    "provider_unavailable",
    "ran late",
    "ready",
    "sent to the model",
    "sent with both",
    "sent with paths",
    "sent without files",
    "session_moving",
    "session_on_other_machine",
    "swept",
    "unsent files_need_text",
    "unsent media_too_large",
    "unsent media_unsupported",
    "unsent runner_unavailable",
    "upload_expired",
    "upload_not_yours",
    "upload_unknown",
];

/// The file is whole on the computer, and perhaps in the project already, and the phone doesn't know it.
#[test]
fn when_only_the_answer_to_the_end_of_an_upload_gets_lost_nothing_comes_twice() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("when_only_the_answer", 200, |case| {
        let mut world = World::new(case);
        world.loses_only_the_end = true;
        world.is_up = [true; 2];
        for chat in &mut world.chats {
            // Either the model takes them, or they go into the project, and both are known from the beginning.
            chat.takes.files_alone = true;
            chat.takes.is_known = true;
            chat.takes.photo = None;
        }
        for computer in 0..COMPUTERS.len() {
            world.comes(Thing::TellComputer(computer));
        }
        for _ in 0..30 {
            world.writes_something();
            let time = world.random.between(0, 30 * SECOND);
            world.run(time);
            // The app can end before it has asked once more.
            if case % 2 == 1 && world.random.once_in(3) {
                world.ends_and_starts();
            }
        }
        world.gets_well();
        let mut all = seen.lock().expect("no other case has failed");
        all.append(&mut world.seen);
        drop(all);
        // Each file has begun once, and nothing had to be asked of a person.
        let files = world.contents.len();
        let stopped = world.outbox.all_messages();
        assert!(stopped.is_empty(), "{stopped:?}\n{}", world.story());
        if case % 2 == 0 {
            let begun = world.computers.uploads.len();
            assert!(
                begun <= files,
                "{begun} uploads for {files} files\n{}",
                world.story()
            );
        }
    });
    let seen = seen.into_inner().expect("no case has failed");
    assert!(seen.contains("the end got lost") || std::env::var("PHONE_FILES_CASE").is_ok());
}

#[test]
fn whatever_happens_each_message_goes_once_with_exactly_its_files() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("whatever_happens", 400, |case| {
        let mut world = World::new(case);
        for _ in 0..200 {
            world.anything();
            let time = world.any_time();
            world.run(time);
        }
        world.gets_well();
        let mut all = seen.lock().expect("no other case has failed");
        all.append(&mut world.seen);
        all.append(&mut world.computers.seen);
    });
    if std::env::var("PHONE_FILES_CASE").is_err() {
        let seen = seen.into_inner().expect("no case has failed");
        let missing: Vec<_> = SEEN.iter().filter(|it| !seen.contains(**it)).collect();
        assert!(missing.is_empty(), "never came up: {missing:?}");
    }
}
