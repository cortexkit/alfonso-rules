//! What the person said elsewhere: on a voice call, or in answer to an ask.

use super::arrival::Came;
use super::call::opened;
use super::*;
use crate::call_record::CallRecord;
use crate::notices::NoticeRecord;
use crate::rows::items::{About, AskCard, CallCard, Mark, Opens};
use crate::wake::{Answer, WakeRefs};
use crate::words::{self, Body, Words};

impl One<'_> {
    /// The person's words from a voice call. The call hands them to the Fonso
    /// inside a text of its own, which is not the person's and never shows
    /// as theirs.
    pub(super) fn hand_off(&self) -> Made {
        if let Some(card) = self.call_card() {
            return card;
        }
        let record = self.content().get("noticeRecord").cloned();
        let record = record.and_then(|record| serde_json::from_value(record).ok());
        let said = record.as_ref().and_then(said_on_call);
        let Some(said) = said.map(str::trim).filter(|said| !said.is_empty()) else {
            return self.line(&text(&list::from_your_call(self.setting.language)));
        };
        let label = text(&list::said_on_call(self.setting.language));
        let mut made = self.bubble(said.to_owned(), &label, false);
        made.ties.wrote = Some(self.message().to_owned());
        made.ties.from_a_call = self.setting.call_cards.then(|| PassedOn {
            message: self.message().to_owned(),
            words: said.to_owned(),
        });
        made
    }

    /// The card of a voice call that ended, when this entry has the call's
    /// record. Only the record says so, whatever kind the entry is of: the
    /// message that ends a call is a hand-off or an arrival, and the call can
    /// have an entry of its own. None also for something that came together
    /// with other things, which the card would hide.
    pub(super) fn call_card(&self) -> Option<Made> {
        let content = self.content();
        let record = content.get("noticeRecord");
        let record = record.filter(|_| self.setting.call_cards)?;
        if let Some(wake) = content.get("wake")
            && (wake["items"].as_array().map_or(0, Vec::len) > 1
                || wake["omittedItems"].as_u64().unwrap_or_default() > 0)
        {
            return None;
        }
        let call = CallRecord::of(record, &self.entry.id)?;
        let passed_on = content.get("passedOn").and_then(Value::as_array);
        let passed_on = passed_on.into_iter().flatten().filter_map(Value::as_str);
        let passed_on = passed_on.chain(call.passed_on.iter().map(String::as_str));
        let passed_on = passed_on.map(str::to_owned).collect();
        let began = self.setting.clock(Some(call.started_at_ms));
        let mut made = Made::from(Item::CallCard(CallCard {
            id: self.key.clone(),
            title: call.title(self.setting.language),
            under: call.under(began, self.setting.language),
            call: Arc::new(call),
            passed_on: Vec::new(),
        }));
        made.ties.passed_on = Some(passed_on);
        Some(made)
    }

    /// The person's words with a line over them that says where they are from.
    fn bubble(&self, text: String, label: &str, asked: bool) -> Made {
        let (sending, reset_wake) = self
            .sending()
            .map(|(sending, wake)| (Some(sending), wake))
            .unwrap_or_default();
        let mut made = Made::from(Item::User(User {
            id: self.key.clone(),
            text,
            quote: None,
            changed_by: Vec::new(),
            about: Some(About {
                label: label.into(),
                asked,
            }),
            photos: 0,
            files: self.files(),
            sending,
            time: self.time(),
        }));
        made.reset_wake = reset_wake;
        made
    }

    /// The person's answer to an ask, as the ask's card. What else came with
    /// it stands under the card. An answer that names no ask is the person's
    /// words.
    pub(super) fn answer(&self) -> Made {
        let came = self.came();
        let Some(wake) = came.wake.as_ref().filter(|wake| !wake.items.is_empty()) else {
            let text = came.words.as_deref().unwrap_or_default();
            if text.is_empty() {
                return self.unsupported();
            }
            let label = chat_words::text(&list::on_ask(self.setting.language));
            let mut made = self.bubble(text.to_owned(), &label, false);
            made.ties.wrote = Some(self.message().to_owned());
            return made;
        };
        let items = wake.items.iter().enumerate();
        let mut answers = items.filter(|_| self.setting.ask_cards);
        // That nobody answered, so that what was set for that case holds, is
        // no word of the person's. It is a row among what arrived.
        let given = answers.find_map(|(at, item)| match &item.refs {
            WakeRefs::AskAnswer {
                ask,
                question,
                answer,
                by_person: true,
                ..
            } => Some((at, ask, question, answer)),
            _ => None,
        });
        let Some((at, ask, question, answer)) = given else {
            return self.brought(self.key.clone(), wake, &came, |_| true);
        };
        let mut made = self.answered(ask, question, answer, &came);
        if wake.items.len() > 1 {
            let id = format!("{}:more", self.key);
            let rest = self.brought(id, wake, &came, |other| other != at);
            made.things.extend(rest.things);
        }
        made
    }

    fn answered(&self, ask: &str, question: &str, answer: &Answer, came: &Came) -> Made {
        let answer = match answer {
            Answer::Option(words) | Answer::Text(words) => words.clone(),
            Answer::Form { answered, total } => text(&list::form_answered(
                self.setting.language,
                *answered,
                *total,
            )),
        };
        let body = came.words.clone();
        let body = Body::Text(Words::whole(body.unwrap_or_else(|| answer.as_str().into())));
        let time = self.time();
        let woke = (came.woke() && !time.is_empty())
            .then(|| words::woke_line(&self.setting.speaker, &time, self.setting.language));
        let mut made = Made::from(Item::Ask(AskCard {
            id: self.key.clone(),
            // How it ended is for the ask to say once it is open. Here is
            // known that it was answered, and with which words.
            opens: Some(Opens {
                answer: Some(answer.clone()),
                ..opened(&Standing::Checking, ask, question)
            }),
            wake_words: Some(Arc::new(words::Page {
                mark: Mark::Ask,
                title: question.to_owned(),
                time,
                woke,
                reason: Some(words::ask_unavailable(self.setting.language).into()),
                body,
                origin: words::LinkOrigin::default(),
            })),
            recipient: None,
            question: question.to_owned(),
            stub: false,
            count: None,
            answers: vec![(None, answer)],
            open: Some(false),
            stands: String::new(),
        }));
        made.ties.ask = Some(Ask {
            id: ask.to_owned(),
            does: Does::Answers,
        });
        made
    }
}

/// What the person said, as the module that holds the call recorded it.
fn said_on_call(record: &NoticeRecord) -> Option<&str> {
    let mut view = record.pin()?.split(':').skip(2);
    let is_hand_off = view.next() == Some("hand_off");
    is_hand_off.then(|| record.data.get("said")?.as_str())?
}
