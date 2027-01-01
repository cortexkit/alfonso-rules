//! The card on the person's other devices when a computer was added, and its button “That wasn't me: remove it”.

use sentences::Millis;

use crate::{
    Button, ButtonKey, Do, Event, Failure, Look, On, Page, Press, Refusal, Standing, Steady,
    TakenBack, Text, TheirName, Title, adding::empty, again::Again,
};

/// After that it isn't tried by itself any more.
const A_DAY: Steady = 86_400_000;
/// A press on a new button that stands where another one stood a moment ago isn't meant for it.
const APART: Steady = 500;

/// What the service has said about the new computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    /// Its request.
    pub request: String,
    /// What it calls itself.
    pub name: TheirName,
    /// The name of the device on which somebody said yes.
    pub by: Option<TheirName>,
    /// From when it works with the others, if that isn't over yet.
    pub works_at: Option<Millis>,
}

#[derive(Debug)]
enum Stage {
    /// The card with its button. Everything that isn't known to be over leads back here.
    Stands,
    /// The person has pressed, and the list is read.
    Reading,
    /// The person stands before the check, or the service has been asked.
    TakingBack,
    /// The service has said that it's gone.
    Removed,
    /// The service doesn't list it any more. That doesn't say that it's gone.
    NotListed,
    Away,
}

/// The person has said that it wasn't them, and nobody knows yet that it's over.
#[derive(Debug)]
struct Wanted {
    /// The order whose answer counts, or when the list is read the next time.
    again: Again,
    /// It's tried again by itself. Otherwise the next press decides.
    tries: bool,
    /// Whether the check may come by itself. Not after one that was stopped, that wasn't possible, or that the service refused: then the list
    /// is only read to hear whether it was taken back after all.
    may_check: bool,
    gives_up: Steady,
}

/// The card of one new computer that was added on another device. It has the same orders and events as [`Adding`](crate::Adding), and its page
/// has the same words.
///
/// **After a press on “That wasn't me: remove it” only a known end puts the card away for good:** it's taken back, it has joined, or the
/// account's list doesn't have it any more. Until then it's tried again by itself as long as that can help, and the card says what the person
/// can do. Look at [`Added::is_shown`] after each call, because a card that was closed can come back.
#[derive(Debug)]
pub struct Added {
    on: On,
    news: News,
    now: Steady,
    number: u64,
    page: u64,
    since: Steady,
    stage: Stage,
    wanted: Option<Wanted>,
    /// What came of the last press.
    note: Option<Text>,
    /// It may have been taken back here already.
    unsure: bool,
    /// The card was closed while there was still something to do.
    hidden: bool,
}

impl Added {
    /// The card as it comes.
    pub fn new(on: On, news: News) -> Self {
        Self {
            on,
            news,
            now: 0,
            number: 0,
            page: 1,
            since: 0,
            stage: Stage::Stands,
            wanted: None,
            note: None,
            unsure: false,
            hidden: false,
        }
    }

    /// Something happened. Gives what to do now, in this order. Of the events it takes [`Event::Pressed`], [`Event::Closed`],
    /// [`Event::Standing`], [`Event::TakenBack`], [`Event::RemovedElsewhere`], [`Event::Online`] and [`Event::Woke`]. All others change
    /// nothing.
    pub fn handle(&mut self, now: Steady, event: Event) -> Vec<Do> {
        self.now = self.now.max(now);
        let mut out = Vec::new();
        let woke = matches!(event, Event::Woke);
        match event {
            Event::Online => {
                if let Some(wanted) = self.wanted.as_mut().filter(|wanted| wanted.tries) {
                    wanted.again.is_online(self.now);
                }
            }
            Event::Pressed(key) => self.pressed(key, &mut out),
            Event::Closed => self.leave(),
            Event::Standing(number, standing) => self.read(number, standing, &mut out),
            Event::TakenBack(number, answer) => self.taken_back(number, answer, &mut out),
            Event::RemovedElsewhere { request } if request == self.news.request => {
                match self.stage {
                    Stage::Reading | Stage::TakingBack => self.gone(&mut out),
                    Stage::Stands | Stage::NotListed if self.wanted.is_some() => {
                        self.gone(&mut out);
                    }
                    Stage::Stands | Stage::NotListed => {
                        self.take_out(&mut out);
                        out.push(Do::Close);
                        self.ends(Stage::Away);
                    }
                    Stage::Removed | Stage::Away => {}
                }
            }
            _ => {}
        }
        self.pass(woke, &mut out);
        out
    }

    /// When to call [`Added::handle`] with [`Event::Woke`], at the latest.
    pub fn wakes_at(&self) -> Option<Steady> {
        // A person who stands before the check takes as long as it takes.
        let wanted = self.wanted.as_ref().filter(|wanted| wanted.tries)?;
        (!matches!(self.stage, Stage::TakingBack)).then(|| wanted.again.at().min(wanted.gives_up))
    }

    /// Whether the card is away for good and nothing is under way any more. Until then keep this and its timer, also when the card was closed.
    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::Away)
    }

    /// Whether the card stands there. Ask it after each call of [`Added::handle`], before you carry out the orders, and show or hide the card
    /// by it.
    ///
    /// A card that was closed after the press is only hidden while it's still being taken back. It comes back when it needs the person: a
    /// check comes next, one was stopped or wasn't possible, the service has refused it, or a day has passed without an answer. While the app
    /// isn't in front, answer [`Do::TakeBack`] with [`TakenBack::NotSent`], and show the card once the app is in front again.
    pub fn is_shown(&self) -> bool {
        !self.hidden && !self.is_over()
    }

    fn go(&mut self, stage: Stage) {
        self.stage = stage;
        self.note = None;
        self.page += 1;
        self.since = self.now;
    }

    /// It's known to be over. Nobody has to see that of a card that was closed.
    fn ends(&mut self, stage: Stage) {
        (self.wanted, self.unsure) = (None, false);
        self.go(if self.hidden { Stage::Away } else { stage });
    }

    /// The card with its button, also when it was closed meanwhile, and with what came of the press.
    fn back(&mut self, note: Option<Text>) {
        self.hidden = false;
        self.go(Stage::Stands);
        self.note = note;
    }

    fn take_out(&self, out: &mut Vec<Do>) {
        out.push(Do::TakeOut {
            request: self.news.request.clone(),
        });
    }

    fn gone(&mut self, out: &mut Vec<Do>) {
        self.take_out(out);
        self.ends(Stage::Removed);
    }

    fn joined(&mut self, out: &mut Vec<Do>) {
        out.push(Do::OpenRemoval {
            request: self.news.request.clone(),
        });
        self.ends(Stage::Stands);
    }

    fn pressed(&mut self, key: ButtonKey, out: &mut Vec<Do>) {
        let page = self.page();
        let stands = [page.main, page.second]
            .into_iter()
            .flatten()
            .any(|button| button.key == key && button.works);
        if !stands {
            return;
        }
        match key.press {
            Press::NotMe => {
                self.hidden = false;
                self.wanted = Some(Wanted {
                    again: Again::at_once(self.now),
                    tries: true,
                    may_check: true,
                    gives_up: self.now.saturating_add(A_DAY),
                });
                // The order to read the list follows at the end of this call.
                self.go(Stage::Reading);
            }
            Press::OpenComputers if self.now.saturating_sub(self.since) >= APART => {
                out.push(Do::OpenComputers);
            }
            Press::Done => {
                self.leave();
                out.push(Do::Close);
            }
            _ => {}
        }
    }

    /// The card is closed. That ends nothing that is under way or is tried again by itself. If it only waits for the person, this is their own
    /// end: then nothing may have gone out without an answer, or the day is over and the card says that it isn't known.
    fn leave(&mut self) {
        let goes_on = self.wanted.as_ref().is_some_and(|wanted| wanted.tries);
        if goes_on {
            self.hidden = true;
        } else {
            self.ends(Stage::Away);
        }
    }

    /// Reads the list if it's time for that, and does what follows from the time if the app has asked for it.
    fn pass(&mut self, woke: bool, out: &mut Vec<Do>) {
        let now = self.now;
        let Some(wanted) = self.wanted.as_mut().filter(|wanted| wanted.tries) else {
            return;
        };
        if matches!(self.stage, Stage::TakingBack) {
            return;
        }
        if woke && matches!(self.stage, Stage::Stands) && now >= wanted.gives_up {
            // From here on the card waits for the person.
            wanted.tries = false;
            let note = self.note.take();
            return self.back(note);
        }
        if wanted.again.is_out() {
            if woke && now >= wanted.again.at() {
                self.unread();
            }
        } else if wanted.again.is_due(now, woke) {
            self.number += 1;
            wanted.again.goes(self.number, now);
            out.push(Do::ReadAdds {
                number: self.number,
                request: self.news.request.clone(),
            });
        }
    }

    /// The list couldn't be read. It's read again after a pause.
    fn unread(&mut self) {
        let now = self.now;
        if let Some(wanted) = &mut self.wanted {
            wanted.again.failed(now);
        }
        // What is tried by itself moves nothing, and brings no card back that was closed.
        if matches!(self.stage, Stage::Reading) {
            self.back(Some(Text::Failed(Failure::NotReached)));
        }
    }

    fn read(&mut self, number: u64, standing: Standing, out: &mut Vec<Do>) {
        let now = self.now;
        let by_itself = match self.stage {
            Stage::Reading => false,
            Stage::Stands => true,
            _ => return,
        };
        let Some(wanted) = self
            .wanted
            .as_mut()
            .filter(|wanted| wanted.again.is(number))
        else {
            return;
        };
        match standing {
            Standing::Waiting if wanted.may_check => {
                self.number += 1;
                wanted.again.goes_without_end(self.number);
                out.push(Do::TakeBack {
                    number: self.number,
                    request: self.news.request.clone(),
                });
                // No check stands there without the card that says what it's for.
                (self.hidden, self.unsure) = (false, false);
                self.go(Stage::TakingBack);
            }
            Standing::Waiting => {
                wanted.tries = false;
                self.unsure = false;
                self.back(Some(Text::NotRemovedYet));
            }
            Standing::Joined if wanted.may_check => self.joined(out),
            // The person has stopped it, so no other page opens by itself.
            Standing::Joined => {
                self.hidden = false;
                self.ends(Stage::Stands);
                self.note = Some(Text::Failed(Failure::Joined));
            }
            Standing::Gone => self.gone(out),
            Standing::NotListed => self.ends(Stage::NotListed),
            Standing::Refused(refusal) => {
                // As long as it may have been taken back, only the list can say it.
                wanted.tries = self.unsure;
                wanted.may_check = false;
                wanted.again.failed(now);
                let note = Some(Text::Failed(why(refusal)));
                if !(by_itself && self.unsure && self.note == note) {
                    self.back(note);
                }
            }
            Standing::NoAnswer => self.unread(),
        }
    }

    fn taken_back(&mut self, number: u64, answer: TakenBack, out: &mut Vec<Do>) {
        let now = self.now;
        if !matches!(self.stage, Stage::TakingBack) {
            return;
        }
        let Some(wanted) = self
            .wanted
            .as_mut()
            .filter(|wanted| wanted.again.is(number))
        else {
            return;
        };
        let note = match answer {
            TakenBack::Done => return self.gone(out),
            TakenBack::Joined => return self.joined(out),
            TakenBack::Refused(Refusal::NoRequest) => return self.ends(Stage::NotListed),
            TakenBack::Stopped => {
                wanted.tries = false;
                // Before the eyes of the person the card is as it was. One that comes back says why.
                self.hidden.then_some(Text::NotRemovedYet)
            }
            TakenBack::NoScreenLock => {
                wanted.tries = false;
                Some(Text::Failed(Failure::NoScreenLock))
            }
            TakenBack::Refused(refusal) => {
                self.unsure = matches!(refusal, Refusal::Busy | Refusal::Unknown);
                wanted.tries = self.unsure;
                wanted.may_check = false;
                Some(Text::Failed(why(refusal)))
            }
            TakenBack::NotSent => Some(Text::NotRemovedYet),
            TakenBack::NoAnswer => {
                self.unsure = true;
                Some(Text::Failed(Failure::NotReached))
            }
        };
        wanted.again.failed(now);
        self.back(note);
    }

    /// The card as it stands now, in the form of a page.
    pub fn page(&self) -> Page {
        let button = |press, look, works| {
            Some(Button {
                key: ButtonKey {
                    page: self.page,
                    press,
                },
                press,
                look,
                works,
                checks: false,
            })
        };
        let card = Page {
            name: Some(self.news.name.clone()),
            second: button(Press::Done, Look::Plain, true),
            ..empty(self.on)
        };
        match &self.stage {
            Stage::Removed => Page {
                title: Title::Removed,
                texts: vec![Text::NothingHappened],
                main: button(Press::Done, Look::Strong, true),
                second: None,
                ..card
            },
            Stage::NotListed => Page {
                title: Title::WasAdded,
                texts: vec![Text::Failed(Failure::NotListed)],
                main: button(Press::OpenComputers, Look::Strong, true),
                ..card
            },
            Stage::Stands | Stage::Reading | Stage::TakingBack | Stage::Away => {
                let mut texts = vec![Text::InAccount(self.news.by.clone())];
                texts.extend(self.news.works_at.map(|at| Text::WorksFrom {
                    at,
                    can_remove: false,
                    others: true,
                }));
                if self.unsure {
                    // After the day nothing finds it out by itself any more.
                    let tries = self.wanted.as_ref().is_some_and(|wanted| wanted.tries);
                    texts.push(if tries {
                        Text::MaybeRemoved
                    } else {
                        Text::Failed(Failure::RemovedUnknown)
                    });
                }
                Page {
                    title: Title::WasAdded,
                    texts,
                    note: self.note.clone(),
                    main: button(Press::NotMe, Look::Red, matches!(self.stage, Stage::Stands)),
                    ..card
                }
            }
        }
    }
}

/// The sentences of the page speak of a new code. On this card there's none.
fn why(refusal: Refusal) -> Failure {
    match refusal {
        Refusal::NoKey => Failure::NoKey,
        Refusal::Deleting => Failure::Deleting,
        Refusal::TooOften { .. } => Failure::TooOften,
        Refusal::SignedOut => Failure::SignInFirst,
        _ => Failure::NotNow,
    }
}
