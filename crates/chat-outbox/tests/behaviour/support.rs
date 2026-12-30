//! An app around the outbox, and small helpers for the tests.

use std::collections::BTreeMap;

use chat_outbox::{
    Action, Address, Answer, Change, ChatShows, Command, ComputerId, Event, FileId, FonsoId, Found,
    Kept, Letter, Message, MessageId, Millis, Mode, NotRun, Now, Offers, Outbox, Outcome, Place,
    Record, Request, Room, Shows, Standing, State, To, WaitsFor, Why, Write,
};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// What the services answer in the usual cases.
pub const OK: &str = r#"{"clientMessageId":"x","duplicate":false,"effectId":"app-1","ok":true}"#;
pub const MOVING: &str = "session_moving";
pub const HELD_ELSEWHERE: &str = "session_held_elsewhere";

/// The app: it stores what the outbox wants, and hands back everything else.
pub struct App {
    pub outbox: Outbox,
    pub now: Now,
    pub disk: BTreeMap<MessageId, Record>,
    pub outside_files: BTreeMap<FileId, Vec<u8>>,
    pub taken_in_files: BTreeMap<MessageId, Vec<Vec<u8>>>,
    /// The words that "Edit" has put back into the field.
    pub field: Option<String>,
    pub writes: usize,
    pub disk_fails: bool,
    follow: bool,
}

impl App {
    pub fn new() -> Self {
        Self::with(true)
    }

    /// An app whose person has to agree when a Fonso has moved to another computer.
    pub fn that_asks() -> Self {
        Self::with(false)
    }

    fn with(follow: bool) -> Self {
        let now = Now {
            steady: 5 * HOUR,
            real: 1_800_000_000_000,
        };
        let found = Found {
            kept: Vec::new(),
            follow,
        };
        let (outbox, actions) = Outbox::start(found, now);
        assert_eq!(actions, []);
        Self {
            outbox,
            now,
            disk: BTreeMap::new(),
            outside_files: BTreeMap::new(),
            taken_in_files: BTreeMap::new(),
            field: None,
            writes: 0,
            disk_fails: false,
            follow,
        }
    }

    /// Mila lives on studio, and there is a session with it.
    pub fn at_studio() -> Self {
        let mut app = Self::new();
        app.mila(Place::At(studio()));
        app.is_here("studio");
        app
    }

    /// The app ends, and starts again after this time. The clock that only runs forward begins anew, as after a restart
    /// of the device.
    pub fn starts_again(&mut self, after: Millis) -> Vec<Action> {
        self.now.real += after;
        let actions = self.starts_again_raw();
        self.stores(actions)
    }

    /// The same without what the outbox wants first.
    pub fn starts_again_raw(&mut self) -> Vec<Action> {
        self.now.steady = 7 * SECOND;
        let kept = |(id, record): (&MessageId, &Record)| Kept {
            id: id.clone(),
            record: record.clone(),
        };
        let found = Found {
            kept: self.disk.iter().map(kept).collect(),
            follow: self.follow,
        };
        let (outbox, actions) = Outbox::start(found, self.now);
        self.outbox = outbox;
        actions
    }

    /// Something happens now, and the storage answers at once.
    ///
    /// The actions that are left are those that aren't about the storage or about what the page shows.
    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let actions = self.handles(event);
        self.stores(actions)
    }

    /// Something happens now, and that's all.
    pub fn handles(&mut self, event: Event) -> Vec<Action> {
        let actions = self.outbox.handle(event, self.now);
        let is_write = |action: &Action| matches!(action, Action::Write(_));
        let writes = actions.iter().filter(|action| is_write(action)).count();
        assert!(writes <= 1, "{actions:?}");
        assert!(
            writes == 0 || is_write(&actions[0]),
            "something comes before the write: {actions:?}"
        );
        actions
    }

    fn stores(&mut self, actions: Vec<Action>) -> Vec<Action> {
        let mut left = Vec::new();
        let mut writes = Vec::new();
        for action in actions {
            match action {
                Action::Write(write) => writes.push(write),
                Action::Changed(_) => {}
                other => left.push(other),
            }
        }
        // The storage needs a moment, so its answer comes after everything else.
        for write in writes {
            let number = write.number;
            let missing_file = write.changes.iter().any(|change| match change {
                Change::TakeIn { files, .. } => files
                    .iter()
                    .any(|file| !self.outside_files.contains_key(file)),
                _ => false,
            });
            let event = if self.disk_fails || missing_file {
                Event::NotStored(number)
            } else {
                self.puts(write);
                Event::Stored(number)
            };
            left.extend(self.does(event));
        }
        left
    }

    /// The storage takes a write, whole.
    pub fn puts(&mut self, write: Write) {
        self.writes += 1;
        for change in write.changes {
            match change {
                Change::TakeIn {
                    id, record, files, ..
                } => {
                    let bytes = files
                        .iter()
                        .map(|file| self.outside_files[file].clone())
                        .collect();
                    self.taken_in_files.insert(id.clone(), bytes);
                    self.disk.insert(id, record);
                }
                Change::Begin { id, record, .. } | Change::Keep { id, record } => {
                    self.disk.insert(id, record);
                }
                Change::Bare { id, record } => {
                    self.taken_in_files.remove(&id);
                    self.disk.insert(id, record);
                }
                Change::HandBack {
                    id, record, text, ..
                } => {
                    self.disk.insert(id, record);
                    self.field = Some(text.to_string());
                }
                Change::Forget { id } => {
                    self.taken_in_files.remove(&id);
                    self.disk.remove(&id);
                }
            }
        }
    }

    /// Lets the time pass, and wakes the outbox whenever it wants to be.
    pub fn waits(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now.steady + span;
        let mut actions = Vec::new();
        while let Some(at) = self.outbox.wake_at().filter(|at| *at <= end) {
            self.passes(at - self.now.steady);
            actions.extend(self.does(Event::Tick));
            let wakes = self.outbox.wake_at();
            assert!(wakes.is_none_or(|at| at > self.now.steady), "it spins");
        }
        self.passes(end - self.now.steady);
        actions
    }

    /// Lets the time pass without waking anybody.
    pub fn passes(&mut self, span: Millis) {
        self.now.steady += span.max(0);
        self.now.real += span.max(0);
    }

    pub fn mila(&mut self, place: Place) -> Vec<Action> {
        self.does(Event::Fonso(FonsoId::new("mila"), place))
    }

    pub fn is_here(&mut self, computer: &str) -> Vec<Action> {
        let computer = ComputerId::new(computer);
        self.does(Event::Computer(computer, Standing::Here))
    }

    pub fn is_away(&mut self, computer: &str) -> Vec<Action> {
        let computer = ComputerId::new(computer);
        self.does(Event::Computer(computer, Standing::Away))
    }

    /// The person writes to Mila.
    pub fn writes_to_mila(&mut self, id: &str) -> Vec<Action> {
        let letter = self.letter(id, to_mila());
        self.does(Event::Send(letter))
    }

    pub fn letter(&self, id: &str, to: To) -> Letter {
        Letter {
            id: id.as_id(),
            to,
            text: words(id).into(),
            files: Vec::new(),
            written: self.now.real,
        }
    }

    /// The person writes to Mila, and the request leaves.
    pub fn sends(&mut self, id: &str) -> Request {
        let actions = self.writes_to_mila(id);
        assert_eq!(actions[0], replied(id, Command::Send, done(id)));
        sent(&actions[1..])
    }

    /// The person writes to Mila, and the message has to wait.
    pub fn has_waiting(&mut self, id: &str) {
        let actions = self.writes_to_mila(id);
        assert_eq!(actions, [replied(id, Command::Send, done(id))]);
    }

    pub fn answers(&mut self, request: &Request, body: &str) -> Vec<Action> {
        self.does(Event::Ended(
            request.number,
            Outcome::Answered(body.to_owned()),
        ))
    }

    pub fn refuses(&mut self, request: &Request, code: &str, detail: &str) -> Vec<Action> {
        self.does(Event::Ended(request.number, refused(code, detail)))
    }

    pub fn loses_the_answer(&mut self, request: &Request) -> Vec<Action> {
        self.does(Event::Ended(request.number, Outcome::Unknown))
    }

    pub fn did_not_run(&mut self, request: &Request, why: NotRun) -> Vec<Action> {
        self.does(Event::Ended(request.number, Outcome::DidNotRun(why)))
    }

    /// A message to Mila that studio has taken.
    pub fn has_taken(&mut self, id: &str) {
        let request = self.sends(id);
        assert_eq!(self.answers(&request, OK), []);
        assert_eq!(self.state(id), State::Taken { awaits: None });
    }

    /// Studio's list of Mila's chat says this of these messages.
    pub fn shows(&mut self, messages: &[(&str, Shows)]) -> Vec<Action> {
        self.is_shown_by(studio(), messages)
    }

    /// The list of this chat says this of these messages.
    pub fn is_shown_by(&mut self, chat: Address, messages: &[(&str, Shows)]) -> Vec<Action> {
        let messages = messages.iter();
        let messages = messages.map(|(id, shows)| (id.as_id(), shows.clone()));
        self.does(Event::ChatShows(ChatShows {
            chat,
            messages: messages.collect(),
        }))
    }

    pub fn message(&self, id: &str) -> &Message {
        let message = self.outbox.message(&id.as_id());
        message.unwrap_or_else(|| panic!("{id} isn't there"))
    }

    pub fn is_there(&self, id: &str) -> bool {
        self.outbox.message(&id.as_id()).is_some()
    }

    pub fn state(&self, id: &str) -> State {
        self.message(id).state.clone()
    }

    pub fn offers(&self, id: &str) -> Offers {
        self.message(id).offers
    }

    /// What the page says that the message waits for.
    pub fn waits_for(&self, id: &str) -> WaitsFor {
        match self.state(id) {
            State::Waiting { what, .. } => what,
            other => panic!("{id} doesn't wait: {other:?}"),
        }
    }

    pub fn why(&self, id: &str) -> Why {
        match self.state(id) {
            State::Stopped { why, .. } => why,
            other => panic!("{id} hasn't stopped: {other:?}"),
        }
    }

    pub fn wants(&mut self, event: Event) -> Answer {
        let actions = self.does(event);
        match &actions[..] {
            [Action::Reply { answer, .. }] => answer.clone(),
            other => panic!("not just an answer: {other:?}"),
        }
    }

    pub fn wants_again(&mut self, id: &str, new_id: &str) -> Vec<Action> {
        self.does(Event::SendAgain {
            id: id.as_id(),
            new_id: new_id.as_id(),
        })
    }

    pub fn offers_retry_at(&mut self, chat: Address) {
        let model = chat_outbox::RetryModel {
            provider: "sample".into(),
            model: "green".into(),
            variant: None,
            service_tier: None,
        };
        assert_eq!(
            self.does(Event::RetryOffer {
                chat,
                model: Some(model)
            }),
            []
        );
    }
}

pub trait AsId {
    fn as_id(&self) -> MessageId;
}

impl AsId for str {
    fn as_id(&self) -> MessageId {
        MessageId::new(self)
    }
}

pub fn words(id: &str) -> String {
    format!("The words of {id}")
}

pub fn guarded(actions: &[Action], previous: &str, replacement: &str) -> Request {
    let request = sent(actions);
    assert_eq!(request.operation, chat_outbox::RETRY_UNSENT);
    let chat_outbox::Door::Chat(chat) = &request.door else {
        panic!("a guarded send must go to a chat");
    };
    let params: serde_json::Value = serde_json::from_str(&request.params).unwrap();
    assert_eq!(
        params,
        serde_json::json!({"harness":chat.harness,"session":chat.session,
        "previousClientMessageId":previous,"clientMessageId":replacement})
    );
    request
}

pub fn retry_accepted(id: &str) -> String {
    serde_json::json!({"ok":true,"clientMessageId":id,"duplicate":false,"held":true}).to_string()
}

pub fn at(computer: &str, harness: &str, session: &str) -> Address {
    Address {
        computer: ComputerId::new(computer),
        harness: harness.to_owned(),
        session: session.to_owned(),
    }
}

pub fn studio() -> Address {
    at("studio", "opencode2", "ses_mila")
}

pub fn laptop() -> Address {
    at("laptop", "opencode2", "ses_mila")
}

pub fn to_mila() -> To {
    To::Fonso {
        fonso: FonsoId::new("mila"),
        mode: Some(Mode::Steer),
    }
}

pub fn room() -> Room {
    Room {
        computer: ComputerId::new("studio"),
        room: "rm_release".to_owned(),
    }
}

pub fn to_the_room() -> To {
    To::Room {
        room: room(),
        urgent: false,
        answers: None,
    }
}

/// A post that answers another one and wakes those whom it names.
pub fn to_a_post_of_the_room() -> To {
    To::Room {
        room: room(),
        urgent: true,
        answers: Some(41),
    }
}

pub fn refused(code: &str, detail: &str) -> Outcome {
    Outcome::Refused {
        code: code.to_owned(),
        detail: (!detail.is_empty()).then(|| detail.to_owned()),
    }
}

/// The runner refuses for now, and names this wait if it isn't nought.
pub fn busy(runner_code: &str, wait: Millis) -> String {
    let wait = if wait == 0 {
        String::new()
    } else {
        format!(r#","retryAfterMs":{wait}"#)
    };
    format!(r#"{{"class":"transient","runnerCode":"{runner_code}"{wait}}}"#)
}

pub fn queued() -> Shows {
    Shows::Waits { awaits: None }
}

pub fn done(id: &str) -> Answer {
    Answer::Done(id.as_id())
}

pub fn replied(id: &str, command: Command, answer: Answer) -> Action {
    Action::Reply {
        id: id.as_id(),
        command,
        answer,
    }
}

/// The one request in these actions, and nothing else.
pub fn sent(actions: &[Action]) -> Request {
    match actions {
        [Action::Send(request)] => request.clone(),
        other => panic!("it doesn't send just one request: {other:?}"),
    }
}

/// The id of the message in a request.
pub fn id_in(request: &Request) -> MessageId {
    let params: serde_json::Value = serde_json::from_str(&request.params).expect("JSON");
    let id = params["clientMessageId"].as_str();
    MessageId::new(id.or_else(|| params["sendId"].as_str()).expect("an id"))
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `CHAT_OUTBOX_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: CHAT_OUTBOX_CASE={} cargo test --offline -p chat-outbox {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("CHAT_OUTBOX_CASE") {
        return run(only);
    }
    let count = number("CHAT_OUTBOX_CASES").unwrap_or(count);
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
