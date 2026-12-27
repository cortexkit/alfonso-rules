//! What the things of a chat asked of the app, with the answer each was made
//! with. When an answer changes, only those that asked for it are made again.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use super::super::thing::{Outside, SentHere};
use super::Spot;
use crate::ask_calls::Standing;
use crate::context::MessageState;
use crate::model_names::ModelName;

/// What a question is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum About {
    /// A Fonso's name, by its id.
    Name,
    /// How an ask stands, by its id.
    Standing,
    /// What Magic Context said of a stored message, by its name.
    Mark,
    /// What the app knows of a message of the person's, by its entry's name.
    Sent,
    /// The name held for a model, by its id.
    Model,
    /// What the computer that serves the chat is called.
    Computer,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Question {
    about: About,
    of: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Answer {
    Name(Option<String>),
    Standing(Standing),
    Mark(Option<MessageState>),
    Sent(Option<SentHere>),
    Model(Option<ModelName>),
    Computer(Option<String>),
}

impl Question {
    fn ask(&self, outside: &dyn Outside) -> Answer {
        match self.about {
            About::Name => Answer::Name(outside.name(&self.of)),
            About::Standing => Answer::Standing(outside.standing(&self.of)),
            About::Mark => Answer::Mark(outside.mark(&self.of).cloned()),
            About::Sent => Answer::Sent(outside.sent(&self.of)),
            About::Model => Answer::Model(outside.model(&self.of)),
            About::Computer => Answer::Computer(outside.computer()),
        }
    }
}

/// Every question that was asked, with its last answer and who asked it.
#[derive(Default)]
pub(super) struct Asked(HashMap<Question, (Answer, BTreeSet<Spot>)>);

impl Asked {
    /// Notes what the entry at `spot` asked. Others that were made with
    /// another answer go to `stale`: the app may have changed it and not said
    /// so yet.
    pub fn note(
        &mut self,
        spot: &Spot,
        asked: Vec<(Question, Answer)>,
        stale: &mut BTreeSet<Spot>,
    ) -> Vec<Question> {
        let mut questions = Vec::with_capacity(asked.len());
        for (question, answer) in asked {
            let held = self.0.entry(question.clone());
            let (held, by) = held.or_insert_with(|| (answer.clone(), BTreeSet::new()));
            if *held != answer {
                *held = answer;
                stale.extend(by.iter().filter(|other| *other != spot).cloned());
            }
            by.insert(spot.clone());
            questions.push(question);
        }
        questions
    }

    pub fn forget(&mut self, spot: &Spot, questions: &[Question]) {
        for question in questions {
            if let Some((_, by)) = self.0.get_mut(question) {
                by.remove(spot);
                if by.is_empty() {
                    self.0.remove(question);
                }
            }
        }
    }

    /// Asks again about each of `of`, and gives who was made with another
    /// answer.
    pub fn heard(&mut self, about: About, of: &[&str], outside: &dyn Outside) -> BTreeSet<Spot> {
        let mut stale = BTreeSet::new();
        for of in of {
            let question = Question {
                about,
                of: (*of).to_owned(),
            };
            if let Some(held) = self.0.get_mut(&question) {
                renew(&question, held, outside, &mut stale);
            }
        }
        stale
    }

    /// Asks every question about these once more.
    pub fn again(&mut self, about: &[About], outside: &dyn Outside) -> BTreeSet<Spot> {
        let mut stale = BTreeSet::new();
        for (question, held) in &mut self.0 {
            if about.contains(&question.about) {
                renew(question, held, outside, &mut stale);
            }
        }
        stale
    }
}

fn renew(
    question: &Question,
    (held, by): &mut (Answer, BTreeSet<Spot>),
    outside: &dyn Outside,
    stale: &mut BTreeSet<Spot>,
) {
    let answer = question.ask(outside);
    if *held != answer {
        *held = answer;
        stale.extend(by.iter().cloned());
    }
}

/// The app's answers, noted as they are given.
pub(super) struct Noting<'a> {
    pub outside: &'a dyn Outside,
    pub asked: RefCell<Vec<(Question, Answer)>>,
}

impl Noting<'_> {
    fn note(&self, about: About, of: &str, answer: Answer) {
        let question = Question {
            about,
            of: of.to_owned(),
        };
        self.asked.borrow_mut().push((question, answer));
    }
}

impl Outside for Noting<'_> {
    fn name(&self, agent: &str) -> Option<String> {
        let name = self.outside.name(agent);
        self.note(About::Name, agent, Answer::Name(name.clone()));
        name
    }

    fn standing(&self, ask: &str) -> Standing {
        let standing = self.outside.standing(ask);
        self.note(About::Standing, ask, Answer::Standing(standing.clone()));
        standing
    }

    fn over(&self, ask: &str) {
        self.outside.over(ask);
    }

    fn mark(&self, message: &str) -> Option<&MessageState> {
        let state = self.outside.mark(message);
        self.note(About::Mark, message, Answer::Mark(state.cloned()));
        state
    }

    fn summary(&self, pin: &str) -> Option<&Value> {
        self.outside.summary(pin)
    }

    fn sent(&self, message: &str) -> Option<SentHere> {
        let sent = self.outside.sent(message);
        self.note(About::Sent, message, Answer::Sent(sent.clone()));
        sent
    }

    fn model(&self, id: &str) -> Option<ModelName> {
        let name = self.outside.model(id);
        self.note(About::Model, id, Answer::Model(name.clone()));
        name
    }

    fn computer(&self) -> Option<String> {
        let computer = self.outside.computer();
        self.note(About::Computer, "", Answer::Computer(computer.clone()));
        computer
    }
}
