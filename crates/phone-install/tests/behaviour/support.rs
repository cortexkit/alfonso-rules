//! A phone without a network, and the recorded exchanges.

use std::{fs, path::Path};

use phone_install::{
    Action, Age, ApplyId, AskId, Asked, Call, ComputerName, Ended, Event, Install, Millis, Now,
    PackageKind, Page, RecordText, Reply, State, What, Yes,
};
pub use serde_json::{Value, json};

use crate::offers::{ready, signing};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const STUDIO: &str = "computer-studio";
pub const ATTIC: &str = "computer-attic";

/// One recorded exchange.
#[derive(Clone, Debug)]
pub struct Exchange {
    pub file: String,
    pub case: String,
    pub operation: String,
    pub params: Value,
    /// It was an answer and no refusal.
    pub is_answer: bool,
    /// The body of the answer without its envelope, or the refusal.
    pub reply: Value,
}

impl Exchange {
    pub fn is_review(&self) -> bool {
        self.is_answer && self.reply["state"] == "review"
    }

    /// The answer as it comes over the wire.
    pub fn to_reply(&self) -> Reply {
        match self.is_answer {
            true => answer(&self.reply),
            false => refused(self.code(), &self.reply["detail"]),
        }
    }

    pub fn code(&self) -> &str {
        self.reply["code"].as_str().expect("a code")
    }
}

pub fn answer(body: &Value) -> Reply {
    Reply::Answered(json!({ "result": body }).to_string().into_bytes())
}

pub fn refused(code: &str, detail: &Value) -> Reply {
    Reply::Refused {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string().into_bytes()),
    }
}

/// The files that are here, by the list of their checksums.
pub fn files() -> Vec<String> {
    let list = fs::read_to_string(folder().join("SHA256SUMS")).expect("the list of the samples");
    let files = list.lines().map(|line| line[66..].to_owned());
    files.filter(|file| file.ends_with(".json")).collect()
}

fn folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/catalog-review-v2.20")
}

/// The service puts a name in the place of a random digest. A digest has 64 hex digits.
fn unmasked(text: &str) -> String {
    let mut parts = text.split("<review-digest-");
    let mut all = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (number, rest) = part.split_once('>').expect("a number");
        all.push_str(&format!(
            "{:064x}",
            0xD16E_5700 + number.parse::<u64>().expect("a number")
        ));
        all.push_str(rest);
    }
    all
}

pub fn exchanges(file: &str) -> Vec<Exchange> {
    let text = fs::read_to_string(folder().join(file)).expect("a sample");
    let rows: Vec<Value> = serde_json::from_str(&text).expect("a list");
    let read = |row: &Value, name: &str| -> Value {
        let text = row[name].as_str().expect("bytes");
        serde_json::from_str(&unmasked(text)).expect("JSON")
    };
    (rows.iter())
        .map(|row| {
            let request = read(row, "request_bytes");
            let mut reply = read(row, "reply_bytes");
            let is_answer = row["outcome"] == "response";
            Exchange {
                file: file.to_owned(),
                case: row["case"].as_str().expect("a name").to_owned(),
                operation: request["method"].as_str().expect("a name").to_owned(),
                params: request["params"].clone(),
                is_answer,
                reply: match is_answer {
                    true => reply["result"].take(),
                    false => reply,
                },
            }
        })
        .collect()
}

pub fn all_exchanges() -> Vec<Exchange> {
    files().iter().flat_map(|file| exchanges(file)).collect()
}

pub fn exchange(file: &str, case: &str) -> Exchange {
    let mut all = exchanges(file).into_iter();
    all.find(|one| one.case == case).expect("this case")
}

pub fn review(file: &str, case: &str) -> Value {
    let one = exchange(file, case);
    assert!(one.is_review(), "{case}");
    one.reply
}

/// What a person has to tap for this review. `None` for one that the phone never asks for.
pub fn asked_for(review: &Value) -> Option<Asked> {
    let change = &review["change"];
    let one = |what, its: &Value| {
        Some(Asked {
            computer: STUDIO.to_owned(),
            what,
            kind: PackageKind::from_word(review["subject"]["kind"].as_str()?),
            name: its["name"].as_str()?.to_owned(),
            version: (its["version"].as_str())
                .or(its["commit"].as_str())?
                .to_owned(),
            content: its["content_sha256"].as_str().map(Into::into),
            title: review["subject"]["title"].as_str().map(Into::into),
        })
    };
    let from = || {
        let packages = review["packages"].as_array()?;
        let its = packages
            .iter()
            .find(|its| its["name"] == review["subject"]["name"])?;
        its["from_version"].as_str().map(Into::into)
    };
    one(What::Add, &change["add"])
        .or_else(|| one(What::Update { from: from() }, &change["update"]))
        .or_else(|| one(What::ApproveHere, &change["approve_here"]))
}

/// A phone with the time in the hand of the test. Its clock is right: the recorded reviews end ten minutes after the first moment.
pub struct Phone {
    pub install: Install,
    pub now: Now,
    /// Everything that was to be done after the last event.
    pub said: Vec<Action>,
    /// The storage writes at once.
    pub stores: bool,
    pub records: Vec<(String, String)>,
    /// What lies sealed beside them.
    pub signed: Vec<(String, String)>,
    /// Not everything on a page is in sight at once. Then a test says by itself which rows were on the screen.
    pub has_a_small_screen: bool,
    keys: u32,
}

pub fn names() -> Vec<ComputerName> {
    let name = |id: &str, name: &str| ComputerName {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    vec![name(STUDIO, "studio"), name(ATTIC, "attic")]
}

impl Phone {
    pub fn new() -> Self {
        Self::started(
            Vec::new(),
            Now {
                steady: 0,
                real: 100,
                lasting: 100,
            },
        )
    }

    pub fn started(records: Vec<(String, String)>, now: Now) -> Self {
        Self::started_with(records, Vec::new(), now)
    }

    /// `signed` is what lies sealed beside the records. What isn't there has a broken seal.
    pub fn started_with(
        records: Vec<(String, String)>,
        signed: Vec<(String, String)>,
        now: Now,
    ) -> Self {
        let (install, said) = Install::start(records.clone(), now);
        let mut phone = Self {
            install,
            now,
            said,
            stores: true,
            records,
            signed,
            has_a_small_screen: false,
            keys: 0,
        };
        for action in phone.said.clone() {
            if let Action::FindSigned(key) = action {
                let its = phone.signed.iter().find(|(its, _)| *its == key);
                let its = its.map(|(_, signed)| RecordText(signed.clone()));
                phone.event(Event::FoundSigned(key, its));
            }
        }
        phone.event(Event::Computers(names()));
        for computer in [STUDIO, ATTIC] {
            phone.event(signing(computer, "Ada", ready()));
            phone.event(Event::Connected(computer.to_owned(), true));
        }
        phone
    }

    /// The app ends and begins anew, with what is on the storage.
    pub fn restarts(self) -> Self {
        Self::started_with(self.records, self.signed, self.now)
    }

    pub fn event(&mut self, event: Event) {
        self.said = self.install.handle(event, self.now);
        // A large screen shows all rows on the page at once, and says so.
        let page = self.install.page().filter(|_| !self.has_a_small_screen);
        let rows = page.and_then(|page| page.rows);
        if let Some(rows) = rows.filter(|rows| !rows.on_a_sheet && !rows.was_read) {
            let seen = Event::RowsWereRead(rows.id);
            self.said.extend(self.install.handle(seen, self.now));
        }
        for action in self.said.clone() {
            match action {
                Action::Keep {
                    key,
                    record,
                    signed,
                } => {
                    assert!(self.records.iter().all(|(other, _)| *other != key));
                    if self.stores {
                        self.records.push((key.clone(), record.0));
                        self.signed.extend(signed.map(|its| (key.clone(), its.0)));
                        let more = self.install.handle(Event::Kept(key), self.now);
                        self.said.extend(more);
                    }
                }
                Action::Forget(key) => {
                    self.records.retain(|(other, _)| *other != key);
                    self.signed.retain(|(other, _)| *other != key);
                }
                _ => {}
            }
        }
    }

    pub fn wait(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while let Some(at) = self.install.wake_at().filter(|at| *at <= end) {
            let step = (at - self.now.steady).max(0);
            self.now.steady += step;
            self.now.real += step;
            let before = self.now.steady;
            self.event(Event::Tick);
            assert!(
                self.install.wake_at().is_none_or(|at| at > before),
                "it wants to be woken at the same moment for ever"
            );
        }
        let rest = end - self.now.steady;
        self.now.steady += rest;
        self.now.real += rest;
    }

    pub fn page(&self) -> Page {
        self.install.page().expect("a sheet is open")
    }

    pub fn state(&self) -> State {
        self.page().state
    }

    /// The questions of the last event.
    pub fn asks(&self) -> Vec<(AskId, Call)> {
        let asks = self.said.iter().filter_map(|action| match action {
            Action::Ask { id, call, .. } => Some((*id, call.clone())),
            _ => None,
        });
        asks.collect()
    }

    /// The only question of the last event.
    pub fn ask(&self, operation: &str) -> (AskId, Value) {
        let asks = self.asks();
        let [(id, call)] = &asks[..] else {
            panic!("one question: {:?}", self.said);
        };
        assert_eq!(call.operation, operation);
        (*id, serde_json::from_str(&call.params).expect("JSON"))
    }

    /// The requests of the last event.
    pub fn applies(&self) -> Vec<(ApplyId, Value)> {
        let applies = self.said.iter().filter_map(|action| match action {
            Action::Apply { id, call, .. } => {
                assert_eq!(call.operation, "catalog.review_apply_checked");
                Some((*id, serde_json::from_str(&call.params).expect("JSON")))
            }
            _ => None,
        });
        applies.collect()
    }

    pub fn apply(&self) -> (ApplyId, Value) {
        let applies = self.applies();
        let [one] = &applies[..] else {
            panic!("one request: {:?}", self.said);
        };
        one.clone()
    }

    pub fn age(&self) -> Age {
        Age {
            asked: self.now.steady,
            clock_ahead: Some(0),
        }
    }

    pub fn replies(&mut self, id: AskId, reply: Reply) {
        self.event(Event::Answered(id, reply, self.age()));
    }

    pub fn ends(&mut self, id: ApplyId, end: Ended) {
        self.event(Event::Ended(id, end));
    }

    /// Opens the sheet for this review and gives it.
    pub fn with(review: &Value) -> Self {
        let mut phone = Self::new();
        phone.opens(review);
        phone
    }

    pub fn opens(&mut self, review: &Value) {
        let asked = asked_for(review).expect("something that a person can tap");
        self.opens_as(asked, review);
    }

    pub fn opens_as(&mut self, asked: Asked, review: &Value) {
        self.event(Event::Open(asked));
        let (id, _) = self.ask("catalog.review_prepare");
        self.replies(id, answer(review));
    }

    /// The person reads the page.
    pub fn reads(&mut self) {
        self.wait(SECOND);
    }

    /// The yes to what is on the page now.
    pub fn yes(&mut self) -> Yes {
        self.keys += 1;
        let page = self.page();
        let review = page.review.expect("a review");
        Yes {
            version: page.version,
            choices: page.choices,
            review: review.id.clone(),
            digest: review.digest.clone(),
            key: format!("key-{}-{}", self.now.steady, self.keys),
        }
    }

    /// The person reads the page and says yes.
    pub fn says_yes(&mut self) {
        self.reads();
        let yes = self.yes();
        self.event(Event::Yes(yes));
    }

    pub fn chooses(&mut self, list: &str, choice: &str, on: bool) {
        self.reads();
        let version = self.page().version;
        self.event(Event::Choose {
            version,
            list: list.to_owned(),
            choice: choice.to_owned(),
            on,
        });
    }

    /// Whether anything of these actions would install something.
    pub fn is_quiet(&self) -> bool {
        let is_loud = |action: &Action| {
            matches!(
                action,
                Action::Apply { .. } | Action::Keep { .. } | Action::Sign { .. }
            )
        };
        !self.said.iter().any(is_loud)
    }
}

pub fn applied() -> Ended {
    let digest = "ab".repeat(32);
    let body = json!({"result": {"state": "applied", "generation": 8, "pin_digest": digest}});
    Ended::Answered(body.to_string().into_bytes())
}

pub fn no(code: &str, detail: &Value) -> Ended {
    match refused(code, detail) {
        Reply::Refused { code, detail } => Ended::Refused { code, detail },
        _ => unreachable!("it's a refusal"),
    }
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

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}
