//! Worlds in which everything happens at any moment: three computers go and come back in the middle of a review or a commit, answers get lost before
//! and after they arrived or come in another order, a second device changes the same addresses, the clock of the day jumps, the app restarts, and a
//! person presses whatever stands there or stood there before.
//!
//! The book of the pretend services says what was really committed. Everything that the crate promises is checked against that, and against
//! what the person has read at the moment of the press.
//!
//! `WORLDS=100000 cargo test --release -p mail-page random` lets it run for longer, and `FIRST=4711 WORLDS=1` repeats one.

use std::collections::{BTreeMap, BTreeSet};

use mail_page::{
    Computer, Device, Do, Event, Lost, Mail, Now, On, Page, Standing, Watched,
    facts::{Field, Status, WhyNot},
    page::{AddressKey, BoxesKey, ButtonKey, Note, Press, RulePage},
};
use serde_json::{Value, json};

use crate::{
    app::{self, BIRCH, OAK, STUDIO, TODAY, account, all_new, computer, fonso},
    services::{CEDAR, MIRA, Services},
};

struct Dice(u64);

impl Dice {
    fn new(world: u64) -> Self {
        Self(world.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % end
    }

    fn once_in(&mut self, times: u64) -> bool {
        self.below(times) == 0
    }

    fn of<T: Clone>(&mut self, all: &[T]) -> T {
        all[usize::try_from(self.below(all.len() as u64)).unwrap()].clone()
    }

    /// Mostly soon, sometimes after the crate has stopped waiting.
    fn delay(&mut self) -> u64 {
        match self.below(40) {
            0..=33 => self.below(900),
            34..=38 => self.below(20_000),
            _ => self.below(400_000),
        }
    }
}

const HOME: [&str; 3] = [BIRCH, OAK, STUDIO];

/// Something that is on its way.
enum Way {
    /// An order of this run of the app, before its computer has it. After a restart it can still arrive, and nobody waits for its answer.
    There(u64, Do),
    /// An answer, or the news that there won't be one.
    Back(u64, Result<Value, Lost>),
    Signal(Watched),
    /// The app hears which computers answer.
    Computers,
}

/// What the person had before them when they pressed the button that changes something.
#[derive(Clone, Debug, PartialEq)]
struct Meant {
    address: String,
    computer: String,
    revision: Option<String>,
    /// `None`: take it away.
    rule: Option<Value>,
    moves_from: Option<String>,
    limits: bool,
    wider: bool,
    checks: bool,
}

/// One commit that was ordered.
struct Sent {
    request_id: String,
    computer: String,
}

struct World {
    dice: Dice,
    world: u64,
    run: u64,
    now: Now,
    mail: Mail,
    services: Services,
    up: BTreeMap<&'static str, bool>,
    /// What the app has said last.
    told: Vec<Computer>,
    home: Option<&'static str>,
    ways: Vec<(u64, Way)>,
    watches: BTreeMap<u64, String>,
    kept: Option<String>,
    /// Every button that ever stood there, with what it meant.
    keys: Vec<(ButtonKey, Option<Meant>)>,
    picks: Vec<AddressKey>,
    boxes: Vec<BoxesKey>,
    /// A press that hasn't committed anything yet.
    press: Option<Meant>,
    commits: BTreeMap<String, Sent>,
    /// The commit of the last press, as long as nothing else was pressed.
    last: Option<String>,
    /// Who has given a current list of Mira's addresses since that computer came back, Mail was opened or the connection was.
    lists: BTreeSet<String>,
    own: BTreeSet<String>,
    /// The last question about each address, and the answer to exactly that one.
    looks: BTreeMap<String, (u64, String, Option<Value>)>,
    orders: BTreeMap<u64, Do>,
    /// Under a finger the list stays as it was. What a press does there is decided by what is true by then.
    touches: bool,
    /// The page that was looked at last.
    seen: Option<Page>,
    reached: BTreeSet<&'static str>,
}

fn rule_of(page: &RulePage) -> Value {
    let mut rule = json!({});
    if !page.rule.from.is_empty() {
        rule["from"] = page.rule.from.iter().map(|one| one.as_str()).collect();
    }
    if let Some(subject) = &page.rule.subject {
        rule["subject_contains"] = json!(subject.as_str());
    }
    if rule == json!({}) { all_new() } else { rule }
}

/// What the button that changes something means on this page.
fn meant(page: &Page, press: Press) -> Option<Meant> {
    match (page, press) {
        (Page::Rule(page), Press::Assign | Press::LimitAndAssign | Press::Move | Press::Save) => {
            Some(Meant {
                address: page.mailbox.address.as_str().to_owned(),
                computer: page.mailbox.computer.id.clone(),
                revision: page.key.as_ref().map(|key| key.revision.clone()),
                rule: Some(rule_of(page)),
                moves_from: page.moves_from.as_ref().map(|one| one.id.clone()),
                limits: page.limit.is_some(),
                wider: page.is_wider,
                checks: page.main.as_ref().unwrap().checks,
            })
        }
        (Page::Unassign(page), Press::Unassign) => Some(Meant {
            address: page.mailbox.address.as_str().to_owned(),
            computer: page.mailbox.computer.id.clone(),
            revision: None,
            rule: None,
            moves_from: None,
            limits: false,
            wider: false,
            checks: page.unassign.as_ref().unwrap().checks,
        }),
        _ => None,
    }
}

impl World {
    fn new(world: u64) -> Self {
        let mut dice = Dice::new(world);
        let mut services = Services {
            accounts: vec![
                account(BIRCH, "gmail", "billing@example.com"),
                account(BIRCH, "apple_mail", "repairs@example.com"),
                account(OAK, "apple_mail", "garden@example.net"),
                account(STUDIO, "gmail", "studio@example.com"),
                account(STUDIO, "gmail", "billing@example.com"),
            ],
            ..Default::default()
        };
        if dice.once_in(3) {
            let one = services.accounts[0].clone();
            let owner = dice.of(&[MIRA, CEDAR]);
            services.assign(owner, &one, json!({"from": ["ada@example.org"]}));
        }
        let mut all = Self {
            mail: fresh(),
            world,
            run: 0,
            now: Now {
                steady: 5_000,
                wall: TODAY,
            },
            services,
            up: HOME.iter().map(|key| (*key, !dice.once_in(5))).collect(),
            told: Vec::new(),
            home: None,
            ways: Vec::new(),
            watches: BTreeMap::new(),
            kept: None,
            keys: Vec::new(),
            picks: Vec::new(),
            boxes: Vec::new(),
            press: None,
            commits: BTreeMap::new(),
            last: None,
            lists: BTreeSet::new(),
            own: BTreeSet::new(),
            looks: BTreeMap::new(),
            orders: BTreeMap::new(),
            touches: false,
            seen: None,
            reached: BTreeSet::new(),
            dice,
        };
        all.start();
        all
    }

    /// The app starts, with what it has kept.
    fn start(&mut self) {
        self.mail = fresh();
        self.run += 1;
        self.ways.retain(|(_, way)| matches!(way, Way::There(..)));
        self.watches.clear();
        self.keys.clear();
        self.picks.clear();
        self.press = None;
        self.last = None;
        self.lists.clear();
        self.looks.clear();
        self.orders.clear();
        let kept = self.kept.clone();
        self.give(Event::Kept(kept));
        self.give(Event::Named {
            agents: vec![fonso(MIRA, "Mira"), fonso(CEDAR, "Cedar")],
        });
        self.home = Some(self.dice.of(&HOME));
        self.give(Event::Home(self.home.map(Into::into)));
        self.tell();
        self.give(Event::Opened);
    }

    fn tell(&mut self) {
        let before = std::mem::take(&mut self.told);
        self.told = HOME
            .iter()
            .map(|key| {
                let name = match *key {
                    BIRCH => "Birch",
                    OAK => "Oak",
                    _ => "studio",
                };
                computer(key, name, self.up[key])
            })
            .collect();
        for one in &self.told {
            let answered = before.iter().any(|old| old.key == one.key && old.answers);
            if !answered || !one.answers {
                self.lists.remove(&one.key);
                self.looks
                    .retain(|_, (_, computer, _)| *computer != one.key);
            }
        }
        self.give(Event::Computers(self.told.clone()));
    }

    fn answers(&self, key: &str) -> bool {
        self.told.iter().any(|one| one.key == key && one.answers)
    }

    fn check(&self, holds: bool, what: &str) {
        assert!(holds, "world {}: {what}", self.world);
    }

    fn later(&mut self, way: Way) {
        let at = self.now.steady + self.dice.delay();
        self.ways.push((at, way));
    }

    fn give(&mut self, event: Event) -> Vec<Do> {
        if matches!(event, Event::Opened | Event::Online) {
            self.lists.clear();
            self.looks.clear();
        }
        let text = format!("{event:?}");
        self.check(!text.contains('@'), "a private text in an event");
        let orders = self.mail.handle(self.now, event);
        for order in &orders {
            self.order(order);
        }
        self.look();
        orders
    }

    fn order(&mut self, order: &Do) {
        let text = format!("{order:?}");
        self.check(!text.contains('@'), "a private text in an order");
        match order {
            Do::Ask {
                number,
                computer,
                operation,
                body,
                checks,
            } => {
                self.check(self.answers(computer), "it asked one that doesn't answer");
                let body: Value = serde_json::from_str(body).unwrap();
                let params = &body["params"];
                match operation.name {
                    "mail.commit" => self.commits(computer, params, *checks),
                    "mail.result" => {
                        let id = params["request_id"].as_str().unwrap();
                        self.check(
                            self.commits[id].computer == *computer,
                            "the result was asked somewhere else",
                        );
                        self.reached.insert("asked for a result");
                    }
                    "mail.prepare" => {
                        if let Some(on) = params["change"]["computer_id"].as_str() {
                            self.check(
                                Some(on) == self.home,
                                "an address on another computer than the Fonso's",
                            );
                        }
                    }
                    "mail.source_state" => {
                        let id = params["assignment_id"].as_str().unwrap().to_owned();
                        let before =
                            self.looks
                                .remove(&id)
                                .and_then(|(_, _, said)| said)
                                .filter(|said| {
                                    said["result"]["revision"] == params["revision"]
                                        || said["error"].is_object()
                                });
                        self.looks.insert(id, (*number, computer.clone(), before));
                    }
                    _ => {}
                }
                self.check(
                    operation.name == "mail.commit" || !checks,
                    "a check for something else",
                );
                self.orders.insert(*number, order.clone());
                if self.dice.once_in(25) {
                    let number = *number;
                    self.later(Way::Back(number, Err(Lost::NotSent)));
                } else {
                    self.later(Way::There(self.run, order.clone()));
                }
            }
            Do::Watch {
                number, computer, ..
            } => {
                self.check(self.answers(computer), "it watches one that doesn't answer");
                self.watches.insert(*number, computer.clone());
                let number = *number;
                self.later(Way::Signal(Watched::New(number)));
            }
            Do::Unwatch { number } => {
                self.watches.remove(number);
            }
            Do::Keep(text) => {
                for account in &self.services.accounts {
                    self.check(
                        self.own.contains(&account.address) || !text.contains(&account.address),
                        "it keeps an address that the Fonso doesn't have",
                    );
                }
                self.kept = Some(text.clone());
            }
            Do::Forget => self.check(false, "it can't read what it has written"),
            _ => {}
        }
    }

    /// The rules about a commit: one for a press, and nothing in it that the person hasn't read.
    fn commits(&mut self, computer: &str, params: &Value, checks: bool) {
        let review = &self.services.reviews[params["review_id"].as_str().unwrap()];
        let Some(meant) = self.press.take() else {
            panic!("world {}: a commit without a press", self.world)
        };
        let change = &review.change;
        self.check(review.computer == computer, "a review of another computer");
        self.check(review.agent == MIRA, "another Fonso");
        self.check(review.address == meant.address, "another address");
        self.check(
            review.needs_presence == checks,
            "the check is announced wrongly",
        );
        self.check(
            !checks || meant.checks,
            "the button had no sign of the check",
        );
        self.check(
            !review.limits || meant.limits,
            "nobody said that access ends",
        );
        self.check(
            !review.is_wider || meant.wider,
            "nobody said that it gets wider",
        );
        self.check(
            change["expected_owner"].as_str() == meant.moves_from.as_deref(),
            "nobody said who loses the address",
        );
        match &meant.rule {
            Some(rule) => self.check(change["rule"] == *rule, "another rule"),
            None => self.check(change["kind"] == "unassign", "not what was asked"),
        }
        if let Some(revision) = &meant.revision {
            self.check(
                change["expected_revision"] == revision.as_str(),
                "another state of the assignment",
            );
        }
        if change["kind"] == "move" {
            self.reached.insert("moved an address");
        }
        if change["kind"] == "unassign" {
            self.check(!checks, "a check before taking access away");
            self.reached.insert("took an address away");
        }
        let id = params["request_id"].as_str().unwrap().to_owned();
        self.last = Some(id.clone());
        let before = self.commits.insert(
            id.clone(),
            Sent {
                request_id: id,
                computer: computer.to_owned(),
            },
        );
        self.check(before.is_none(), "the same commit twice");
        self.reached.insert("committed");
    }

    /// What has to be true of every page at every moment.
    fn look(&mut self) {
        let Some(page) = self.mail.page() else { return };
        let text = format!("{page:?}{:?}", self.mail);
        self.check(!text.contains('@'), "a private text in a page");
        if self.seen.as_ref() != Some(&page) {
            let clock = mail_page::words::Clock {
                now: self.now.wall,
                zone: &chrono::Utc,
            };
            let words = mail_page::words::page(sentences::Language::English, &page, &clock);
            app::reads(&page, &words, self.now.wall);
            self.seen = Some(page.clone());
        }
        let has_list = self
            .mail
            .asks()
            .is_some_and(|key| self.lists.contains(key) && self.answers(key));
        for button in page.buttons() {
            let always = matches!(
                button.press,
                Press::Cancel
                    | Press::WhatCounts
                    | Press::CheckAgain
                    | Press::TryAgain
                    | Press::ConnectAccount
            );
            self.check(
                always || !button.works || has_list,
                "a button works from old facts",
            );
            self.check(!button.works || !button.waits, "a button waits and works");
            // The last ones are the likeliest to be the same.
            if !self.keys.iter().rev().any(|(key, _)| *key == button.key) {
                self.keys
                    .push((button.key.clone(), meant(&page, button.press)));
            }
        }
        match &page {
            Page::List(list) => self.look_at_list(list),
            Page::Pick(pick) => {
                for row in &pick.rows {
                    self.check(
                        self.touches
                            || row.why_not.is_some()
                            || Some(row.mailbox.computer.id.as_str()) == self.home,
                        "an address on another computer can be taken",
                    );
                    self.check(
                        pick.is_home_unknown == self.home.is_none(),
                        "the Fonso's computer",
                    );
                    if matches!(row.why_not, Some(WhyNot::UseHome(_))) {
                        self.reached.insert("the same account is at home");
                    }
                    self.picks.push(row.key.clone());
                }
            }
            Page::Rule(rule) => {
                self.touches = false;
                self.boxes.extend(rule.boxes);
                if rule.boxes.is_some() {
                    self.check(
                        !rule.main.as_ref().is_some_and(|main| main.works),
                        "a box wasn't seen",
                    );
                }
                if matches!(rule.note, Some(Note::Conflict(_))) {
                    self.reached.insert("somebody else has changed it");
                }
                self.says(rule.note.as_ref());
            }
            Page::Unassign(sheet) => self.says(sheet.note.as_ref()),
        }
    }

    /// "It wasn't done" has to be true.
    fn says(&mut self, note: Option<&Note>) {
        match note {
            Some(Note::Refused(_)) => {
                let is_done = self.last.as_ref().is_some_and(|last| {
                    self.services
                        .book
                        .iter()
                        .any(|one| one.request_id == *last && one.is_done)
                });
                self.check(!is_done, "it was done, and the page says that it wasn't");
            }
            Some(Note::ResultUnknown) => {
                self.reached.insert("nobody knows what became of it");
            }
            _ => {}
        }
    }

    fn look_at_list(&mut self, list: &mail_page::page::ListPage) {
        self.touches = false;
        self.says(list.note.as_ref());
        for row in list.rows.iter().flatten() {
            let assignment = &row.assignment;
            let computer = &assignment.mailbox.computer.id;
            let said = self
                .looks
                .get(&assignment.key.assignment_id)
                .and_then(|(_, _, said)| said.as_ref())
                .map(|said| &said["result"]);
            if let Some(said) = said
                && said["revision"] == assignment.key.revision.as_str()
            {
                let code = said["state"]["code"].as_str().unwrap();
                let has_gap = said["gap"].is_object();
                match &assignment.state {
                    Some(Status::Ok) => {
                        self.check(code == "ok" && !has_gap, "a problem is hidden");
                    }
                    Some(Status::Missed(gap)) => {
                        self.check(
                            code == "ok" && said["gap"]["gap_id"] == gap.id.as_str(),
                            "another warning",
                        );
                        self.reached.insert("mail may have been missed");
                    }
                    _ => self.check(
                        code != "ok"
                            || !self.answers(computer)
                            || assignment.state == Some(Status::Unknown)
                            || assignment.state.is_none(),
                        "a problem that isn't there",
                    ),
                }
            } else {
                self.check(
                    !matches!(assignment.state, Some(Status::Ok)),
                    "nobody said that it's fine",
                );
            }
            self.check(
                assignment.last_checked.is_none() || self.answers(computer),
                "a time from a computer that doesn't answer",
            );
        }
    }

    fn arrive(&mut self, way: Way) {
        match way {
            Way::There(run, order) => {
                let Do::Ask {
                    number,
                    computer,
                    operation,
                    body,
                    ..
                } = &order
                else {
                    return;
                };
                let key = HOME.iter().find(|key| *key == computer).unwrap();
                let is_commit = operation.name == "mail.commit";
                let is_awaited = run == self.run;
                if !self.up[key] || self.dice.once_in(if is_commit { 6 } else { 20 }) {
                    if is_commit {
                        self.reached.insert("a commit was lost on its way");
                    }
                    if is_awaited {
                        self.later(Way::Back(*number, Err(Lost::MayHaveArrived)));
                    }
                    return;
                }
                let said = match operation.part {
                    "plexus" => self.services.answer_source(computer, "gmail", body),
                    "cerebellum" => self.services.answer_source(computer, "apple_mail", body),
                    _ => self.services.answer(computer, body, self.now.wall),
                };
                if operation.name == "mail.commit" && said["result"]["status"] == "done" {
                    self.signal();
                }
                if !is_awaited {
                    return;
                }
                if self.dice.once_in(if is_commit { 4 } else { 12 }) {
                    if is_commit && said["result"]["status"] == "done" {
                        self.reached.insert("a commit was done and its answer lost");
                    }
                    // An app can also forget to say anything.
                    if !self.dice.once_in(4) {
                        self.later(Way::Back(*number, Err(Lost::MayHaveArrived)));
                    }
                    return;
                }
                self.later(Way::Back(*number, Ok(said)));
            }
            Way::Back(number, answer) => {
                let Some(Do::Ask {
                    computer,
                    operation,
                    ..
                }) = self.orders.remove(&number)
                else {
                    return;
                };
                if let Ok(said) = &answer
                    && self.answers(&computer)
                {
                    if said["result"]["agent_id"] == MIRA
                        && operation.name == "mail.assignments_read"
                    {
                        if said["result"]["sync_state"] == "current" {
                            self.lists.insert(computer.clone());
                        }
                        self.own = said["result"]["assignments"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|one| one["address"].as_str().unwrap().to_owned())
                            .collect();
                    }
                    for (asked, _, held) in self.looks.values_mut() {
                        if *asked == number {
                            *held = Some(said.clone());
                        }
                    }
                }
                let answer = answer.map(|said| said.to_string().into_bytes());
                self.give(Event::Answer { number, answer });
            }
            Way::Signal(watched) => {
                let (Watched::New(number) | Watched::Ended(number)) = watched;
                if self.watches.contains_key(&number) {
                    if matches!(watched, Watched::Ended(_)) {
                        self.watches.remove(&number);
                    }
                    self.give(Event::Changed(watched));
                }
            }
            Way::Computers => self.tell(),
        }
    }

    /// Everybody who watches hears of a change, or nearly everybody.
    fn signal(&mut self) {
        for number in self.watches.keys().copied().collect::<Vec<_>>() {
            if !self.dice.once_in(10) {
                self.later(Way::Signal(Watched::New(number)));
            }
        }
    }

    fn press(&mut self, key: ButtonKey) {
        let page = self.mail.page();
        let button = page.as_ref().and_then(|page| {
            page.buttons()
                .into_iter()
                .find(|button| button.key == key)
                .cloned()
        });
        let works = button
            .as_ref()
            .is_some_and(|button| button.works && !button.waits);
        if let (true, Some(page), Some(button)) = (works, &page, &button) {
            let now = meant(page, button.press);
            let then = self
                .keys
                .iter()
                .find(|(one, _)| *one == key)
                .and_then(|(_, then)| then.clone());
            self.check(now == then, "the button means something else by now");
            match button.press {
                Press::CheckAgain | Press::TryAgain | Press::WhatCounts => {}
                _ => self.last = None,
            }
            if now.is_some() {
                if self.press.is_some() && self.press == now {
                    self.reached.insert("a second press");
                }
                self.press = now;
            }
            if button.press == Press::Checked {
                self.reached.insert("acknowledged a warning");
            }
            if button.press == Press::CheckAgain {
                self.reached.insert("asked again");
            }
        }
        let orders = self.give(Event::Pressed(key));
        if !works {
            self.check(orders.is_empty(), "a button that isn't there did something");
            self.check(
                self.mail.page() == page,
                "a button that isn't there changed the page",
            );
            self.reached.insert("a press that came too late");
        }
    }

    fn person(&mut self) {
        let Some(page) = self.mail.page() else {
            self.give(Event::Opened);
            return;
        };
        if self.dice.once_in(6) && !self.keys.is_empty() {
            let (key, _) = self.dice.of(&self.keys);
            self.press(key);
            return;
        }
        if self.dice.once_in(40) {
            self.press = None;
            self.give(Event::Closed);
            return;
        }
        match &page {
            Page::Pick(pick) => {
                if self.dice.once_in(6) {
                    let touches = self.dice.once_in(2);
                    self.touches = touches;
                    self.give(Event::Touching(touches));
                } else if self.dice.once_in(8) {
                    let query = self.dice.of(&["", "bill", "nobody"]);
                    self.give(Event::Searched(query.into()));
                } else if !pick.rows.is_empty() {
                    let key = if self.dice.once_in(6) {
                        self.dice.of(&self.picks)
                    } else {
                        let free: Vec<_> = pick
                            .rows
                            .iter()
                            .filter(|row| row.why_not.is_none())
                            .collect();
                        if free.is_empty() || self.dice.once_in(4) {
                            self.dice.of(&pick.rows).key
                        } else {
                            self.dice.of(&free).key.clone()
                        }
                    };
                    self.last = None;
                    self.give(Event::Picked(key));
                    if let Some(Page::Rule(page)) = self.mail.page() {
                        self.check(
                            Some(page.mailbox.computer.id.as_str()) == self.home,
                            "an address on another computer was taken",
                        );
                    }
                }
            }
            Page::Rule(rule) if self.dice.once_in(2) => {
                if let Some(boxes) = rule.boxes
                    && !self.dice.once_in(4)
                {
                    self.give(Event::SawEnd(boxes));
                    return;
                }
                if !self.boxes.is_empty() && self.dice.once_in(10) {
                    let old = self.dice.of(&self.boxes);
                    self.give(Event::SawEnd(old));
                }
                // An edit ends the press that waits for its review, and there can't be a commit for it any more.
                let before = rule_of(rule);
                self.type_something();
                if let Some(Page::Rule(after)) = self.mail.page()
                    && rule_of(&after) != before
                {
                    self.press = None;
                }
                return;
            }
            _ => {}
        }
        if self.dice.once_in(12) {
            let is_sent = self.last.is_some();
            if !is_sent {
                self.press = None;
            }
            self.give(Event::Back);
            return;
        }
        // Somebody who has come this far mostly wants to do it.
        let changes = page
            .buttons()
            .into_iter()
            .find(|button| {
                button.works
                    && (button.press == Press::CheckAgain || meant(&page, button.press).is_some())
            })
            .map(|button| button.key.clone());
        if let Some(key) = changes
            && self.dice.once_in(2)
        {
            self.press(key);
            return;
        }
        let working: Vec<ButtonKey> = page
            .buttons()
            .into_iter()
            .filter(|button| button.works)
            .map(|button| button.key.clone())
            .collect();
        if !working.is_empty() {
            let key = self.dice.of(&working);
            self.press(key);
        }
    }

    fn type_something(&mut self) {
        let event = match self.dice.below(7) {
            0 => Event::AddRule(Field::From),
            1 => Event::AddRule(Field::Subject),
            2 => Event::RemoveRule(self.dice.of(&[Field::From, Field::Subject])),
            3 => Event::TypedFrom(
                self.dice
                    .of(&["ada@example.org,", "bo@example.net", "nobody", ""])
                    .into(),
            ),
            4 => Event::EndedFrom,
            5 => Event::RemoveFrom("ada@example.org".into()),
            _ => Event::TypedSubject(self.dice.of(&["Invoice", "Inv", ""]).into()),
        };
        self.give(event);
    }

    /// Another device of the person, or the world of mail.
    fn somebody_else(&mut self) {
        let at = self.dice.below(self.services.accounts.len() as u64);
        let account = self.services.accounts[usize::try_from(at).unwrap()].clone();
        let held = self
            .services
            .assigned
            .iter()
            .position(|one| one.address == account.address);
        match (self.dice.below(8), held) {
            (0 | 1, _) => {
                let owner = self.dice.of(&[MIRA, CEDAR, CEDAR]);
                self.services.assign(owner, &account, all_new());
            }
            (2, Some(at)) => {
                self.services.assigned.remove(at);
            }
            (3, Some(at)) => {
                let held = &mut self.services.assigned[at];
                held.revision += 1;
                held.gap = None;
                held.rule = json!({"subject_contains": "Invoice"});
            }
            (4 | 5, Some(at)) => {
                let number = self.dice.below(1_000);
                self.services.assigned[at].gap = Some(format!("gap-{number}"));
            }
            (6, Some(at)) => {
                let code = self.dice.of(&[
                    "ok",
                    "ok",
                    "a_new_code",
                    "mail_closed",
                    "starting",
                    "too_old",
                ]);
                self.services.assigned[at].state = json!({ "code": code });
            }
            (7, _) => {
                let key = self.dice.of(&HOME).to_owned();
                if !self.services.apart.remove(&key) {
                    self.services.apart.insert(key);
                }
            }
            _ => return,
        }
        self.signal();
    }

    fn step(&mut self) {
        // Time goes on to whatever comes next.
        let next = self
            .ways
            .iter()
            .map(|(at, _)| *at)
            .chain(self.mail.wakes_at())
            .min()
            .unwrap_or(self.now.steady);
        let gone = if next > self.now.steady && self.dice.once_in(2) {
            next - self.now.steady
        } else {
            self.dice.below(400)
        };
        self.now.steady += gone;
        self.now.wall += i64::try_from(gone).unwrap();
        if self.mail.wakes_at().is_some_and(|at| at <= self.now.steady) {
            self.give(Event::Woke);
            let now = self.now.steady;
            self.check(
                self.mail.wakes_at().is_none_or(|at| at > now),
                "it never sleeps",
            );
        }
        while let Some(at) = self.ways.iter().position(|(at, _)| *at <= self.now.steady) {
            let (_, way) = self.ways.swap_remove(at);
            self.arrive(way);
        }
        match self.dice.below(100) {
            0..=54 => self.person(),
            55..=61 => self.somebody_else(),
            62..=65 => {
                let key = self.dice.of(&HOME);
                let is_up = !self.up[key];
                self.up.insert(key, is_up);
                if !is_up {
                    let on_its_way = |name: &str| {
                        self.orders.values().any(|order| {
                            app::name(order) == name
                                && matches!(order, Do::Ask { computer, .. } if computer == key)
                        })
                    };
                    let (commits, prepares) =
                        (on_its_way("mail.commit"), on_its_way("mail.prepare"));
                    if commits {
                        self.reached.insert("a computer goes during a commit");
                    }
                    if prepares {
                        self.reached.insert("a computer goes during a review");
                    }
                }
                self.later(Way::Computers);
            }
            66 => {
                let jump = self.dice.of(&[-90_000_000, -400_000, 400_000, 90_000_000]);
                self.now.wall += jump;
            }
            67 => {
                self.home = if self.dice.once_in(4) {
                    None
                } else {
                    Some(self.dice.of(&HOME))
                };
                self.give(Event::Home(self.home.map(Into::into)));
            }
            68 => {
                self.give(Event::Online);
            }
            69 => {
                let standing = self.dice.of(&[
                    Standing::Counts,
                    Standing::Counts,
                    Standing::Waits,
                    Standing::NotListed,
                ]);
                if let Some(computer) = self.mail.asks().map(str::to_owned) {
                    self.give(Event::Standing { computer, standing });
                }
            }
            70 if self.dice.once_in(4) => self.start(),
            71 => {
                if let Some(number) = self.watches.keys().next().copied() {
                    self.later(Way::Signal(Watched::Ended(number)));
                }
            }
            _ => {}
        }
    }

    /// In the end everything works again. Then the page shows what is true, and the person can go on.
    fn end(&mut self) {
        self.services.apart.clear();
        for key in HOME {
            self.up.insert(key, true);
        }
        self.home = Some(BIRCH);
        self.give(Event::Home(Some(BIRCH.into())));
        self.tell();
        self.give(Event::Closed);
        self.give(Event::Opened);
        for _ in 0..400 {
            let Some(next) = self
                .ways
                .iter()
                .map(|(at, _)| *at)
                .chain(self.mail.wakes_at())
                .min()
            else {
                break;
            };
            let gone = next.saturating_sub(self.now.steady);
            self.now.steady += gone;
            self.now.wall += i64::try_from(gone).unwrap();
            self.give(Event::Woke);
            while let Some(at) = self.ways.iter().position(|(at, _)| *at <= self.now.steady) {
                let (_, way) = self.ways.swap_remove(at);
                self.arrive(way);
            }
            if self.ways.is_empty() && self.mail.wakes_at().is_none() {
                break;
            }
        }
        // Whatever nobody has answered until now never gets an answer.
        self.orders.clear();
        self.ways.clear();
        // A change whose end nobody could say doesn't block it for ever.
        self.give(Event::Closed);
        self.give(Event::Opened);
        for _ in 0..200 {
            let orders = std::mem::take(&mut self.orders);
            self.ways.clear();
            if orders.is_empty() {
                break;
            }
            for (number, order) in orders {
                let Do::Ask {
                    computer,
                    operation,
                    body,
                    ..
                } = &order
                else {
                    continue;
                };
                let said = match operation.part {
                    "plexus" => self.services.answer_source(computer, "gmail", body),
                    "cerebellum" => self.services.answer_source(computer, "apple_mail", body),
                    _ => self.services.answer(computer, body, self.now.wall),
                };
                self.orders.insert(number, order.clone());
                self.arrive(Way::Back(number, Ok(said)));
            }
        }
        let Some(Page::List(list)) = self.mail.page() else {
            panic!("world {}: Mail opens with its list", self.world)
        };
        let shown: BTreeSet<_> = list
            .rows
            .iter()
            .flatten()
            .map(|row| {
                (
                    row.assignment.key.assignment_id.clone(),
                    row.assignment.key.revision.clone(),
                )
            })
            .collect();
        let real: BTreeSet<_> = self
            .services
            .assigned
            .iter()
            .filter(|one| one.agent == MIRA)
            .map(|one| (one.id.clone(), one.revision.to_string()))
            .collect();
        self.check(shown == real, "the list isn't what is true");
        self.check(list.assign.works, "nothing can be assigned any more");
        // The book has no commit that wasn't ordered, and none twice.
        let mut ids = BTreeSet::new();
        for one in &self.services.book {
            self.check(ids.insert(one.request_id.clone()), "a commit came twice");
            self.check(
                self.commits
                    .get(&one.request_id)
                    .is_some_and(|sent| sent.request_id == one.request_id),
                "a commit that nobody has ordered",
            );
        }
    }
}

fn fresh() -> Mail {
    Mail::new(
        fonso(MIRA, "Mira"),
        On {
            device: Device::IPhone,
        },
    )
}

#[test]
fn whatever_happens_nothing_is_committed_twice_or_unread() {
    let number = |name: &str, or: u64| {
        std::env::var(name)
            .ok()
            .map_or(or, |text| text.parse().unwrap())
    };
    let (first, worlds) = (number("FIRST", 0), number("WORLDS", 400));
    let mut reached: BTreeMap<&str, u64> = BTreeMap::new();
    for world in first..first + worlds {
        let mut all = World::new(world);
        for _ in 0..350 {
            all.step();
        }
        all.end();
        for what in all.reached {
            *reached.entry(what).or_default() += 1;
        }
    }
    if worlds < 400 {
        return;
    }
    // Worlds in which nothing of this ever happens would prove nothing.
    for what in [
        "committed",
        "moved an address",
        "took an address away",
        "a second press",
        "a commit was lost on its way",
        "a commit was done and its answer lost",
        "asked for a result",
        "nobody knows what became of it",
        "asked again",
        "a computer goes during a commit",
        "a computer goes during a review",
        "somebody else has changed it",
        "mail may have been missed",
        "acknowledged a warning",
        "a press that came too late",
        "the same account is at home",
    ] {
        let times = reached.get(what).copied().unwrap_or_default();
        // This needs a computer that doesn't know it and still answers, which is rare.
        let least = if what == "asked again" { 1 } else { 5 };
        assert!(times >= least, "{what}: only in {times} of {worlds} worlds");
    }
}
