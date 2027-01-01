//! Worlds in which everything happens at any moment: a pretend app, a pretend new computer and a pretend service answer late, twice, never or in
//! another order, the app restarts, and a person presses whatever stands there or stood there before.
//!
//! What they promise about taking back: after a press on “Remove” only the service's word, the person who stops the check while they look at the
//! page, or the end of the day ends it. And nothing is taken in after the service has said that it was taken back.
//!
//! `WORLDS=1000000 cargo test --release -p add-computer-page random` lets it run for longer.

use std::collections::{BTreeMap, BTreeSet};

use add_computer_page::{
    Adding, Approved, Asked, ButtonKey, Checked, Computer, Decision, Device, Do, Event, Exchanged,
    Failure, Field, Found, Kept, Link, Member, Network, Page, Phase, Prepared, Press, Receipt,
    Refusal, RowKey, Says, Sent, Standing, TakenBack, Text, Title, tries,
};

use crate::app::{COMPUTER, PHONE, SCANNED, computer, frankfurt};

pub struct Dice {
    seed: u64,
    /// Nothing goes wrong, and everything is answered at once.
    is_lucky: bool,
}

impl Dice {
    pub fn new(world: u64) -> Self {
        Self {
            seed: world.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            is_lucky: false,
        }
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) % end
    }

    pub fn once_in(&mut self, times: u64) -> bool {
        self.below(times) == 0 && !(self.is_lucky && times >= 5)
    }

    pub fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[usize::try_from(self.below(all.len() as u64)).unwrap()]
    }

    /// Mostly soon, sometimes after everybody has stopped waiting.
    pub fn delay(&mut self) -> u64 {
        if self.is_lucky {
            return 0;
        }
        match self.below(60) {
            0..=51 => self.below(1_500),
            52..=58 => self.below(90_000),
            _ => self.below(1_500_000),
        }
    }
}

const MINUTES: u64 = 60_000;
const DAY: u64 = 24 * 60 * MINUTES;
/// The moment of the day at which each world begins.
const TODAY: i64 = 1_800_000_000_000;

/// What the service and the new computer really know about one request.
#[derive(Default)]
struct Truth {
    born: u64,
    says_same: bool,
    in_account: bool,
    /// The new computer has stored the decision.
    receipt: Option<Decision>,
    approved: bool,
    /// What the program on a computer has stored as the final result of approval.
    approval_ended: Option<Refusal>,
    works_at: u64,
    cancelled: bool,
    cancelled_at: Option<u64>,
    joined: bool,
    declined: bool,
    statement: bool,
}

/// What this device's person was shown and has said about one request.
#[derive(Default)]
struct Told {
    /// The service's words that the app has handed in.
    heard_same: bool,
    heard_other: bool,
    /// The decision that has left.
    decision: Option<Decision>,
    receipt_at: Option<u64>,
    stored_at: Option<u64>,
    gave_up: bool,
    heard_end: bool,
    taken_in: bool,
    /// The device couldn't store the end, so a restart knows nothing of it.
    is_end_lost: bool,
    /// The check has passed, and the crate has heard it.
    is_sealed: bool,
    /// The person wants to take it back, and nothing has ended that yet. The moment is the end of the day.
    removes_until: Option<u64>,
    /// Since then something may have arrived whose answer nobody has heard.
    may_be_removed: bool,
    heard_taken_back: bool,
    heard_joined: bool,
    /// When the service was asked the last time how it stands.
    looked_at: u64,
}

/// One run of the app with one adding.
struct Run {
    adding: Adding,
    began: u64,
    answers: Vec<(u64, Event)>,
    /// Every button that this run has shown.
    keys: Vec<ButtonKey>,
    request: Option<String>,
    exchange: Option<u64>,
    /// The question and everything after it, for the places of the rows.
    rows: Vec<RowKey>,
    asked_before: bool,
    /// What the check stands for that is open.
    check: Option<(u64, Decision)>,
    passed: Option<Decision>,
    /// The number of the receipt that is awaited.
    receipt: Option<u64>,
    /// It began at the question.
    is_begun: bool,
    /// The page was closed, and nobody has pressed “Remove” on it since.
    is_closed: bool,
    /// The order to take it back whose answer is awaited.
    take_back: Option<u64>,
    /// The signed statements that are on their way, and since when.
    statements: Option<(u64, u64)>,
    /// The buttons of the run that it replaced.
    strange: Vec<ButtonKey>,
}

impl Run {
    fn new(adding: Adding, began: u64, request: Option<String>) -> Self {
        Self {
            adding,
            began,
            answers: Vec::new(),
            keys: Vec::new(),
            request,
            exchange: None,
            rows: Vec::new(),
            asked_before: false,
            check: None,
            passed: None,
            receipt: None,
            is_begun: false,
            is_closed: false,
            take_back: None,
            statements: None,
            strange: Vec::new(),
        }
    }

    /// The request whose question stands here and can be answered.
    fn question(&self) -> Option<String> {
        let page = self.adding.page();
        let stands = matches!(page.title, Title::Add | Title::Connect)
            && page.second.is_some_and(|button| button.works);
        self.request.clone().filter(|_| stands)
    }
}

/// Something on its way to the service.
enum Way {
    Approve(String),
    Statement(String),
    Decision(Decision),
    Decline(String),
    TakeBack(String),
}

struct World {
    dice: Dice,
    world: u64,
    now: u64,
    on: add_computer_page::On,
    runs: Vec<Run>,
    stored: BTreeMap<String, String>,
    truth: BTreeMap<String, Truth>,
    told: BTreeMap<String, Told>,
    ways: Vec<(u64, Way)>,
    paired: Vec<Computer>,
    /// The person often types a wrong code, or that of the computer before them.
    is_clumsy: bool,
    /// What the app stores for the pauses.
    begun: Vec<i64>,
    /// When an exchange really ran with a code that didn't match.
    wrong: Vec<u64>,
    count: u64,
    reached: BTreeSet<&'static str>,
}

fn is_over(truth: &Truth, now: u64) -> bool {
    now >= truth.born + 10 * MINUTES || truth.declined || truth.approval_ended.is_some()
}

impl World {
    fn new(world: u64) -> Self {
        let mut dice = Dice::new(world);
        let on = if dice.once_in(4) { COMPUTER } else { PHONE };
        let mut all = Self {
            dice,
            world,
            now: 5_000_000,
            on,
            runs: Vec::new(),
            stored: BTreeMap::new(),
            truth: BTreeMap::new(),
            told: BTreeMap::new(),
            ways: Vec::new(),
            paired: Vec::new(),
            is_clumsy: false,
            begun: Vec::new(),
            wrong: Vec::new(),
            count: 0,
            reached: BTreeSet::new(),
        };
        all.is_clumsy = all.dice.once_in(5);
        all.pair();
        all.start();
        if all.dice.once_in(3) {
            all.hurry();
        }
        all
    }

    /// Up to a computer from another network that was added just now, because most of what can go wrong with taking it back begins there.
    fn hurry(&mut self) {
        (self.dice.is_lucky, self.is_clumsy) = (true, false);
        for _ in 0..60 {
            self.now += 600;
            let run = &mut self.runs[0];
            let page = run.adding.page();
            if page.title == Title::Added {
                self.reached.insert("begun with an added computer");
                break;
            }
            if !run.answers.is_empty() {
                let (_, event) = run.answers.remove(0);
                self.give(0, event);
            } else if page.field.is_some() {
                self.enter(0);
                let request = self.runs[0].request.as_ref().unwrap();
                self.truth.get_mut(request).unwrap().says_same = false;
            } else if let Some(main) = page.main {
                self.give(0, Event::Pressed(main.key));
            }
        }
        self.dice.is_lucky = false;
    }

    fn pair(&mut self) {
        let count = self.dice.of(&[0, 1, 2, 2, 3, 5]);
        self.paired = (0..count)
            .map(|at| Computer {
                same_machine: self.dice.once_in(12),
                takes_yes: !self.dice.once_in(6),
                // A phone never knows it.
                asks_there: self.on == COMPUTER && self.dice.once_in(3),
                ..computer(
                    &format!("key{at}{at}{at}{at}{at}"),
                    "studio",
                    self.dice.once_in(2),
                )
            })
            .collect();
    }

    fn start(&mut self) {
        // The person had closed the app, and some questions stand there again.
        let open: Vec<String> = self.runs.iter().filter_map(Run::question).collect();
        self.runs = self
            .stored
            .iter()
            .map(|(request, text)| {
                let adding = Adding::kept(self.on, Kept::from_text(text));
                Run::new(adding, self.now, Some(request.clone()))
            })
            .collect();
        for (request, text) in &self.stored {
            let told = self.told.get_mut(request).unwrap();
            if told.removes_until.is_none() {
                continue;
            }
            // A device that couldn't store the press and then restarts knows nothing of it.
            let knows = Kept::from_text(text).phase() == Some(Phase::Removing);
            told.removes_until = knows.then_some(self.now + DAY);
            told.may_be_removed = true;
        }
        for request in open {
            if self.dice.once_in(2) {
                let run = self.begin_at_question(request);
                self.runs.push(run);
            }
        }
        if self.runs.is_empty() || self.dice.once_in(2) {
            self.runs
                .push(Run::new(Adding::new(self.on), self.now, None));
        }
        for at in 0..self.runs.len() {
            self.give(at, Event::Woke);
            self.give(at, Event::Paired(self.paired.clone()));
        }
    }

    /// The app begins at the question of a request, with what is true of it now.
    fn begin_at_question(&mut self, request: String) -> Run {
        let told = self.told.get_mut(&request).unwrap();
        let truth = self.truth.get_mut(&request).unwrap();
        assert!(!told.is_sealed && told.decision.is_none());
        truth.says_same &= !self.dice.once_in(4);
        let says = if truth.says_same && !told.heard_other {
            Network::Same
        } else {
            frankfurt()
        };
        let network = (!self.dice.once_in(5)).then_some(says);
        match network {
            Some(Network::Same) => told.heard_same = true,
            Some(Network::Other(_)) => told.heard_other = true,
            None => {}
        }
        let member = if self.dice.once_in(12) {
            Member::Elsewhere
        } else if truth.in_account {
            Member::Here
        } else {
            Member::New
        };
        let asked = Asked {
            request: request.clone(),
            ends_in_ms: (truth.born + 10 * MINUTES).saturating_sub(self.now),
            name: self.dice.of(&["Test Mac", "Test Mac 2"]).into(),
            member,
            network,
            computers: self.paired.clone(),
        };
        self.reached.insert("begun at the question");
        Run {
            exchange: Some(0),
            is_begun: true,
            ..Run::new(Adding::question(self.on, asked), self.now, Some(request))
        }
    }

    /// The yes has left, and the clear answer is that something has changed: nobody has taken it, and nobody will. `None` if it isn't clear.
    fn refuse_yes(&mut self, at: usize) -> Option<String> {
        let run = &self.runs[at];
        let request = run.request.clone()?;
        let (truth, told) = (&self.truth[&request], self.told.get_mut(&request)?);
        let has_left = matches!(run.adding.page().title, Title::Adding | Title::Connecting)
            && told.decision.is_some();
        if !has_left || told.receipt_at.is_some() || truth.receipt.is_some() {
            return None;
        }
        *told = Told {
            heard_same: told.heard_same,
            heard_other: told.heard_other,
            ..Told::default()
        };
        self.ways
            .retain(|(_, way)| !matches!(way, Way::Decision(one) if one.request == request));
        self.stored.remove(&request);
        self.reached.insert("a yes that had left was refused");
        Some(request)
    }

    /// Something about the new computer has changed while its question stood. The app drops that one and begins again. It's a careless app: it
    /// gives the new one the answers that were meant for the old one.
    fn change(&mut self, at: usize, request: String) {
        let run = self.begin_at_question(request);
        let old = std::mem::replace(&mut self.runs[at], run);
        self.runs[at].strange = old.keys;
        self.runs[at].answers = old.answers;
        self.give(at, Event::Woke);
        // The old one may still have been declining a computer before this one. That goes on from what is stored, as after a start.
        let left: Vec<(String, String)> = self
            .stored
            .iter()
            .filter(|(request, _)| {
                let mut runs = self.runs.iter();
                !runs.any(|run| run.request.as_ref() == Some(*request))
            })
            .map(|(request, text)| (request.clone(), text.clone()))
            .collect();
        for (request, text) in left {
            let adding = Adding::kept(self.on, Kept::from_text(&text));
            self.runs.push(Run::new(adding, self.now, Some(request)));
            self.give(self.runs.len() - 1, Event::Woke);
        }
    }

    fn give(&mut self, at: usize, event: Event) {
        // What the app has heard counts from the moment when it hands it in.
        let run = &mut self.runs[at];
        let clock = self.now - run.began;
        let before = run.adding.page();
        let is_question = matches!(before.title, Title::Add | Title::Connect);
        let hears = |network: &Network, told: &mut Told| match network {
            Network::Same => told.heard_same = true,
            Network::Other(_) => told.heard_other = true,
        };
        match &event {
            Event::Exchanged(number, Exchanged::Met { network, .. })
                if run.exchange == Some(*number) =>
            {
                let told = self.told.get_mut(run.request.as_ref().unwrap()).unwrap();
                network.iter().for_each(|network| hears(network, told));
            }
            Event::Network(number, network) if run.exchange == Some(*number) => {
                let told = self.told.get_mut(run.request.as_ref().unwrap()).unwrap();
                // Once a question stands there, “the same” is late.
                if !is_question || matches!(network, Network::Other(_)) {
                    hears(network, told);
                }
            }
            Event::Checked(number, Checked::Passed) => {
                if let Some((awaited, decision)) = &run.check
                    && awaited == number
                {
                    run.passed = Some(decision.clone());
                }
            }
            Event::Receipt(number, Receipt::Stored)
                if run.receipt == Some(*number)
                    && matches!(before.title, Title::Adding | Title::Connecting) =>
            {
                let told = self.told.get_mut(run.request.as_ref().unwrap()).unwrap();
                told.receipt_at.get_or_insert(self.now);
            }
            _ => {}
        }
        if let Event::HandedOut(number, _) = &event {
            run.statements.take_if(|(awaited, _)| awaited == number);
        }
        let ends = self.ends(at, &event);
        let is_press = matches!(event, Event::Pressed(_));
        let run = &mut self.runs[at];
        run.is_closed |= matches!(event, Event::Closed);
        let orders = run.adding.handle(clock, event);
        self.removes(at, is_press, ends, &before, &orders);
        let is_yes = matches!(
            self.runs[at].adding.page().title,
            Title::Adding | Title::Connecting
        );
        if is_question && is_yes {
            let request = self.runs[at].request.as_ref().unwrap();
            self.told.get_mut(request).unwrap().is_sealed = true;
        }
        self.look(at, &before, &orders);
        for order in orders {
            self.carry_out(at, order, &before);
        }
        self.check(at);
    }

    /// Whether this may end what the person has begun to take back.
    fn ends(&mut self, at: usize, event: &Event) -> bool {
        let run = &mut self.runs[at];
        let Some(request) = run.request.as_ref() else {
            return false;
        };
        let Some(told) = self.told.get_mut(request) else {
            return false;
        };
        match event {
            Event::TakenBack(number, answer) => {
                if run.take_back != Some(*number) {
                    return false;
                }
                run.take_back = None;
                match answer {
                    TakenBack::Done => told.heard_taken_back = true,
                    TakenBack::Joined => told.heard_joined = true,
                    TakenBack::Stopped | TakenBack::NoScreenLock => {
                        let is_theirs = !run.is_closed && !told.may_be_removed;
                        self.reached.insert(match (is_theirs, run.is_closed) {
                            (true, _) => "stopped by the person",
                            (false, true) => "stopped behind a closed page",
                            (false, false) => "stopped after a lost answer",
                        });
                        return is_theirs;
                    }
                    TakenBack::Refused(refusal) => return *refusal == Refusal::Mistake,
                    TakenBack::NotSent => {
                        self.reached.insert("not sent");
                        return false;
                    }
                    TakenBack::NoAnswer => return false,
                }
                true
            }
            Event::RemovedElsewhere { .. } | Event::Approved(_, Approved::TakenBack) => {
                told.heard_taken_back = true;
                true
            }
            Event::Approved(_, Approved::Ended(_)) => true,
            Event::Woke => told.removes_until.is_some_and(|until| self.now >= until),
            _ => false,
        }
    }

    /// A press on “Remove” is never forgotten.
    fn removes(&mut self, at: usize, is_press: bool, ends: bool, before: &Page, orders: &[Do]) {
        let (world, now) = (self.world, self.now);
        let run = &mut self.runs[at];
        let Some(told) = run
            .request
            .as_ref()
            .and_then(|request| self.told.get_mut(request))
        else {
            return;
        };
        let page = run.adding.page();
        let stands = matches!(page.title, Title::Removing | Title::Remove);
        let order = orders.iter().find_map(|order| match order {
            Do::TakeBack { number, .. } => Some(*number),
            _ => None,
        });
        if let Some(number) = order {
            assert!(
                is_press || before.title != Title::Remove,
                "world {world}: a check by itself after one that was stopped"
            );
            run.take_back = Some(number);
        }
        if is_press && order.is_some() {
            run.is_closed = false;
            told.may_be_removed &= before.title == Title::Remove;
            told.removes_until = Some(now + DAY);
        }
        if told.removes_until.is_some() {
            assert!(
                stands || ends,
                "world {world}: a removal is forgotten, and {:?} stands there",
                page.title
            );
            // An earlier computer can still be declined meanwhile, and what is stored about that one is deleted.
            let about_it = orders.iter().any(|order| match order {
                Do::TakeIn { request } | Do::Forget { request } => {
                    run.request.as_ref() == Some(request)
                }
                _ => false,
            });
            assert!(
                ends || !about_it,
                "world {world}: {orders:?} while it's taken back"
            );
            if stands {
                assert!(!run.adding.is_over(), "world {world}: over too early");
                let remove = page.second.unwrap();
                assert_eq!(remove.press, Press::Remove);
                assert_eq!(remove.works, page.title == Title::Remove, "world {world}");
                if page.texts.contains(&Text::MaybeRemoved) {
                    self.reached.insert("not known yet whether it was removed");
                }
                if page.texts.contains(&Text::NotRemovedYet) {
                    assert!(!told.may_be_removed, "world {world}: it may be removed");
                    self.reached.insert("not removed yet");
                }
            } else {
                told.removes_until = None;
            }
        }
    }

    /// Whether what stands there may stand there.
    fn check(&mut self, at: usize) {
        let world = self.world;
        let run = &mut self.runs[at];
        let page = run.adding.page();
        for button in [page.main, page.second].into_iter().flatten() {
            if !run.keys.contains(&button.key) {
                run.keys.push(button.key);
            }
        }
        let is_question = matches!(page.title, Title::Add | Title::Connect);
        let is_after = matches!(
            page.title,
            Title::Adding
                | Title::Connecting
                | Title::Added
                | Title::CanConnect
                | Title::Removing
                | Title::Remove
        );
        if is_question && !run.asked_before {
            assert!(
                page.main.is_none_or(|main| !matches!(
                    main.press,
                    Press::PressAgainToAdd | Press::PressAgainToConnect
                )),
                "world {world}: half of the yes is there already"
            );
        }
        // Nothing jumps.
        if is_question || is_after {
            assert!(
                page.main.is_some(),
                "world {world}: the first button is gone"
            );
            assert!(
                page.second.is_some() || !is_question,
                "world {world}: the second button is gone"
            );
            let rows: Vec<RowKey> = page.rows.iter().map(|row| row.key.clone()).collect();
            if run.asked_before {
                let is_same = rows == run.rows;
                let is_shorter = is_question
                    && rows.iter().all(|row| run.rows.contains(row))
                    && rows.len() < run.rows.len();
                assert!(
                    is_same || is_shorter,
                    "world {world}: {:?} then {rows:?}",
                    run.rows
                );
            }
            run.rows = rows;
            run.asked_before = true;
        } else {
            run.asked_before = false;
        }
        // A page on which nothing can be pressed is on its way out, and it keeps its look for that moment.
        let is_open = [page.main, page.second]
            .into_iter()
            .flatten()
            .any(|button| button.works);
        // The question says at once who asks somebody there, and whoever can't take the yes has no row that could say it.
        if is_question && is_open {
            for row in &page.rows {
                let RowKey::Computer(key) = &row.key else {
                    continue;
                };
                let one = self.paired.iter().find(|one| one.key == *key).unwrap();
                assert!(one.takes_yes, "world {world}: {key} gets no connection");
                assert_eq!(
                    row.says == Some(Says::AsksThere),
                    one.asks_there,
                    "world {world}: {page:?}"
                );
                if one.asks_there {
                    self.reached.insert("asks there");
                }
            }
        }
        if page.texts.contains(&Text::Failed(Failure::ThisComputer)) {
            assert_eq!(page.texts.len(), 1, "world {world}");
            assert_eq!(page.field, Some(Field::Digits), "world {world}: no field");
            assert!(
                page.main.is_some_and(|main| main.press == Press::Continue),
                "world {world}: the next code has to wait"
            );
            self.reached.insert("this computer");
        }
        if page.texts.contains(&Text::Failed(Failure::TooManyWrong)) {
            self.reached.insert("a pause");
            if self.reached.contains("this computer") {
                self.reached.insert("a pause with its own code before");
            }
        }
        let Some(request) = run.request.clone() else {
            return;
        };
        let truth = &self.truth[&request];
        if page.texts.contains(&Text::NotAdded) {
            assert!(
                truth.approval_ended.is_some() && !truth.approved,
                "world {world}: the page says it ended without a final refusal"
            );
            assert!(
                !self.stored.contains_key(&request),
                "world {world}: a final refusal left the yes stored"
            );
            assert!(
                !page
                    .texts
                    .iter()
                    .any(|text| matches!(text, Text::TryAgain(_)))
            );
            self.told.get_mut(&request).unwrap().heard_end = true;
            self.reached.insert("approval ended");
        }
        let told = &self.told[&request];
        // The same network is never said by mistake.
        if is_open && page.texts.contains(&Text::SameNetwork) {
            assert!(
                told.heard_same,
                "world {world}: nobody said that it's the same network"
            );
            assert!(
                !told.heard_other || told.is_sealed,
                "world {world}: it's another network"
            );
        }
        // Only what is known is said.
        let failure = page.texts.iter().find_map(|text| match text {
            Text::Failed(why) => Some(*why),
            _ => None,
        });
        match page.title {
            Title::Added => {
                assert!(truth.approved, "world {world}: not added");
                self.reached.insert("added");
                if run.is_begun {
                    self.reached
                        .insert("added after a beginning at the question");
                }
            }
            Title::CanConnect => {
                assert!(truth.statement, "world {world}: nobody knows of it");
                self.reached.insert("connected");
            }
            Title::Removed => {
                assert!(truth.cancelled, "world {world}: not removed");
                self.reached.insert("removed");
            }
            _ => {}
        }
        match failure {
            Some(Failure::AddedUnknown | Failure::ConnectedUnknown | Failure::RemovedUnknown) => {
                self.reached.insert("unknown");
            }
            Some(Failure::Joined) => {
                assert!(truth.joined, "world {world}: it hasn't joined");
                self.reached.insert("joined");
            }
            Some(_) if page.title == Title::AddAComputer && told.decision.is_some() => {
                assert!(
                    !truth.approved || truth.cancelled,
                    "world {world}: it was added, and the page says {failure:?}"
                );
                self.told.get_mut(&request).unwrap().gave_up = true;
                self.reached.insert("not added");
            }
            _ => {}
        }
    }

    /// No code is in anything that could be logged.
    fn look(&self, at: usize, before: &Page, orders: &[Do]) {
        if self.count.is_multiple_of(7) {
            let seen = format!("{before:?}{orders:?}{:?}", self.runs[at].adding);
            assert!(
                !seen.contains("AAECAw") && !seen.contains("83025519"),
                "world {}: {seen}",
                self.world
            );
        }
    }

    fn answer(&mut self, at: usize, event: impl Fn() -> Event) {
        if self.dice.once_in(12) {
            return;
        }
        let delay = self.now + self.dice.delay();
        self.runs[at].answers.push((delay, event()));
        if self.dice.once_in(8) {
            let delay = self.now + self.dice.delay();
            self.runs[at].answers.push((delay, event()));
        }
    }

    fn send(&mut self, way: Way) {
        let delay = if self.dice.once_in(6) {
            self.dice.delay()
        } else {
            0
        };
        self.ways.push((self.now + delay, way));
        self.arrive(false);
    }

    /// What has come to the service by now counts there.
    fn arrive(&mut self, all: bool) {
        let now = self.now;
        let (come, ways): (Vec<_>, Vec<_>) = std::mem::take(&mut self.ways)
            .into_iter()
            .partition(|(at, _)| all || *at <= now);
        self.ways = ways;
        for (_, way) in come {
            match way {
                Way::Approve(request) => {
                    let told = &self.told[&request];
                    let gave_up = told.gave_up;
                    let truth = self.truth.get_mut(&request).unwrap();
                    if let Some(decision) = &truth.receipt
                        && !is_over(truth, now)
                        && !truth.approved
                    {
                        assert!(
                            !gave_up,
                            "world {}: added after the page said that it wasn't",
                            self.world
                        );
                        truth.approved = true;
                        let is_far = decision.from_other_network;
                        truth.works_at = now + if is_far { 10 * MINUTES } else { 0 };
                    }
                }
                Way::Statement(request) => {
                    let truth = self.truth.get_mut(&request).unwrap();
                    truth.statement |= truth.receipt.is_some() && !truth.cancelled;
                }
                Way::Decision(decision) => {
                    let truth = self.truth.get_mut(&decision.request).unwrap();
                    if !is_over(truth, now) {
                        let first = truth.receipt.get_or_insert_with(|| decision.clone());
                        assert_eq!(*first, decision, "world {}: two decisions", self.world);
                    }
                }
                Way::Decline(request) => {
                    let truth = self.truth.get_mut(&request).unwrap();
                    truth.declined |= !truth.approved;
                }
                Way::TakeBack(request) => {
                    let truth = self.truth.get_mut(&request).unwrap();
                    if truth.approved && !truth.joined {
                        truth.cancelled = true;
                        truth.cancelled_at.get_or_insert(now);
                    }
                }
            }
        }
    }

    /// Only a computer shows a code of its own.
    fn types_own_code(&mut self) -> bool {
        let times = if self.is_clumsy { 5 } else { 12 };
        self.on == COMPUTER && self.dice.once_in(times)
    }

    fn carry_out(&mut self, at: usize, order: Do, before: &Page) {
        let world = self.world;
        let now = self.now;
        match order {
            Do::LookUp { number, .. } => {
                self.count += 1;
                let request = format!("request-{}", self.count);
                let refusal = self.dice.of(&[
                    Refusal::NoRequest,
                    Refusal::Full,
                    Refusal::SignedOut,
                    Refusal::Busy,
                ]);
                let refusal = if self.types_own_code() {
                    Refusal::ThisComputer
                } else {
                    refusal
                };
                let works = refusal != Refusal::ThisComputer && !self.dice.once_in(8);
                if works {
                    let truth = Truth {
                        born: now - self.dice.below(8 * MINUTES),
                        says_same: self.dice.once_in(2),
                        in_account: self.dice.once_in(5),
                        ..Truth::default()
                    };
                    let ends_in_ms = truth.born + 10 * MINUTES - now;
                    self.truth.insert(request.clone(), truth);
                    self.told.insert(request.clone(), Told::default());
                    self.answer(at, || {
                        let request = request.clone();
                        Event::Found(
                            number,
                            Found::Taken {
                                request,
                                ends_in_ms,
                            },
                        )
                    });
                    // The app knows it from the answer. The number of the exchange says whether it came.
                    self.runs[at].request = Some(request);
                } else {
                    self.runs[at].request = None;
                    self.answer(at, || Event::Found(number, Found::Refused(refusal)));
                }
                self.runs[at].exchange = None;
            }
            Do::Exchange { number, code } => {
                let length = if code.is_scanned() { SCANNED.len() } else { 12 };
                assert_eq!(code.into_exchange().len(), length);
                self.runs[at].exchange = Some(number);
                // The pause is for ten wrong codes within an hour or thirty within a day, and for nothing else.
                let wrong_within = |span: u64| {
                    let recent = self.wrong.iter().filter(|at| now - **at < span);
                    recent.count()
                };
                let has_pause =
                    wrong_within(60 * MINUTES) >= 10 || wrong_within(24 * 60 * MINUTES) >= 30;
                let today = TODAY + i64::try_from(now).unwrap();
                let until = tries::wait_until(&self.begun, today);
                assert_eq!(
                    until.is_some(),
                    has_pause,
                    "world {world}: {} wrong codes in the last hour",
                    wrong_within(60 * MINUTES)
                );
                if until.is_some() {
                    return self.answer(at, || {
                        Event::Exchanged(number, Exchanged::TooManyWrong { until })
                    });
                }
                self.begun.push(today);
                if self.types_own_code() {
                    self.begun.pop();
                    let own = || Exchanged::Refused(Refusal::ThisComputer);
                    return self.answer(at, || Event::Exchanged(number, own()));
                }
                let request = self.runs[at].request.clone().unwrap();
                let truth = &self.truth[&request];
                let member = if truth.in_account {
                    Member::Here
                } else {
                    Member::New
                };
                let says = if truth.says_same {
                    Network::Same
                } else {
                    frankfurt()
                };
                let network = (!self.dice.once_in(5)).then_some(says);
                let is_wrong = if self.is_clumsy {
                    !self.dice.once_in(6)
                } else {
                    self.dice.once_in(8)
                };
                if is_wrong {
                    self.wrong.push(now);
                    self.answer(at, || Event::Exchanged(number, Exchanged::NoMatch));
                } else {
                    self.begun.pop();
                    self.answer(at, || {
                        let network = network.clone();
                        let name = "Test Mac".into();
                        Event::Exchanged(
                            number,
                            Exchanged::Met {
                                name,
                                member,
                                network,
                            },
                        )
                    });
                }
            }
            Do::Prepare {
                number,
                request,
                from_other_network,
            } => {
                let truth = &self.truth[&request];
                let prepared = if !from_other_network && !truth.says_same {
                    Prepared::Refused(Refusal::NetworkDiffers)
                } else if self.dice.once_in(15) {
                    self.dice.of(&[
                        Prepared::NoAnswer,
                        Prepared::Refused(Refusal::Elsewhere),
                        Prepared::Refused(Refusal::ThreeFar { until: None }),
                    ])
                } else {
                    Prepared::Ready
                };
                self.answer(at, || Event::Prepared(number, prepared));
            }
            Do::Check { number, decision } => {
                let told = &self.told[&decision.request];
                assert!(
                    !told.is_sealed && !told.heard_end,
                    "world {world}: a second yes for what is sealed"
                );
                // It's exactly what stood there when the person pressed, or when the crate had asked the service anew for that press.
                let rows: Vec<&String> = before
                    .rows
                    .iter()
                    .filter_map(|row| match &row.key {
                        RowKey::Computer(key) => Some(key),
                        RowKey::ThisDevice => None,
                    })
                    .collect();
                assert_eq!(
                    rows,
                    decision.computers.iter().collect::<Vec<_>>(),
                    "world {world}"
                );
                assert_eq!(before.name.as_ref(), Some(&decision.name));
                assert_eq!(
                    before.strong == Some(Text::OtherNetwork),
                    decision.from_other_network,
                    "world {world}"
                );
                assert_eq!(before.title == Title::Connect, decision.only_connects);
                self.runs[at].check = Some((number, decision));
                let checked = if self.dice.once_in(5) {
                    self.dice.of(&[
                        Checked::Cancelled,
                        Checked::NoAnswer,
                        Checked::NoScreenLock,
                        Checked::Refused(Refusal::NetworkDiffers),
                        Checked::Refused(Refusal::ChallengeOver),
                    ])
                } else {
                    Checked::Passed
                };
                self.answer(at, || Event::Checked(number, checked));
            }
            Do::Store { number, kept } => {
                let request = kept.request().unwrap();
                let told = self.told.get_mut(request).unwrap();
                assert!(
                    !told.heard_end,
                    "world {world}: stored after a final refusal"
                );
                let works = !self.dice.once_in(20);
                if kept.phase() == Some(Phase::Deciding) {
                    told.is_end_lost = !works;
                }
                if works {
                    self.stored.insert(request.to_owned(), kept.to_text());
                }
                self.answer(at, || Event::Stored(number, works));
            }
            Do::Forget { request } => {
                self.stored.remove(&request);
            }
            Do::Send { number, decision } => {
                assert_eq!(
                    self.runs[at].passed.as_ref(),
                    Some(&decision),
                    "world {world}: nobody said yes to this"
                );
                let told = self.told.get_mut(&decision.request).unwrap();
                assert!(
                    !told.heard_end,
                    "world {world}: sent a yes after a final refusal"
                );
                let first = told.decision.get_or_insert_with(|| decision.clone());
                assert_eq!(*first, decision, "world {world}: two decisions for one yes");
                assert!(
                    decision.from_other_network || told.heard_same,
                    "world {world}: it's another network"
                );
                told.stored_at.get_or_insert(now);
                self.send(Way::Decision(decision));
                self.answer(at, || Event::Sent(number, Sent::Arrived));
            }
            Do::AwaitReceipt { number, .. } => {
                self.runs[at].receipt = Some(number);
                let receipt = if self.dice.once_in(8) {
                    Receipt::Storage
                } else {
                    Receipt::Stored
                };
                self.answer(at, || Event::Receipt(number, receipt));
            }
            Do::Approve { number, request } => {
                if let Some((_, since)) = self.runs[at].statements
                    && self.runs[at].adding.page().title == Title::Adding
                {
                    assert!(
                        now >= since + 5_000,
                        "world {world}: the approval overtakes the signed statements"
                    );
                    self.reached
                        .insert("approved without an answer to the statements");
                }
                let told = self.told.get_mut(&request).unwrap();
                assert!(
                    !told.heard_end,
                    "world {world}: approved after a final refusal"
                );
                if told.is_end_lost && self.runs[at].adding.page().title != Title::AddAComputer {
                    told.gave_up = false;
                }
                let (sent, came) = (told.stored_at.unwrap(), told.receipt_at);
                assert!(
                    came.is_some_and(|came| came <= sent + MINUTES),
                    "world {world}: approved without a receipt in time"
                );
                assert!(!told.gave_up, "world {world}: approved after the end");
                assert!(!told.decision.as_ref().unwrap().only_connects);
                told.looked_at = now;
                if self.dice.once_in(6) {
                    return self.answer(at, || Event::Approved(number, Approved::NotSent));
                }
                let truth = self.truth.get_mut(&request).unwrap();
                if self.on == COMPUTER
                    && !truth.approved
                    && truth.approval_ended.is_none()
                    && self.dice.once_in(5)
                {
                    truth.approval_ended = Some(self.dice.of(&[
                        Refusal::Busy,
                        Refusal::TooOften { until: None },
                        Refusal::SignedOut,
                        Refusal::NoKey,
                        Refusal::SwitchedOff,
                        Refusal::Unknown,
                        Refusal::Full,
                        Refusal::NetworkDiffers,
                    ]));
                }
                if truth.approval_ended.is_none() {
                    self.send(Way::Approve(request.clone()));
                }
                let truth = &self.truth[&request];
                let approved = if let Some(reason) = truth.approval_ended {
                    Approved::Ended(reason)
                } else if truth.cancelled {
                    Approved::TakenBack
                } else if truth.approved {
                    Approved::Added {
                        works_at: 1_800_000_000_000,
                        works_in_ms: truth.works_at.saturating_sub(now),
                    }
                } else if is_over(truth, now) {
                    Approved::Refused(self.dice.of(&[Refusal::NoRequest, Refusal::ChallengeOver]))
                } else {
                    Approved::NoAnswer
                };
                let approved = if self.dice.once_in(5) {
                    Approved::NoAnswer
                } else {
                    approved
                };
                self.answer(at, || Event::Approved(number, approved));
            }
            Do::HandOut { number, request } => {
                let told = &self.told[&request];
                assert!(told.receipt_at.is_some(), "world {world}");
                assert!(
                    !told.heard_end,
                    "world {world}: sent statements after a final refusal"
                );
                self.send(Way::Statement(request.clone()));
                self.runs[at].statements = Some((number, now));
                let sent = if self.truth[&request].statement && !self.dice.once_in(5) {
                    Sent::Arrived
                } else {
                    Sent::NoAnswer
                };
                self.answer(at, || Event::HandedOut(number, sent));
            }
            Do::TakeBack { number, request } => {
                if self.dice.once_in(3) {
                    let answer = self.dice.of(&[
                        TakenBack::Stopped,
                        TakenBack::NoScreenLock,
                        TakenBack::NotSent,
                        TakenBack::NotSent,
                        TakenBack::Refused(Refusal::ChallengeOver),
                        TakenBack::Refused(Refusal::SignedOut),
                    ]);
                    return self.answer(at, || Event::TakenBack(number, answer));
                }
                if self.dice.once_in(60) {
                    let no = TakenBack::Refused(Refusal::Mistake);
                    return self.answer(at, || Event::TakenBack(number, no));
                }
                let truth = self.truth.get_mut(&request).unwrap();
                if self.dice.once_in(2) && truth.approved && !truth.cancelled {
                    // The person takes so long for the check that the ten minutes run out, and the new computer joins the account meanwhile.
                    self.now = self.now.max(truth.works_at);
                    truth.joined = true;
                }
                self.send(Way::TakeBack(request.clone()));
                let truth = &self.truth[&request];
                let answer = if truth.cancelled && !self.dice.once_in(4) {
                    TakenBack::Done
                } else if truth.joined {
                    TakenBack::Joined
                } else {
                    self.dice
                        .of(&[TakenBack::NoAnswer, TakenBack::Refused(Refusal::Busy)])
                };
                if matches!(answer, TakenBack::NoAnswer | TakenBack::Refused(_)) {
                    self.told.get_mut(&request).unwrap().may_be_removed = true;
                }
                self.answer(at, || Event::TakenBack(number, answer));
            }
            Do::Decline { number, request } => {
                if let Some(request) = request {
                    assert!(
                        !self.truth[&request].approved,
                        "world {world}: declined after it was added"
                    );
                    assert!(
                        !self.told[&request].heard_end,
                        "world {world}: declined after a final refusal"
                    );
                    self.send(Way::Decline(request));
                }
                self.answer(at, || Event::Declined(number, Sent::Arrived));
            }
            Do::TakeIn { request } => {
                let truth = &self.truth[&request];
                let told = self.told.get_mut(&request).unwrap();
                if told.decision.as_ref().unwrap().only_connects {
                    assert!(
                        truth.statement,
                        "world {world}: taken in without a statement"
                    );
                } else {
                    assert!(
                        truth.approved,
                        "world {world}: taken in without an approval"
                    );
                    assert!(now >= truth.works_at, "world {world}: taken in too early");
                    assert!(
                        told.heard_joined
                            || (told.looked_at >= truth.works_at
                                && truth.cancelled_at.is_none_or(|at| at >= told.looked_at)),
                        "world {world}: taken in without asking once more how it stands"
                    );
                }
                assert!(
                    !told.heard_taken_back,
                    "world {world}: taken in after the service has said that it was taken back"
                );
                told.taken_in = true;
                self.reached.insert("taken in");
                if told.looked_at >= truth.works_at && truth.works_at > truth.born + MINUTES {
                    self.reached.insert("taken in after a last look");
                }
            }
            Do::TakeOut { request } => {
                let truth = &self.truth[&request];
                assert!(
                    truth.cancelled || truth.approval_ended.is_some(),
                    "world {world}: taken out, and still there"
                );
                self.told.get_mut(&request).unwrap().taken_in = false;
            }
            Do::OpenComputer { request } => {
                assert!(
                    self.told[&request].taken_in,
                    "world {world}: opened before it's there"
                );
            }
            Do::Close => self.runs[at].is_closed = true,
            Do::PairInstead(_) => {
                self.runs[at].is_closed = true;
                self.reached.insert("went on with the older pairing");
            }
            Do::OpenSettings | Do::OpenComputers | Do::SignIn => {}
            Do::ReadAdds { .. } | Do::OpenRemoval { .. } => {
                panic!("world {world}: that's for the card of another device")
            }
        }
    }

    fn step(&mut self) {
        self.count += 1;
        self.arrive(false);
        if self.runs.iter().all(|run| run.adding.is_over()) && self.dice.once_in(4) {
            self.start();
        }
        let at = usize::try_from(self.dice.below(self.runs.len() as u64)).unwrap();
        if self.is_clumsy && self.runs[at].adding.page().field.is_some() && self.dice.once_in(2) {
            return self.enter(at);
        }
        if self.dice.once_in(40)
            && let Some(request) = self.runs[at].question()
        {
            return self.change(at, request);
        }
        if self.dice.once_in(10)
            && let Some(request) = self.refuse_yes(at)
        {
            return self.change(at, request);
        }
        let title = self.runs[at].adding.page().title;
        if matches!(title, Title::Added | Title::Removing | Title::Remove) {
            match self.dice.below(30) {
                // The page is closed, or the phone is in a pocket.
                0 | 1 => return self.give(at, Event::Closed),
                // Another device takes it back, and the news of it don't come.
                2 => {
                    let request = self.runs[at].request.as_ref().unwrap();
                    let truth = self.truth.get_mut(request).unwrap();
                    if truth.approved && !truth.joined && !truth.cancelled {
                        truth.cancelled = true;
                        truth.cancelled_at = Some(self.now);
                        self.reached.insert("taken back elsewhere without news");
                    }
                }
                // The device sleeps over the ten minutes.
                3 => self.now += 10 * MINUTES + self.dice.below(60 * MINUTES),
                _ => {}
            }
        }
        match self.dice.below(20) {
            // An answer comes, not always the first one.
            0..=7 => {
                let run = &mut self.runs[at];
                let now = self.now;
                let ready: Vec<usize> = (0..run.answers.len())
                    .filter(|one| run.answers[*one].0 <= now)
                    .collect();
                if ready.is_empty() {
                    // No answer is ready, so time goes on to the next one.
                    let next = self.runs[at].answers.iter().map(|(due, _)| *due).min();
                    self.now = next.unwrap_or(self.now).max(self.now);
                } else {
                    let which = self.dice.of(&ready);
                    let (_, event) = self.runs[at].answers.swap_remove(which);
                    self.give(at, event);
                }
            }
            8..=11 => self.press(at),
            12..=14 => {
                // Often just until the next thing comes, so that a world gets somewhere.
                let run = &self.runs[at];
                let next = run.answers.iter().map(|(due, _)| *due);
                let next = next
                    .chain(run.adding.wakes_at().map(|due| run.began + due))
                    .min();
                self.now = match next {
                    Some(next) if !self.dice.once_in(3) => self.now.max(next),
                    _ => self.now + self.dice.delay(),
                };
                self.arrive(false);
                let run = &self.runs[at];
                let is_due = run
                    .adding
                    .wakes_at()
                    .is_some_and(|due| run.began + due <= self.now);
                if is_due || self.dice.once_in(5) {
                    self.give(at, Event::Woke);
                }
            }
            15 => {
                if self.dice.once_in(6) {
                    self.pair();
                } else {
                    let on = self.dice.once_in(2);
                    self.paired.iter_mut().for_each(|one| one.on_now = on);
                }
                for at in 0..self.runs.len() {
                    self.give(at, Event::Paired(self.paired.clone()));
                }
            }
            16 if self.dice.once_in(3) => {
                // The service changes its mind, or says an old thing late.
                let run = &self.runs[at];
                if let (Some(number), Some(request)) = (run.exchange, run.request.clone()) {
                    let truth = self.truth.get_mut(&request).unwrap();
                    let network = if self.dice.once_in(2) {
                        truth.says_same = false;
                        frankfurt()
                    } else {
                        Network::Same
                    };
                    self.give(at, Event::Network(number, network));
                }
            }
            16 | 17 => self.elsewhere(at),
            18 if self.dice.once_in(12) => {
                self.start();
                self.reached.insert("restarted");
            }
            18 if self.dice.once_in(12) => self.give(at, Event::Closed),
            18 => {}
            _ => self.enter(at),
        }
    }

    /// The person types a code or holds it before the camera.
    fn enter(&mut self, at: usize) {
        let code = SCANNED.replace("4711", &format!("{:04}", self.count % 10_000));
        let event = if self.runs[at].adding.page().field == Some(Field::Digits) {
            Event::Typed("4711 8302 5519".into())
        } else if self.dice.once_in(12) {
            Event::Scanned("ckpair:AAQx12".into())
        } else {
            Event::Scanned(code.into())
        };
        self.give(at, event);
        self.give(at, Event::Standing(3, Standing::Joined));
    }

    fn press(&mut self, at: usize) {
        let page = self.runs[at].adding.page();
        if !self.runs[at].strange.is_empty() && self.dice.once_in(4) {
            // A press that began before this question stood there.
            let run = &mut self.runs[at];
            let key = self.dice.of(&run.strange);
            let orders = run.adding.handle(self.now - run.began, Event::Pressed(key));
            assert!(
                orders.is_empty() && run.adding.page() == page,
                "world {}: {key:?} did something: {orders:?}",
                self.world
            );
        }
        let now: Vec<ButtonKey> = [page.main, page.second]
            .into_iter()
            .flatten()
            .map(|button| button.key)
            .collect();
        let key = if self.dice.once_in(12) {
            let old = self.runs[at].keys.clone();
            self.dice.of(&old)
        } else if page
            .main
            .is_some_and(|main| main.press == Press::TypeInstead)
        {
            // Scanning goes on more often than not.
            return;
        } else if page.main.is_none() && !self.dice.once_in(15) {
            // The only button is “Cancel”, and most people wait.
            return;
        } else if self.dice.once_in(12) {
            self.dice.of(&now)
        } else if let Some(remove) = page.second
            && remove.press == Press::Remove
            && self.dice.once_in(3)
        {
            remove.key
        } else {
            now[0]
        };
        self.give(at, Event::Pressed(key));
    }

    /// What happens on the new computer and on other devices.
    fn elsewhere(&mut self, at: usize) {
        let Some(request) = self.runs[at].request.clone() else {
            return;
        };
        let now = self.now;
        let truth = self.truth.get_mut(&request).unwrap();
        let is_in = truth.approved && !truth.cancelled;
        match self.dice.below(4) {
            0 if is_in && now >= truth.works_at => truth.joined = true,
            1 if is_in && !truth.joined => {
                truth.cancelled = true;
                truth.cancelled_at = Some(now);
                self.give(at, Event::RemovedElsewhere { request });
            }
            2 if self.dice.once_in(2) => self.give(at, Event::Online),
            2 => self.give(at, Event::Continued { request }),
            _ => {
                let link = self.dice.of(&[
                    Link::Connected,
                    Link::ConnectedWhenOn,
                    Link::Waiting,
                    Link::AsksThere,
                ]);
                let links = vec![(Some("key00000".into()), link)];
                self.give(at, Event::Links { request, links });
            }
        }
    }

    /// From now on everything arrives and is answered at once. Then everything that was begun has an end.
    fn end(&mut self) {
        self.arrive(true);
        for at in 0..self.runs.len() {
            for _ in 0..2_000 {
                let run = &mut self.runs[at];
                run.answers.sort_by_key(|(due, _)| *due);
                if run.answers.is_empty() {
                    let Some(due) = run.adding.wakes_at() else {
                        break;
                    };
                    self.now = self.now.max(run.began + due);
                    self.arrive(true);
                    self.give(at, Event::Woke);
                } else {
                    let (due, event) = run.answers.remove(0);
                    self.now = self.now.max(due);
                    self.arrive(true);
                    self.give(at, event);
                }
            }
            let adding = &self.runs[at].adding;
            assert_eq!(
                adding.wakes_at(),
                None,
                "world {}: it never ends",
                self.world
            );
            let page = adding.page();
            let is_unknown = page.texts.contains(&Text::Failed(Failure::AddedUnknown))
                || page.texts.contains(&Text::Failed(Failure::RemovedUnknown));
            if let Some(request) = &self.runs[at].request {
                let (truth, told) = (&self.truth[request], &self.told[request]);
                let is_added = truth.approved && !truth.cancelled && page.title != Title::Removing;
                if is_added && !is_unknown && told.decision.is_some() {
                    assert!(
                        told.taken_in,
                        "world {}: added, and never taken in",
                        self.world
                    );
                }
            }
        }
        assert!(
            self.stored.is_empty(),
            "world {}: {:?}",
            self.world,
            self.stored
        );
    }
}

#[test]
fn whatever_happens_only_what_is_true_stands_there() {
    let worlds = std::env::var("WORLDS")
        .ok()
        .map_or(3_000, |text| text.parse().unwrap());
    let first = std::env::var("FIRST")
        .ok()
        .map_or(0, |text| text.parse().unwrap());
    let mut reached: BTreeMap<&str, u64> = BTreeMap::new();
    for world in first..first + worlds {
        let mut all = World::new(world);
        for _ in 0..400 {
            all.step();
        }
        all.end();
        for what in all.reached {
            *reached.entry(what).or_default() += 1;
        }
    }
    println!("{worlds} worlds: {reached:?}");
    if worlds >= 3_000 {
        for what in [
            "added",
            "connected",
            "removed",
            "not added",
            "approval ended",
            "joined",
            "taken in",
            "restarted",
            "went on with the older pairing",
            "unknown",
            "asks there",
            "this computer",
            "a pause",
            "a pause with its own code before",
            "begun at the question",
            "a yes that had left was refused",
            "added after a beginning at the question",
            "begun with an added computer",
            "taken in after a last look",
            "taken back elsewhere without news",
            "stopped by the person",
            "stopped behind a closed page",
            "stopped after a lost answer",
            "not sent",
            "not removed yet",
            "approved without an answer to the statements",
            "not known yet whether it was removed",
        ] {
            assert!(
                reached.contains_key(what),
                "no world has {what:?}: {reached:?}"
            );
        }
    }
    let _ = Device::Phone;
}
