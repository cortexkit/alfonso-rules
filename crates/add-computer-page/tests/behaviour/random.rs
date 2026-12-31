//! Worlds in which everything happens at any moment: a pretend app, a pretend new computer and a pretend service answer late, twice, never or in
//! another order, the app restarts, and a person presses whatever stands there or stood there before.
//!
//! `WORLDS=1000000 cargo test --release -p add-computer-page random` lets it run for longer.

use std::collections::{BTreeMap, BTreeSet};

use add_computer_page::{
    Adding, Approved, ButtonKey, Checked, Computer, Decision, Device, Do, Event, Exchanged,
    Failure, Field, Found, Kept, Link, Member, Network, Page, Phase, Prepared, Press, Receipt,
    Refusal, RowKey, Sent, Standing, TakenBack, Text, Title,
};

use crate::app::{COMPUTER, PHONE, SCANNED, computer, frankfurt};

pub struct Dice(pub u64);

impl Dice {
    pub fn new(world: u64) -> Self {
        Self(world.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % end
    }

    pub fn once_in(&mut self, times: u64) -> bool {
        self.below(times) == 0
    }

    pub fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[usize::try_from(self.below(all.len() as u64)).unwrap()]
    }

    /// Mostly soon, sometimes after everybody has stopped waiting.
    pub fn delay(&mut self) -> u64 {
        match self.below(60) {
            0..=51 => self.below(1_500),
            52..=58 => self.below(90_000),
            _ => self.below(1_500_000),
        }
    }
}

const MINUTES: u64 = 60_000;

/// What the service and the new computer really know about one request.
#[derive(Default)]
struct Truth {
    born: u64,
    says_same: bool,
    in_account: bool,
    /// The new computer has stored the decision.
    receipt: Option<Decision>,
    approved: bool,
    works_at: u64,
    cancelled: bool,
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
    taken_in: bool,
    /// The device couldn't store the end, so a restart knows nothing of it.
    is_end_lost: bool,
    /// The check has passed, and the crate has heard it.
    is_sealed: bool,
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
    count: u64,
    reached: BTreeSet<&'static str>,
}

fn is_over(truth: &Truth, now: u64) -> bool {
    now >= truth.born + 10 * MINUTES || truth.declined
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
            count: 0,
            reached: BTreeSet::new(),
        };
        all.pair();
        all.start();
        all
    }

    fn pair(&mut self) {
        let count = self.dice.of(&[0, 1, 2, 2, 3, 5]);
        self.paired = (0..count)
            .map(|at| Computer {
                same_machine: self.dice.once_in(12),
                takes_yes: !self.dice.once_in(6),
                ..computer(
                    &format!("key{at}{at}{at}{at}{at}"),
                    "studio",
                    self.dice.once_in(2),
                )
            })
            .collect();
    }

    fn start(&mut self) {
        let began = self.now;
        let run = |adding, request: Option<String>| Run {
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
        };
        self.runs = self
            .stored
            .iter()
            .map(|(request, text)| {
                run(
                    Adding::kept(self.on, Kept::from_text(text)),
                    Some(request.clone()),
                )
            })
            .collect();
        if self.runs.is_empty() || self.dice.once_in(2) {
            self.runs.push(run(Adding::new(self.on), None));
        }
        for at in 0..self.runs.len() {
            self.give(at, Event::Woke);
            self.give(at, Event::Paired(self.paired.clone()));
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
            Event::Receipt(_, Receipt::Stored)
                if matches!(before.title, Title::Adding | Title::Connecting) =>
            {
                let told = self.told.get_mut(run.request.as_ref().unwrap()).unwrap();
                told.receipt_at.get_or_insert(self.now);
            }
            _ => {}
        }
        let orders = run.adding.handle(clock, event);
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
            Title::Adding | Title::Connecting | Title::Added | Title::CanConnect | Title::Removing
        );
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
        let Some(request) = run.request.clone() else {
            return;
        };
        let (truth, told) = (&self.truth[&request], &self.told[&request]);
        // The same network is never said by mistake.
        // A page on which nothing can be pressed is on its way out, and it keeps its look for that moment.
        let is_open = [page.main, page.second]
            .into_iter()
            .flatten()
            .any(|button| button.works);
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
                    truth.cancelled |= truth.approved && !truth.joined;
                }
            }
        }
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
                let works = !self.dice.once_in(8);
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
                if self.dice.once_in(8) {
                    self.answer(at, || Event::Exchanged(number, Exchanged::NoMatch));
                } else {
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
                assert!(
                    !self.told[&decision.request].is_sealed,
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
                let works = !self.dice.once_in(20);
                if kept.phase() == Some(Phase::Deciding) {
                    let told = self.told.get_mut(kept.request().unwrap()).unwrap();
                    told.is_end_lost = !works;
                }
                if works {
                    self.stored
                        .insert(kept.request().unwrap().to_owned(), kept.to_text());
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
                let receipt = if self.dice.once_in(8) {
                    Receipt::Storage
                } else {
                    Receipt::Stored
                };
                self.answer(at, || Event::Receipt(number, receipt));
            }
            Do::Approve { number, request } => {
                let told = self.told.get_mut(&request).unwrap();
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
                if self.dice.once_in(6) {
                    return self.answer(at, || Event::Approved(number, Approved::NotSent));
                }
                self.send(Way::Approve(request.clone()));
                let truth = &self.truth[&request];
                let approved = if truth.cancelled {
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
                assert!(self.told[&request].receipt_at.is_some(), "world {world}");
                self.send(Way::Statement(request.clone()));
                let sent = if self.truth[&request].statement && !self.dice.once_in(5) {
                    Sent::Arrived
                } else {
                    Sent::NoAnswer
                };
                self.answer(at, || Event::HandedOut(number, sent));
            }
            Do::TakeBack { number, request } => {
                if self.dice.once_in(8) {
                    let answer = self.dice.of(&[TakenBack::Stopped, TakenBack::NoScreenLock]);
                    return self.answer(at, || Event::TakenBack(number, answer));
                }
                let truth = self.truth.get_mut(&request).unwrap();
                if self.dice.once_in(6) && truth.approved && !truth.cancelled {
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
                    TakenBack::NoAnswer
                };
                self.answer(at, || Event::TakenBack(number, answer));
            }
            Do::Decline { number, request } => {
                if let Some(request) = request {
                    assert!(
                        !self.truth[&request].approved,
                        "world {world}: declined after it was added"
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
                }
                told.taken_in = true;
                self.reached.insert("taken in");
            }
            Do::TakeOut { request } => {
                assert!(
                    self.truth[&request].cancelled,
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
            Do::Close | Do::OpenSettings | Do::OpenComputers | Do::SignIn => {}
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
            _ => {
                let code = SCANNED.replace("4711", &format!("{:04}", self.count % 10_000));
                let event = if self.runs[at].adding.page().field == Some(Field::Digits) {
                    Event::Typed("4711 8302 5519".into())
                } else {
                    Event::Scanned(code.into())
                };
                self.give(at, event);
                self.give(at, Event::Standing(3, Standing::Joined));
            }
        }
    }

    fn press(&mut self, at: usize) {
        let page = self.runs[at].adding.page();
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
                self.give(at, Event::RemovedElsewhere { request });
            }
            2 if self.dice.once_in(2) => self.give(at, Event::Online),
            2 => self.give(at, Event::Continued { request }),
            _ => {
                let link = self
                    .dice
                    .of(&[Link::Connected, Link::Waiting, Link::AsksThere]);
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
            "joined",
            "taken in",
            "restarted",
            "unknown",
        ] {
            assert!(
                reached.contains_key(what),
                "no world has {what:?}: {reached:?}"
            );
        }
    }
    let _ = Device::Phone;
}
