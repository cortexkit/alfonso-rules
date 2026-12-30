//! The state machine: takes an event, applies it, and says what is to be done.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::phone_signed::{CantSign, Place, ThisComputer, Timing, sign_confirmations};
use phone_approval::{NoCheck, SIGNATURE_WAITS_FOR, SignEnd, SignedLine};

use crate::calls::{self, ForReview};
use crate::choices::Chosen;
use crate::events::{
    Action, Age, ApplyId, AskId, Asked, Call, ComputerName, Ended, Event, Here, Installed, Millis,
    Now, RecordText, Reply, SignId, SignedBytes, TextId, What, Yes,
};
use crate::limits::{ASKING, FIRST_PAUSE, LONGEST_PAUSE, REMEMBERED, REVIEWING, SENDING};
use crate::outcome::{Word, applied, word_of};
use crate::page::{
    ChoicesVersion, Computer, End, Failure, Line, NotSent, Page, Saved, State, TextOf, TextState,
};
use crate::refusal::{Refusal, successor};
use crate::request::{Containers, Record, Request, SignedGrant, Step, room_beside};
use crate::review::{PackageKind, Review};
use crate::sheet::{Held, OpenText, Sheet, Stage};
use crate::texts::{Misfit, Text, TextContent, body, read_files, read_piece, read_source};
use crate::ticks::{Ceremony, Signs};
use crate::turn::Turn;

/// Installing packages from the phone. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Install {
    turn: Turn,
    sheet: Option<Sheet>,
    /// The requests without a last word, and those whose last word the person hasn't seen.
    requests: Vec<Request>,
    /// The questions without an answer.
    questions: Vec<Question>,
    computers: Vec<ComputerName>,
    /// Somebody has said which computers are paired. Until then a list of packages can come before the names.
    knows_computers: bool,
    /// The computers with a session.
    here: BTreeSet<String>,
    /// The number at which the last session with each computer began. Questions with a smaller one were asked before it.
    sessions: BTreeMap<String, u64>,
    /// The computers that have refused [`ForReview::accepting`] in this session. They only get the plain form until the next one,
    /// because they can be a newer version by then.
    older: BTreeSet<String>,
    installed: BTreeMap<String, Installed>,
    /// By how much each computer's clock is ahead, as it was said last.
    clocks: BTreeMap<String, Millis>,
    /// What this phone knows for signatures at each computer.
    signs: BTreeMap<String, Signs>,
}

/// A question that is out.
#[derive(Debug)]
struct Question {
    id: AskId,
    about: About,
    /// After this moment nobody waits for it any more.
    until: Millis,
    /// For one that went out as [`ForReview::accepting`]: both forms, and the time that it gets. So it can go once more in the plain
    /// form if the computer doesn't understand it.
    in_two_forms: Option<(ForReview, Millis)>,
}

/// What a question is about. An answer only counts where it belongs: at the visit that has asked, and at the review that it was asked
/// about.
#[derive(Clone, Debug)]
enum About {
    /// A new review.
    Prepare {
        visit: u64,
        /// The review that it takes the place of at the computer.
        replaces: Option<String>,
    },
    /// The review that has taken the place of the one that was on the page.
    Successor { visit: u64, review: String },
    /// The review of a request that never arrived.
    Again { visit: u64, key: String },
    /// A piece of a program, or a comparison.
    Text {
        visit: u64,
        text: TextId,
        review: String,
        of: TextOf,
        /// How much was here when it was asked for.
        offset: u64,
    },
    /// What the ticks allow for good. Only the answer to the newest one counts.
    Ticks { visit: u64, review: String },
    /// What became of a request. It belongs to no visit.
    Status { key: String },
}

impl About {
    fn visit(&self) -> Option<u64> {
        match self {
            Self::Prepare { visit, .. }
            | Self::Successor { visit, .. }
            | Self::Again { visit, .. }
            | Self::Text { visit, .. }
            | Self::Ticks { visit, .. } => Some(*visit),
            Self::Status { .. } => None,
        }
    }
}

/// A request that the pages of its package show, also when no sheet is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnderWay {
    /// What was tapped.
    pub asked: Asked,
    /// How it stands.
    pub state: State,
    /// It has no last word yet: "Installing…".
    pub is_installing: bool,
}

impl Install {
    /// Begins with the records that the store has kept, each with its name. The computers are asked about them as soon as there's a
    /// session.
    pub fn start(records: Vec<(String, String)>, now: Now) -> (Self, Vec<Action>) {
        let mut install = Self {
            turn: Turn::new(now),
            sheet: None,
            requests: Vec::new(),
            questions: Vec::new(),
            computers: Vec::new(),
            knows_computers: false,
            here: BTreeSet::new(),
            sessions: BTreeMap::new(),
            older: BTreeSet::new(),
            installed: BTreeMap::new(),
            clocks: BTreeMap::new(),
            signs: BTreeMap::new(),
        };
        for (key, text) in records {
            let record = Record::from_text(&key, &text);
            let is_kept = |record: &Record| now.lasting.saturating_sub(record.at) < REMEMBERED;
            match record.filter(is_kept) {
                Some(record) => {
                    let containers = match record.grants.is_empty() {
                        true => Containers::Here(Vec::new()),
                        false => {
                            install.turn.act(Action::FindSigned(key));
                            Containers::NotYet
                        }
                    };
                    install.requests.push(Request {
                        record,
                        last: None,
                        containers,
                        step: Step::DOUBT,
                    });
                }
                // Nobody can say any more what became of it.
                None => install.turn.act(Action::Forget(key)),
            }
        }
        let actions = std::mem::take(&mut install.turn.actions);
        (install, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the last one
    /// counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        let turn = &mut self.turn;
        turn.now = Now {
            steady: turn.now.steady.max(now.steady),
            real: now.real,
            lasting: now.lasting,
        };
        turn.is_tick = event == Event::Tick;
        if let Some(sheet) = &mut self.sheet {
            sheet.is_due(turn);
        }
        self.take(event);
        self.turn.wake = None;
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there's nothing to wait for. Every call of
    /// [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What the sheet shows now. `None` if none is open.
    pub fn page(&self) -> Option<Page> {
        let sheet = self.sheet.as_ref()?;
        let request = match &sheet.stage {
            Stage::Request(key) => self.request(key),
            _ => None,
        };
        let state = match (&sheet.stage, request) {
            (_, Some(request)) => self.state_of(request),
            (Stage::Failed(failure), _) => State::Failed(failure.clone()),
            (Stage::Reviewing, _) => State::Reviewing,
            (Stage::Signing, _) => State::Signing,
            (Stage::Checking | Stage::Request(_), _) => State::Checking,
        };
        let held = sheet.held.as_ref();
        let computer = self.computer(&sheet.asked.computer);
        let is_reviewing = state == State::Reviewing;
        let can_check_again = match &state {
            State::Checking | State::Signing | State::Saving | State::Saved(_) => false,
            State::NoReply { is_asking } => !is_asking,
            State::Failed(Failure::Refused(refusal)) | State::Refused(refusal) => {
                refusal.can_be_checked_again()
            }
            State::Reviewing | State::Failed(_) | State::NeverArrived | State::NotSent(_) => true,
        };
        let signs = self.signs.get(&sheet.asked.computer);
        let room = room_beside(&self.requests);
        let no_yes = (held.filter(|_| is_reviewing)).and_then(|held| {
            let signed = self.signed_before(held);
            held.no_yes(&sheet.asked, &computer.name, signs, signed, room)
        });
        let is_unread = held.is_some_and(|held| held.ticks.have_unread_rows());
        let nothing_else = is_reviewing && no_yes.is_none();
        let end = |held: &Held| match (held.end, held.ticks.last()) {
            (End::At { at: end }, Some(last)) => End::At { at: end.min(last) },
            (end, _) => end,
        };
        Some(Page {
            can_say_yes: nothing_else && !is_unread,
            waits_for_the_end: nothing_else && is_unread,
            no_yes,
            ready_at: sheet.ready_at(),
            yes_ready_at: sheet.yes_ready_at(),
            ticks_allow: held.and_then(|held| held.ticks.shown()),
            permissions: held.and_then(|held| held.permissions(room)),
            rows: held.and_then(|held| held.ticks.rows()),
            asks_twice: held.is_some_and(Held::asks_twice),
            asked: sheet.asked.clone(),
            version: sheet.version,
            choices: sheet.choices,
            review: held.map(|held| held.review.clone()),
            changed: held.and_then(|held| held.changed.clone()),
            choosing: held.map(Held::choosing).unwrap_or_default(),
            choices_are_fixed: held.is_some_and(|held| held.again.is_some()),
            access: held.map(|held| held.access.clone()).unwrap_or_default(),
            end: held.filter(|_| is_reviewing).map(end),
            text: sheet.text_page(),
            can_check_again,
            line: sheet.line.clone(),
            computer,
            state,
        })
    }

    /// Every request that isn't over, and every one whose end nobody has seen. The page of each package looks here.
    pub fn under_way(&self) -> impl Iterator<Item = UnderWay> + '_ {
        self.requests.iter().map(|request| {
            let state = self.state_of(request);
            UnderWay {
                asked: request.record.asked.clone(),
                is_installing: matches!(state, State::Saving | State::NoReply { .. }),
                state,
            }
        })
    }

    fn request(&self, key: &str) -> Option<&Request> {
        self.requests
            .iter()
            .find(|request| request.record.key == key)
    }

    /// The signatures of the request that a yes to this review sends once more.
    fn signed_before(&self, held: &Held) -> Option<&Containers> {
        let request = self.request(held.again.as_deref()?)?;
        Some(&request.containers)
    }

    fn state_of(&self, request: &Request) -> State {
        match &request.step {
            Step::Storing { .. } | Step::Out(_) => State::Saving,
            Step::Doubt { asks, .. } => State::NoReply {
                is_asking: asks.is_some(),
            },
            Step::NeverArrived => State::NeverArrived,
            Step::Refused(refusal) => State::Refused(refusal.clone()),
            Step::NotSent(why) => State::NotSent(*why),
            Step::Saved { since } => {
                let asked = &request.record.asked;
                let computers = self.computers.iter().map(|computer| {
                    let here = self.has(&computer.id, asked, *since);
                    (self.computer(&computer.id), here)
                });
                State::Saved(Saved {
                    version: asked.version.clone(),
                    computers: computers.collect(),
                })
            }
        }
    }

    /// How this computer stands with a package that was installed at this moment.
    fn has(&self, computer: &str, asked: &Asked, since: Millis) -> Here {
        if !self.here.contains(computer) {
            return Here::Offline;
        }
        let list = self
            .installed
            .get(computer)
            .filter(|list| list.asked >= since);
        let mut rows = list.into_iter().flat_map(|list| &list.packages);
        let its = rows.find(|row| {
            row.kind == asked.kind
                && row.name == asked.name
                && row.version == asked.version
                && row.is_selected
        });
        its.map_or(Here::NotKnown, |row| row.state.clone())
    }

    fn computer(&self, id: &str) -> Computer {
        let its = self.computers.iter().find(|computer| computer.id == id);
        let name = its.map(|its| its.name.clone()).unwrap_or_default();
        let glance = |name: &str| name.trim().to_lowercase();
        let mut others = self.computers.iter().filter(|computer| computer.id != id);
        Computer {
            id: id.to_owned(),
            shares_its_name: others.any(|other| glance(&other.name) == glance(&name)),
            name,
        }
    }

    // ---- What happens ----

    fn take(&mut self, event: Event) {
        match event {
            Event::Open(asked) => self.open(asked),
            Event::Close => self.close(),
            Event::Yes(yes) => self.yes(yes),
            Event::Choose {
                version,
                list,
                choice,
                on,
            } => {
                let turn = &mut self.turn;
                if let Some(sheet) = &mut self.sheet
                    && sheet.was_seen(version, turn)
                    && sheet.stage == Stage::Reviewing
                    && let Some(held) = &mut sheet.held
                    && held.again.is_none()
                    && held.chosen.set(&held.review.choices, &list, &choice, on)
                {
                    held.ticks.are_ticked(turn.now.steady);
                    sheet.choices = ChoicesVersion(turn.number());
                    sheet.line = None;
                }
            }
            Event::RowsWereRead(id) => {
                if let Some(held) = self.sheet.as_mut().and_then(|sheet| sheet.held.as_mut()) {
                    held.ticks.rows_were_read(id);
                }
            }
            Event::TickAccess {
                version,
                package,
                on,
            } => {
                let turn = &mut self.turn;
                if let Some(sheet) = &mut self.sheet
                    && sheet.was_seen(version, turn)
                    && sheet.stage == Stage::Reviewing
                    && let Some(held) = &mut sheet.held
                    && !held.is_over
                    && let Some(access) = held
                        .access
                        .iter_mut()
                        .find(|access| access.package == package)
                    && access.ticked != on
                {
                    access.ticked = on;
                    sheet.choices = ChoicesVersion(turn.number());
                    sheet.line = None;
                }
            }
            Event::ReadTicksAgain => self.reads_failed_ticks(),
            Event::Signed(id, end) => self.signed(id, end),
            Event::Signing {
                computer,
                place,
                signing,
            } => {
                let place = *place;
                self.signs.insert(computer, Signs { place, signing });
                self.names_the_ticks();
            }
            Event::CheckAgain => self.check_again(),
            Event::OpenSource { version, package } => {
                self.open_text(version, TextOf::Source { package });
            }
            Event::OpenFiles { version, package } => {
                self.open_text(version, TextOf::Files { package });
            }
            Event::ReadAgain => {
                if let Some(sheet) = &mut self.sheet
                    && let Some(text) = &mut sheet.text
                    && text.state == TextState::Failed
                {
                    text.bytes.clear();
                    self.read_on();
                }
            }
            Event::CloseText => {
                if let Some(sheet) = &mut self.sheet {
                    sheet.text = None;
                }
            }
            Event::Answered(id, reply, age) => self.answered(id, reply, age),
            Event::Kept(key) => self.kept(&key),
            Event::NotKept(key) => {
                if matches!(self.step(&key), Some(Step::Storing { .. })) {
                    self.not_sent(&key, NotSent::NotStored);
                }
            }
            Event::FoundSigned(key, kept) => {
                let mut requests = self.requests.iter_mut();
                if let Some(its) = requests.find(|its| its.record.key == key)
                    && its.containers == Containers::NotYet
                {
                    let kept = kept.as_ref().map(|kept| kept.0.as_str());
                    its.containers = Containers::from_text(kept, its.record.grants.len());
                }
                self.gives_up_without_a_signature();
            }
            Event::Ended(id, end) => self.ended(id, end),
            Event::Computers(computers) => {
                self.computers = computers;
                self.knows_computers = true;
                self.gives_up_the_unpaired();
            }
            Event::Connected(computer, true) => self.is_here(computer),
            Event::Connected(computer, false) => {
                self.here.remove(&computer);
            }
            Event::Installed(list) => {
                let known = self.installed.get(&list.computer);
                // A reading can end after its computer was unpaired. It mustn't come back when that computer is paired again.
                let is_paired = !self.knows_computers
                    || (self.computers.iter()).any(|computer| computer.id == list.computer);
                if is_paired && known.is_none_or(|known| known.asked <= list.asked) {
                    self.installed.insert(list.computer.clone(), list);
                }
            }
            Event::Tick => {}
        }
    }

    fn open(&mut self, asked: Asked) {
        self.close();
        let mut sheet = Sheet::new(asked, &mut self.turn);
        let mut requests = self.requests.iter();
        let its = requests.find(|request| request.record.asked.is_about_the_same(&sheet.asked));
        let Some(its) = its else {
            self.sheet = Some(sheet);
            return self.prepare();
        };
        // First the person hears what became of that one.
        let key = its.record.key.clone();
        sheet.asked = its.record.asked.clone();
        sheet.stage = Stage::Request(key.clone());
        self.sheet = Some(sheet);
        self.ask_status(&key);
    }

    fn close(&mut self) {
        let Some(mut sheet) = self.sheet.take() else {
            return;
        };
        sheet.ends_the_ceremony(&mut self.turn);
        self.questions
            .retain(|question| question.about.visit().is_none());
        // Its end was on the page. One that never arrived is given up with the sheet.
        let keys: Vec<String> = (self.requests.iter())
            .filter(|request| request.step.is_over())
            .filter(|request| request.record.asked.is_about_the_same(&sheet.asked))
            .map(|request| request.record.key.clone())
            .collect();
        for key in keys {
            self.forget(&key);
        }
    }

    /// Lets go of a request, and of its record.
    fn forget(&mut self, key: &str) {
        let before = self.requests.len();
        self.requests.retain(|request| request.record.key != key);
        if self.requests.len() < before {
            self.turn.act(Action::Forget(key.to_owned()));
        }
    }

    fn step(&mut self, key: &str) -> Option<&mut Step> {
        let mut requests = self.requests.iter_mut();
        requests
            .find(|request| request.record.key == key)
            .map(|request| &mut request.step)
    }

    fn goes_to(&mut self, key: &str, step: Step) {
        if let Some(its) = self.step(key) {
            *its = step;
        }
    }

    /// Whether the open sheet shows this request.
    fn shows(&self, key: &str) -> bool {
        (self.sheet.as_ref()).is_some_and(|sheet| sheet.stage == Stage::Request(key.to_owned()))
    }

    fn gives_up_the_unpaired(&mut self) {
        let is_paired = |id: &str| self.computers.iter().any(|computer| computer.id == id);
        let gone: Vec<String> = (self.requests.iter())
            .filter(|request| !is_paired(&request.record.asked.computer))
            .map(|request| request.record.key.clone())
            .collect();
        let is_open = (self.sheet.as_ref()).is_some_and(|sheet| !is_paired(&sheet.asked.computer));
        for key in gone {
            self.forget(&key);
        }
        (self.signs).retain(|id, _| self.computers.iter().any(|computer| computer.id == *id));
        // Paired again, the computer can have other packages. A lost connection alone keeps the list, because it's often short.
        (self.installed).retain(|id, _| self.computers.iter().any(|computer| computer.id == *id));
        if is_open {
            self.close();
        }
    }

    // ---- Questions ----

    fn ask(&mut self, about: About, call: Call, time: Millis) -> AskId {
        let id = self.turn.ask();
        self.turn.act(Action::Ask { id, call, time });
        self.questions.push(Question {
            id,
            about,
            until: self.turn.after(time),
            in_two_forms: None,
        });
        id
    }

    /// Asks for a review, in the form that this computer understands as far as anybody knows.
    fn ask_for_review(&mut self, about: About, forms: ForReview, time: Millis) {
        if self.older.contains(&forms.plain.computer) {
            self.ask(about, forms.plain, time);
            return;
        }
        self.ask(about, forms.accepting.clone(), time);
        if let Some(question) = self.questions.last_mut() {
            question.in_two_forms = Some((forms, time));
        }
    }

    /// Asks for a new review. It takes the place of the last one there, so that nothing can be done with that one any more.
    fn prepare(&mut self) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let replaces = sheet.last_id.clone();
        sheet.lets_go();
        sheet.stage = Stage::Checking;
        let forms = calls::prepare(&sheet.asked, replaces.as_deref());
        let about = About::Prepare {
            visit: sheet.visit,
            replaces,
        };
        self.ask_for_review(about, forms, REVIEWING);
    }

    /// Reads the review that has taken the place of another one, once.
    fn follow(&mut self, review: String) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        if !sheet.gone.contains(&review) {
            sheet.lets_go();
            sheet.stage = Stage::Checking;
            let forms = calls::get(&sheet.asked.computer, &review);
            let visit = sheet.visit;
            self.ask_for_review(About::Successor { visit, review }, forms, ASKING);
        } else {
            sheet.fails(Failure::Refused(Refusal::Replaced));
        }
    }

    /// The button that asks once more. What it does depends on what stands there.
    fn check_again(&mut self) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        sheet.line = None;
        let key = match &sheet.stage {
            Stage::Checking | Stage::Signing => return,
            Stage::Failed(Failure::Refused(refusal)) if !refusal.can_be_checked_again() => return,
            Stage::Failed(_) | Stage::Reviewing => return self.prepare(),
            Stage::Request(key) => key.clone(),
        };
        let Some(request) = self
            .requests
            .iter()
            .find(|request| request.record.key == key)
        else {
            return;
        };
        match &request.step {
            Step::Doubt { .. } => self.ask_status(&key),
            // It would be another request without its signature, so it begins with a new review.
            Step::NeverArrived if request.containers == Containers::Gone => {
                sheet.last_id = Some(request.record.review.clone());
                self.prepare();
            }
            Step::NeverArrived => {
                let review = request.record.review.clone();
                sheet.stage = Stage::Checking;
                sheet.last_id = Some(review.clone());
                let forms = calls::get(&sheet.asked.computer, &review);
                let visit = sheet.visit;
                self.ask_for_review(About::Again { visit, key }, forms, ASKING);
            }
            Step::Refused(refusal) if !refusal.can_be_checked_again() => {}
            Step::Refused(_) | Step::NotSent(_) => {
                sheet.last_id = Some(request.record.review.clone());
                self.forget(&key);
                self.prepare();
            }
            Step::Storing { .. } | Step::Out(_) | Step::Saved { .. } => {}
        }
    }

    fn answered(&mut self, id: AskId, reply: Reply, age: Age) {
        let Some(place) = self.questions.iter().position(|question| question.id == id) else {
            return;
        };
        let Question {
            about,
            in_two_forms,
            ..
        } = self.questions.remove(place);
        let is_its = (self.sheet.as_ref()).is_some_and(|sheet| Some(sheet.visit) == about.visit());
        if let Some((sheet, ahead)) = self.sheet.as_ref().filter(|_| is_its).zip(age.clock_ahead) {
            self.clocks.insert(sheet.asked.computer.clone(), ahead);
        }
        if let Some((forms, time)) = in_two_forms
            && matches!(&reply, Reply::Refused { code, .. } if code == "invalid_params")
        {
            // It has refused before it did anything. If a new session has begun since it was asked, that was the version from before,
            // and nobody knows yet what this one understands.
            let computer = &forms.plain.computer;
            let is_of_this_session =
                (self.sessions.get(computer)).is_none_or(|began| *began < id.0);
            if is_of_this_session {
                self.older.insert(computer.clone());
            }
            return self.ask_for_review(about, forms, time);
        }
        match about {
            About::Status { key } => self.heard_status(&key, id, &reply),
            _ if !is_its => {}
            About::Prepare { replaces, .. } => self.prepared(replaces.is_some(), &reply, age),
            About::Successor { review, .. } => match reply {
                Reply::Answered(body) => self.accept(&body, Some(&review), age),
                Reply::Refused { code, detail } => {
                    self.fails(Failure::Refused(Refusal::read(&code, detail.as_deref())));
                }
                Reply::NoAnswer => self.fails(Failure::NoAnswer),
            },
            About::Again { key, .. } => self.came_back(&key, &reply, age),
            About::Text {
                text,
                review,
                of,
                offset,
                ..
            } => self.text_came(text, &review, &of, offset, reply),
            About::Ticks { review, .. } => self.ticks_came(id, &review, reply),
        }
    }

    fn fails(&mut self, failure: Failure) {
        if let Some(sheet) = &mut self.sheet {
            sheet.fails(failure);
        }
    }

    /// An answer to the wish for a new review.
    ///
    /// Until then, a request that never arrived can still be there for the same package. It's only given up when the computer has put
    /// another review in the place of its own, because from then on it can't be taken any more.
    fn prepared(&mut self, replaced: bool, reply: &Reply, age: Age) {
        let old = self.sheet.as_ref().and_then(|sheet| {
            let mut requests = self.requests.iter();
            requests.find(|request| request.record.asked.is_about_the_same(&sheet.asked))
        });
        let has_left = old.is_some_and(|old| !matches!(old.step, Step::Storing { .. }));
        let old = old.map(|old| old.record.key.clone());
        let (code, detail) = match reply {
            Reply::Answered(body) => {
                if let Some(key) = &old {
                    self.forget(key);
                }
                return self.accept(body, None, age);
            }
            Reply::NoAnswer => return self.fails(Failure::NoAnswer),
            Reply::Refused { code, detail } => (code.as_str(), detail.as_deref()),
        };
        match (code, old, successor(detail)) {
            // It arrived after all, and is being done right now.
            ("review_applying", Some(key), _) if has_left => {
                self.goes_to(&key, Step::DOUBT);
                if let Some(sheet) = &mut self.sheet {
                    sheet.stage = Stage::Request(key.clone());
                }
                self.ask_status(&key);
            }
            ("review_replaced", old, Some(next)) => {
                if let Some(key) = &old {
                    self.forget(key);
                }
                self.follow(next);
            }
            // The last review is over at the computer. There's nothing that a new one could take the place of.
            ("replace_mismatch" | "review_expired" | "review_unknown", ..) if replaced => {
                if let Some(sheet) = &mut self.sheet {
                    sheet.last_id = None;
                }
                self.prepare();
            }
            _ => self.fails(Failure::Refused(Refusal::read(code, detail))),
        }
    }

    /// Reads a review and puts it on the page. `expected` is its number, if it's already known.
    fn accept(&mut self, answer: &[u8], expected: Option<&str>, age: Age) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some(review) = body(answer).and_then(Review::read) else {
            return sheet.fails(Failure::NotReadable);
        };
        if sheet.gone.contains(&review.id) || expected.is_some_and(|id| id != review.id) {
            return sheet.fails(Failure::OldReview);
        }
        let held = Held::new(review, age, None, &self.turn);
        sheet.shows(held, &mut self.turn);
    }

    /// The review of a request that never arrived was asked for. Only if it's still exactly the one that the person said yes to can
    /// the same request go once more.
    fn came_back(&mut self, key: &str, reply: &Reply, age: Age) {
        let Some((sheet, request)) = (self.sheet.as_mut()).zip(
            self.requests
                .iter()
                .find(|request| request.record.key == key),
        ) else {
            return;
        };
        let record = &request.record;
        match reply {
            Reply::NoAnswer => {
                sheet.stage = Stage::Request(key.to_owned());
                sheet.line = Some(Line::NoAnswer);
                return;
            }
            Reply::Answered(answer) => {
                let review = body(answer).and_then(Review::read);
                let same = review.filter(|review| {
                    review.id == record.review
                        && review.digest == record.digest
                        && review.content == record.content
                });
                let held = same.map(|review| {
                    let again = Some(key.to_owned());
                    Held::new(review, age, again, &self.turn)
                });
                // Permissions that no computer takes any more can't go once more, and a new signature would be another request.
                let now = self.turn.now.steady;
                let is_in_time = |held: &Held| {
                    let last = record.deliver_until;
                    last.is_none_or(|last| held.clock.at(now).ms <= last)
                };
                if let Some(mut held) = held.filter(is_in_time) {
                    let lists = &held.review.choices;
                    if let Some(chosen) = Chosen::of_request(lists, &record.selections) {
                        held.chosen = chosen;
                        sheet.shows(held, &mut self.turn);
                        return self.gives_up_without_a_signature();
                    }
                }
            }
            Reply::Refused { .. } => {}
        }
        self.prepare();
    }

    // ---- The yes ----

    fn yes(&mut self, yes: Yes) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let turn = &mut self.turn;
        let its = self
            .computers
            .iter()
            .find(|its| its.id == sheet.asked.computer);
        let name = its.map(|its| its.name.as_str()).unwrap_or_default();
        let is_seen = sheet.stage == Stage::Reviewing
            && sheet.was_seen(yes.version, turn)
            && turn.now.steady >= sheet.yes_ready_at()
            && yes.choices == sheet.choices;
        let signs = self.signs.get(&sheet.asked.computer);
        let Some(held) = sheet.held.as_ref().filter(|_| is_seen) else {
            return;
        };
        let mut requests = self.requests.iter();
        let before = requests.find(|its| Some(its.record.key.as_str()) == held.again.as_deref());
        let signed = before.map(|its| &its.containers);
        let room = room_beside(&self.requests);
        // What the button said has to be what is held, also when a review has come under the finger.
        if held.review.id != yes.review
            || held.review.digest != yes.digest
            || held
                .no_yes(&sheet.asked, name, signs, signed, room)
                .is_some()
            || held.ticks.have_unread_rows()
        {
            return;
        }
        let Some(grants) = held.ticks.grants() else {
            return;
        };
        sheet.line = None;
        sheet.text = None;
        if let Some(key) = held.again.clone() {
            // What was signed for the first try is what goes, so it has to be what is on the page.
            let is_it = before.and_then(|its| held.ticks.were_signed_as(&its.record.grants));
            let is_it = is_it == Some(true) && matches!(signed, Some(Containers::Here(_)));
            if !is_it {
                return self.gives_up_what_was_signed();
            }
            let last = held.last_for_a_yes();
            sheet.stage = Stage::Request(key.clone());
            if let Some(request) = self.requests.iter_mut().find(|its| its.record.key == key) {
                request.last = Some(last);
            }
            return self.sends(&key);
        }
        let is_used = self.requests.iter().any(|request| {
            request.record.key == yes.key || request.record.asked.is_about_the_same(&sheet.asked)
        });
        if is_used || yes.key.is_empty() {
            return;
        }
        if grants.is_empty() {
            return self.writes_down(yes.key, Vec::new(), Vec::new(), None);
        }
        // Nothing leaves without the signature that its ticks need, and nothing is written down before it's there: a record with a yes
        // that nobody has confirmed would be one after a new start, too.
        let Ok(key) = Signs::key(signs).cloned() else {
            return;
        };
        let now = held.clock.at(turn.now.steady);
        let records = match sign_confirmations(&grants, key.fingerprint(), now) {
            Ok(records) => records,
            Err(why) => {
                sheet.line = Some(Line::Signed(match why {
                    CantSign::Time(state) => SignedLine::Time(Timing { state, by: now.by }),
                    _ => SignedLine::CannotBeWritten,
                }));
                return;
            }
        };
        let id = SignId(turn.number());
        turn.act(Action::Sign {
            id,
            bytes: SignedBytes(records.bytes().to_vec()),
        });
        sheet.ceremony = Some(Ceremony {
            id,
            records,
            key,
            sections: held.ticks.sections(),
            request: yes.key,
            shown: held.ticks.shown(),
            until: turn.after(SIGNATURE_WAITS_FOR),
        });
        sheet.stage = Stage::Signing;
    }

    /// Makes the request for what is on the page. It leaves when its record is on the storage.
    fn writes_down(
        &mut self,
        key: String,
        grants: Vec<SignedGrant>,
        containers: Vec<String>,
        deliver_until: Option<Millis>,
    ) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some(held) = &sheet.held else {
            return;
        };
        let record = Record {
            key: key.clone(),
            asked: sheet.asked.clone(),
            review: held.review.id.clone(),
            digest: held.review.digest.clone(),
            content: held.review.content.clone(),
            selections: held.chosen.selections(&held.review.choices),
            grants,
            deliver_until,
            at: self.turn.now.lasting,
        };
        let containers = Containers::Here(containers);
        self.turn.act(Action::Keep {
            key: key.clone(),
            record: RecordText(record.to_text()),
            signed: containers.to_text().map(RecordText),
        });
        self.requests.push(Request {
            record,
            containers,
            last: Some(held.last_for_a_yes()),
            step: Step::Storing { is_spoiled: false },
        });
        sheet.stage = Stage::Request(key);
    }

    /// The end of a signature. One for a yes that doesn't count any more changes nothing.
    fn signed(&mut self, id: SignId, end: SignEnd) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some(ceremony) = sheet.ceremony.take_if(|its| its.id == id) else {
            return;
        };
        sheet.stage = Stage::Reviewing;
        let signature = match end {
            SignEnd::Signature(signature) => signature,
            SignEnd::Cancelled => return sheet.line = Some(Line::NothingApproved),
            SignEnd::NotPossible(why) => return sheet.line = Some(Line::NoCheck(why)),
            SignEnd::KeyGone => return sheet.line = Some(Line::NoCheck(NoCheck::KeyGone)),
        };
        let digests: Vec<String> = ceremony.records.digests().map(str::to_owned).collect();
        let Ok(signed) = (ceremony.records).publish(&signature, &ceremony.key, None) else {
            sheet.line = Some(Line::Signed(SignedLine::WrongSignature));
            return;
        };
        let parts = ceremony.sections.into_iter().zip(signed.ids);
        let grants = parts
            .zip(digests)
            .map(|((section, id), digest)| SignedGrant {
                section,
                id,
                digest,
            });
        let grants = grants.collect();
        let until = Some(signed.deliver_until_ms);
        self.writes_down(ceremony.request, grants, signed.containers, until);
    }

    /// The review of a request is on the page once more, and its signatures can't be read any more. It never goes without them, and new
    /// ones would be another request.
    fn gives_up_without_a_signature(&mut self) {
        let sheet = self.sheet.as_ref();
        let sheet = sheet.filter(|sheet| sheet.stage == Stage::Reviewing);
        let held = sheet.and_then(|sheet| sheet.held.as_ref());
        let signed = held.and_then(|held| self.signed_before(held));
        if signed == Some(&Containers::Gone) {
            self.gives_up_what_was_signed();
        }
    }

    /// Looks whether the yes that is being signed still counts. If it doesn't, Android's prompt has to go.
    fn looks_at_the_ceremony(&mut self) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some(ceremony) = &sheet.ceremony else {
            return;
        };
        let turn = &mut self.turn;
        if sheet.stage != Stage::Signing {
            // Something has taken the review from the page.
            return sheet.ends_the_ceremony(turn);
        }
        let Some(held) = &sheet.held else {
            return;
        };
        let signs = self.signs.get(&sheet.asked.computer);
        if held.is_over || held.ticks.is_over {
            sheet.ends_the_ceremony(turn);
            sheet.stage = Stage::Reviewing;
            self.prepare();
            if let Some(sheet) = &mut self.sheet {
                sheet.line = Some(Line::NotSent(NotSent::Expired));
            }
        } else if held.ticks.shown() != ceremony.shown || Signs::key(signs) != Ok(&ceremony.key) {
            sheet.ends_the_ceremony(turn);
            sheet.stage = Stage::Reviewing;
            sheet.line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
        } else if turn.is_overdue(ceremony.until) {
            sheet.ends_the_ceremony(turn);
            sheet.stage = Stage::Reviewing;
            sheet.line = Some(Line::NothingApproved);
        }
    }

    // ---- What the ticks allow ----

    /// Asks what the ticks allow, when that's due.
    fn asks_for_the_ticks(&mut self) {
        let turn = &mut self.turn;
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let mut computers = self.computers.iter();
        let its = computers.find(|its| its.id == sheet.asked.computer);
        let name = its.map(|its| its.name.as_str()).unwrap_or_default();
        let is_reviewing = sheet.stage == Stage::Reviewing;
        let Some(held) = (sheet.held.as_mut()).filter(|_| is_reviewing) else {
            return;
        };
        if held.is_over {
            return held.ticks.are_not_asked_for();
        }
        let of = held.ticks_to_ask_for(&sheet.asked, name);
        let count = held.permissions(0).map_or(0, |its| its.ticked);
        held.ticks.are_about(of, count, turn.now.steady);
        let Some(selections) = held.ticks.are_due(turn) else {
            return;
        };
        let review = held.review.clone();
        let (id, digest) = (&review.id, &review.digest);
        let call = calls::picked_grants(&sheet.asked.computer, id, digest, &selections);
        let about = About::Ticks {
            visit: sheet.visit,
            review: id.clone(),
        };
        let id = self.ask(about, call, ASKING);
        if let Some(held) = self.sheet.as_mut().and_then(|sheet| sheet.held.as_mut()) {
            held.ticks.are_asked(id);
        }
    }

    /// Asks once more for ticks that couldn't be read.
    fn reads_failed_ticks(&mut self) {
        let now = self.turn.now.steady;
        if let Some(sheet) = &mut self.sheet
            && sheet.stage == Stage::Reviewing
            && let Some(held) = &mut sheet.held
            && held.ticks.have_failed()
        {
            held.ticks.are_read_again(now);
        }
    }

    /// The names of this phone have changed, and those are among the words that are signed.
    fn names_the_ticks(&mut self) {
        if let Some(sheet) = &mut self.sheet
            && let Some(signs) = self.signs.get(&sheet.asked.computer)
            && let Some(held) = &mut sheet.held
        {
            let review = held.review.clone();
            held.ticks
                .are_named_anew(&review, &signs.place, &mut self.turn);
        }
    }

    /// The computer has said what the ticks allow, or why it doesn't.
    fn ticks_came(&mut self, id: AskId, review: &str, reply: Reply) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let computer = &sheet.asked.computer;
        let held = (sheet.held.as_mut()).filter(|held| held.review.id == review);
        let Some(held) = held.filter(|held| held.ticks.have_asked(id)) else {
            return;
        };
        let (code, detail) = match reply {
            Reply::Answered(answer) => {
                let nothing = Place {
                    this_computer: ThisComputer::NotKnown,
                    this_vault: None,
                    own_names: Vec::new(),
                    own_fonsos: Vec::new(),
                };
                let place = self.signs.get(computer).map_or(&nothing, |its| &its.place);
                let review = held.review.clone();
                let clock = held.clock;
                (held.ticks).were_answered(answer, &review, place, clock, &mut self.turn);
                let again = held.again.as_deref();
                let mut requests = self.requests.iter();
                let its = requests.find(|its| Some(its.record.key.as_str()) == again);
                let is_other = its.is_some_and(|its| {
                    held.ticks.were_signed_as(&its.record.grants) == Some(false)
                });
                if is_other {
                    self.gives_up_what_was_signed();
                }
                return;
            }
            Reply::NoAnswer => return held.ticks.fail(),
            Reply::Refused { code, detail } => (code, detail),
        };
        held.ticks.fail();
        // Nothing was asked of it but that, so nothing was installed either. But it can say that the review doesn't hold any more.
        match Refusal::read(&code, detail.as_deref()) {
            Refusal::Expired | Refusal::NotThere => held.is_over = true,
            refusal @ (Refusal::Replaced | Refusal::Changed) => {
                let is_reviewing = sheet.stage == Stage::Reviewing;
                if is_reviewing {
                    self.another_has_its_place(&refusal, detail.as_deref());
                }
            }
            _ => {}
        }
    }

    /// The computer has other permissions behind these ticks than those that were signed for the first try. So it's another
    /// installation, and it begins with a new review.
    fn gives_up_what_was_signed(&mut self) {
        self.prepare();
        if let Some(sheet) = &mut self.sheet {
            sheet.line = Some(Line::ReviewChanged);
        }
    }

    /// The computer has refused the signed permissions, and installed nothing. If the review is still on the page, the ticks are read
    /// again, and only a new yes with a new check goes. Returns whether it is.
    fn reads_other_permissions(&mut self, key: &str) -> bool {
        let now = self.turn.now.steady;
        if self.shows(key)
            && let Some(sheet) = &mut self.sheet
            && let Some(held) = &mut sheet.held
        {
            held.again = None;
            held.ticks.are_read_again(now);
            sheet.stage = Stage::Reviewing;
            sheet.line = Some(Line::PermissionsChanged);
            self.forget(key);
            return true;
        }
        false
    }

    /// The record is on the storage. Before anything leaves, it's looked at once more.
    fn kept(&mut self, key: &str) {
        match self.step(key) {
            Some(Step::Storing { is_spoiled: false }) => self.sends(key),
            Some(Step::Storing { is_spoiled: true }) => {
                // The page has said already why.
                self.forget(key);
            }
            Some(_) => {}
            // It was given up while the storage was busy.
            None => self.turn.act(Action::Forget(key.to_owned())),
        }
    }

    /// The one place from which an installation leaves.
    fn sends(&mut self, key: &str) {
        let turn = &mut self.turn;
        let Some(request) = self.requests.iter_mut().find(|its| its.record.key == key) else {
            return;
        };
        let last = request.last.unwrap_or(turn.now.steady);
        if last <= turn.now.steady {
            return self.not_sent(key, NotSent::Expired);
        }
        let Containers::Here(containers) = &request.containers else {
            // Before a yes counts, they are here.
            return;
        };
        let id = turn.apply();
        let record = &request.record;
        let call = calls::apply(
            &record.asked.computer,
            &record.review,
            &record.digest,
            &record.key,
            &record.selections,
            &record.grants,
            containers,
        );
        let until = turn.after(SENDING).min(last);
        turn.act(Action::Apply { id, call, until });
        request.step = Step::Out(id);
    }

    /// It surely never left the phone. If the review is still on the page, the yes can be given again.
    fn not_sent(&mut self, key: &str, why: NotSent) {
        if self.shows(key)
            && let Some(sheet) = &mut self.sheet
            && let Some(held) = &mut sheet.held
        {
            sheet.stage = Stage::Reviewing;
            sheet.line = Some(Line::NotSent(why));
            // One that goes once more stays what it is: the first try has left, and never arrived.
            if held.again.is_some() {
                return self.goes_to(key, Step::NeverArrived);
            }
            return self.forget(key);
        }
        self.goes_to(key, Step::NotSent(why));
    }

    fn ended(&mut self, id: ApplyId, end: Ended) {
        let is_it = |request: &&Request| matches!(request.step, Step::Out(out) if out == id);
        let Some(request) = self.requests.iter().find(is_it) else {
            return;
        };
        let key = request.record.key.clone();
        match end {
            Ended::Done => self.saved(&key),
            Ended::Answered(body) if applied(&body) => self.saved(&key),
            Ended::NotSent => self.not_sent(&key, NotSent::NoWay),
            Ended::NotStored => self.not_sent(&key, NotSent::NotStored),
            Ended::Refused { code, detail } => self.refused(&key, &code, detail.as_deref()),
            Ended::Answered(_) | Ended::NotKnown => {
                self.goes_to(&key, Step::DOUBT);
                self.ask_status(&key);
            }
        }
    }

    fn saved(&mut self, key: &str) {
        let since = self.turn.now.steady;
        self.goes_to(key, Step::Saved { since });
        if !self.shows(key) {
            // The list of installed packages says it from now on.
            self.forget(key);
        }
    }

    fn refused(&mut self, key: &str, code: &str, detail: Option<&[u8]>) {
        let refusal = Refusal::read(code, detail);
        if !refusal.settles_a_request() {
            self.goes_to(key, Step::DOUBT);
            return self.ask_status(key);
        }
        if refusal == Refusal::OtherPermissions && self.reads_other_permissions(key) {
            return;
        }
        if self.shows(key) && self.another_has_its_place(&refusal, detail) {
            return self.forget(key);
        }
        self.goes_to(key, Step::Refused(refusal));
    }

    /// Goes on with the review that has taken the place of the one on the page, if the refusal names one or brings it along. Returns
    /// whether it does.
    fn another_has_its_place(&mut self, refusal: &Refusal, detail: Option<&[u8]>) -> bool {
        let next = successor(detail).filter(|_| *refusal == Refusal::Replaced);
        // The new review comes with the refusal. That of an approval comes without one.
        let new = detail.filter(|detail| {
            *refusal == Refusal::Changed && body(detail).and_then(Review::read).is_some()
        });
        if next.is_none() && new.is_none() {
            return false;
        }
        if let Some(sheet) = &mut self.sheet {
            sheet.lets_go();
            sheet.line = Some(Line::ReviewChanged);
        }
        if let Some(next) = next {
            self.follow(next);
        } else if let Some(new) = new {
            let computer = (self.sheet.as_ref()).map(|sheet| &sheet.asked.computer);
            let age = Age {
                asked: self.turn.now.steady,
                clock_ahead: computer
                    .and_then(|computer| self.clocks.get(computer))
                    .copied(),
            };
            self.accept(new, None, age);
        }
        true
    }

    // ---- After a lost answer ----

    /// Asks what became of a request, unless somebody is asking already or there's no way.
    ///
    /// One of which the computer has never heard is asked about again, too: it can have been on its way just then, and arrive later. Not
    /// while its review is on the page or on the way there, because a new yes brings the same answer. A review that is
    /// over takes no yes any more, so then it's asked.
    fn ask_status(&mut self, key: &str) {
        let Some(request) = self
            .requests
            .iter()
            .find(|request| request.record.key == key)
        else {
            return;
        };
        let computer = &request.record.asked.computer;
        let held = self.sheet.as_ref().and_then(|sheet| sheet.held.as_ref());
        let is_back = held.is_some_and(|held| held.again.as_deref() == Some(key) && !held.is_over)
            || (self.questions.iter()).any(
                |question| matches!(&question.about, About::Again { key: its, .. } if its == key),
            );
        let tries = match request.step {
            Step::NeverArrived if !is_back && self.here.contains(computer) => 0,
            Step::Doubt {
                asks: None, tries, ..
            } if self.here.contains(computer) => tries,
            _ => return,
        };
        let call = calls::status(computer, key);
        let about = About::Status {
            key: key.to_owned(),
        };
        let id = self.ask(about, call, ASKING);
        let step = Step::Doubt {
            asks: Some(id),
            next: None,
            tries,
        };
        self.goes_to(key, step);
    }

    fn heard_status(&mut self, key: &str, id: AskId, reply: &Reply) {
        let tries = match self.step(key) {
            Some(Step::Doubt {
                asks: Some(asks),
                tries,
                ..
            }) if *asks == id => *tries,
            _ => return,
        };
        let word = match reply {
            Reply::Answered(body) => word_of(body),
            Reply::Refused { .. } | Reply::NoAnswer => Word::NotSaid,
        };
        match word {
            Word::Applied => self.saved(key),
            // What belongs to the code isn't said here, so a review that has changed is read anew when the person asks for it.
            Word::Refused(code) => {
                let refusal = Refusal::read(&code, None);
                if refusal != Refusal::OtherPermissions || !self.reads_other_permissions(key) {
                    self.goes_to(key, Step::Refused(refusal));
                }
            }
            Word::NeverHeardOf => self.goes_to(key, Step::NeverArrived),
            Word::NotSaid => {
                let pause = (FIRST_PAUSE << tries.min(10)).min(LONGEST_PAUSE);
                let step = Step::Doubt {
                    asks: None,
                    next: Some(self.turn.after(pause)),
                    tries: tries.saturating_add(1),
                };
                self.goes_to(key, step);
            }
        }
    }

    /// The way to a computer is there again.
    fn is_here(&mut self, computer: String) {
        self.here.insert(computer.clone());
        self.older.remove(&computer);
        self.sessions.insert(computer.clone(), self.turn.number());
        let keys: Vec<String> = (self.requests.iter())
            .filter(|request| request.record.asked.computer == computer)
            .map(|request| request.record.key.clone())
            .collect();
        for key in keys {
            self.ask_status(&key);
        }
        let waits = (self.sheet.as_ref()).is_some_and(|sheet| {
            sheet.asked.computer == computer && sheet.stage == Stage::Failed(Failure::NoAnswer)
        });
        if waits {
            self.prepare();
        }
        if (self.sheet.as_ref()).is_some_and(|sheet| sheet.asked.computer == computer) {
            self.reads_failed_ticks();
        }
    }

    // ---- Programs and comparisons ----

    fn open_text(&mut self, version: crate::page::Version, of: TextOf) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let can = sheet.was_seen(version, &self.turn)
            && sheet.stage == Stage::Reviewing
            && (sheet.held.as_ref()).is_some_and(|held| match &of {
                TextOf::Source { package } => held.source(package).is_some(),
                TextOf::Files { package } => held.can_compare(package),
            });
        if can {
            sheet.text = Some(OpenText {
                id: self.turn.text(),
                of,
                state: TextState::Loading { here: 0, of: 0 },
                bytes: Vec::new(),
            });
            self.read_on();
        }
    }

    /// Asks for the next piece of the open text.
    fn read_on(&mut self) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some((held, text)) = sheet.held.as_ref().zip(sheet.text.as_mut()) else {
            return;
        };
        let (computer, review) = (&sheet.asked.computer, &held.review.id);
        let offset = text.bytes.len() as u64;
        let (call, whole) = match &text.of {
            TextOf::Source { package } => {
                let Some(source) = held.source(package) else {
                    return;
                };
                let call = calls::source(computer, review, &source.reference, offset);
                (call, source.bytes)
            }
            TextOf::Files { package } => (calls::compare(computer, review, package), 0),
        };
        text.state = TextState::Loading {
            here: offset,
            of: whole,
        };
        let about = About::Text {
            visit: sheet.visit,
            text: text.id,
            review: review.clone(),
            of: text.of.clone(),
            offset,
        };
        self.ask(about, call, ASKING);
    }

    /// A piece of a program or a comparison has come. **What it says about the review counts also when its page was closed.**
    fn text_came(&mut self, id: TextId, review: &str, of: &TextOf, offset: u64, reply: Reply) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let Some(held) = (sheet.held.as_mut()).filter(|held| held.review.id == review) else {
            return;
        };
        // Reopening the same text starts at the same offset, but owns a different request.
        let page = (sheet.text.as_mut()).filter(|text| {
            text.id == id
                && text.of == *of
                && text.bytes.len() as u64 == offset
                && matches!(text.state, TextState::Loading { .. })
        });
        let (TextOf::Source { package } | TextOf::Files { package }) = of;
        let answer = match reply {
            Reply::Answered(answer) => answer,
            Reply::NoAnswer => {
                if let Some(page) = page {
                    page.state = TextState::Failed;
                }
                return;
            }
            Reply::Refused { code, detail } => {
                return match (code.as_str(), successor(detail.as_deref())) {
                    ("review_replaced", Some(next)) => {
                        self.spoils(None);
                        self.follow_after_a_text(next);
                    }
                    ("review_expired", _) => {
                        held.is_over = true;
                        if let Some(page) = page {
                            page.state = TextState::Failed;
                        }
                    }
                    // The review names something that its computer doesn't have in it.
                    ("source_mismatch" | "source_unknown" | "not_in_review", _) => {
                        self.spoils(Some(package.clone()));
                    }
                    _ => {
                        if let Some(page) = page {
                            page.state = TextState::Failed;
                        }
                    }
                };
            }
        };
        let read = match of {
            TextOf::Files { .. } => read_files(&answer, &held.review).map(Some),
            TextOf::Source { package } => {
                let Some(source) = held.source(package).cloned() else {
                    return;
                };
                let Some(page) = &page else {
                    return;
                };
                let piece = read_piece(&answer, &source, &page.bytes);
                piece
                    .map(|piece| {
                        let mut bytes = page.bytes.clone();
                        bytes.extend(piece);
                        (bytes.len() as u64 >= source.bytes, bytes, source)
                    })
                    .and_then(|(is_whole, bytes, source)| match is_whole {
                        true => read_source(bytes, &source).map(|content| Some((content, false))),
                        false => {
                            if let Some(page) = sheet.text.as_mut() {
                                page.bytes = bytes;
                            }
                            Ok(None)
                        }
                    })
            }
        };
        match read {
            Err(Misfit) => self.spoils(Some(package.clone())),
            Ok(None) => self.read_on(),
            Ok(Some((content, hides_a_path))) => {
                held.hides_a_path |= hides_a_path;
                self.shows_text(content, id);
            }
        }
    }

    fn shows_text(&mut self, content: TextContent, id: TextId) {
        let page = self.sheet.as_mut().and_then(|sheet| sheet.text.as_mut());
        if let Some(page) = page.filter(|page| page.id == id) {
            page.state = TextState::Ready;
            page.bytes = Vec::new();
            self.turn.act(Action::ShowText(Box::new(Text {
                id: page.id,
                of: page.of.clone(),
                content,
            })));
        }
    }

    /// Something has shown that the review doesn't hold. A request for it that hasn't left yet never leaves.
    fn spoils(&mut self, package: Option<String>) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        if let Stage::Request(key) = &sheet.stage {
            let key = key.clone();
            match self.requests.iter_mut().find(|its| its.record.key == key) {
                Some(Request {
                    step: Step::Storing { is_spoiled },
                    ..
                }) => *is_spoiled = true,
                // It's out, and the computer has the last word.
                _ => return,
            }
        }
        let package = package.unwrap_or_default();
        sheet.fails(Failure::FileMismatch { package });
    }

    /// Another review has taken the place of the one on the page, and that came out while a text was read.
    fn follow_after_a_text(&mut self, next: String) {
        let is_open = (self.sheet.as_ref()).is_some_and(|sheet| {
            matches!(sheet.stage, Stage::Failed(Failure::FileMismatch { .. }))
        });
        if is_open {
            self.follow(next);
        }
    }

    // ---- The time ----

    fn settle(&mut self) {
        let mut late = Vec::new();
        for question in &self.questions {
            if self.turn.is_overdue(question.until) {
                late.push(question.id);
            }
        }
        for id in late {
            let age = Age {
                asked: self.turn.now.steady,
                clock_ahead: None,
            };
            self.answered(id, Reply::NoAnswer, age);
        }
        let mut due = Vec::new();
        for request in &self.requests {
            if let Step::Doubt {
                asks: None,
                next: Some(next),
                ..
            } = request.step
                && self.here.contains(&request.record.asked.computer)
                && self.turn.has_come(next)
            {
                due.push(request.record.key.clone());
            }
        }
        for key in due {
            self.ask_status(&key);
        }
        if let Some(sheet) = &mut self.sheet {
            sheet.is_due(&mut self.turn);
        }
        self.looks_at_the_ceremony();
        self.asks_for_the_ticks();
        // What has just been asked has an end, too.
        for question in &self.questions {
            let _ = self.turn.is_overdue(question.until);
        }
        let turn = &mut self.turn;
        if let Some(sheet) = &mut self.sheet {
            sheet.is_due(turn);
            let its = self
                .computers
                .iter()
                .find(|its| its.id == sheet.asked.computer);
            let name = its.map(|its| its.name.as_str()).unwrap_or_default();
            let signs = self.signs.get(&sheet.asked.computer);
            let again = sheet.held.as_ref().and_then(|held| held.again.as_deref());
            let mut requests = self.requests.iter();
            let signed = requests.find(|its| Some(its.record.key.as_str()) == again);
            let signed = signed.map(|its| &its.containers);
            sheet.finish(name, signs, signed, room_beside(&self.requests), turn);
        }
    }
}

impl UnderWay {
    /// Whether it's about this package, on this computer if it's an approval.
    pub fn is_about(&self, kind: &PackageKind, name: &str, computer: Option<&str>) -> bool {
        self.asked.kind == *kind
            && self.asked.name == name
            && (self.asked.what != What::ApproveHere
                || computer.is_none_or(|computer| self.asked.computer == computer))
    }
}
