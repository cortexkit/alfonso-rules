//! What comes next, from the code to the end.

use std::sync::atomic::{AtomicU64, Ordering};

use sentences::Millis;

use crate::{
    Approved, ButtonKey, Checked, Code, Computer, Do, Event, Exchanged, Failure, Field, Found,
    Kept, Link, Member, Network, On, Page, Place, Prepared, Press, Receipt, Refusal, Secret, Sent,
    Steady, TakenBack, Text, TheirName, TooOld,
    again::Again,
    code::{self, Foreign, PairingCode, Trace},
    given,
    kept::{Ask, Listed, MOST, Record, Step},
};

mod view;

pub(crate) use view::empty;

/// How long the look-up and the service's preparation may take.
const LOOKS: Steady = 30_000;
/// How long the new computer may take for the exchange.
const EXCHANGES: Steady = 60_000;
/// What the service has prepared can be signed for five minutes. After the press the check and the receipt still need some time.
const FRESH: Steady = 240_000;
/// Two presses closer than this are one.
const APART: Steady = 500;
/// How long the receipt may take, and how long storing may.
const RECEIPT: Steady = 60_000;
/// How long a request lives, and how long the others wait for a computer from another network.
const TEN_MINUTES: Steady = 600_000;
/// After that nobody waits any more for the end of something that isn't known.
const A_DAY: Steady = 86_400_000;
/// The exchange of an adding that begins at the question. No order has this number.
const NO_EXCHANGE: u64 = 0;

/// Numbers that never come twice.
#[derive(Debug, Default)]
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    /// Where the numbers of an adding begin that replaces an open one. No other adding comes to these numbers, so a button or an answer of the
    /// one before fits nothing in it.
    fn apart() -> u64 {
        static LAST: AtomicU64 = AtomicU64::new(0);
        (LAST.fetch_add(1, Ordering::Relaxed) + 1) << 32
    }
}

/// A question, or what became of it.
#[derive(Clone, Debug)]
struct Asked {
    ask: Ask,
    place: Place,
    /// When the request is over.
    ends: Steady,
}

/// What a question waits for after the press.
#[derive(Clone, Copy, Debug)]
enum Busy {
    Preparing { number: u64, until: Steady },
    Checking { number: u64 },
}

#[derive(Debug)]
enum Stage {
    /// The scanner or the digits, with what was wrong before.
    Entry(Option<Failure>),
    Looking {
        number: u64,
        until: Steady,
        code: Code,
    },
    Exchanging {
        number: u64,
        until: Steady,
        request: String,
        ends: Steady,
    },
    /// The new computer is known, and the question waits for the service and for the list of the paired computers.
    Preparing {
        asked: Box<Asked>,
        /// `None` once the service has agreed, or if it has nothing to agree to.
        number: Option<u64>,
        since: Steady,
        until: Steady,
    },
    Question {
        asked: Box<Asked>,
        /// When the page asked for the second press.
        armed: Option<Steady>,
        /// When the service was asked for what will be signed.
        prepared: Option<Steady>,
        busy: Option<Busy>,
        /// Why the last press led to nothing.
        note: Option<Text>,
    },
    /// The person said yes, and the decision is being stored. It hasn't left yet, but it's sealed: from here on there's no question any more.
    StoringDecision {
        asked: Box<Asked>,
        number: u64,
        until: Steady,
    },
    Sending {
        asked: Box<Asked>,
        until: Steady,
        /// `None` once it arrived.
        send: Option<Again>,
        receipt: u64,
    },
    /// The receipt is there, and that is being stored.
    StoringReceipt {
        asked: Box<Asked>,
        number: u64,
        until: Steady,
    },
    Approving {
        asked: Box<Asked>,
        /// `None` for a computer that only gets connected.
        approve: Option<Again>,
        hand_out: Option<Again>,
        /// Something that counts may have arrived without an answer.
        unsure: bool,
        /// Somebody has to know that it takes longer.
        slow: bool,
        gives_up: Steady,
    },
    Done(Box<Done>),
    /// The person has pressed “Remove”. Only three things lead out of here: the service's word, a check that the person stops while they look
    /// at the page and nothing has left this device, and the end of the day.
    Removing {
        done: Box<Done>,
        /// `None` once a check was stopped or wasn't possible. Then none comes by itself, and the page has its button again.
        again: Option<Again>,
        /// As long as it isn't stored. A restart would find it among the added ones and take it in.
        store: Option<Again>,
        /// It may have been taken back already.
        unsure: bool,
        /// Why the last press led to nothing.
        note: Option<Text>,
        gives_up: Steady,
    },
    /// It was taken back.
    Removed(Box<Asked>),
    ApprovalEnded {
        reason: Refusal,
        name: TheirName,
    },
    Failed {
        why: Failure,
        until: Option<Millis>,
        name: Option<TheirName>,
    },
    /// The page is closed, and nothing follows from it any more. It keeps its look while it goes away.
    Shut(Box<Page>),
}

/// The new computer is added, or can connect.
#[derive(Clone, Debug)]
struct Done {
    asked: Asked,
    /// From when it works with the others, as long as that isn't over.
    works_at: Option<Millis>,
    /// The same on the steady clock. Missing after a restart, until the service has said it again.
    waits_until: Option<Steady>,
    /// Hears from the service how it stands: after a restart, and once more when the time until the others let it in is over, because another
    /// device may have taken it back meanwhile. As long as this is here it isn't taken in.
    look: Option<Again>,
    /// That time is over, and the service hasn't said since how it stands.
    is_time_over: bool,
    /// The service was asked how it stands, and that has led to nothing so far.
    is_slow: bool,
    hand_out: Option<Again>,
    gives_up: Steady,
    /// Why the last press led to nothing.
    note: Option<Text>,
    /// The app was told to take it among its own computers.
    taken_in: bool,
    /// Nothing is left to do: this device has the new computer among its own, and nothing is stored any more.
    settled: bool,
}

/// A request that has to be ended at the service.
#[derive(Debug)]
struct Declining {
    request: Option<String>,
    again: Again,
    gives_up: Steady,
    stored: bool,
    /// The person's yes has led to nothing, and that isn't known to be stored yet. The number is that of the last try. A restart would find
    /// an older step and go on from there, so storing is tried again with every try to decline.
    unstored: Option<(u64, Box<Ask>)>,
}

/// One new computer, from its code to its end. The app keeps it until [`Adding::is_over`], also when the page is closed.
#[derive(Debug)]
pub struct Adding {
    on: On,
    now: Steady,
    numbers: Numbers,
    /// Counts what stands on the page. A yes belongs to one of them.
    page: u64,
    /// When that began to stand there.
    since: Steady,
    /// The first page of this code.
    first_page: u64,
    field: Field,
    camera_forbidden: bool,
    /// The last scanned code that was used up.
    used: Option<Trace>,
    stage: Stage,
    /// The number of this code's exchange, and what the service said about the networks so far.
    exchange: Option<u64>,
    network: Option<Network>,
    /// `None` until the app has said it.
    paired: Option<Vec<Computer>>,
    links: Vec<(Option<String>, Link)>,
    /// Somebody has pressed “Continue” on the new computer.
    continued: bool,
    /// The page was closed, and nobody has pressed “Remove” on it since. What a check behind a closed page comes to isn't the person's word.
    closed: bool,
    declining: Vec<Declining>,
    /// What was stored, until the first event says what time it is.
    kept: Option<Record>,
    /// The computer with which it begins at the question, until the first event says what time it is.
    begins: Option<Box<given::Asked>>,
}

/// Whether the same request can succeed a little later.
fn is_passing(refusal: Refusal) -> bool {
    matches!(
        refusal,
        Refusal::TooOften { .. }
            | Refusal::Busy
            | Refusal::SignedOut
            | Refusal::NoKey
            | Refusal::SwitchedOff
            | Refusal::Unknown
    )
}

/// Whether something may have happened behind this refusal. The service stores an approval before it tells the new computer, and says
/// `approval_unavailable` when only the second one failed.
fn is_unclear(refusal: Refusal) -> bool {
    matches!(refusal, Refusal::Busy | Refusal::Unknown)
}

fn failure(refusal: Refusal) -> (Failure, Option<Millis>) {
    let why = match refusal {
        Refusal::NoRequest => Failure::CodeOver,
        Refusal::Full => Failure::Full,
        Refusal::Deleting => Failure::Deleting,
        Refusal::NoKey => Failure::NoKey,
        Refusal::TooOften { until } => return (Failure::TooOften, until),
        Refusal::ThreeFar { until } => return (Failure::ThreeFar, until),
        Refusal::Busy => Failure::Busy,
        Refusal::Elsewhere => Failure::Elsewhere,
        Refusal::Here => Failure::Here,
        Refusal::KeyRetired => Failure::KeyRetired,
        Refusal::ChallengeOver => Failure::TooLong,
        Refusal::SignedOut => Failure::SignedOut,
        Refusal::SwitchedOff => Failure::SwitchedOff,
        Refusal::ThisComputer => Failure::ThisComputer,
        Refusal::NetworkDiffers | Refusal::Mistake | Refusal::Unknown => Failure::Refused,
    };
    (why, None)
}

impl Adding {
    /// Begins with the scanner, or with the digits on a device without a camera.
    pub fn new(on: On) -> Self {
        Self {
            on,
            now: 0,
            numbers: Numbers::default(),
            page: 1,
            since: 0,
            first_page: 1,
            field: if on.camera {
                Field::Scanner
            } else {
                Field::Digits
            },
            camera_forbidden: false,
            used: None,
            stage: Stage::Entry(None),
            exchange: None,
            network: None,
            paired: None,
            links: Vec::new(),
            continued: false,
            closed: false,
            declining: Vec::new(),
            kept: None,
            begins: None,
        }
    }

    /// Goes on with what was stored. The app does it once for each new computer that's stored when it starts, and calls [`Adding::handle`]
    /// with [`Event::Woke`] at once: that gives the first orders.
    pub fn kept(on: On, kept: Kept) -> Self {
        let mut adding = Self::new(on);
        match kept.0 {
            Some(record) => {
                adding.go_on(&record);
                adding.kept = Some(record);
            }
            None => {
                adding.stage = Stage::Failed {
                    why: Failure::TooLong,
                    until: None,
                    name: None,
                };
            }
        }
        adding
    }

    /// Begins at the question, for a new computer whose code is used up already. Call [`Adding::handle`] with [`Event::Woke`] at once: that
    /// gives the first order, [`Do::Prepare`]. From there everything is as after [`Event::Exchanged`], so nothing is pressed yet, a computer
    /// from another network needs both presses, and facts that lead to no question there lead to none here.
    ///
    /// There are two occasions for it:
    ///
    /// - **Something about the new computer has changed.** Whoever keeps the state of the addition has refused the person's yes and has sent
    ///   the new facts. Drop the open `Adding` and begin with this one. Don't give the old one [`Event::Closed`] and carry out nothing more of
    ///   it: in a question that's a no, and it ends the request. No button and no answer of the old one counts here. The old one may still have
    ///   been declining a computer before this one. If something is stored under another request, go on with that by [`Adding::kept`].
    /// - **The app was closed while the question stood,** and opens again.
    ///
    /// **Only if whoever keeps the state of the addition says that no yes for this request counts:** after a clear refusal because something
    /// has changed, or while that state itself is still the question. After a yes whose end nobody knows, never: that yes may still count, and
    /// a second one would be another decision for the same request. Go on with the open `Adding` then, or with [`Adding::kept`] after a restart.
    /// If the refused yes is stored here, delete what is stored under its request before you begin, or a restart would go on with it.
    pub fn question(on: On, asked: given::Asked) -> Self {
        let mut adding = Self::new(on);
        let apart = Numbers::apart();
        adding.numbers = Numbers(apart);
        (adding.page, adding.first_page) = (apart, apart);
        adding.stage = adding.exchanging(NO_EXCHANGE, asked.request.clone(), asked.ends_in_ms);
        adding.begins = Some(Box::new(asked));
        adding
    }

    /// Something happened. Gives what to do now, in this order. `now` is the device's steady clock.
    pub fn handle(&mut self, now: Steady, event: Event) -> Vec<Do> {
        self.now = self.now.max(now);
        let mut out = Vec::new();
        if let Some(record) = self.kept.take() {
            if record.step == Step::Deciding {
                self.declining.push(Declining {
                    request: Some(record.ask.request.clone()),
                    again: Again::at_once(self.now),
                    gives_up: self.now.saturating_add(TEN_MINUTES),
                    stored: true,
                    unstored: None,
                });
            }
            self.go_on(&record);
        }
        if let Some(asked) = self.begins.take() {
            self.meets(*asked, &mut out);
        }
        let woke = matches!(event, Event::Woke);
        self.take(event, &mut out);
        self.pass(woke, &mut out);
        out
    }

    /// When to call [`Adding::handle`] with [`Event::Woke`], at the latest. It can be over already: then at once. Ask again after every call.
    pub fn wakes_at(&self) -> Option<Steady> {
        if self.kept.is_some() || self.begins.is_some() {
            return Some(0);
        }
        let again = |again: &Option<Again>| again.as_ref().map(Again::at);
        let declining = self
            .declining
            .iter()
            .map(|one| one.again.at().min(one.gives_up))
            .min();
        let stage = match &self.stage {
            Stage::Entry(_)
            | Stage::Removed(_)
            | Stage::ApprovalEnded { .. }
            | Stage::Failed { .. }
            | Stage::Shut(_) => None,
            Stage::Looking { until, .. }
            | Stage::StoringDecision { until, .. }
            | Stage::StoringReceipt { until, .. } => Some(*until),
            Stage::Exchanging { until, ends, .. } => Some(*until.min(ends)),
            Stage::Preparing { asked, until, .. } => Some(asked.ends.min(*until)),
            Stage::Question { asked, busy, .. } => Some(match busy {
                Some(Busy::Preparing { until, .. }) => asked.ends.min(*until),
                _ => asked.ends,
            }),
            Stage::Sending { until, send, .. } => {
                Some(again(send).map_or(*until, |at| at.min(*until)))
            }
            Stage::Approving {
                asked,
                approve,
                hand_out,
                unsure,
                gives_up,
                ..
            } => {
                // While an attempt is under way, the end of the request decides nothing yet.
                let is_out = [approve, hand_out].into_iter().flatten().any(Again::is_out);
                let ends = (!unsure && !is_out).then_some(asked.ends);
                let goes_first = hand_out.as_ref().and_then(Again::goes_first_until);
                let approve = again(approve).map(|at| at.max(goes_first.unwrap_or(0)));
                [approve, again(hand_out), ends, Some(*gives_up)]
                    .into_iter()
                    .flatten()
                    .min()
            }
            Stage::Done(done) => {
                let hand_out = again(&done.hand_out).map(|at| at.min(done.gives_up));
                [again(&done.look), hand_out, done.waits_until]
                    .into_iter()
                    .flatten()
                    .min()
            }
            Stage::Removing {
                again: take_back,
                store,
                gives_up,
                ..
            } => [again(take_back), again(store), Some(*gives_up)]
                .into_iter()
                .flatten()
                .min(),
        };
        stage.into_iter().chain(declining).min()
    }

    /// Whether nothing is left to do, also in the background. After the page is closed the app keeps this until then. A computer that the
    /// person wants to take back is never over before the service has answered or the day has ended, also when nothing is under way: then the
    /// page has its button “Remove” again, so show that page when the person comes back.
    ///
    /// It can be true while the last page is still open, and that page has buttons that work, such as “Done” and “Type again”. So keep giving
    /// it events, and let it go only when it’s over and the page is closed.
    pub fn is_over(&self) -> bool {
        let is_end = matches!(
            self.stage,
            Stage::Done(_)
                | Stage::Removed(_)
                | Stage::ApprovalEnded { .. }
                | Stage::Failed { .. }
                | Stage::Shut(_)
        );
        is_end && self.wakes_at().is_none()
    }

    /// Something else stands on the page now.
    fn turn(&mut self) {
        self.page += 1;
        self.since = self.now;
    }

    fn go(&mut self, stage: Stage) {
        self.stage = stage;
        self.turn();
    }

    /// Back to the scanner or the digits. Nothing of the last code counts for the next one.
    fn begin(&mut self, note: Option<Failure>) {
        self.go(Stage::Entry(note));
        self.first_page = self.page;
        self.exchange = None;
        self.network = None;
        self.links = Vec::new();
        self.continued = false;
    }

    fn fail(&mut self, (why, until): (Failure, Option<Millis>), name: Option<TheirName>) {
        self.go(Stage::Failed { why, until, name });
    }

    fn decline(&mut self, out: &mut Vec<Do>, request: Option<String>, stored: bool) {
        let mut again = Again::at_once(self.now);
        let number = self.numbers.next();
        again.goes(number, self.now);
        out.push(Do::Decline {
            number,
            request: request.clone(),
        });
        self.declining.push(Declining {
            request,
            again,
            gives_up: self.now.saturating_add(TEN_MINUTES),
            stored,
            unstored: None,
        });
    }

    fn store(&mut self, out: &mut Vec<Do>, ask: &Ask, step: Step) -> u64 {
        let number = self.numbers.next();
        out.push(Do::Store {
            number,
            kept: Kept::new(ask.clone(), step),
        });
        number
    }

    /// The yes leads to nothing. From here on nothing can be approved, not even after a restart in the next moment.
    fn give_up(&mut self, out: &mut Vec<Do>, asked: &Asked, why: (Failure, Option<Millis>)) {
        let number = self.store(out, &asked.ask, Step::Deciding);
        self.decline(out, Some(asked.ask.request.clone()), true);
        if let Some(one) = self.declining.last_mut() {
            one.unstored = Some((number, Box::new(asked.ask.clone())));
        }
        self.fail(why, Some(asked.ask.name.clone()));
    }

    fn forget(&self, out: &mut Vec<Do>, request: &str) {
        out.push(Do::Forget {
            request: request.to_owned(),
        });
    }

    fn not_confirmed(ask: &Ask) -> (Failure, Option<Millis>) {
        let why = if ask.only_connects {
            Failure::NotConfirmedConnect
        } else {
            Failure::NotConfirmed
        };
        (why, None)
    }

    /// Goes on with what was stored, from this moment.
    fn go_on(&mut self, record: &Record) {
        let Record { ask, step, .. } = record;
        let asked = Asked {
            ask: ask.clone(),
            place: Place::default(),
            // Nobody knows how old the request is. The service does, and it says so to the first attempt.
            ends: self.now.saturating_add(TEN_MINUTES),
        };
        let gives_up = self.now.saturating_add(A_DAY);
        let done = |works_at: Option<Millis>, handed_out: bool| Done {
            works_at,
            // The service says how long it still is. Where it can't, the whole time begins anew, so that nothing comes too early.
            waits_until: (ask.only_connects && ask.far)
                .then(|| self.now.saturating_add(TEN_MINUTES)),
            look: (!asked.ask.only_connects).then(|| Again::at_once(self.now)),
            is_time_over: false,
            is_slow: false,
            hand_out: (!handed_out).then(|| Again::at_once(self.now)),
            gives_up,
            note: None,
            taken_in: false,
            settled: false,
            asked: asked.clone(),
        };
        self.stage = match step {
            Step::Deciding => {
                let (why, until) = Self::not_confirmed(ask);
                Stage::Failed {
                    why,
                    until,
                    name: Some(ask.name.clone()),
                }
            }
            Step::Approving => Stage::Approving {
                approve: (!ask.only_connects).then(|| Again::at_once(self.now)),
                hand_out: Some(Again::at_once(self.now)),
                // It may have gone out before the restart.
                unsure: true,
                slow: true,
                gives_up,
                asked: Box::new(asked),
            },
            Step::Added {
                works_at,
                handed_out,
            } => Stage::Done(Box::new(done(*works_at, *handed_out))),
            Step::Removing { works_at } => Stage::Removing {
                done: Box::new(done(*works_at, true)),
                again: Some(Again::at_once(self.now)),
                store: None,
                unsure: true,
                note: None,
                gives_up,
            },
        };
        self.turn();
    }

    /// Goes the way of [`Event::Exchanged`] with a computer that is known already.
    fn meets(&mut self, asked: given::Asked, out: &mut Vec<Do>) {
        self.stage = self.exchanging(NO_EXCHANGE, asked.request, asked.ends_in_ms);
        self.exchange = Some(NO_EXCHANGE);
        self.paired = Some(asked.computers);
        let met = Exchanged::Met {
            name: asked.name,
            member: asked.member,
            network: asked.network,
        };
        self.exchanged(NO_EXCHANGE, met, out);
    }

    fn exchanging(&self, number: u64, request: String, ends_in_ms: u64) -> Stage {
        Stage::Exchanging {
            number,
            until: self.now.saturating_add(EXCHANGES),
            request,
            ends: self.now.saturating_add(ends_in_ms.min(TEN_MINUTES)),
        }
    }

    /// Sends what is ready, and does what follows from the time if the app has asked for it.
    fn pass(&mut self, woke: bool, out: &mut Vec<Do>) {
        self.pass_declining(woke, out);
        let now = self.now;
        let is_over = |until: Steady| woke && now >= until;
        match &mut self.stage {
            Stage::Entry(_)
            | Stage::Removed(_)
            | Stage::ApprovalEnded { .. }
            | Stage::Failed { .. }
            | Stage::Shut(_) => {}
            Stage::Looking { until, .. } => {
                if is_over(*until) {
                    self.decline(out, None, false);
                    self.fail((Failure::NotReached, None), None);
                }
            }
            Stage::Exchanging {
                until,
                ends,
                request,
                ..
            } => {
                if is_over(*until.min(ends)) {
                    let request = request.clone();
                    self.decline(out, Some(request), false);
                    self.begin(Some(Failure::NoAnswer));
                }
            }
            Stage::Preparing { asked, until, .. } => {
                if is_over(asked.ends) {
                    self.fail((Failure::TooLong, None), None);
                } else if is_over(*until) {
                    let ask = asked.ask.clone();
                    self.refuse(out, &ask, (Failure::NotReached, None));
                }
            }
            Stage::Question { asked, busy, .. } => {
                if is_over(asked.ends) {
                    self.fail((Failure::TooLong, None), None);
                } else if let Some(Busy::Preparing { until, .. }) = busy
                    && is_over(*until)
                {
                    self.ask_again(Some(Failure::NotReached));
                }
            }
            Stage::StoringDecision { asked, until, .. }
            | Stage::StoringReceipt { asked, until, .. } => {
                if is_over(*until) {
                    let asked = asked.clone();
                    self.give_up(out, &asked, (Failure::NotStoredHere, None));
                }
            }
            Stage::Sending {
                asked, until, send, ..
            } => {
                if is_over(*until) {
                    let asked = asked.clone();
                    self.give_up(out, &asked, Self::not_confirmed(&asked.ask));
                } else if let Some(send) = send
                    && send.is_due(now, woke)
                {
                    let number = self.numbers.next();
                    send.goes(number, now);
                    out.push(Do::Send {
                        number,
                        decision: asked.ask.decision(),
                    });
                }
            }
            Stage::Approving { .. } => self.pass_approving(woke, out),
            Stage::Done(_) => self.pass_done(woke, out),
            Stage::Removing {
                done,
                again,
                store,
                gives_up,
                ..
            } => {
                if is_over(*gives_up) {
                    let ask = done.asked.ask.clone();
                    self.forget(out, &ask.request);
                    self.fail((Failure::RemovedUnknown, None), Some(ask.name));
                    return;
                }
                if let Some(store) = store
                    && store.is_due(now, woke)
                {
                    let number = self.numbers.next();
                    store.goes_without_end(number);
                    let step = Step::Removing {
                        works_at: done.works_at,
                    };
                    out.push(Do::Store {
                        number,
                        kept: Kept::new(done.asked.ask.clone(), step),
                    });
                }
                if let Some(again) = again
                    && again.is_due(now, woke)
                {
                    let number = self.numbers.next();
                    again.goes_without_end(number);
                    out.push(Do::TakeBack {
                        number,
                        request: done.asked.ask.request.clone(),
                    });
                }
            }
        }
    }

    fn pass_declining(&mut self, woke: bool, out: &mut Vec<Do>) {
        let now = self.now;
        let numbers = &mut self.numbers;
        self.declining.retain_mut(|one| {
            if woke && now >= one.gives_up {
                if let Some(request) = one.request.clone().filter(|_| one.stored) {
                    out.push(Do::Forget { request });
                }
                return false;
            }
            if one.again.is_due(now, woke) {
                if let Some((number, ask)) = &mut one.unstored {
                    *number = numbers.next();
                    out.push(Do::Store {
                        number: *number,
                        kept: Kept::new((**ask).clone(), Step::Deciding),
                    });
                }
                let number = numbers.next();
                one.again.goes(number, now);
                out.push(Do::Decline {
                    number,
                    request: one.request.clone(),
                });
            }
            true
        });
    }

    fn pass_approving(&mut self, woke: bool, out: &mut Vec<Do>) {
        let now = self.now;
        let Stage::Approving {
            asked,
            approve,
            hand_out,
            unsure,
            slow,
            gives_up,
        } = &mut self.stage
        else {
            return;
        };
        if woke && now >= *gives_up {
            let ask = asked.ask.clone();
            self.forget(out, &ask.request);
            let why = if ask.only_connects {
                Failure::ConnectedUnknown
            } else {
                Failure::AddedUnknown
            };
            return self.fail((why, None), Some(ask.name));
        }
        // The answer to the approval says whether the computer is added. One that only gets connected has none, and there it's the answer to the
        // signed statements for the other computers.
        let decides = if asked.ask.only_connects {
            &*hand_out
        } else {
            &*approve
        };
        let was_out = decides.as_ref().is_some_and(Again::is_out);
        if woke && now >= asked.ends && !*unsure && !was_out {
            let asked = asked.clone();
            return self.give_up(out, &asked, (Failure::TooLong, None));
        }
        let request = asked.ask.request.clone();
        // The signed statements arrive before the approval: the person's other computers fetch them as soon as the service tells them about the
        // approval, and each counts the ten minutes from the moment when it hears of the new one. Two orders of one turn can overtake each other
        // on the way, so the approval waits for the first answer, but never for long.
        let mut waits_until = None;
        for (again, is_approval) in [(&mut *hand_out, false), (&mut *approve, true)] {
            let decides = is_approval || asked.ask.only_connects;
            let waits = waits_until.is_some_and(|until| !woke || now < until);
            if let Some(again) = again
                && again.is_due(now, woke)
                && !waits
            {
                if decides && was_out {
                    (*unsure, *slow) = (true, true);
                }
                let number = self.numbers.next();
                again.goes(number, now);
                let request = request.clone();
                out.push(if is_approval {
                    Do::Approve { number, request }
                } else {
                    Do::HandOut { number, request }
                });
            }
            waits_until = again.as_ref().and_then(Again::goes_first_until);
        }
    }

    fn pass_done(&mut self, woke: bool, out: &mut Vec<Do>) {
        let now = self.now;
        let Stage::Done(done) = &mut self.stage else {
            return;
        };
        if woke && now >= done.gives_up {
            done.hand_out = None;
        }
        let is_over = woke && done.waits_until.is_some_and(|until| now >= until);
        if is_over {
            done.waits_until = None;
            // One that only gets connected was never approved, so there are no bytes that the service would answer.
            if done.asked.ask.only_connects {
                done.works_at = None;
            } else {
                // The page keeps its look for this moment.
                done.is_time_over = true;
                done.look = Some(Again::at_once(now));
            }
        }
        let request = done.asked.ask.request.clone();
        for (again, is_approval) in [(&mut done.hand_out, false), (&mut done.look, true)] {
            if let Some(again) = again
                && again.is_due(now, woke)
            {
                done.is_slow |= is_approval && again.is_out();
                let number = self.numbers.next();
                again.goes(number, now);
                let request = request.clone();
                out.push(if is_approval {
                    Do::Approve { number, request }
                } else {
                    Do::HandOut { number, request }
                });
            }
        }
        let works = done.look.is_none() && done.waits_until.is_none();
        if works && !done.taken_in {
            done.taken_in = true;
            out.push(Do::TakeIn {
                request: request.clone(),
            });
        }
        if works && done.hand_out.is_none() && !done.settled {
            done.settled = true;
            out.push(Do::Forget { request });
        }
        if is_over && works {
            self.turn();
        }
    }

    /// Something was refused before the yes.
    fn refuse(&mut self, out: &mut Vec<Do>, ask: &Ask, why: (Failure, Option<Millis>)) {
        self.decline(out, Some(ask.request.clone()), false);
        self.fail(why, Some(ask.name.clone()));
    }

    fn take(&mut self, event: Event, out: &mut Vec<Do>) {
        match event {
            Event::Woke => {}
            Event::Online => self.online(),
            Event::Scanned(text) => self.scanned(text, out),
            Event::Typed(text) => {
                if matches!(self.stage, Stage::Entry(_)) && self.field == Field::Digits {
                    if let Some(code) = code::of_a_pairing(&text) {
                        self.pair_instead(code, out);
                    } else if let Some(code) = code::typed_code(&text) {
                        self.look_up(code, out);
                    }
                }
            }
            Event::CameraForbidden => self.camera_forbidden = true,
            Event::CameraAllowed => self.camera_forbidden = false,
            Event::Pressed(key) => self.pressed(key, out),
            Event::Closed => self.leave(out),
            Event::Found(number, found) => self.found(number, found, out),
            Event::Exchanged(number, exchanged) => self.exchanged(number, exchanged, out),
            Event::Network(number, network) => {
                if self.exchange == Some(number) {
                    self.network_said(network, out);
                }
            }
            Event::Paired(computers) => {
                self.paired = Some(computers);
                self.paired_changed();
                self.ask_if_ready();
            }
            Event::Prepared(number, prepared) => self.prepared(number, prepared, out),
            Event::Checked(number, checked) => self.checked(number, checked, out),
            Event::Stored(number, worked) => self.stored(number, worked, out),
            Event::Sent(number, sent) => self.sent(number, sent, out),
            Event::Receipt(number, receipt) => self.receipt(number, receipt, out),
            Event::Approved(number, approved) => self.approved(number, approved, out),
            Event::HandedOut(number, sent) => self.handed_out(number, sent, out),
            Event::TakenBack(number, answer) => self.taken_back(number, answer, out),
            Event::Declined(number, sent) => self.declined(number, sent, out),
            // Only the card of another device reads the list.
            Event::Standing(..) => {}
            Event::Links { request, links } => {
                if self.is_about(&request) {
                    // Nobody connects with the new computer before somebody has pressed “Continue” there.
                    let know_each_other = [Link::Connected, Link::ConnectedWhenOn];
                    self.continued |= links.iter().any(|(_, link)| know_each_other.contains(link));
                    self.links = links;
                }
            }
            Event::Continued { request } => self.continued |= self.is_about(&request),
            Event::RemovedElsewhere { request } => {
                if self.is_about(&request) {
                    self.removed(out);
                }
            }
        }
    }

    /// Everything that waits for its next try goes with the orders of this call.
    fn online(&mut self) {
        let now = self.now;
        let declining = self.declining.iter_mut().map(|one| &mut one.again);
        declining.for_each(|again| again.is_online(now));
        let waiting = match &mut self.stage {
            Stage::Sending { send, .. } => [send.as_mut(), None],
            Stage::Approving {
                approve, hand_out, ..
            } => [approve.as_mut(), hand_out.as_mut()],
            Stage::Done(done) => [done.look.as_mut(), done.hand_out.as_mut()],
            Stage::Removing { again, store, .. } => [again.as_mut(), store.as_mut()],
            _ => [None, None],
        };
        for again in waiting.into_iter().flatten() {
            again.is_online(now);
        }
    }

    /// The question after the yes, or nothing.
    fn agreed(&self) -> Option<&Asked> {
        match &self.stage {
            Stage::StoringDecision { asked, .. }
            | Stage::Sending { asked, .. }
            | Stage::StoringReceipt { asked, .. }
            | Stage::Approving { asked, .. } => Some(asked),
            Stage::Done(done) | Stage::Removing { done, .. } => Some(&done.asked),
            _ => None,
        }
    }

    fn agreed_mut(&mut self) -> Option<&mut Asked> {
        match &mut self.stage {
            Stage::StoringDecision { asked, .. }
            | Stage::Sending { asked, .. }
            | Stage::StoringReceipt { asked, .. }
            | Stage::Approving { asked, .. } => Some(asked),
            Stage::Done(done) | Stage::Removing { done, .. } => Some(&mut done.asked),
            _ => None,
        }
    }

    /// Whether news about this request is news about the computer to which the person said yes.
    fn is_about(&self, request: &str) -> bool {
        self.agreed()
            .is_some_and(|asked| asked.ask.request == request)
    }

    fn scanned(&mut self, text: Secret, out: &mut Vec<Do>) {
        let is_scanning = matches!(self.stage, Stage::Entry(_))
            && self.field == Field::Scanner
            && !self.camera_forbidden;
        if !is_scanning {
            return;
        }
        if let Some(code) = code::of_a_pairing(&text) {
            return self.pair_instead(code, out);
        }
        let why = match code::scanned(text) {
            Ok(code) => {
                // A code that was used up still lies before the camera. It isn't another input of the person.
                if self.used.is_none() || code.trace() != self.used {
                    self.look_up(code, out);
                }
                return;
            }
            Err(Foreign::Newer) => Failure::UpdateHere,
            Err(Foreign::OtherUse) => Failure::OtherUse,
            Err(Foreign::NoCode) => Failure::NoCode,
        };
        // The camera reads the same thing many times in a second.
        if !matches!(self.stage, Stage::Entry(Some(note)) if note == why) {
            self.go(Stage::Entry(Some(why)));
        }
    }

    /// The code of a computer that has Alfonso already. This page is over, and the app's own pairing goes on with it.
    fn pair_instead(&mut self, code: PairingCode, out: &mut Vec<Do>) {
        self.leave(out);
        out.push(Do::PairInstead(code));
    }

    fn look_up(&mut self, code: Code, out: &mut Vec<Do>) {
        self.begin(None);
        let number = self.numbers.next();
        out.push(Do::LookUp {
            number,
            find: code.find(),
        });
        self.go(Stage::Looking {
            number,
            until: self.now.saturating_add(LOOKS),
            code,
        });
    }

    fn found(&mut self, number: u64, found: Found, out: &mut Vec<Do>) {
        if !matches!(self.stage, Stage::Looking { number: awaited, .. } if awaited == number) {
            return;
        }
        // The code goes into its only order, or it's gone.
        let stage = std::mem::replace(&mut self.stage, Stage::Entry(None));
        let Stage::Looking { code, .. } = stage else {
            return;
        };
        match found {
            Found::Taken {
                request,
                ends_in_ms,
            } => {
                self.used = code.trace().or(self.used);
                let number = self.numbers.next();
                self.exchange = Some(number);
                out.push(Do::Exchange { number, code });
                self.go(self.exchanging(number, request, ends_in_ms));
            }
            Found::TooOld(who) => {
                self.used = code.trace().or(self.used);
                self.decline(out, None, false);
                self.fail(too_old(who), None);
            }
            Found::TooManyWrong { until } => self.fail((Failure::TooManyWrong, until), None),
            Found::Refused(Refusal::NoRequest) => {
                self.used = code.trace().or(self.used);
                self.begin(Some(Failure::CodeOver));
            }
            Found::Refused(Refusal::ThisComputer) => {
                self.used = code.trace().or(self.used);
                self.begin(Some(Failure::ThisComputer));
            }
            Found::Refused(refusal) => self.fail(failure(refusal), None),
            Found::NoAnswer => self.fail((Failure::NotReached, None), None),
        }
    }

    fn exchanged(&mut self, number: u64, exchanged: Exchanged, out: &mut Vec<Do>) {
        let Stage::Exchanging {
            number: awaited,
            request,
            ends,
            ..
        } = &self.stage
        else {
            return;
        };
        if *awaited != number {
            return;
        }
        let (request, ends) = (request.clone(), *ends);
        let (why, name) = match exchanged {
            Exchanged::Met {
                name,
                member,
                network,
            } => {
                if member == Member::Elsewhere {
                    ((Failure::Elsewhere, None), Some(name))
                } else {
                    return self.met(request, ends, name, member, network, out);
                }
            }
            Exchanged::NoMatch => {
                self.decline(out, Some(request), false);
                return self.begin(Some(Failure::NoMatch));
            }
            Exchanged::Refused(Refusal::ThisComputer) => {
                self.decline(out, Some(request), false);
                return self.begin(Some(Failure::ThisComputer));
            }
            Exchanged::NoAnswer => {
                self.decline(out, Some(request), false);
                return self.begin(Some(Failure::NoAnswer));
            }
            Exchanged::Refused(Refusal::NoRequest) => return self.begin(Some(Failure::CodeOver)),
            Exchanged::TooOld(who) => (too_old(who), None),
            Exchanged::TooManyWrong { until } => ((Failure::TooManyWrong, until), None),
            Exchanged::Refused(refusal) => (failure(refusal), None),
        };
        self.decline(out, Some(request), false);
        self.fail(why, name);
    }

    fn met(
        &mut self,
        request: String,
        ends: Steady,
        name: TheirName,
        member: Member,
        network: Option<Network>,
        out: &mut Vec<Do>,
    ) {
        if let Some(network) = network {
            self.hear(network);
        }
        // Whatever hasn't been said by now is another network.
        let (far, place) = match self.network.take() {
            Some(Network::Same) => (false, Place::default()),
            Some(Network::Other(place)) => (true, place),
            None => (true, Place::default()),
        };
        let ask = Ask {
            request,
            name,
            only_connects: member == Member::Here,
            far,
            computers: Vec::new(),
            apart: Vec::new(),
            replaces: None,
        };
        let asked = Box::new(Asked { ask, place, ends });
        self.prepare(asked, out);
        self.ask_if_ready();
    }

    /// Lets the service say whether it would accept the approval, before a person is asked.
    fn prepare(&mut self, asked: Box<Asked>, out: &mut Vec<Do>) {
        let number = (!asked.ask.only_connects).then(|| self.order_prepare(&asked.ask, out));
        self.go(Stage::Preparing {
            asked,
            number,
            since: self.now,
            until: self.now.saturating_add(LOOKS),
        });
    }

    fn order_prepare(&mut self, ask: &Ask, out: &mut Vec<Do>) -> u64 {
        let number = self.numbers.next();
        out.push(Do::Prepare {
            number,
            request: ask.request.clone(),
            from_other_network: ask.far,
        });
        number
    }

    /// The question comes once the service has agreed and the paired computers are known. From then on its list only gets shorter.
    fn ask_if_ready(&mut self) {
        let Stage::Preparing {
            asked,
            number: None,
            since,
            ..
        } = &self.stage
        else {
            return;
        };
        let Some(paired) = &self.paired else { return };
        let mut asked = asked.clone();
        let prepared = Some(*since);
        for one in paired {
            let listed = Listed {
                key: one.key.clone(),
                name: one.name.clone(),
                on_now: one.on_now,
                asks_there: one.asks_there,
            };
            let ask = &mut asked.ask;
            let is_there = |list: &[Listed]| list.iter().any(|other| other.key == one.key);
            if is_there(&ask.computers) || is_there(&ask.apart) {
                continue;
            }
            if one.same_machine {
                ask.replaces.get_or_insert(listed);
            } else if !one.takes_yes {
                ask.apart.push(listed);
            } else if ask.computers.len() < MOST {
                ask.computers.push(listed);
            }
        }
        self.go(Stage::Question {
            asked,
            armed: None,
            prepared,
            busy: None,
            note: None,
        });
    }

    /// Another network once is another network for good.
    fn hear(&mut self, network: Network) {
        if !matches!(self.network, Some(Network::Other(_))) {
            self.network = Some(network);
        }
    }

    fn network_said(&mut self, network: Network, out: &mut Vec<Do>) {
        match &self.stage {
            Stage::Exchanging { .. } => self.hear(network),
            Stage::Preparing { asked, .. } | Stage::Question { asked, .. } => {
                if let Network::Other(place) = network
                    && !asked.ask.far
                {
                    self.turns_far(place, out);
                }
            }
            // The person's yes is sealed, for what the service had said until then, and nobody can seal another one. The service compares the
            // networks itself before it approves anything.
            _ => {}
        }
    }

    /// It isn't the same network after all, and the person hasn't been asked about that.
    fn turns_far(&mut self, place: Place, out: &mut Vec<Do>) {
        let (mut asked, is_asked) = match &self.stage {
            Stage::Preparing { asked, .. } => (asked.clone(), false),
            Stage::Question { asked, .. } => (asked.clone(), true),
            _ => return,
        };
        (asked.ask.far, asked.place) = (true, place);
        if is_asked {
            self.go(Stage::Question {
                asked,
                armed: None,
                // The service prepared it for the same network.
                prepared: None,
                busy: None,
                note: None,
            });
        } else {
            self.prepare(asked, out);
        }
    }

    /// A computer that isn't paired any more, or can't take the yes any more, leaves the question. None ever comes in.
    fn paired_changed(&mut self) {
        let Some(paired) = &self.paired else { return };
        let find = |key: &str| paired.iter().find(|one| one.key == key);
        if let Stage::Question {
            asked, armed, busy, ..
        } = &mut self.stage
        {
            let ask = &mut asked.ask;
            let before = ask.computers.len() + usize::from(ask.replaces.is_some());
            let (mut apart, mut replaces) = (Vec::new(), None);
            ask.computers.retain(|listed| match find(&listed.key) {
                Some(one) if one.same_machine => {
                    replaces = Some(listed.clone());
                    false
                }
                Some(one) if one.takes_yes => true,
                Some(_) => {
                    apart.push(listed.clone());
                    false
                }
                None => false,
            });
            ask.apart.extend(apart);
            let has_moved = replaces.is_some();
            ask.replaces = ask
                .replaces
                .take()
                .filter(|old| find(&old.key).is_some())
                .or(replaces);
            let after = ask.computers.len() + usize::from(ask.replaces.is_some());
            if has_moved || before != after {
                (*armed, *busy) = (None, None);
                self.turn();
            }
        }
        self.set_says();
    }

    /// Whether one is on, and whether it asks somebody there first, changes only the words beside its name.
    fn set_says(&mut self) {
        let Some(paired) = self.paired.take() else {
            return;
        };
        let asked = match &mut self.stage {
            Stage::Question { asked, .. } => Some(&mut **asked),
            _ => self.agreed_mut(),
        };
        if let Some(asked) = asked {
            for listed in &mut asked.ask.computers {
                let now = paired.iter().find(|one| one.key == listed.key);
                listed.on_now = now.is_some_and(|one| one.on_now);
                listed.asks_there = now.is_some_and(|one| one.asks_there);
            }
        }
        self.paired = Some(paired);
    }

    /// The question stands there again after a press that led to nothing. For another network it begins with the first press.
    fn ask_again(&mut self, why: Option<Failure>) {
        if let Stage::Question {
            armed, busy, note, ..
        } = &mut self.stage
        {
            (*armed, *busy) = (None, None);
            *note = why.map(Text::Failed);
            self.turn();
        }
    }

    fn prepared(&mut self, number: u64, prepared: Prepared, out: &mut Vec<Do>) {
        let (asked, is_pressed) = match &mut self.stage {
            Stage::Preparing {
                asked,
                number: awaited,
                ..
            } if *awaited == Some(number) => {
                if prepared == Prepared::Ready {
                    *awaited = None;
                    return self.ask_if_ready();
                }
                (asked.ask.clone(), false)
            }
            Stage::Question {
                asked,
                busy:
                    Some(Busy::Preparing {
                        number: awaited, ..
                    }),
                ..
            } if *awaited == number => {
                if prepared == Prepared::Ready {
                    return self.check(out);
                }
                (asked.ask.clone(), true)
            }
            _ => return,
        };
        match prepared {
            Prepared::Refused(refusal) => self.service_refused(&asked, refusal, out),
            _ if is_pressed => self.ask_again(Some(Failure::NotReached)),
            _ => self.refuse(out, &asked, (Failure::NotReached, None)),
        }
    }

    /// The service refuses something before the decision has left.
    fn service_refused(&mut self, ask: &Ask, refusal: Refusal, out: &mut Vec<Do>) {
        if refusal == Refusal::NetworkDiffers && !ask.far {
            self.turns_far(Place::default(), out);
        } else if refusal == Refusal::NoRequest {
            self.fail((Failure::TooLong, None), None);
        } else if refusal == Refusal::ThisComputer {
            self.decline(out, Some(ask.request.clone()), false);
            self.begin(Some(Failure::ThisComputer));
        } else {
            self.refuse(out, ask, failure(refusal));
        }
    }

    /// The person said yes to what stands there. What the service has prepared must not be too old for the signature.
    fn agree(&mut self, out: &mut Vec<Do>) {
        let now = self.now;
        let Stage::Question {
            asked, prepared, ..
        } = &self.stage
        else {
            return;
        };
        let is_fresh = prepared.is_some_and(|at| now.saturating_sub(at) <= FRESH);
        if asked.ask.only_connects || is_fresh {
            return self.check(out);
        }
        let ask = asked.ask.clone();
        let number = self.order_prepare(&ask, out);
        if let Stage::Question {
            prepared,
            busy,
            note,
            ..
        } = &mut self.stage
        {
            *prepared = Some(now);
            *busy = Some(Busy::Preparing {
                number,
                until: now.saturating_add(LOOKS),
            });
            *note = None;
            self.turn();
        }
    }

    fn check(&mut self, out: &mut Vec<Do>) {
        let Stage::Question {
            asked, busy, note, ..
        } = &mut self.stage
        else {
            return;
        };
        let number = self.numbers.next();
        out.push(Do::Check {
            number,
            decision: asked.ask.decision(),
        });
        *busy = Some(Busy::Checking { number });
        *note = None;
        self.turn();
    }

    fn checked(&mut self, number: u64, checked: Checked, out: &mut Vec<Do>) {
        let Stage::Question {
            asked,
            prepared,
            busy: Some(Busy::Checking { number: awaited }),
            ..
        } = &mut self.stage
        else {
            return;
        };
        if *awaited != number {
            return;
        }
        match checked {
            Checked::Passed => {
                let asked = asked.clone();
                let number = self.store(out, &asked.ask, Step::Deciding);
                self.go(Stage::StoringDecision {
                    asked,
                    number,
                    until: self.now.saturating_add(RECEIPT),
                });
            }
            Checked::Cancelled => self.ask_again(None),
            Checked::NoAnswer => self.ask_again(Some(Failure::NotReached)),
            Checked::NoScreenLock => self.ask_again(Some(Failure::NoScreenLock)),
            // The person stood before the check for longer than the service waits. The next press asks it anew.
            Checked::Refused(Refusal::ChallengeOver) => {
                *prepared = None;
                self.ask_again(None);
            }
            Checked::Refused(refusal) => {
                let ask = asked.ask.clone();
                self.service_refused(&ask, refusal, out);
            }
        }
    }

    fn stored(&mut self, number: u64, worked: bool, out: &mut Vec<Do>) {
        for one in &mut self.declining {
            one.unstored
                .take_if(|(awaited, _)| worked && *awaited == number);
        }
        let now = self.now;
        if let Stage::Removing { store, .. } = &mut self.stage
            && let Some(again) = store.as_mut().filter(|again| again.is(number))
        {
            if worked {
                *store = None;
            } else {
                again.failed(now);
            }
            return;
        }
        match &self.stage {
            Stage::StoringDecision {
                asked,
                number: awaited,
                ..
            } if *awaited == number => {
                let asked = asked.clone();
                if !worked {
                    return self.give_up(out, &asked, (Failure::NotStoredHere, None));
                }
                let mut send = Again::at_once(self.now);
                let first = self.numbers.next();
                let receipt = self.numbers.next();
                send.goes(first, self.now);
                out.push(Do::Send {
                    number: first,
                    decision: asked.ask.decision(),
                });
                out.push(Do::AwaitReceipt {
                    number: receipt,
                    request: asked.ask.request.clone(),
                });
                self.go(Stage::Sending {
                    asked,
                    until: self.now.saturating_add(RECEIPT),
                    send: Some(send),
                    receipt,
                });
            }
            Stage::StoringReceipt {
                asked,
                number: awaited,
                ..
            } if *awaited == number => {
                let asked = asked.clone();
                if !worked {
                    return self.give_up(out, &asked, (Failure::NotStoredHere, None));
                }
                self.go(Stage::Approving {
                    approve: (!asked.ask.only_connects).then(|| Again::at_once(self.now)),
                    hand_out: Some(Again::at_once(self.now)),
                    unsure: false,
                    slow: false,
                    gives_up: self.now.saturating_add(A_DAY),
                    asked,
                });
            }
            _ => {}
        }
    }

    fn sent(&mut self, number: u64, sent: Sent, out: &mut Vec<Do>) {
        let now = self.now;
        let Stage::Sending { asked, send, .. } = &mut self.stage else {
            return;
        };
        let Some(again) = send.as_mut().filter(|again| again.is(number)) else {
            return;
        };
        match sent {
            Sent::Arrived => *send = None,
            Sent::NoAnswer => again.failed(now),
            Sent::Refused(refusal) if is_passing(refusal) => again.failed(now),
            Sent::Refused(refusal) => {
                let asked = asked.clone();
                let why = if refusal == Refusal::NoRequest {
                    (Failure::TooLong, None)
                } else {
                    failure(refusal)
                };
                self.give_up(out, &asked, why);
            }
        }
    }

    fn receipt(&mut self, number: u64, receipt: Receipt, out: &mut Vec<Do>) {
        let Stage::Sending {
            asked,
            until,
            receipt: awaited,
            ..
        } = &self.stage
        else {
            return;
        };
        if *awaited != number {
            return;
        }
        let asked = asked.clone();
        let is_late = self.now > *until;
        let why = match receipt {
            // The one time that runs out without being asked: a late receipt approves nothing.
            Receipt::Stored if is_late => Self::not_confirmed(&asked.ask),
            Receipt::Stored => {
                let number = self.store(out, &asked.ask, Step::Approving);
                return self.go(Stage::StoringReceipt {
                    asked,
                    number,
                    until: self.now.saturating_add(RECEIPT),
                });
            }
            Receipt::AccountNotAccepted => (Failure::AccountNotAccepted, None),
            Receipt::Storage => (Failure::Storage, None),
            Receipt::Expired => (Failure::TooLong, None),
        };
        self.give_up(out, &asked, why);
    }

    fn approved(&mut self, number: u64, approved: Approved, out: &mut Vec<Do>) {
        let now = self.now;
        // A last look that was under way when the person pressed “Remove”. An end is the service's word, and everything else waits for the
        // answer about taking it back.
        if let Stage::Removing { done, .. } = &self.stage {
            if done.look.as_ref().is_some_and(|look| look.is(number)) {
                match approved {
                    Approved::TakenBack => self.removed(out),
                    Approved::Expired => self.never_came(out),
                    Approved::Ended(reason) => self.approval_ended(reason, out),
                    Approved::Added { .. }
                    | Approved::Refused(_)
                    | Approved::NotSent
                    | Approved::NoAnswer => {}
                }
            }
            return;
        }
        // After a restart, and when the ten minutes are over, the same bytes only tell how it stands.
        if let Stage::Done(done) = &mut self.stage {
            let Some(again) = done.look.as_mut().filter(|again| again.is(number)) else {
                return;
            };
            match approved {
                Approved::Added {
                    works_at,
                    works_in_ms,
                } => {
                    done.look = None;
                    done.wait(works_at, works_in_ms, now);
                    self.turn();
                }
                Approved::TakenBack => self.removed(out),
                Approved::Expired => self.never_came(out),
                Approved::Ended(reason) => self.approval_ended(reason, out),
                Approved::Refused(_) | Approved::NotSent | Approved::NoAnswer => {
                    again.failed(now);
                    done.is_slow = true;
                }
            }
            return;
        }
        let Stage::Approving {
            asked,
            approve,
            hand_out,
            unsure,
            slow,
            gives_up,
        } = &mut self.stage
        else {
            return;
        };
        let Some(again) = approve.as_mut().filter(|again| again.is(number)) else {
            return;
        };
        match approved {
            Approved::Added {
                works_at,
                works_in_ms,
            } => {
                let mut done = Done {
                    asked: (**asked).clone(),
                    works_at: None,
                    waits_until: None,
                    look: None,
                    is_time_over: false,
                    is_slow: false,
                    hand_out: hand_out.take(),
                    gives_up: *gives_up,
                    note: None,
                    taken_in: false,
                    settled: false,
                };
                done.wait(works_at, works_in_ms, now);
                self.is_done(done, out);
            }
            Approved::TakenBack => self.removed(out),
            Approved::Expired => self.never_came(out),
            Approved::Ended(reason) => self.approval_ended(reason, out),
            Approved::NotSent => {
                again.failed(now);
                *slow = true;
            }
            Approved::NoAnswer => {
                again.failed(now);
                (*unsure, *slow) = (true, true);
            }
            // The service gives the same bytes the same answer. So this says that they never counted, whatever became of an earlier try.
            Approved::Refused(Refusal::NoRequest | Refusal::ChallengeOver) => {
                let asked = asked.clone();
                self.give_up(out, &asked, (Failure::TooLong, None));
            }
            // The same holds for this one. The yes was sealed for the same network, and there's no second one.
            Approved::Refused(Refusal::NetworkDiffers) => {
                let asked = asked.clone();
                self.give_up(out, &asked, (Failure::Refused, None));
            }
            Approved::Refused(refusal) if is_passing(refusal) || *unsure => {
                again.failed(now);
                *unsure |= is_unclear(refusal);
                *slow = true;
            }
            Approved::Refused(refusal) => {
                let asked = asked.clone();
                self.give_up(out, &asked, failure(refusal));
            }
        }
    }

    fn handed_out(&mut self, number: u64, sent: Sent, out: &mut Vec<Do>) {
        let now = self.now;
        if let Stage::Done(done) = &mut self.stage {
            let Some(again) = done.hand_out.as_mut().filter(|again| again.is(number)) else {
                return;
            };
            match sent {
                Sent::NoAnswer => again.failed(now),
                Sent::Refused(refusal) if is_passing(refusal) => again.failed(now),
                Sent::Arrived | Sent::Refused(_) => {
                    done.hand_out = None;
                    let (ask, works_at) = (done.asked.ask.clone(), done.works_at);
                    if done.waits_until.is_some() || done.look.is_some() {
                        self.store(
                            out,
                            &ask,
                            Step::Added {
                                works_at,
                                handed_out: true,
                            },
                        );
                    }
                }
            }
            return;
        }
        let Stage::Approving {
            asked,
            hand_out,
            unsure,
            slow,
            gives_up,
            ..
        } = &mut self.stage
        else {
            return;
        };
        let Some(again) = hand_out.as_mut().filter(|again| again.is(number)) else {
            return;
        };
        if !asked.ask.only_connects {
            match sent {
                Sent::NoAnswer => again.failed(now),
                Sent::Refused(refusal) if is_passing(refusal) => again.failed(now),
                Sent::Arrived | Sent::Refused(_) => *hand_out = None,
            }
            return;
        }
        match sent {
            Sent::Arrived => {
                let done = Done {
                    works_at: None,
                    waits_until: asked.ask.far.then(|| now.saturating_add(TEN_MINUTES)),
                    look: None,
                    is_time_over: false,
                    is_slow: false,
                    hand_out: None,
                    gives_up: *gives_up,
                    note: None,
                    taken_in: false,
                    settled: false,
                    asked: (**asked).clone(),
                };
                self.is_done(done, out);
            }
            Sent::NoAnswer => {
                again.failed(now);
                (*unsure, *slow) = (true, true);
            }
            Sent::Refused(Refusal::NoRequest) => {
                let asked = asked.clone();
                self.give_up(out, &asked, (Failure::TooLong, None));
            }
            Sent::Refused(refusal) if is_passing(refusal) || *unsure => {
                again.failed(now);
                *unsure |= is_unclear(refusal);
                *slow = true;
            }
            Sent::Refused(refusal) => {
                let asked = asked.clone();
                self.give_up(out, &asked, failure(refusal));
            }
        }
    }

    fn is_done(&mut self, done: Done, out: &mut Vec<Do>) {
        self.store(
            out,
            &done.asked.ask,
            Step::Added {
                works_at: done.works_at,
                handed_out: done.hand_out.is_none(),
            },
        );
        self.go(Stage::Done(Box::new(done)));
    }

    /// The approval is taken back, here or on another device.
    fn removed(&mut self, out: &mut Vec<Do>) {
        let Some(asked) = self.agreed().cloned() else {
            return;
        };
        self.leaves(out, &asked.ask.request);
        self.go(Stage::Removed(Box::new(asked)));
    }

    /// The new computer had a day to come for its approval, and it didn't.
    fn never_came(&mut self, out: &mut Vec<Do>) {
        let Some(ask) = self.agreed().map(|asked| asked.ask.clone()) else {
            return;
        };
        self.leaves(out, &ask.request);
        self.fail((Failure::TooLong, None), Some(ask.name));
    }

    fn approval_ended(&mut self, reason: Refusal, out: &mut Vec<Do>) {
        let Some(asked) = self.agreed() else { return };
        self.leaves(out, &asked.ask.request);
        let name = asked.ask.name.clone();
        self.go(Stage::ApprovalEnded { reason, name });
    }

    fn leaves(&self, out: &mut Vec<Do>, request: &str) {
        out.push(Do::TakeOut {
            request: request.to_owned(),
        });
        self.forget(out, request);
    }

    fn taken_back(&mut self, number: u64, answer: TakenBack, out: &mut Vec<Do>) {
        let now = self.now;
        let Stage::Removing {
            done,
            again: waits,
            unsure,
            note,
            ..
        } = &mut self.stage
        else {
            return;
        };
        let Some(again) = waits.as_mut().filter(|again| again.is(number)) else {
            return;
        };
        let ask = done.asked.ask.clone();
        let why = match answer {
            TakenBack::Done => return self.removed(out),
            TakenBack::Joined => {
                out.push(Do::TakeIn {
                    request: ask.request.clone(),
                });
                Failure::Joined
            }
            TakenBack::Stopped | TakenBack::NoScreenLock => {
                let why = (answer == TakenBack::NoScreenLock)
                    .then_some(Text::Failed(Failure::NoScreenLock));
                if !*unsure && !self.closed {
                    // Nothing has left this device, and the person looks at the page. So everything is as it was.
                    let mut done = (**done).clone();
                    done.note = why;
                    return self.is_done(done, out);
                }
                (*waits, *note) = (None, why);
                return self.turn();
            }
            TakenBack::NotSent => return again.failed(now),
            TakenBack::NoAnswer => {
                *unsure = true;
                return again.failed(now);
            }
            TakenBack::Refused(refusal)
                if is_passing(refusal) || refusal == Refusal::ChallengeOver =>
            {
                *unsure |= is_unclear(refusal);
                return again.failed(now);
            }
            TakenBack::Refused(_) => Failure::RemovedUnknown,
        };
        self.forget(out, &ask.request);
        self.fail((why, None), Some(ask.name));
    }

    fn declined(&mut self, number: u64, sent: Sent, out: &mut Vec<Do>) {
        let now = self.now;
        let Some(at) = self.declining.iter().position(|one| one.again.is(number)) else {
            return;
        };
        let is_passing = match sent {
            Sent::Arrived => false,
            Sent::NoAnswer => true,
            Sent::Refused(refusal) => is_passing(refusal),
        };
        if is_passing {
            if let Some(one) = self.declining.get_mut(at) {
                one.again.failed(now);
            }
            return;
        }
        let one = self.declining.swap_remove(at);
        if let Some(request) = one.request.filter(|_| one.stored) {
            out.push(Do::Forget { request });
        }
    }

    fn pressed(&mut self, key: ButtonKey, out: &mut Vec<Do>) {
        let page = self.page();
        let stands = [page.main, page.second]
            .into_iter()
            .flatten()
            .any(|button| button.press == key.press && button.works);
        // Somebody who leaves means it, also when the page has just changed. But a no that comes after the yes has left isn't one any more,
        // and then the page stays, so that they see it.
        let leaves = match key.press {
            Press::Cancel | Press::DontAdd | Press::NotNow => matches!(
                self.stage,
                Stage::Looking { .. }
                    | Stage::Exchanging { .. }
                    | Stage::Preparing { .. }
                    | Stage::Question { .. }
            ),
            Press::Close => self.agreed().is_some(),
            _ => false,
        };
        // Only for the page that stands there: a yes that was meant for another one doesn't count, and neither does taking back.
        let is_exact = key.page == self.page;
        if !(stands || leaves) || !(self.first_page..=self.page).contains(&key.page) {
            return;
        }
        match key.press {
            Press::Add | Press::Connect if is_exact => self.agree(out),
            Press::AddAnyway | Press::ConnectAnyway if is_exact => {
                if let Stage::Question { armed, note, .. } = &mut self.stage {
                    *armed = Some(self.now);
                    *note = None;
                    self.turn();
                }
            }
            Press::PressAgainToAdd | Press::PressAgainToConnect if is_exact => {
                if let Stage::Question {
                    armed: Some(at), ..
                } = &self.stage
                    && self.now.saturating_sub(*at) >= APART
                {
                    self.agree(out);
                }
            }
            // It stands where “Close” stood a moment ago.
            Press::Remove if is_exact && self.now.saturating_sub(self.since) >= APART => {
                self.take_back();
            }
            Press::NotMe
            | Press::Add
            | Press::Connect
            | Press::AddAnyway
            | Press::ConnectAnyway
            | Press::PressAgainToAdd
            | Press::PressAgainToConnect
            | Press::Remove
            | Press::Continue => {}
            Press::TypeInstead | Press::TypeCode => {
                self.field = Field::Digits;
                self.begin(None);
            }
            Press::ScanAgain | Press::TypeAgain => self.begin(None),
            Press::Cancel | Press::DontAdd | Press::NotNow | Press::Close | Press::Done => {
                self.leave(out);
                out.push(Do::Close);
            }
            Press::OpenSettings => out.push(Do::OpenSettings),
            Press::OpenComputers => out.push(Do::OpenComputers),
            Press::SignIn => out.push(Do::SignIn),
            Press::Open => {
                if let Some(asked) = self.agreed() {
                    out.push(Do::OpenComputer {
                        request: asked.ask.request.clone(),
                    });
                }
            }
        }
    }

    fn take_back(&mut self) {
        let (done, store, unsure) = match &self.stage {
            Stage::Done(done) => (done.clone(), Some(Again::at_once(self.now)), false),
            // Once more, after a check that was stopped or wasn't possible.
            Stage::Removing {
                done,
                store,
                unsure,
                ..
            } => (done.clone(), store.clone(), *unsure),
            _ => return,
        };
        self.closed = false;
        // The orders to store it and to take it back follow at the end of this call.
        self.go(Stage::Removing {
            done,
            again: Some(Again::at_once(self.now)),
            store,
            unsure,
            note: None,
            gives_up: self.now.saturating_add(A_DAY),
        });
    }

    /// The page goes away. Before the yes that's a no, and after it nothing changes.
    fn leave(&mut self, out: &mut Vec<Do>) {
        self.closed = true;
        let request = match &self.stage {
            Stage::Entry(_) => None,
            Stage::Looking { .. } => Some(None),
            Stage::Exchanging { request, .. } => Some(Some(request.clone())),
            Stage::Preparing { asked, .. } | Stage::Question { asked, .. } => {
                Some(Some(asked.ask.request.clone()))
            }
            _ => return,
        };
        let mut page = self.page();
        for button in [&mut page.main, &mut page.second].into_iter().flatten() {
            button.works = false;
        }
        if let Some(request) = request {
            self.decline(out, request, false);
        }
        self.go(Stage::Shut(Box::new(page)));
    }
}

impl Done {
    /// Takes what the service says about the time until the others let the new computer in.
    fn wait(&mut self, works_at: Millis, works_in_ms: u64, now: Steady) {
        let waits = works_in_ms > 0;
        self.works_at = waits.then_some(works_at);
        self.waits_until = waits.then(|| now.saturating_add(works_in_ms.min(TEN_MINUTES)));
        (self.is_time_over, self.is_slow) = (false, false);
    }
}

fn too_old(who: TooOld) -> (Failure, Option<Millis>) {
    match who {
        TooOld::Here => (Failure::UpdateHere, None),
        TooOld::There => (Failure::UpdateThere, None),
    }
}
