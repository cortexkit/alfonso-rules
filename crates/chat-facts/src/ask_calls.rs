//! What a chat shows of its `ask` calls: how the ask a call filed stands, and the
//! entry a call appended to one.
//!
//! The reads of how an ask ended are `alfonso-wire`'s, which passes this module on
//! under its own.

use chat_words::{Filling, Language, Of, facts, name, text};
use serde::Deserialize;
use serde_json::{Map, Value};

/// Another Fonso that a question went to instead of the person: the one that the
/// asking Fonso reports to. Either part is absent when the service didn't say it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recipient {
    pub agent: Option<String>,
    /// The name it has in the fleet, or else the one in the ask's record.
    pub name: Option<String>,
}

impl Recipient {
    /// The Fonso with id `agent`, before anybody has said its name.
    pub fn of(agent: &str) -> Self {
        Self {
            agent: Some(agent.to_owned()),
            name: None,
        }
    }

    /// The same Fonso by the name that `fleet` has for its id, because the name
    /// in the ask's record can be from before a person changed it.
    pub fn named(&self, fleet: impl Fn(&str) -> Option<String>) -> Self {
        let now = self.agent.as_deref().and_then(fleet);
        Self {
            agent: self.agent.clone(),
            name: now.or_else(|| self.name.clone()),
        }
    }

    fn known(&self) -> Option<Filling> {
        Filling::name(self.name.as_deref()?, Of::Fonso, self.agent.as_deref())
    }

    /// Over the question, once it was asked.
    pub fn asked(&self, language: Language) -> String {
        text(&facts::ask_recipient_asked(language, self.known()))
    }

    /// Under the question, while the Fonso hasn't answered.
    pub fn waits(&self, language: Language) -> String {
        text(&facts::ask_recipient_waits(language, self.known()))
    }

    /// That the Fonso answered.
    pub fn answered(&self, language: Language) -> String {
        text(&facts::ask_recipient_answered(language, None, self.known()))
    }

    /// The line in the opened question that stands where the person would answer
    /// their own. `asker` is the Fonso that asked.
    pub fn not_yours(&self, asker: &str, language: Language) -> String {
        text(&facts::ask_not_yours(
            language,
            name(asker, Of::Fonso),
            self.known(),
        ))
    }
}

/// How an ask that no longer waits on the person ended, as prefrontal's
/// `ask.get` records it, each with when.
#[derive(Clone, Debug, PartialEq)]
pub enum Closing {
    /// It hasn't ended, but another Fonso has it (the ask's [`Recipient`]), so the
    /// person can only read it.
    WithFonso,
    /// The person answered. `delivered` stays false until prefrontal has
    /// handed the answer to the agent.
    Answered { at: i64, delivered: bool },
    /// The person dismissed it, with the note they left, if any.
    Dismissed { at: i64, note: Option<String> },
    /// It was cancelled before the person answered: the work it was for
    /// ended (prefrontal's word for why, as `cause`), or it was cancelled by
    /// its id, which records no cause.
    Cancelled { at: i64, cause: Option<String> },
    /// Its time to answer ran out and the agent went ahead with its default,
    /// `with`.
    Proceeded { at: i64, with: Option<String> },
}

/// An ask of one Alfonso's that no longer waits on the person, as Prefrontal
/// lists it among the Alfonso's details: what it asked, how it ended, the
/// answer Prefrontal stored, and when it closed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ClosedAsk {
    pub id: String,
    pub question: String,
    /// Prefrontal's word for how it ended, `answered`, `dismissed` or
    /// `expired`; a word this app doesn't know is shown as Prefrontal sent it.
    /// Or [`WITH_FONSO`], which is the app's own word.
    pub outcome: String,
    /// Present only when the person answered and Prefrontal stored the answer's
    /// text: the option chosen, their own words, or a form's answers.
    pub answer: Option<String>,
    pub closed_at: i64,
}

/// Stands in [`ClosedAsk::outcome`] for a question that another Fonso has and that
/// hasn't ended. Prefrontal's list of closed asks never says it.
pub const WITH_FONSO: &str = "with_fonso";

/// How an ask a card names ended, as `ask.get` read it.
#[derive(Clone, Debug, PartialEq)]
pub enum Ended {
    Closed {
        closing: Closing,
        /// The answer's text: an option's label, the person's own words, or
        /// a form's answers.
        answer: Option<String>,
        /// The ask's option labels, to tell an option chosen from words.
        options: Vec<String>,
        form: bool,
        /// The Fonso that had the ask when it ended. None when it was the person.
        recipient: Option<Recipient>,
    },
    /// Prefrontal no longer keeps the ask.
    Pruned,
}

/// How an ask card's ask stands, for its one state line.
#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    /// The ask's id, or how it ended, isn't known yet.
    Checking,
    /// The call failed, or its record names no ask: there is nothing to open.
    NotFiled,
    Open,
    /// It waits for the answer of another Fonso, and not for the person.
    With(Recipient),
    Ended(Ended),
}

/// A form's answers, one pair of question and answer for each, from the
/// one text Prefrontal keeps for an answered form: a line for each question,
/// `- <question> [<its id>]: <answer> (answered)`. Shown as that text, an
/// answered form read as a list with its dashes, ids and marks. `None` when
/// any line is not of that shape, so text this app does not know is shown
/// as it is and never half taken apart. The mark "(answered)" is dropped;
/// any other mark at a line's end says something (an answer nobody gave,
/// say) and stays with its answer.
pub fn form_answers(text: &str) -> Option<Vec<(String, String)>> {
    let mut pairs = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let rest = line.strip_prefix("- ")?;
        // The id is the last bracketed word before ": "; a question may
        // itself hold brackets or a colon.
        let (question, answer) = rest.rmatch_indices("]: ").find_map(|(close, _)| {
            let open = rest[..close].rfind(" [")?;
            let id = &rest[open + 2..close];
            let named = id.starts_with(|c: char| c.is_ascii_lowercase())
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            named.then(|| (&rest[..open], &rest[close + 3..]))
        })?;
        let answer = answer.strip_suffix(" (answered)").unwrap_or(answer);
        pairs.push((question.trim().to_string(), answer.trim().to_string()));
    }
    (!pairs.is_empty()).then_some(pairs)
}

impl Standing {
    /// The state line, as the phone words it, and whether it is in the
    /// accent ink that marks an ask waiting on the person.
    pub fn words(&self, language: Language) -> (String, bool) {
        let words = match self {
            Self::Checking => text(&facts::ask_checking(language)),
            Self::NotFiled => text(&facts::ask_not_filed(language)),
            Self::Open => return (text(&facts::ask_open(language)), true),
            Self::With(fonso) => fonso.waits(language),
            Self::Ended(Ended::Pruned) => text(&facts::ask_pruned(language)),
            Self::Ended(Ended::Closed {
                closing,
                answer,
                options,
                form,
                recipient,
            }) => match closing {
                Closing::Answered { .. } => {
                    // The record gives only labels, not a choice ID. Both sides
                    // are the service's original text and neither is translated.
                    let option = answer
                        .as_ref()
                        .filter(|label| !form && options.contains(label))
                        .map(|label| name(label, Of::Other));
                    text(&match recipient {
                        Some(fonso) => {
                            facts::ask_recipient_answered(language, option, fonso.known())
                        }
                        None => facts::ask_person_answered(language, option),
                    })
                }
                Closing::WithFonso => text(&facts::ask_recipient_waits(
                    language,
                    recipient.as_ref().and_then(Recipient::known),
                )),
                Closing::Dismissed { .. } => text(&facts::ask_dismissed(language)),
                Closing::Cancelled { .. } => text(&facts::ask_cancelled(language)),
                Closing::Proceeded { with, .. } => text(&if *form {
                    facts::ask_form_default(language)
                } else {
                    facts::ask_question_default(
                        language,
                        with.as_deref().map(|option| name(option, Of::Other)),
                    )
                }),
            },
        };
        (words, false)
    }

    /// The Fonso that has the ask, or had it when it ended. None when that is the
    /// person, or while it isn't known.
    pub fn recipient(&self) -> Option<&Recipient> {
        match self {
            Self::With(fonso) => Some(fonso),
            Self::Ended(Ended::Closed { recipient, .. }) => recipient.as_ref(),
            _ => None,
        }
    }

    /// The same with the name that `fleet` has for that Fonso now.
    pub fn named(mut self, fleet: impl Fn(&str) -> Option<String>) -> Self {
        match &mut self {
            Self::With(fonso)
            | Self::Ended(Ended::Closed {
                recipient: Some(fonso),
                ..
            }) => *fonso = fonso.named(fleet),
            _ => {}
        }
        self
    }

    /// Whether a press on the card opens its ask: one that waits on the
    /// person or on another Fonso, or one whose ending was read
    /// ([`Ended::Closed`]). Before the
    /// standing is known, when the call filed nothing, and when the ask is
    /// gone ([`Ended::Pruned`]), the card is words, as on the phone.
    pub fn opens(&self) -> bool {
        matches!(
            self,
            Self::Open | Self::With(_) | Self::Ended(Ended::Closed { .. })
        )
    }

    /// The row a closed ask opens from, read only, while the model's list of
    /// closed asks (`Model::closed_asks`) doesn't hold it: what this
    /// standing knows of how the ask ended, under the ask's own `id` and its
    /// `question`. The dialog reads the ask whole once it is open and shows
    /// that in the row's place.
    ///
    /// An ask that stopped waiting between the card's draw and the press has
    /// no known ending yet. Its row says answered, the most common ending,
    /// with no time (`closed_at` 0), until that read lands.
    pub fn closed_row(&self, id: &str, question: &str) -> ClosedAsk {
        let (outcome, answer, closed_at) = match self {
            Self::Ended(Ended::Closed {
                closing, answer, ..
            }) => match closing {
                Closing::Answered { at, .. } => ("answered", answer.clone(), *at),
                Closing::Dismissed { at, .. } | Closing::Cancelled { at, .. } => {
                    ("dismissed", None, *at)
                }
                Closing::Proceeded { at, .. } => ("expired", None, *at),
                Closing::WithFonso => (WITH_FONSO, None, 0),
            },
            Self::With(_) => (WITH_FONSO, None, 0),
            _ => ("answered", None, 0),
        };
        ClosedAsk {
            id: id.to_string(),
            question: question.to_string(),
            outcome: outcome.into(),
            answer,
            closed_at,
        }
    }
}

/// What an agent's append call names. Its text locates the entry in the
/// ask's thread; it is not a message to draw in the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Append<'a> {
    pub id: Option<&'a str>,
    pub text: Option<&'a str>,
    /// The written entry's one-based place in the thread, from the tool
    /// reply, when the chat holds it.
    pub position: Option<usize>,
}

/// Reads an append's destination and text from its input. A failed call
/// wrote nothing, while an input with no ask id still names the action.
pub fn append<'a>(
    tool: &str,
    input: &'a Map<String, Value>,
    output: Option<&str>,
    failed: bool,
) -> Option<Append<'a>> {
    let string = |key| input.get(key).and_then(Value::as_str);
    if failed || tool != "ask" || string("action") != Some("append") {
        return None;
    }
    Some(Append {
        id: string("id").filter(|id| !id.trim().is_empty()),
        text: string("text"),
        position: output.and_then(appended_at),
    })
}

/// The place of the entry an append wrote, from prefrontal's reply to it:
/// "<id> · clarification appended (N thread entries). …", where N is the
/// thread's length right after the write ("entries" for every N, 1
/// included). Prefrontal sends that sentence alone, with no structured
/// member, so the number is read from the words, whether the chat holds the
/// sentence bare or inside the reply's JSON. A reply worded any other way
/// gives no place.
fn appended_at(output: &str) -> Option<usize> {
    const BEFORE: &str = "clarification appended (";
    let rest = &output[output.find(BEFORE)? + BEFORE.len()..];
    let (number, after) = rest.split_at(rest.find(|c: char| !c.is_ascii_digit())?);
    after.strip_prefix(" thread entries")?;
    number.parse().ok().filter(|&at| at > 0)
}

#[cfg(test)]
#[path = "../tests/unit/ask_calls/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/unit/ask_calls/form_answer_tests.rs"]
mod form_answer_tests;
