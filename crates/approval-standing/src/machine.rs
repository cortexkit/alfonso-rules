//! When to ask a computer, which answer counts, and "Ask again".

use crate::standing::{Standing, read};

/// Names one question or one registration. It never comes twice from the same [`PhoneKey`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// The session with the computer, and what the phone is to it. When any of `id`, `pairing`, `account` and `key` changes, everything that was
/// known is forgotten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Another one for each connection.
    pub id: u64,
    /// Which pairing it is. It changes when the two are paired anew.
    pub pairing: String,
    /// Whose account the phone is in.
    pub account: String,
    /// The fingerprint of the phone's present approval key, in 64 small hex digits. `None` as long as it has none.
    pub key: Option<String>,
    /// The session's catalog offers [`STANDING`](crate::STANDING).
    pub offers_standing: bool,
    /// The session's catalog offers [`REGISTER`](crate::REGISTER).
    pub offers_register: bool,
}

/// A page in front that needs the standing. **For every other page, also that of another kind of card, there's none.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Front {
    /// The card of changed settings. `phone_approval::Approval::needs_standing` says whether the open card is one.
    Settings {
        /// The card's id.
        card: String,
    },
    /// "Verify it's you".
    Verify {
        /// The request's id.
        request: String,
    },
    /// The page of the computer, where "Ask again" is.
    Computer,
}

/// What has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The session with this computer as it is now, or `None` without one. To be said whenever anything in it changes.
    Session(Option<Session>),
    /// Which of the pages is in front, or `None` if none is, also because the app itself isn't. The check of the person over the app doesn't
    /// count as going away. The same page said twice in a row is no news.
    Front(Option<Front>),
    /// An [`Action::Read`] has ended. The whole body of the reply, or `None` if the computer refused it or nothing came.
    Answered {
        /// Its number.
        number: Number,
        /// The reply.
        reply: Option<Vec<u8>>,
    },
    /// The person has tapped "Ask again".
    AskAgain,
    /// An [`Action::Register`] has ended. **Each needs one end.**
    Asked {
        /// Its number.
        number: Number,
        /// How it has ended.
        end: AskEnd,
    },
}

/// How a registration has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskEnd {
    /// The computer has the key: it says `already_registered`, or `registered`.
    Sent,
    /// The computer has refused it, or it surely didn't go out.
    Refused,
    /// Nobody knows whether it has arrived.
    Unknown,
}

/// What to do now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Call [`STANDING`](crate::STANDING) with `{}`, and end it with [`Event::Answered`].
    Read {
        /// Its number.
        number: Number,
        /// The session that it goes over, and no other.
        session: u64,
    },
    /// Call [`REGISTER`](crate::REGISTER) with this key, once, and end it with [`Event::Asked`]. It's the phone's present key and never a new one.
    Register {
        /// Its number.
        number: Number,
        /// The session that it goes over, and no other.
        session: u64,
        /// The key's fingerprint.
        key: String,
    },
}

/// What is known now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// How the phone's key stands. When it changes, it goes to `phone-approval` as an event, with the name of this computer.
    pub standing: Standing,
    /// The card on the computer's page. It's there only for [`Standing::NotListed`].
    pub ask_again: Option<AskAgain>,
}

/// The card on the computer's page that says that approvals from this phone don't count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskAgain {
    /// The button can be tapped. Otherwise a tap does nothing.
    pub can_press: bool,
    /// A tap is under way, until the standing was read after it.
    pub is_under_way: bool,
    /// What became of the last tap, if it didn't end well. It's gone with the next tap and when another page comes to the front.
    pub failed: Option<AskFailed>,
}

/// Why a tap on "Ask again" didn't end well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskFailed {
    /// It has changed nothing.
    Refused,
    /// Nobody knows whether it has.
    Unknown,
}

/// A tap on "Ask again".
#[derive(Clone, Copy, Debug)]
enum Ask {
    /// The registration has no end yet.
    UnderWay(Number),
    /// It has ended, and the standing is being read.
    ReadsBack(AskEnd),
}

/// The phone's approval key at one paired computer. See the [crate] for how it's used.
#[derive(Debug, Default)]
pub struct PhoneKey {
    session: Option<Session>,
    front: Option<Front>,
    count: u64,
    standing: Standing,
    /// The newest question without an answer. No other answer counts.
    question: Option<Number>,
    ask: Option<Ask>,
    failed: Option<AskFailed>,
}

impl PhoneKey {
    /// Takes one event and says what to do now.
    pub fn handle(&mut self, event: Event) -> Vec<Action> {
        let action = match event {
            Event::Session(session) => self.session_is(session),
            Event::Front(front) => self.front_is(front),
            Event::Answered { number, reply } => {
                self.answered(number, reply.as_deref());
                None
            }
            Event::AskAgain => self.asks_again(),
            Event::Asked { number, end } => self.asked(number, end),
        };
        action.into_iter().collect()
    }

    /// What is known now.
    pub fn view(&self) -> View {
        let ask_again = (self.standing == Standing::NotListed).then(|| AskAgain {
            can_press: self.registers().is_some(),
            is_under_way: self.ask.is_some(),
            failed: self.failed,
        });
        View {
            standing: self.standing,
            ask_again,
        }
    }

    /// Whether this call may still leave. To be asked right before it does: a session, the phone's key or the question may be another one by
    /// now. A call that may not leave needs no end.
    pub fn may_leave(&self, number: Number) -> bool {
        self.question == Some(number)
            || matches!(self.ask, Some(Ask::UnderWay(its)) if its == number)
    }

    fn session_is(&mut self, session: Option<Session>) -> Option<Action> {
        if self.session == session {
            return None;
        }
        let is_same = match (&self.session, &session) {
            (Some(old), Some(new)) => {
                (old.id, &old.pairing, &old.account, &old.key)
                    == (new.id, &new.pairing, &new.account, &new.key)
            }
            _ => false,
        };
        let could_read = is_same && self.reads().is_some();
        if !is_same {
            self.standing = Standing::NotKnown;
            self.question = None;
            self.ask = None;
            self.failed = None;
        }
        self.session = session;
        if could_read {
            None
        } else {
            self.asks_how_it_stands()
        }
    }

    fn front_is(&mut self, front: Option<Front>) -> Option<Action> {
        if self.front == front {
            return None;
        }
        self.front = front;
        self.failed = None;
        self.asks_how_it_stands()
    }

    /// The session over which the standing can be read.
    fn reads(&self) -> Option<&Session> {
        self.session
            .as_ref()
            .filter(|its| its.offers_standing && its.key.is_some())
    }

    /// Asks how the key stands, if a page needs it and the computer can say it.
    fn asks_how_it_stands(&mut self) -> Option<Action> {
        self.front.as_ref()?;
        let session = self.reads()?.id;
        let number = self.number();
        self.question = Some(number);
        Some(Action::Read { number, session })
    }

    fn answered(&mut self, number: Number, reply: Option<&[u8]>) {
        if self.question != Some(number) {
            return;
        }
        self.question = None;
        let key = self.session.as_ref().and_then(|its| its.key.as_ref());
        let news = reply
            .map(read)
            .filter(|its| its.fingerprint.is_none() || its.fingerprint.as_ref() == key);
        let end = match self.ask {
            Some(Ask::ReadsBack(end)) => Some(end),
            _ => None,
        };
        if let Some(news) = news {
            self.standing = news.standing;
        } else if end == Some(AskEnd::Sent) {
            // What was known is from before the registration, which the computer has taken.
            self.standing = Standing::NotKnown;
        }
        if end.is_some() {
            self.ask = None;
        }
        if self.standing != Standing::NotListed {
            self.failed = None;
        }
    }

    /// With which key "Ask again" would register now, and over which session.
    fn registers(&self) -> Option<(u64, String)> {
        let session = self.session.as_ref().filter(|its| its.offers_register)?;
        let is_free = self.standing == Standing::NotListed && self.ask.is_none();
        is_free.then(|| Some((session.id, session.key.clone()?)))?
    }

    fn asks_again(&mut self) -> Option<Action> {
        let (session, key) = self.registers()?;
        let number = self.number();
        self.ask = Some(Ask::UnderWay(number));
        self.failed = None;
        Some(Action::Register {
            number,
            session,
            key,
        })
    }

    fn asked(&mut self, number: Number, end: AskEnd) -> Option<Action> {
        if !matches!(self.ask, Some(Ask::UnderWay(its)) if its == number) {
            return None;
        }
        // An answer to a question from before this end can't know what it has changed.
        self.question = None;
        let action = self.asks_how_it_stands();
        self.ask = action.as_ref().map(|_| Ask::ReadsBack(end));
        if action.is_none() && end != AskEnd::Refused {
            // No page is in front that needs it, and the next one asks. Until then nobody knows it.
            self.standing = Standing::NotKnown;
        }
        self.failed = match end {
            AskEnd::Refused if self.standing == Standing::NotListed => Some(AskFailed::Refused),
            AskEnd::Unknown if self.standing == Standing::NotListed => Some(AskFailed::Unknown),
            _ => None,
        };
        action
    }

    fn number(&mut self) -> Number {
        self.count = self.count.wrapping_add(1);
        Number(self.count)
    }
}
