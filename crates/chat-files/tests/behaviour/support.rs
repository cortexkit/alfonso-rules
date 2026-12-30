//! An app around the machine, and small helpers for the tests. All names are invented.

use chat_files::{Action, Call, Change, Event, File, Files, Kept, OwnerId, Progress, Record};
use chat_outbox::{
    Address, ComputerId, FileId, FilesSay, Millis, NotRun, Outcome, Part, Standing, Wanted,
};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;
pub const KIB: u64 = 1024;

/// The app: it stores at once what the machine wants, and hands back the rest.
pub struct App {
    pub files: Files,
    pub now: Millis,
    /// The lines of the files, as the storage has them.
    pub lines: Vec<Kept>,
    pub disk_fails: bool,
    pub writes: usize,
}

impl App {
    /// Studio is there.
    pub fn at_studio() -> Self {
        let mut app = Self {
            files: Files::start(Vec::new(), 0),
            now: 0,
            lines: Vec::new(),
            disk_fails: false,
            writes: 0,
        };
        assert_eq!(app.is_here("studio"), []);
        app
    }

    /// The app ends and starts again. What was asked is forgotten, and studio is there after a moment.
    pub fn starts_again(&mut self) {
        self.now += MINUTE;
        self.files = Files::start(self.lines.clone(), self.now);
        assert_eq!(self.is_here("studio"), []);
    }

    /// Something happens now, and the storage answers at once.
    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let mut left = Vec::new();
        let mut writes = Vec::new();
        for action in self.files.handle(event, self.now) {
            match action {
                Action::Write(write) => writes.push(write),
                Action::Progress(_) => {}
                other => left.push(other),
            }
        }
        for write in writes {
            let number = write.number;
            let event = if self.disk_fails {
                Event::NotStored(number)
            } else {
                self.writes += 1;
                for change in write.changes {
                    self.puts(change);
                }
                Event::Stored(number)
            };
            left.extend(self.does(event));
        }
        left
    }

    fn puts(&mut self, change: Change) {
        let (id, made, record) = match change {
            Change::Upload { file, record } => (file, None, record),
            Change::Replaced { file, record } => (file.id.clone(), Some(file), record),
        };
        let line = self.lines.iter_mut().find(|line| line.file.id == id);
        let line = line.expect("a line");
        line.record = Some(record);
        if let Some(made) = made {
            line.file = made;
        }
    }

    /// Lets the time pass, and wakes the machine whenever it wants to be.
    pub fn waits(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now + span;
        let mut actions = Vec::new();
        while let Some(at) = self.files.wake_at().filter(|at| *at <= end) {
            self.now = at.max(self.now);
            actions.extend(self.does(Event::Tick));
            let wakes = self.files.wake_at();
            assert!(wakes.is_none_or(|at| at > self.now), "it spins");
        }
        self.now = end;
        actions
    }

    pub fn stands(&mut self, computer: &str, standing: Standing) -> Vec<Action> {
        self.does(Event::Computer(ComputerId::new(computer), standing))
    }

    pub fn is_here(&mut self, computer: &str) -> Vec<Action> {
        self.stands(computer, Standing::Here)
    }

    /// A message with these files is stored.
    pub fn has(&mut self, owner: &str, files: Vec<File>) {
        let owner = OwnerId::new(owner);
        for file in &files {
            self.lines.push(Kept {
                owner: owner.clone(),
                file: file.clone(),
                record: None,
            });
        }
        assert_eq!(self.does(Event::Has { owner, files }), []);
    }

    /// The files of this message have to come, as far as the lines know them.
    pub fn brings(&mut self, owner: &str, mut wanted: Wanted) -> Vec<Action> {
        let owner = OwnerId::new(owner);
        let its = self.lines.iter().filter(|line| line.owner == owner);
        wanted.files = its.map(|line| line.file.id.clone()).collect();
        self.does(Event::Bring { owner, wanted })
    }

    pub fn answers(&mut self, call: &Call, answer: Value) -> Vec<Action> {
        self.ends(call, Outcome::Answered(answer.to_string()))
    }

    pub fn refuses(&mut self, call: &Call, code: &str, detail: Value) -> Vec<Action> {
        self.ends(call, refused(code, &detail))
    }

    pub fn ends(&mut self, call: &Call, outcome: Outcome) -> Vec<Action> {
        self.does(Event::Ended(call.number, outcome))
    }

    pub fn loses(&mut self, call: &Call) -> Vec<Action> {
        self.ends(call, Outcome::Unknown)
    }

    pub fn did_not_run(&mut self, call: &Call, why: NotRun) -> Vec<Action> {
        self.ends(call, Outcome::DidNotRun(why))
    }

    /// The computer takes this piece whole.
    pub fn takes(&mut self, call: &Call) -> Vec<Action> {
        let piece = call.piece.as_ref().expect("a piece");
        self.answers(call, json!({ "committed": piece.offset + piece.length }))
    }

    /// One photo for Mila's chat has begun to come. The first piece is out.
    pub fn has_begun(&mut self, photo: File) -> Call {
        self.has("m1", vec![photo]);
        let begin = called(&self.brings("m1", to_mila()));
        assert_eq!(begin.operation, "upload.begin");
        called(&self.answers(&begin, begun("up1")))
    }

    pub fn progress(&self, owner: &str) -> Option<Progress> {
        self.files.progress(&OwnerId::new(owner))
    }

    pub fn record(&self, file: &str) -> Option<&Record> {
        let line = self.lines.iter().find(|it| it.file.id.as_str() == file);
        line?.record.as_ref()
    }
}

pub fn studio() -> Address {
    Address {
        computer: ComputerId::new("studio"),
        harness: "opencode2".to_owned(),
        session: "ses_mila".to_owned(),
    }
}

pub fn laptop() -> Address {
    Address {
        computer: ComputerId::new("laptop"),
        ..studio()
    }
}

pub fn to_mila() -> Wanted {
    Wanted {
        to: studio(),
        files: Vec::new(),
        has_words: true,
        into_project: false,
        same_bytes: false,
        spent: Vec::new(),
    }
}

pub fn photo(id: &str, size: u64) -> File {
    File {
        id: FileId::new(id),
        stored_as: format!("{id}.jpg"),
        name: format!("photo {id}.jpg"),
        mime: "image/jpeg".to_owned(),
        size,
        sha256: format!("{size:064x}"),
        long_side: Some(2560),
    }
}

pub fn attachment(file: &File, upload: &str) -> Part {
    Part::Attachment {
        id: upload.to_owned(),
        name: file.name.clone(),
        mime: file.mime.clone(),
    }
}

/// What a computer answers to a photo for the model.
pub fn begun(upload: &str) -> Value {
    json!({
        "upload_id": upload, "chunk_bytes": 1024 * KIB, "destination": "prompt", "media_only": true,
        "expires_at": 1_767_312_000_000_i64, "placement_checks_folder": true,
    })
}

pub fn refused(code: &str, detail: &Value) -> Outcome {
    Outcome::Refused {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string()),
    }
}

/// The one call in these actions, and nothing else.
pub fn called(actions: &[Action]) -> Call {
    match actions {
        [Action::Call(call)] => call.clone(),
        other => panic!("it isn't just one call: {other:?}"),
    }
}

/// What the owner hears, and nothing else.
pub fn said(actions: &[Action]) -> FilesSay {
    match actions {
        [Action::Say { says, .. }] => says.clone(),
        other => panic!("it isn't just an answer: {other:?}"),
    }
}

/// The operation and the piece of the one call in these actions.
pub fn step(actions: &[Action]) -> (&'static str, Option<(u64, u64)>) {
    let call = called(actions);
    let piece = call.piece.map(|piece| (piece.offset, piece.length));
    (call.operation, piece)
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.number() % end as u64) as usize
    }

    pub fn number(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_FILES_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_FILES_CASE={} cargo test --offline -p chat-files {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_FILES_CASE") {
        return run(only);
    }
    let count = number("PHONE_FILES_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
