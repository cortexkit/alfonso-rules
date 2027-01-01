//! A call of a tool: a row of the Fonso's work, or the card of what it did.

use std::borrow::Cow;

use chat_words::{Filling, steps};

use super::super::commands;
use super::*;
use crate::ask_calls::{self, Closing, Ended, Recipient};
use crate::context::{CallMark, CallName};
use crate::opens;
use crate::resumed;
use crate::rows::ending::unanswered_words;
use crate::rows::fold::lasted;
use crate::rows::items::{
    Arrival, ArrivalReading, AskCard, AskReplyCard, Call, Doing, Note, Opens, Pinned, Resumed,
    ThreadPlace, Tone, Trailing,
};
use crate::rows::tools::{self, Input};
use crate::tool_label::unqualified;
use crate::words::{self, Words};

impl One<'_> {
    pub(super) fn call(&self) -> Made {
        let tool = self.word("tool");
        if tool.is_empty() {
            return self.unsupported();
        }
        let input = self.given();
        let ended = !matches!(self.entry.state, State::Writing | State::Running);
        let failed = self.entry.state == State::Failed;
        let Some(input) = input.as_deref() else {
            if ended {
                return self.work(tool, None, false);
            }
            // A call without its input may still turn out to be a card. It
            // shows once that is known, and never as a row of work first.
            let is_a_room = tool == "room" && self.in_record("action").is_empty();
            let hides = is_a_room || tool == "peer_send" || self.asks(tool, "");
            let mut made = if hides {
                Made::default()
            } else {
                self.work(tool, None, false)
            };
            made.ties.nameless = Some(Nameless { hides });
            return made;
        };
        let action = self.action(input);
        if self.setting.ask_cards && tool == "ask" && action == "append" && !failed {
            return self.added(tool, input);
        }
        if self.asks(tool, action) {
            return self
                .asked(input)
                .unwrap_or_else(|| self.work(tool, Some(input), true));
        }
        if tool == "peer_send" {
            return self.sent(input);
        }
        self.work(tool, Some(input), false)
    }

    /// What the tool was given. None before it has come.
    fn given(&self) -> Option<Cow<'_, Input>> {
        match self.content().get("input").and_then(Value::as_object) {
            Some(input) => Some(Cow::Borrowed(input)),
            None => serde_json::from_str(self.word("arguments"))
                .ok()
                .map(Cow::Owned),
        }
    }

    /// What the tool is asked to do. The record says it of a call whose input was
    /// cut short.
    fn action<'a>(&'a self, input: &'a Input) -> &'a str {
        match word(input, "action") {
            "" => self.in_record("action"),
            action => action,
        }
    }

    /// What the call does, for the one line at the chat's end. A call that stands
    /// in the chat as a card has words for this, too. None when all that is known
    /// is the tool's name.
    pub(super) fn doing(&self) -> Option<String> {
        let tool = unqualified(self.word("tool"));
        let language = self.setting.language;
        let input = self.given();
        match tool {
            "peer_send" => return Some(self.writes_to(&input.unwrap_or_default())),
            "say" => return Some(text(&steps::write_person_now(language))),
            _ => {}
        }
        // Nothing yet says what it does, neither its input nor its record.
        if input.is_none() && self.in_record("action").is_empty() && tools::needs_input(tool) {
            return None;
        }
        let input = input.unwrap_or_default();
        match tool {
            "ask" if matches!(self.action(&input), "" | "create") => {
                return Some(self.asks_whom(&input));
            }
            _ => {}
        }
        // It takes the same input as the other shell.
        let tool = if tool == "powershell" { "bash" } else { tool };
        let name_of = |id: &str| self.outside.name(id);
        let row = tools::row(tool, &input, &self.setting.ask_to, &name_of, language);
        let sum = tools::sum(tool, &input);
        (!tools::only_names(&row, &sum)).then(|| tools::doing(tool, &row, &sum, language))
    }

    /// To whom the Fonso writes a message. The call can name another Fonso by its
    /// id, or only the message it answers. Then its record has the id.
    fn writes_to(&self, input: &Input) -> String {
        let language = self.setting.language;
        let agent = word(input, "agent");
        let ids = [agent, word(input, "agent_id"), self.in_record("toAgent")];
        let known = || ids.into_iter().find_map(|id| self.outside.name(id));
        let is_id = agent
            .strip_prefix("agent_")
            .is_some_and(|rest| rest.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let named = !agent.trim().is_empty() && !is_id;
        let name = named.then(|| agent.to_owned()).or_else(known);
        if name.is_none() && input.contains_key("external") {
            return text(&steps::write_session_now(language));
        }
        let name = name.and_then(|name| Filling::name(&name, Of::Fonso, None));
        text(&steps::write_fonso_now(language, name))
    }

    /// Whom the Fonso asks. The call doesn't say it: the questions of a Fonso that
    /// reports to another one go there first. So until the record is here, nobody
    /// is named.
    fn asks_whom(&self, input: &Input) -> String {
        let language = self.setting.language;
        let fonso = self.in_record("recipientAgent");
        if !fonso.is_empty() {
            let name = self.outside.name(fonso);
            let name = name.and_then(|name| Filling::name(&name, Of::Fonso, None));
            return text(&match name {
                Some(name) => steps::ask_fonso_now(language, Some(name)),
                None => steps::ask_another_fonso_now(language),
            });
        }
        if self.setting.ask_to == AskTo::Person && self.in_record("askId").is_empty() {
            return text(&steps::ask_question_now(language));
        }
        let name_of = |id: &str| self.outside.name(id);
        let row = tools::row("ask", input, &self.setting.ask_to, &name_of, language);
        tools::doing("ask", &row, &tools::sum("ask", input), language)
    }

    fn call_key(&self) -> Option<&str> {
        Some(self.word("callKey")).filter(|key| !key.is_empty())
    }

    /// A word of the call's record. Empty while there is none.
    fn in_record(&self, name: &str) -> &str {
        let record = record(self.entry).and_then(Value::as_object);
        record.map_or("", |record| word(record, name))
    }

    fn millis(&self, name: &str) -> Option<i64> {
        millis(self.content().get(name)?)
    }

    /// Whether the call puts a question to the person, where the chat shows
    /// those as cards.
    fn asks(&self, tool: &str, action: &str) -> bool {
        let filed = self.content().get("ask");
        let filed = filed.is_some_and(|ask| !matches!(ask, Value::Null | Value::Bool(false)));
        self.setting.ask_cards && (filed || tool == "ask" && matches!(action, "" | "create"))
    }

    /// The card of the ask that the call filed. None when it filed none: the
    /// tool turned it away, and the Fonso most often asks again right after.
    fn asked(&self, input: &Input) -> Option<Made> {
        let failed = self.entry.state == State::Failed;
        let named = [self.in_record("askId"), self.word("ask")];
        let ask = named.into_iter().find(|ask| !ask.is_empty());
        let standing = match ask {
            _ if failed => Standing::NotFiled,
            Some(ask) => self.outside.standing(ask),
            None if record(self.entry).is_some() => Standing::NotFiled,
            None => Standing::Checking,
        };
        if standing == Standing::NotFiled {
            return None;
        }
        let standing = standing.named(|agent| self.outside.name(agent));
        if let Standing::With(_) = &standing
            && let Some(ask) = ask
            && self
                .content()
                .get("completion")
                .is_some_and(Value::is_object)
        {
            self.outside.over(ask);
        }
        // The record says whom the call asked first, and the ask itself who has it
        // now: the Fonso can have passed it on to the person since.
        let first = Some(self.in_record("recipientAgent"));
        let first = first.filter(|agent| standing == Standing::Checking && !agent.is_empty());
        let recipient = standing.recipient().cloned().or_else(|| {
            let fonso = Recipient::of(first?);
            Some(fonso.named(|agent| self.outside.name(agent)))
        });
        let question = [word(input, "question"), word(input, "title")]
            .into_iter()
            .find(|question| !question.is_empty())
            .map_or_else(
                || text(&list::ask_name_missing(self.setting.language)),
                str::to_owned,
            );
        let questions = input.get("questions").and_then(Value::as_array);
        let questions = questions.map(|questions| questions.len() as u64);
        let questions = questions.or_else(|| {
            let form = record(self.entry)?.get("formQuestions")?;
            form.as_u64()
        });
        let questions = questions.unwrap_or_default();
        let opens = ask.filter(|_| standing.opens());
        let opens = opens.map(|ask| opened(&standing, ask, &question));
        let card = AskCard {
            id: self.key.clone(),
            opens,
            wake_words: None,
            question,
            recipient: recipient.clone(),
            stub: false,
            count: (questions > 1)
                .then(|| text(&list::ask_part_count(self.setting.language, questions))),
            answers: answers(&standing, self.setting.language),
            open: match standing {
                Standing::Open => Some(true),
                Standing::With(_) | Standing::Ended(_) => Some(false),
                _ => None,
            },
            stands: match standing {
                // Until more is known, only that the Fonso asked. Where the record
                // says whom, the heading has said so already.
                Standing::Checking if recipient.is_some() => String::new(),
                Standing::Checking => text(&list::ask_filed(self.setting.language)),
                standing => standing.words(self.setting.language).0,
            },
        };
        let mut made = Made::from(Item::Ask(card));
        made.ties.ask = ask.map(|id| Ask {
            id: id.to_owned(),
            does: Does::Asks,
        });
        Some(made)
    }

    /// An entry the Fonso added to an ask: a pointer to it in the ask.
    fn added(&self, tool: &str, input: &Input) -> Made {
        // The input can be cut short, and the entry is found by its text.
        let is_cut = self.content().get("argumentsTruncated") == Some(&Value::Bool(true));
        let whole = (!is_cut).then(|| self.word("arguments"));
        let whole = whole.and_then(|json| serde_json::from_str::<Input>(json).ok());
        let Some(added) = ask_calls::append(tool, whole.as_ref().unwrap_or(input), None, false)
        else {
            return self.work(tool, Some(input), false);
        };
        let ask = added.id.map(str::to_owned);
        let mut made = Made::from(Item::AskReply(AskReplyCard {
            id: self.key.clone(),
            ask: ask.clone(),
            place: ThreadPlace {
                text: added.text.map(str::to_owned),
                position: added.position,
                at_ms: self.began(),
            },
            earlier: None,
        }));
        made.ties.ask = ask.map(|id| Ask {
            id,
            does: Does::Adds,
        });
        made
    }

    fn began(&self) -> i64 {
        let began = self.millis("startedAtMs").or(self.entry.at_ms);
        began.unwrap_or_default()
    }

    /// A message to another Fonso, as its card.
    fn sent(&self, input: &Input) -> Made {
        let failed = self.entry.state == State::Failed;
        let (name, by_id) = (word(input, "agent"), word(input, "agent_id"));
        let went = self.in_record("toAgent");
        let named = |name: String, id: Option<&str>| {
            Some(Party::Alfonso {
                name,
                id: id.map(str::to_owned),
            })
        };
        let to = if !name.is_empty() {
            named(name.to_owned(), None)
        } else if !by_id.is_empty() {
            let name = self.outside.name(by_id);
            named(name.unwrap_or_else(|| by_id.to_owned()), None)
        } else if input.contains_key("external") {
            named(text(&list::another_session(self.setting.language)), None)
        } else if failed || went.is_empty() {
            None
        } else {
            // It answers a message and names nobody. The record names the
            // Fonso by its id, which says nothing to the person: until its
            // name is known, the card says nobody.
            let name = self.outside.name(went);
            name.and_then(|name| named(name, Some(went)))
        };
        let opens = match &to {
            // A message that was turned away reached nobody, so its card
            // opens its own words and no conversation. So does one of which
            // isn't known yet whom it reached.
            Some(Party::Alfonso { name, .. }) if !failed => opens::Opens::Sent {
                to: Some(name.clone()),
                message: Some(self.in_record("messageId"))
                    .filter(|message| !message.is_empty())
                    .map(str::to_owned),
            },
            _ => opens::Opens::Words,
        };
        let message = word(input, "message");
        Item::Message(Arrival {
            id: self.key.clone(),
            reading: Arc::new(ArrivalReading {
                opens,
                body: Some(words::Body::Text(Words::whole(message))),
                ..ArrivalReading::default()
            }),
            from: Party::Alfonso {
                name: self.setting.speaker.clone(),
                id: None,
            },
            to,
            subject: None,
            lead: None,
            text: preview(message),
            time: self.setting.clock(Some(self.began())),
            urgent: word(input, "urgency") == "high",
            ended: None,
            status: None,
        })
        .into()
    }

    /// A row of the Fonso's work. `not_filed`: it was to ask the person
    /// something, and no ask came of it. `input` is None while it's being written.
    fn work(&self, tool: &str, input: Option<&Input>, not_filed: bool) -> Made {
        let message = self.entry.message.as_deref();
        let state = message.and_then(|message| self.outside.mark(message));
        let id = self.entry.content.get("callId").and_then(Value::as_str);
        let part = self.entry.part.as_deref();
        let mark: Option<CallMark> = state.and_then(|state| state.call_mark(CallName { part, id }));
        let name_of = |id: &str| self.outside.name(id);
        let language = self.setting.language;
        let is_over = !matches!(self.entry.state, State::Writing | State::Running);
        let ask_to = &self.setting.ask_to;
        let row = match input {
            Some(input) => tools::row(tool, input, ask_to, &name_of, language),
            None => tools::row_without_input(tool, is_over, ask_to, language),
        };
        // The view of a tool would take an input that isn't here for an empty one, and say what that does.
        let has_view = input.is_some() || is_over;
        let nothing = Input::default();
        let input = input.unwrap_or(&nothing);
        let sum = tools::sum(tool, input);
        let call_key = self.call_key();
        let pin = Some(self.word("schemaPin")).filter(|pin| !pin.is_empty() && has_view);
        let running = self.entry.state == State::Running;
        let failed = self.entry.state == State::Failed;
        let doing = running.then(|| Doing {
            key: call_key.map(str::to_owned),
            only_names: tools::only_names(&row, &sum),
            words: tools::doing(tool, &row, &sum, language),
        });
        let muted = |words: String| Some(Trailing::Text(Note::new(words, Tone::Muted)));
        let trailing = match self.entry.state {
            State::Running => Some(Trailing::Running { elapsed: None }),
            State::Unanswered => muted(self.unanswered()),
            State::Failed => Some(Trailing::Text(Note::new(
                text(&chat_words::rows::call_failed(language)),
                Tone::Danger,
            ))),
            _ if not_filed => muted(text(&list::ask_not_filed(language))),
            _ => row.trailing,
        };
        let (began, ended) = (self.millis("startedAtMs"), self.millis("finishedAtMs"));
        let mut made = Made::from(items::Entry::Call(Call {
            id: self.key.clone(),
            group: tools::kind(tool, input),
            icon: row.icon,
            title: row.title,
            subtitle: row.subtitle,
            mono: row.mono,
            cut_middle: row.cut_middle,
            failed,
            stamped: mark.is_some_and(|mark| mark.stamp.is_some()),
            dropped: mark.is_some_and(|mark| mark.dropped),
            not_sent: mark.is_some_and(|mark| mark.not_sent),
            trailing,
            body: row.body,
            preview: None,
            took: match (began, ended) {
                (Some(began), Some(ended)) if ended >= began => {
                    lasted(ended.saturating_sub(began), language)
                }
                _ => String::new(),
            },
            tokens: mark.and_then(|mark| mark.tokens),
            at: began.unwrap_or_default(),
            end: ended.unwrap_or_default(),
            sum: Some(sum),
            doing,
            resumed: self.resumed(tool, input).map(Arc::new),
            pinned: call_key.zip(pin).map(|(key, pin)| {
                Arc::new(Pinned {
                    tool: tool.to_owned(),
                    key: key.to_owned(),
                    pin: pin.to_owned(),
                })
            }),
        }));
        if self.setting.names_commands {
            made.ties.began = commands::began(self.entry);
            made.ties.about = commands::about(tool, input).map(str::to_owned);
        }
        made
    }

    /// Why the call has no answer, as its runner says it.
    fn unanswered(&self) -> String {
        let said = [self.word("unanswered"), self.word("reason")];
        let said = said.into_iter().find(|why| !why.is_empty());
        unanswered_words(said.unwrap_or_default(), self.setting.language)
    }

    /// Where the row of a web search that went on after its spending was
    /// approved finds what it searched for: its own input doesn't say.
    fn resumed(&self, tool: &str, input: &Input) -> Option<Resumed> {
        let pin = self.word("schemaPin");
        let cut = self.content().get("inputTruncatedFields");
        let cut = cut.and_then(Value::as_array).map(|fields| {
            let fields = fields.iter().filter_map(Value::as_str);
            fields.map(str::to_owned).collect::<Vec<_>>()
        });
        let resumes = tool == resumed::TOOL
            && resumed::is_resumed(pin, input, cut.as_deref().unwrap_or_default());
        Some(Resumed {
            chat: self.setting.chat.clone().filter(|_| resumes)?,
            call: self.call_key()?.to_owned(),
            pin: pin.to_owned(),
        })
    }
}

/// A time or a length of time in milliseconds. Rows add and subtract them, so
/// one that no clock can show is as good as none.
pub(super) fn millis(value: &Value) -> Option<i64> {
    let millis = value.as_i64()?;
    (0..1 << 53).contains(&millis).then_some(millis)
}

/// What a press on the card of `ask` opens.
pub(super) fn opened(standing: &Standing, ask: &str, question: &str) -> Opens {
    let row = standing.closed_row(ask, question);
    Opens {
        ask: row.id,
        outcome: row.outcome,
        answer: row.answer,
        closed_at: row.closed_at,
    }
}

/// The answers, as the ask itself holds them. One answer of another Fonso has that
/// Fonso's name before it, as the card has no line of its own for who answered.
fn answers(standing: &Standing, language: crate::Language) -> Vec<(Option<String>, String)> {
    let Standing::Ended(Ended::Closed {
        closing: Closing::Answered { .. },
        answer: Some(answer),
        form,
        recipient,
        ..
    }) = standing
    else {
        return Vec::new();
    };
    let pairs = form.then(|| ask_calls::form_answers(answer)).flatten();
    match pairs {
        Some(pairs) => {
            let pairs = pairs.into_iter();
            pairs.map(|(asked, said)| (Some(asked), said)).collect()
        }
        None => match recipient {
            Some(fonso) => vec![(
                None,
                [fonso.answered(language).as_str(), answer].join(" · "),
            )],
            None => vec![(None, answer.clone())],
        },
    }
}

/// Words on one line.
pub(super) fn preview(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
