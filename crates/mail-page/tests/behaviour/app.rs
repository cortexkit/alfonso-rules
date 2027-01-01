//! An app as it should be: it carries out each order once, and hands everything back.

use chrono::{TimeZone as _, Utc};
use mail_page::{
    Computer, Device, Do, Event, Lost, Mail, Now, On, Page, Part, Watched,
    facts::Fonso,
    page::{AddressKey, Button, ButtonKey, Press},
    words,
};
use sentences::{Language, Piece, Sentence, TimeForm};
use serde_json::{Value, json};

use crate::services::{Account, CEDAR, MIRA, Services};

pub const BIRCH: &str = "01010101010101010101010101010101";
pub const OAK: &str = "02020202020202020202020202020202";
pub const STUDIO: &str = "03030303030303030303030303030303";
/// 29 December 2026, 14:06 in UTC.
pub const TODAY: i64 = 1_798_553_160_000;

pub const REGISTRY: [&str; 5] = [
    "mail.assignments_read",
    "mail.assignments_watch",
    "mail.prepare",
    "mail.commit",
    "mail.result",
];
pub const SOURCE: [&str; 4] = [
    "mail.source_addresses",
    "mail.source_state",
    "mail.source_state_watch",
    "mail.gap_seen",
];

pub fn part(id: &str, operations: &[&str], features: &[&str]) -> Part {
    Part {
        id: id.into(),
        operations: operations.iter().map(|one| (*one).into()).collect(),
        features: features.iter().map(|one| (*one).into()).collect(),
    }
}

pub fn parts() -> Vec<Part> {
    vec![
        part("entorhinal", &REGISTRY, &[]),
        part("plexus", &SOURCE, &["gmail-addresses/v1"]),
        part("cerebellum", &SOURCE, &[]),
        part("basal", &[], &["mail-delivery/v1"]),
        part("prefrontal", &[], &["mail-notices/v1"]),
    ]
}

pub fn computer(key: &str, name: &str, answers: bool) -> Computer {
    Computer {
        key: key.into(),
        name: name.into(),
        answers,
        parts: parts(),
        signs_in: true,
    }
}

pub fn fonso(id: &str, name: &str) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
    }
}

pub fn account(computer: &str, source: &str, address: &str) -> Account {
    Account {
        computer: computer.into(),
        source: source.into(),
        id: format!("{source} {address}"),
        address: address.into(),
        name: String::new(),
        reason: None,
        names: Vec::new(),
    }
}

/// The value of an order's body.
pub fn body(order: &Do) -> Value {
    match order {
        Do::Ask { body, .. } | Do::Watch { body, .. } => serde_json::from_str(body).unwrap(),
        other => panic!("{other:?} has no body"),
    }
}

pub fn name(order: &Do) -> &'static str {
    match order {
        Do::Ask { operation, .. } | Do::Watch { operation, .. } => operation.name,
        _ => "",
    }
}

pub struct App {
    pub mail: Mail,
    pub now: Now,
    pub services: Services,
    pub computers: Vec<Computer>,
    /// The orders that nobody has answered yet.
    pub asked: Vec<Do>,
    pub watches: Vec<Do>,
    pub kept: Option<String>,
    /// Everything else that was ordered.
    pub other: Vec<Do>,
}

impl App {
    /// Birch has Mira and two accounts, Oak another one. Nothing was read yet.
    pub fn new() -> Self {
        let mail = Mail::new(
            fonso(MIRA, "Mira"),
            On {
                device: Device::AndroidPhone,
            },
        );
        let mut app = Self {
            mail,
            now: Now {
                steady: 1_000,
                wall: TODAY,
            },
            services: Services {
                accounts: vec![
                    account(BIRCH, "gmail", "billing@example.com"),
                    account(BIRCH, "apple_mail", "repairs@example.com"),
                    account(OAK, "apple_mail", "garden@example.net"),
                ],
                ..Default::default()
            },
            computers: vec![computer(BIRCH, "Birch", true), computer(OAK, "Oak", true)],
            asked: Vec::new(),
            watches: Vec::new(),
            kept: None,
            other: Vec::new(),
        };
        app.give(Event::Home(Some(BIRCH.into())));
        app.give(Event::Named {
            agents: vec![fonso(MIRA, "Mira"), fonso(CEDAR, "Cedar")],
        });
        app
    }

    /// Mail is open and everything was read.
    pub fn opened() -> Self {
        let mut app = Self::new();
        app.start();
        app
    }

    pub fn start(&mut self) {
        self.meet();
        self.give(Event::Opened);
        self.answer_all();
    }

    pub fn meet(&mut self) {
        self.give(Event::Computers(self.computers.clone()));
    }

    pub fn give(&mut self, event: Event) -> Vec<Do> {
        let text = format!("{event:?}");
        assert!(!text.contains('@'), "{text}");
        let orders = self.mail.handle(self.now, event);
        for order in &orders {
            let text = format!("{order:?}");
            assert!(!text.contains('@'), "{text}");
            match order {
                Do::Ask { .. } => self.asked.push(order.clone()),
                Do::Watch { .. } => self.watches.push(order.clone()),
                Do::Unwatch { number } => self
                    .watches
                    .retain(|held| !matches!(held, Do::Watch { number: one, .. } if one == number)),
                Do::Keep(text) => self.kept = Some(text.clone()),
                Do::Forget => self.kept = None,
                _ => self.other.push(order.clone()),
            }
        }
        orders
    }

    /// Time passes without anything else. Every moment for which the crate has asked comes.
    pub fn wait(&mut self, millis: u64) -> Vec<Do> {
        let end = self.now.steady + millis;
        let wall = self.now.wall + i64::try_from(millis).unwrap();
        let mut out = Vec::new();
        while let Some(at) = self.mail.wakes_at().filter(|at| *at <= end) {
            let at = at.max(self.now.steady);
            self.now.wall += i64::try_from(at - self.now.steady).unwrap();
            self.now.steady = at;
            out.extend(self.give(Event::Woke));
            assert!(
                self.mail.wakes_at().is_none_or(|next| next > at),
                "it would never sleep again"
            );
        }
        self.now = Now { steady: end, wall };
        out
    }

    /// What the computer says to this order now.
    pub fn say(&mut self, order: &Do) -> Value {
        let Do::Ask {
            computer,
            operation,
            body,
            ..
        } = order
        else {
            panic!("{order:?} isn't asked");
        };
        match operation.part {
            "plexus" => self.services.answer_source(computer, "gmail", body),
            "cerebellum" => self.services.answer_source(computer, "apple_mail", body),
            _ => self.services.answer(computer, body, self.now.wall),
        }
    }

    /// Takes the next order for this operation out of those without an answer.
    pub fn take(&mut self, operation: &str) -> Do {
        let at = self
            .asked
            .iter()
            .position(|order| name(order) == operation)
            .unwrap_or_else(|| panic!("nobody has asked for {operation}: {:?}", self.asked));
        self.asked.remove(at)
    }

    pub fn is_asked(&self, operation: &str) -> bool {
        self.asked.iter().any(|order| name(order) == operation)
    }

    pub fn reply(&mut self, order: &Do, answer: Result<Value, Lost>) -> Vec<Do> {
        let Do::Ask { number, .. } = order else {
            panic!("{order:?} isn't asked");
        };
        self.give(Event::Answer {
            number: *number,
            answer: answer.map(|value| value.to_string().into_bytes()),
        })
    }

    /// Answers the next order for this operation as its computer would.
    pub fn answer(&mut self, operation: &str) -> Vec<Do> {
        let order = self.take(operation);
        let value = self.say(&order);
        self.reply(&order, Ok(value))
    }

    /// The order arrives, and its answer gets lost.
    pub fn lose_answer(&mut self, operation: &str) -> Vec<Do> {
        let order = self.take(operation);
        self.say(&order);
        self.reply(&order, Err(Lost::MayHaveArrived))
    }

    pub fn answer_all(&mut self) {
        while !self.asked.is_empty() {
            let order = self.asked.remove(0);
            let value = self.say(&order);
            self.reply(&order, Ok(value));
        }
    }

    /// Each watch says that something is new.
    pub fn signal(&mut self) {
        for watch in self.watches.clone() {
            let Do::Watch { number, .. } = watch else {
                continue;
            };
            self.give(Event::Changed(Watched::New(number)));
        }
        self.answer_all();
    }

    pub fn set_answers(&mut self, key: &str, answers: bool) {
        for one in &mut self.computers {
            if one.key == key {
                one.answers = answers;
            }
        }
        if !answers {
            // The connection is gone, and nobody hears of these any more.
            self.asked
                .retain(|order| !matches!(order, Do::Ask { computer, .. } if computer == key));
        }
        self.meet();
    }

    pub fn page(&self) -> Page {
        let page = self.mail.page().expect("Mail is closed");
        let text = format!("{page:?} {:?}", self.mail);
        assert!(!text.contains('@'), "{text}");
        page
    }

    pub fn button(&self, press: Press) -> Button {
        self.find(press)
            .unwrap_or_else(|| panic!("no {press:?} here: {:#?}", self.reads()))
    }

    pub fn find(&self, press: Press) -> Option<Button> {
        self.page()
            .buttons()
            .into_iter()
            .find(|button| button.press == press)
            .cloned()
    }

    pub fn press(&mut self, press: Press) -> Vec<Do> {
        let button = self.button(press);
        assert!(button.works, "{press:?} doesn't work: {:#?}", self.reads());
        self.give(Event::Pressed(button.key))
    }

    pub fn press_key(&mut self, key: &ButtonKey) -> Vec<Do> {
        self.give(Event::Pressed(key.clone()))
    }

    pub fn pick_keys(&self) -> Vec<(String, AddressKey)> {
        let Page::Pick(page) = self.page() else {
            panic!("not the list to pick from: {:#?}", self.reads());
        };
        page.rows
            .iter()
            .map(|row| (row.mailbox.address.as_str().to_owned(), row.key.clone()))
            .collect()
    }

    /// Opens the list to pick from and picks an address.
    pub fn pick(&mut self, address: &str) {
        self.press(Press::AssignAddress);
        self.answer_all();
        let (_, key) = self
            .pick_keys()
            .into_iter()
            .find(|(one, _)| one == address)
            .unwrap();
        self.give(Event::Picked(key));
    }

    pub fn open(&mut self, address: &str) {
        let Page::List(page) = self.page() else {
            panic!("not the list: {:#?}", self.reads());
        };
        let key = page
            .rows
            .unwrap()
            .iter()
            .find(|row| row.assignment.mailbox.address == address)
            .unwrap()
            .open
            .key
            .clone();
        self.give(Event::Pressed(key));
    }

    /// The person scrolls to the end of whatever stands above the rule.
    pub fn see_end(&mut self) {
        if let Page::Rule(page) = self.page()
            && let Some(boxes) = page.boxes
        {
            self.give(Event::SawEnd(boxes));
        }
    }

    pub fn words(&self) -> words::PageWords {
        self.words_in(Language::English)
    }

    pub fn words_in(&self, language: Language) -> words::PageWords {
        let clock = words::Clock {
            now: self.now.wall,
            zone: &Utc,
        };
        words::page(language, &self.page(), &clock)
    }

    /// The page as a person reads it, line by line. A button stands in brackets, in parentheses if it doesn't work, and with a `✓` if the check of
    /// the person follows.
    pub fn reads(&self) -> Vec<String> {
        reads(&self.page(), &self.words(), self.now.wall)
    }

    pub fn assert_reads(&self, line: &str) {
        let all = self.reads();
        assert!(all.iter().any(|one| one == line), "no {line:?} in {all:#?}");
    }

    pub fn assert_silent(&self, part: &str) {
        let all = self.reads();
        assert!(!all.iter().any(|one| one.contains(part)), "{all:#?}");
    }

    /// Everything that was really committed.
    pub fn done(&self) -> usize {
        self.services.book.iter().filter(|one| one.is_done).count()
    }
}

/// A sentence as an English phone would write it.
pub fn say(sentence: &Sentence, now: i64) -> String {
    let moment = |at: i64| Utc.timestamp_millis_opt(at).unwrap();
    sentence
        .pieces
        .iter()
        .map(|piece| match piece {
            Piece::Time { at, form } => {
                let is_today = moment(*at).date_naive() == moment(now).date_naive();
                let form = match form {
                    TimeForm::Clock => "%H:%M",
                    _ if is_today => "%H:%M",
                    _ => "%-d %b, %H:%M",
                };
                moment(*at).format(form).to_string()
            }
            other => sentences::text(&Sentence {
                language: sentence.language,
                pieces: vec![other.clone()],
            }),
        })
        .collect()
}

pub fn reads(page: &Page, words: &words::PageWords, now: i64) -> Vec<String> {
    let text = |sentence: &Sentence| say(sentence, now);
    let button = |button: &Button, words: &Sentence| {
        let sign = if button.checks { " ✓" } else { "" };
        let waits = if button.waits { " …" } else { "" };
        let words = text(words);
        if button.works {
            format!("[{words}{sign}{waits}]")
        } else {
            format!("({words}{sign}{waits})")
        }
    };
    let maybe = |one: &Option<Button>, words: &Option<Sentence>| {
        assert_eq!(one.is_some(), words.is_some());
        one.as_ref().zip(words.as_ref()).map(|(a, b)| button(a, b))
    };
    let heading = |one: &approval_words::Heading| {
        std::iter::once(&one.title)
            .chain(&one.line)
            .map(|line| format!("! {}", text(line)))
            .collect::<Vec<_>>()
    };
    let line = |one: &words::Line| match one.tone {
        words::Tone::Quiet => text(&one.text),
        words::Tone::Warning => format!("! {}", text(&one.text)),
        words::Tone::Stopped => format!("!! {}", text(&one.text)),
    };
    let mut out = Vec::new();
    match (page, words) {
        (Page::List(page), words::PageWords::List(words)) => {
            out.push(text(&words.title));
            out.extend(words.told.iter().map(text));
            out.extend(words.limit.iter().map(|one| format!("! {}", text(one))));
            out.extend(words.reading.iter().map(text));
            out.extend(words.note.iter().map(text));
            out.extend(maybe(&page.check_again, &words.check_again));
            for (row, said) in page.rows.iter().flatten().zip(&words.rows) {
                let arrow = if row.open.works { " >" } else { "" };
                out.push(format!("- {}{arrow}", text(&said.address)));
                out.extend(said.lines.iter().map(|one| format!("  {}", line(one))));
                assert_eq!(row.actions.len(), said.actions.len());
                out.extend(
                    row.actions
                        .iter()
                        .zip(&said.actions)
                        .map(|(a, b)| format!("  {}", button(a, b))),
                );
            }
            out.extend(words.empty.iter().map(text));
            out.extend(words.full.iter().map(text));
            out.extend(maybe(&page.try_again, &words.try_again));
            out.push(button(&page.assign, &words.assign));
        }
        (Page::Pick(page), words::PageWords::Pick(words)) => {
            out.push(text(&words.title));
            let query = if page.query.is_empty() {
                text(&words.search)
            } else {
                page.query.as_str().to_owned()
            };
            out.push(format!("search: {query}"));
            for (row, said) in page.rows.iter().zip(&words.rows) {
                let arrow = if row.why_not.is_none() { " >" } else { "" };
                out.push(format!("- {}{arrow}", text(&said.address)));
                out.extend(said.line.iter().map(|one| format!("  {}", text(one))));
            }
            out.extend(words.no_match.iter().map(text));
            out.extend(words.below.iter().map(text));
            out.push(button(&page.connect, &words.connect));
            out.extend(words.add_there.iter().map(text));
        }
        (Page::Rule(page), words::PageWords::Rule(words)) => {
            out.push(text(&words.title));
            out.push(text(&words.address));
            out.extend(words.not_counted.iter().flat_map(heading));
            out.extend(words.status.iter().map(line));
            out.extend(
                page.actions
                    .iter()
                    .zip(&words.actions)
                    .map(|(a, b)| button(a, b)),
            );
            out.extend(
                words
                    .moves_from
                    .iter()
                    .map(|one| format!("| {}", text(one))),
            );
            if let Some((strong, also)) = &words.limit {
                out.push(format!("| *{}*", text(strong)));
                out.push(format!("| {}", text(also)));
            }
            out.push(format!(
                "{} [{}]",
                text(&words.receiving),
                text(&words.what_counts)
            ));
            if let (Some(from), Some(said)) = (&page.from, &words.from) {
                let all: Vec<_> = from
                    .addresses
                    .iter()
                    .map(|one| format!("({} x) ", one.as_str()))
                    .collect();
                let typed = if from.typed.is_empty() {
                    text(&words.add_address)
                } else {
                    from.typed.as_str().to_owned()
                };
                out.push(format!("{}: {}{typed}", text(&said.label), all.concat()));
                out.extend(said.issue.iter().map(|one| format!("  ! {}", text(one))));
            }
            if let (Some(subject), Some(said)) = (&page.subject, &words.subject) {
                out.push(format!("{}: {}", text(&said.label), subject.typed.as_str()));
                out.extend(said.issue.iter().map(|one| format!("  ! {}", text(one))));
            }
            if let Some(add) = &words.add_rule {
                let all: Vec<_> = words.missing.iter().map(text).collect();
                out.push(format!("[{}: {}]", text(add), all.join(" / ")));
            }
            out.push(text(&words.means));
            out.extend(words.below.iter().map(text));
            out.extend(words.note.iter().map(text));
            out.extend(maybe(&page.check_again, &words.check_again));
            out.extend(maybe(&page.main, &words.main));
            out.extend(
                words
                    .scroll
                    .iter()
                    .map(|one| format!("  until the end was seen: [{}]", text(one))),
            );
            out.extend(maybe(&page.unassign, &words.unassign));
        }
        (Page::Unassign(page), words::PageWords::Unassign(words)) => {
            out.push(text(&words.title));
            out.extend(words.texts.iter().map(text));
            out.extend(words.not_counted.iter().flat_map(heading));
            out.extend(words.note.iter().map(text));
            out.extend(maybe(&page.check_again, &words.check_again));
            out.extend(maybe(&page.unassign, &words.unassign));
            out.push(button(&page.cancel, &words.cancel));
        }
        _ => panic!("the words belong to another page"),
    }
    out
}

pub fn all_new() -> Value {
    json!({"all_new": true})
}
