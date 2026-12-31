//! The card on the person's other devices when a computer was added, and its button “That wasn't me: remove it”.

use sentences::Millis;

use crate::{
    Button, ButtonKey, Do, Event, Failure, Look, On, Page, Press, Refusal, Standing, Steady,
    TakenBack, Text, TheirName, Title, adding::empty,
};

/// How long reading may take.
const READS: Steady = 30_000;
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
    /// The card as it came. Everything that leads to nothing leads back here.
    Stands,
    Reading {
        number: u64,
        until: Steady,
    },
    /// The person stands before the check, or the service has been asked.
    TakingBack {
        number: u64,
    },
    /// The service has said that it's gone.
    Removed,
    /// The service doesn't list it any more. That doesn't say that it's gone.
    NotListed,
    Away,
}

/// The card of one new computer that was added on another device. It has the same orders and events as [`Adding`](crate::Adding), and its page
/// has the same words.
#[derive(Debug)]
pub struct Added {
    on: On,
    news: News,
    now: Steady,
    number: u64,
    page: u64,
    since: Steady,
    stage: Stage,
    note: Option<Failure>,
    /// It may have been taken back here already.
    unsure: bool,
    /// The card was put away while it's being taken back.
    away: bool,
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
            note: None,
            unsure: false,
            away: false,
        }
    }

    /// Something happened. Gives what to do now, in this order. Of the events it takes [`Event::Pressed`], [`Event::Closed`],
    /// [`Event::Standing`], [`Event::TakenBack`], [`Event::RemovedElsewhere`] and [`Event::Woke`]. All others change nothing.
    pub fn handle(&mut self, now: Steady, event: Event) -> Vec<Do> {
        self.now = self.now.max(now);
        let mut out = Vec::new();
        match event {
            Event::Woke => {
                if matches!(self.stage, Stage::Reading { until, .. } if self.now >= until) {
                    self.back(Some(Failure::NotReached));
                }
            }
            Event::Pressed(key) => self.pressed(key, &mut out),
            Event::Closed => self.leave(),
            Event::Standing(number, standing) => self.read(number, standing, &mut out),
            Event::TakenBack(number, answer) => self.taken_back(number, answer, &mut out),
            Event::RemovedElsewhere { request } if request == self.news.request => {
                match self.stage {
                    Stage::Reading { .. } | Stage::TakingBack { .. } => self.gone(&mut out),
                    Stage::Stands | Stage::NotListed if self.unsure => self.gone(&mut out),
                    Stage::Stands | Stage::NotListed => {
                        self.take_out(&mut out);
                        out.push(Do::Close);
                        self.go(Stage::Away);
                    }
                    Stage::Removed | Stage::Away => {}
                }
            }
            _ => {}
        }
        out
    }

    /// When to call [`Added::handle`] with [`Event::Woke`], at the latest.
    pub fn wakes_at(&self) -> Option<Steady> {
        match self.stage {
            Stage::Reading { until, .. } => Some(until),
            _ => None,
        }
    }

    /// Whether the card is away and nothing is under way any more.
    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::Away)
    }

    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn go(&mut self, stage: Stage) {
        // An end that nobody sees any more is only an end.
        let is_end = !matches!(stage, Stage::Reading { .. } | Stage::TakingBack { .. });
        self.stage = if self.away && is_end {
            Stage::Away
        } else {
            stage
        };
        self.note = None;
        self.page += 1;
        self.since = self.now;
    }

    /// The card as it was, with what came of the press.
    fn back(&mut self, why: Option<Failure>) {
        self.go(Stage::Stands);
        self.note = why;
    }

    fn take_out(&self, out: &mut Vec<Do>) {
        out.push(Do::TakeOut {
            request: self.news.request.clone(),
        });
    }

    fn gone(&mut self, out: &mut Vec<Do>) {
        self.take_out(out);
        self.go(Stage::Removed);
    }

    fn joined(&mut self, out: &mut Vec<Do>) {
        out.push(Do::OpenRemoval {
            request: self.news.request.clone(),
        });
        self.back(None);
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
                let number = self.next();
                out.push(Do::ReadAdds {
                    number,
                    request: self.news.request.clone(),
                });
                self.go(Stage::Reading {
                    number,
                    until: self.now.saturating_add(READS),
                });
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

    fn leave(&mut self) {
        self.away = true;
        // What the person has begun to take back is brought to its end.
        if !matches!(self.stage, Stage::TakingBack { .. }) {
            self.go(Stage::Away);
        }
    }

    fn read(&mut self, number: u64, standing: Standing, out: &mut Vec<Do>) {
        if !matches!(self.stage, Stage::Reading { number: awaited, .. } if awaited == number) {
            return;
        }
        match standing {
            Standing::Waiting => {
                let number = self.next();
                out.push(Do::TakeBack {
                    number,
                    request: self.news.request.clone(),
                });
                self.go(Stage::TakingBack { number });
            }
            Standing::Joined => self.joined(out),
            Standing::Gone => self.gone(out),
            Standing::NotListed => self.go(Stage::NotListed),
            Standing::Refused(refusal) => self.back(Some(why(refusal))),
            Standing::NoAnswer => self.back(Some(Failure::NotReached)),
        }
    }

    fn taken_back(&mut self, number: u64, answer: TakenBack, out: &mut Vec<Do>) {
        if !matches!(self.stage, Stage::TakingBack { number: awaited } if awaited == number) {
            return;
        }
        match answer {
            TakenBack::Done => self.gone(out),
            TakenBack::Joined => self.joined(out),
            TakenBack::Stopped => self.back(None),
            TakenBack::NoScreenLock => self.back(Some(Failure::NoScreenLock)),
            TakenBack::Refused(Refusal::NoRequest) => self.go(Stage::NotListed),
            TakenBack::Refused(refusal) => {
                self.unsure |= matches!(refusal, Refusal::Busy | Refusal::Unknown);
                self.back(Some(why(refusal)));
            }
            TakenBack::NoAnswer => {
                self.unsure = true;
                self.back(Some(Failure::NotReached));
            }
        }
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
            Stage::Stands | Stage::Reading { .. } | Stage::TakingBack { .. } | Stage::Away => {
                let mut texts = vec![Text::InAccount(self.news.by.clone())];
                texts.extend(self.news.works_at.map(|at| Text::WorksFrom {
                    at,
                    can_remove: false,
                    others: true,
                }));
                Page {
                    title: Title::WasAdded,
                    texts,
                    note: self.note.map(Text::Failed),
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
