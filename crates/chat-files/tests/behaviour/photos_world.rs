//! Everything at once for photos of answers: several questions, two computers, one of them older, a storage that fails, answers
//! that get lost at each call, moves, days that pass, starts of the app and people who change their mind. A chat brings a file
//! beside them.
//!
//! The service keeps the real rules, see [`Photos`]. In the end the world is well. Then each answer that was taken had exactly
//! its photos in their order, byte for byte, and each one that waits for its photos gets them.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chat_files::{
    Action, Call, CallId, Change, Event, File, Files, Kept, OwnerId, PhotosSay, PieceForm, Write,
};
use chat_files_fakes::{Photos, digest};
use chat_outbox::{ComputerId, FileId, FileTrouble, FilesSay, Millis, NotRun, Outcome, Standing};
use serde_json::{Value, json};

use crate::support::*;

const COMPUTERS: [&str; 2] = ["studio", "laptop"];
const QUESTIONS: usize = 4;
/// The owner of the chat's file.
const CHAT: &str = "m1";

/// The answer to a question, as the rest of the app holds it.
#[derive(Default)]
struct Answer {
    photos: Vec<FileId>,
    /// The person has sent it, and these photos have to come here.
    wanted: Option<(usize, Vec<FileId>)>,
    /// How often it was taken.
    taken: u32,
}

enum Thing {
    Called(CallId, Outcome),
    RunsLate(Call, Vec<u8>),
    Disk,
    Tell(usize),
    Carries(usize),
}

struct World {
    random: Random,
    now: Millis,
    files: Files,
    service: Photos,
    /// How much is there of each upload of the chat.
    chat: BTreeMap<String, u64>,
    is_up: [bool; 2],
    coming: Vec<(Millis, Thing)>,
    writes: VecDeque<Write>,
    lines: Vec<Kept>,
    contents: BTreeMap<FileId, Vec<u8>>,
    answers: Vec<Answer>,
    count: u64,
    is_well: bool,
    /// Something on the way breaks most pieces.
    breaks_pieces: bool,
    /// What had gone wrong before has arrived by now, too.
    is_settled: bool,
    seen: BTreeSet<String>,
    log: Vec<String>,
}

impl World {
    fn new(case: u64) -> Self {
        let mut world = Self {
            random: Random::new(case),
            now: 0,
            files: Files::start(Vec::new(), 0),
            service: Photos::default(),
            chat: BTreeMap::new(),
            is_up: [false; 2],
            coming: Vec::new(),
            writes: VecDeque::new(),
            lines: Vec::new(),
            contents: BTreeMap::new(),
            answers: (0..QUESTIONS).map(|_| Answer::default()).collect(),
            count: 0,
            is_well: false,
            breaks_pieces: case.is_multiple_of(8),
            is_settled: false,
            seen: BTreeSet::new(),
            log: Vec::new(),
        };
        if world.random.once_in(2) {
            world.service.old.insert(COMPUTERS[1].to_owned());
        }
        let file = photo("chat", 700 * KIB);
        world.lines.push(Kept {
            owner: OwnerId::new(CHAT),
            file: file.clone(),
            record: None,
        });
        let owner = OwnerId::new(CHAT);
        world.tell(Event::Has {
            owner: owner.clone(),
            files: vec![file.clone()],
        });
        let mut wanted = to_mila();
        wanted.files = vec![file.id];
        world.tell(Event::Bring { owner, wanted });
        world
    }

    fn story(&self) -> String {
        let is_alone = std::env::var("PHONE_FILES_CASE").is_ok();
        let lines = if is_alone { usize::MAX } else { 60 };
        self.log[self.log.len().saturating_sub(lines)..].join("\n")
    }

    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && self.random.once_in(once_in)
    }

    fn comes(&mut self, thing: Thing) {
        let delay = if self.is_well {
            20
        } else {
            match self.random.below(12) {
                0..9 => self.random.between(0, 200),
                9..11 => self.random.between(0, 30 * SECOND),
                _ => self.random.between(0, 2 * MINUTE),
            }
        };
        self.coming.push((self.now + delay, thing));
    }

    fn owner(question: usize) -> OwnerId {
        OwnerId::new(format!("ask-{question}"))
    }

    fn tell(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now));
        for action in self.files.handle(event, self.now) {
            if !matches!(action, Action::Progress(_)) {
                self.log.push(format!("    -> {action:?}"));
            }
            match action {
                Action::Write(write) => {
                    self.writes.push_back(write);
                    self.comes(Thing::Disk);
                }
                Action::Call(call) => self.serve(call),
                Action::PhotosSay {
                    owner,
                    computer,
                    says,
                } => self.photos_say(&owner, computer.as_str(), says),
                Action::Say { owner, says, .. } => {
                    assert_eq!(owner.as_str(), CHAT);
                    assert!(
                        matches!(says, FilesSay::Ready(_)),
                        "{says:?}\n{}",
                        self.story()
                    );
                    self.seen.insert("the chat has its file".to_owned());
                }
                Action::Progress(owner) => {
                    if let Some(progress) = self.files.progress(&owner) {
                        assert!(progress.percent <= 100 && progress.number <= progress.of);
                    }
                }
                Action::MakeSmaller { .. } => panic!("nobody asks for it\n{}", self.story()),
            }
        }
    }

    /// The answer goes with these ids, or the photos can't be brought.
    fn photos_say(&mut self, owner: &OwnerId, computer: &str, says: PhotosSay) {
        let question: usize = owner.as_str()[4..].parse().expect("a question");
        let (to, photos) = (self.answers[question].wanted.clone())
            .unwrap_or_else(|| panic!("{owner} waits for nothing\n{}", self.story()));
        assert_eq!(COMPUTERS[to], computer);
        match says {
            PhotosSay::There(ids) => {
                assert_eq!(ids.len(), photos.len());
                let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
                match self.service.take(computer, &ids, self.now) {
                    Ok(taken) => {
                        let expected: Vec<_> =
                            photos.iter().map(|id| self.contents[id].clone()).collect();
                        assert!(taken == expected, "other photos\n{}", self.story());
                        self.seen.insert("taken".to_owned());
                        self.answers[question].taken += 1;
                        self.is_over(question);
                    }
                    // Nothing was saved, so they are asked for once more, as `phone-changes` does it.
                    Err(code) => {
                        self.log.push(format!("    == {code}"));
                        self.brings(question, to);
                    }
                }
            }
            PhotosSay::Stopped { photo, why, .. } => {
                assert!(photos.contains(&photo));
                assert_eq!(why, FileTrouble::Damaged, "{}", self.story());
                assert!(!self.is_settled, "{}", self.story());
                self.seen.insert("damaged".to_owned());
                self.answers[question].wanted = None;
            }
            PhotosSay::Refused { outcome, .. } => {
                assert!(!self.is_settled, "{outcome:?}\n{}", self.story());
                self.seen.insert("refused".to_owned());
                self.answers[question].wanted = None;
            }
        }
    }

    /// The answer was recorded. Its lines go, and with them the photos.
    fn is_over(&mut self, question: usize) {
        self.answers[question].wanted = None;
        self.answers[question].photos.clear();
        let owner = Self::owner(question);
        self.lines.retain(|line| line.owner != owner);
        self.tell(Event::Free {
            owner,
            may_be_used: true,
        });
    }

    fn brings(&mut self, question: usize, to: usize) {
        let photos = self.answers[question].photos.clone();
        self.answers[question].wanted = Some((to, photos.clone()));
        let owner = Self::owner(question);
        let its = self.lines.iter().filter(|line| line.owner == owner);
        let files: Vec<File> = its.map(|line| line.file.clone()).collect();
        assert_eq!(files.len(), photos.len());
        self.tell(Event::Has {
            owner: owner.clone(),
            files,
        });
        self.tell(Event::BringPhotos {
            owner,
            computer: ComputerId::new(COMPUTERS[to]),
            photos,
        });
    }

    fn rests(&mut self, question: usize) {
        self.answers[question].wanted = None;
        self.tell(Event::Rest(Self::owner(question)));
    }

    // The person

    /// Chooses a photo. There are only a few, so the same one is often in two answers, or twice in one.
    fn adds(&mut self, question: usize) {
        if self.answers[question].photos.len() == 4 {
            return;
        }
        self.count += 1;
        let which = self.random.below(5) as u64;
        let size = [1, 20_000, 47_613, 150_000, 1_200_000][which as usize];
        let bytes: Vec<u8> = (0..size).map(|place| (place % 253 + which) as u8).collect();
        let mut file = photo(&format!("p{}", self.count), size);
        file.sha256 = digest(&bytes);
        self.contents.insert(file.id.clone(), bytes);
        self.answers[question].photos.push(file.id.clone());
        self.lines.push(Kept {
            owner: Self::owner(question),
            file,
            record: None,
        });
    }

    fn takes_out(&mut self, question: usize) {
        let photos = &mut self.answers[question].photos;
        if !photos.is_empty() {
            let gone = photos.remove(self.random.below(photos.len()));
            self.lines.retain(|line| line.file.id != gone);
        }
    }

    fn anything(&mut self) {
        let question = self.random.below(QUESTIONS);
        let is_sent = self.answers[question].wanted.is_some();
        match self.random.below(24) {
            // What was sent can't be changed.
            0..5 if !is_sent => self.adds(question),
            5 if !is_sent => self.takes_out(question),
            6..12 if !is_sent && !self.answers[question].photos.is_empty() => {
                let to = self.random.below(2);
                self.brings(question, to);
            }
            12 if is_sent => self.rests(question),
            // The Fonso has moved.
            13 if is_sent => {
                let to = self.random.below(2);
                self.seen.insert("moved".to_owned());
                self.brings(question, to);
            }
            14..18 => {
                let computer = self.random.below(2);
                self.is_up[computer] = !self.is_up[computer];
                self.comes(Thing::Tell(computer));
            }
            18 | 19 => self.ends_and_starts(),
            20 => {
                if self.service.damage() {
                    self.seen.insert("changed on the way".to_owned());
                }
            }
            21 => self.service.lose_one(),
            22 => {
                let contents: Vec<_> = self.contents.values().cloned().collect();
                let find = |sha256: &str| {
                    let mut all = contents.iter();
                    all.find(|bytes| digest(bytes) == sha256)
                        .expect("a photo")
                        .clone()
                };
                self.service.is_finished_elsewhere(find, self.now);
            }
            // The older computer was updated.
            23 if self.random.once_in(4) => {
                self.service.old.clear();
                self.comes(Thing::Tell(1));
            }
            _ => {}
        }
    }

    // The app's end

    fn ends_and_starts(&mut self) {
        while !self.writes.is_empty() && self.random.once_in(2) {
            let write = self.writes.pop_front().expect("one");
            self.puts(write);
        }
        self.writes.clear();
        self.coming
            .retain(|(_, thing)| matches!(thing, Thing::RunsLate(..)));
        self.now += match self.random.below(6) {
            0..4 => self.random.between(0, MINUTE),
            4 => self.random.between(0, 3 * HOUR),
            _ => self.random.between(0, 9 * DAY),
        };
        self.log.push(format!("{} the app starts", self.now));
        self.files = Files::start(self.lines.clone(), self.now);
        // No answer goes on by itself after a start. The person finds it in its field.
        for answer in &mut self.answers {
            answer.wanted = None;
        }
        let mut wanted = to_mila();
        wanted.files = vec![FileId::new("chat")];
        let owner = OwnerId::new(CHAT);
        self.tell(Event::Bring { owner, wanted });
        for computer in 0..2 {
            self.comes(Thing::Tell(computer));
        }
    }

    fn puts(&mut self, write: Write) {
        for change in write.changes {
            let Change::Upload { file, record } = change else {
                panic!("no photo is replaced");
            };
            // An answer that was recorded meanwhile has no lines any more.
            if let Some(line) = self.lines.iter_mut().find(|line| line.file.id == file) {
                line.record = Some(record);
            }
        }
    }

    // The computers

    fn serve(&mut self, call: Call) {
        self.tell(Event::Leaves(call.number));
        let bytes = call.piece.as_ref().map_or_else(Vec::new, |piece| {
            let line = self
                .lines
                .iter()
                .find(|line| line.file.stored_as == piece.stored_as);
            let Some(line) = line else {
                return Vec::new();
            };
            let content = self.contents.get(&line.file.id).cloned();
            let content = content.unwrap_or_else(|| vec![7; line.file.size as usize]);
            content[piece.offset as usize..(piece.offset + piece.length) as usize].to_vec()
        });
        if call.piece.is_some() && bytes.is_empty() {
            // It was taken out of the answer when the piece had its turn.
            return self.tell(Event::NotReadable(call.number));
        }
        let index = usize::from(call.computer.as_str() == COMPUTERS[1]);
        if !self.is_up[index] || self.fails(12) {
            let outcome = Outcome::DidNotRun(NotRun::NoConnection);
            return self.comes(Thing::Called(call.number, outcome));
        }
        if !self.fails(6) {
            let outcome = self.runs(&call, &bytes);
            return self.comes(Thing::Called(call.number, outcome));
        }
        self.seen.insert(format!("lost {}", call.operation));
        let number = call.number;
        match self.random.below(3) {
            0 => {}
            1 => drop(self.runs(&call, &bytes)),
            _ => self.comes(Thing::RunsLate(call, bytes)),
        }
        if !self.random.once_in(6) {
            self.comes(Thing::Called(number, Outcome::Unknown));
        }
    }

    fn runs(&mut self, call: &Call, bytes: &[u8]) -> Outcome {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        if call.service == "occipital" {
            return self.runs_for_the_chat(call, &params, bytes);
        }
        if self.fails(15) {
            return refused("provider_unavailable", &Value::Null);
        }
        if self.fails(80) {
            return refused("store_error", &Value::Null);
        }
        let computer = call.computer.as_str();
        let form = call.piece.as_ref().map(|piece| piece.form);
        let is_raw = form == Some(PieceForm::Raw);
        if is_raw && self.service.old.contains(computer) {
            // A call from before the computer runs an older version. No session carries it.
            return Outcome::DidNotRun(NotRun::TooLarge);
        }
        let both = match form {
            None => (None, None),
            Some(PieceForm::Raw) => (Some(bytes), None),
            Some(PieceForm::Base64(_)) => (None, Some(bytes)),
        };
        let outcome = self
            .service
            .answer(computer, call.operation, &params, both, self.now);
        self.log.push(format!("    == {outcome:?}"));
        if self.breaks_pieces && !self.is_well && !self.random.once_in(4) {
            self.service.damage();
        }
        outcome
    }

    fn runs_for_the_chat(&mut self, call: &Call, params: &Value, bytes: &[u8]) -> Outcome {
        let id = params["upload_id"].as_str().unwrap_or_default().to_owned();
        let count = self.chat.len();
        let there = self.chat.entry(id.clone()).or_default();
        let answer = match call.operation {
            "upload.begin" => {
                let id = format!("up{count}");
                self.chat.insert(id.clone(), 0);
                begun(&id)
            }
            "upload.chunk" => {
                let offset = params["offset"].as_u64().expect("a place");
                assert!(offset <= *there);
                *there = (*there).max(offset + bytes.len() as u64);
                json!({"committed": *there})
            }
            "upload.status" => json!({"committed": *there}),
            "upload.finish" => json!({"attachment_id": id, "size": *there}),
            "upload.abort" => json!({"aborted": true}),
            other => panic!("{other}"),
        };
        Outcome::Answered(answer.to_string())
    }

    fn arrives(&mut self, thing: Thing) {
        match thing {
            Thing::Called(number, outcome) => self.tell(Event::Ended(number, outcome)),
            Thing::RunsLate(call, bytes) => {
                self.seen.insert("ran late".to_owned());
                self.runs(&call, &bytes);
            }
            Thing::Disk => {
                let fails = self.fails(10);
                if let Some(write) = self.writes.pop_front() {
                    let number = write.number;
                    if fails {
                        return self.tell(Event::NotStored(number));
                    }
                    self.puts(write);
                    self.tell(Event::Stored(number));
                }
            }
            Thing::Tell(computer) => {
                let standing = match self.is_up[computer] {
                    true => Standing::Here,
                    false => Standing::Away,
                };
                let id = ComputerId::new(COMPUTERS[computer]);
                self.tell(Event::Computer(id, standing));
                // The service has just started, or its word never comes.
                if self.fails(6) {
                    self.comes(Thing::Carries(computer));
                } else if !self.fails(20) {
                    self.arrives(Thing::Carries(computer));
                }
            }
            Thing::Carries(computer) => {
                let id = ComputerId::new(COMPUTERS[computer]);
                let max_bytes = self.service.carries(COMPUTERS[computer]);
                self.tell(Event::CarriesPhotos {
                    computer: id,
                    max_bytes,
                });
            }
        }
    }

    fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            self.coming.sort_by_key(|(at, _)| *at);
            let arrives = self.coming.first().map(|(at, _)| *at);
            let next = arrives.into_iter().chain(self.files.wake_at()).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.now = self.now.max(at);
            if arrives.is_some_and(|arrives| arrives <= self.now) {
                let (_, thing) = self.coming.remove(0);
                self.arrives(thing);
                continue;
            }
            self.tell(Event::Tick);
            let wake = self.files.wake_at();
            assert!(
                wake.is_none_or(|at| at > self.now),
                "it spins\n{}",
                self.story()
            );
        }
        self.now = end;
    }

    /// Everybody sends what stands in their fields, and everything works. No photo may wait for another one for ever.
    fn gets_well(&mut self) {
        self.is_well = true;
        self.is_up = [true; 2];
        for computer in 0..2 {
            self.comes(Thing::Tell(computer));
        }
        self.run(HOUR);
        self.is_settled = true;
        for question in 0..QUESTIONS {
            if self.answers[question].wanted.is_none() && !self.answers[question].photos.is_empty()
            {
                let to = self.random.below(2);
                self.brings(question, to);
            }
        }
        self.run(9 * MINUTE);
        for answer in &self.answers {
            assert_eq!(answer.wanted, None, "it never came\n{}", self.story());
            assert!(answer.photos.is_empty(), "{}", self.story());
        }
        assert_eq!(self.files.wake_at(), None, "{}", self.story());
        assert_eq!(self.lines.len(), 1, "only the chat's");
    }
}

/// What has to come up in so many worlds. A rule that never applied would show here.
const SEEN: [&str; 21] = [
    "answer attachment_unknown",
    "attachment_digest_mismatch",
    "attachment_expired",
    "attachment_unknown",
    "changed on the way",
    "damaged",
    "goes on",
    "invalid_request",
    "lost attachment.append",
    "lost attachment.begin",
    "lost attachment.commit",
    "lost attachment.status",
    "lost upload.chunk",
    "missing",
    "moved",
    "old",
    "ran late",
    "refused",
    "taken",
    "the chat has its file",
    "updated",
];

#[test]
fn each_answer_gets_exactly_its_photos_in_their_order() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("each_answer_gets_exactly", 120, |case| {
        let mut world = World::new(case);
        let was_old = !world.service.old.is_empty();
        for _ in 0..120 {
            world.anything();
            let time = match world.random.below(20) {
                0..8 => 0,
                8..13 => world.random.between(0, SECOND),
                13..17 => world.random.between(0, 30 * SECOND),
                17 | 18 => world.random.between(0, 10 * MINUTE),
                _ => world.random.between(0, 2 * DAY),
            };
            world.run(time);
        }
        if was_old {
            world.seen.insert("old".to_owned());
            if world.service.old.is_empty() {
                world.seen.insert("updated".to_owned());
            }
        }
        world.gets_well();
        let mut all = seen.lock().expect("no other case has failed");
        all.append(&mut world.seen);
        all.append(&mut world.service.seen);
    });
    if std::env::var("PHONE_FILES_CASE").is_err() {
        let seen = seen.into_inner().expect("no case has failed");
        let missing: Vec<_> = SEEN.iter().filter(|it| !seen.contains(**it)).collect();
        assert!(missing.is_empty(), "never came up: {missing:?}");
    }
}
