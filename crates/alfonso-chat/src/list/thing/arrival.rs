//! What came from others: another Fonso, a module, a worker.

use super::call::{millis, preview};
use super::*;
use crate::module_names;
use crate::notices::{Location, NoticeRecord, card_belongs_to_row};
use crate::opens;
use crate::rows::excerpt;
use crate::rows::fold::lasted;
use crate::rows::items::{
    Arrival, ArrivalReading, Arrivals, Delivery, Mark, Note, Notice, PromptFrom, Tone,
};
use crate::transcript::Marks;
use crate::wake::{WakeItem, WakeRecord, WakeRefs};
use crate::words::{self, Body, Command, Words};
use chat_words::{Filling, digits};
use serde_json::json;

/// How something reached the Fonso, and who sent it.
pub(super) struct Came {
    pub wake: Option<WakeRecord>,
    record: Option<NoticeRecord>,
    /// Its sender promises a record for each notice, and this one's isn't here: still on its way or, after a while, never to come.
    is_without_its_record: bool,
    marks: Marks,
    /// The module that sent it. Empty when nothing says so.
    module: String,
    delivered_as: String,
    /// Its words as they went to the Fonso, without the tags around them.
    pub words: Option<Arc<str>>,
}

impl Came {
    /// Whether it came with the result of a call.
    fn rode(&self) -> bool {
        matches!(
            self.delivered_as.as_str(),
            "tool_result" | "turn_system_cleared"
        )
    }

    /// Whether it woke the Fonso, which was at rest. One that came between
    /// two steps of a turn or with a call's result woke nobody.
    pub fn woke(&self) -> bool {
        !self.rode() && self.delivered_as != "steer"
    }

    fn delivery(&self, time: String) -> Delivery {
        if self.rode() {
            Delivery::WithResult(time)
        } else if self.woke() {
            Delivery::Woken(time)
        } else {
            Delivery::Arrived(time)
        }
    }
}

impl One<'_> {
    pub(super) fn came(&self) -> Came {
        let read = |name: &str| self.content().get(name).cloned().unwrap_or_default();
        let marks = self.stored(self.content(), &["speaksFor", "notice", "sentBy"]);
        let marks = marks.map(|stored| stored.marks).unwrap_or_default();
        let (module, delivered_as) = match (&marks.notice, &marks.sent_by) {
            (Some(notice), _) => (notice.sender.clone(), notice.delivered_as.clone()),
            (None, Some(sent)) => (sent.module.clone(), None),
            (None, None) => (String::new(), None),
        };
        let wake: Option<WakeRecord> = serde_json::from_value(read("wake")).ok();
        // A delivery can contain other notifications beside the private mail instructions.
        // A non-mail notification must use its own excerpt, not the combined delivery.
        let has_mail = wake.as_ref().is_some_and(|wake| {
            wake.items
                .iter()
                .any(|item| matches!(item.refs, WakeRefs::Mail(_)))
        });
        let record: Option<NoticeRecord> = serde_json::from_value(read("noticeRecord")).ok();
        let record = record.filter(|record| {
            let at = Location::Message(self.message());
            !has_mail && card_belongs_to_row(at, &module, wake.as_ref(), record)
        });
        // Several things in one delivery have a row each, with or without a record.
        let is_alone = wake.as_ref().is_none_or(|wake| wake.items.len() <= 1);
        let is_without_its_record =
            record.is_none() && !has_mail && is_alone && read("awaitsRecord").is_boolean();
        let words = unwrapped(self.word("text"));
        Came {
            wake,
            record,
            is_without_its_record,
            marks,
            module,
            delivered_as: delivered_as.unwrap_or_default(),
            words: (!has_mail && !words.is_empty()).then(|| words.into()),
        }
    }

    pub(super) fn arrival(&self) -> Made {
        if let Some(card) = self.call_card() {
            return card;
        }
        // The host program's own words are for the model. The app says what
        // happened.
        let mut parts = self.parts();
        let note = parts.find_map(|part| match part {
            Part::HostNote(note) => Some(note),
            _ => None,
        });
        if let Some(note) = note {
            return self.line(&note.words(self.setting.language));
        }
        let came = self.came();
        if let Some(record) = &came.record {
            let row = self.recorded(record, &came);
            return self.together(self.key.clone(), vec![row], &came);
        }
        if came.is_without_its_record {
            let row = self.unrecorded(&came);
            return self.together(self.key.clone(), vec![row], &came);
        }
        if let Some(wake) = came.wake.as_ref().filter(|wake| !wake.items.is_empty()) {
            return self.brought(self.key.clone(), wake, &came, |_| true);
        }
        let is_told = came.marks.notice.is_some() || came.marks.speaks_for.is_some();
        if self.setting.prompts && !is_told && !came.module.is_empty() {
            // One without words asks nothing.
            return self.prompt(&came.module).unwrap_or_default();
        }
        let Some(words) = &came.words else {
            return self.unsupported();
        };
        if let Some(from) = &came.marks.speaks_for {
            return Item::Message(Arrival {
                to: Some(self.setting.addressee.clone()),
                text: preview(words),
                ..self.row(
                    self.key.clone(),
                    self.fonso(&from.agent_id, None),
                    Body::Text(Words::whole(words.clone())),
                )
            })
            .into();
        }
        // A module's own line that came with a result asks nothing of the
        // Fonso: the time, how full its context is. It stands with the call.
        if came.rode() {
            return items::Entry::Notice(Notice {
                id: self.key.clone(),
                from: sender(&came.module, self.setting.language),
                text: first_line(words).to_owned(),
                whole: words.clone(),
                time: self.time(),
                woke: None,
            })
            .into();
        }
        let name = module_names::plain(&came.module, self.setting.language);
        let mut row = self.row(
            format!("{}:0", self.key),
            Party::Mark(Mark::Notice, None),
            Body::Text(Words::whole(words.clone())),
        );
        Arc::make_mut(&mut row.reading).title = name.clone();
        row.subject = name;
        row.text = first_line(words).to_owned();
        if came.delivered_as.is_empty() {
            return Item::Arrivals(Arrivals {
                id: self.key.clone(),
                delivery: None,
                rows: vec![row],
            })
            .into();
        }
        self.together(self.key.clone(), vec![row], &came)
    }

    /// What the model was told before the first message. Only a run's transcript
    /// shows it.
    pub(super) fn instructions(&self) -> Made {
        let shown = self.setting.prompts;
        let made = shown.then(|| self.input(PromptFrom::System, String::new()));
        made.flatten().unwrap_or_default()
    }

    /// What a module asked of the model in a run, as an entry of its own.
    fn prompt(&self, module: &str) -> Option<Made> {
        let time = self.entry.at_ms.map(|at| {
            let zone = self.setting.zone;
            crate::clock::clock_seconds(at, zone, self.setting.language)
        });
        let from = PromptFrom::Module(sender(module, self.setting.language));
        self.input(from, time.unwrap_or_default())
    }

    /// The entry's words as an input of a run that nobody typed in the chat.
    fn input(&self, from: PromptFrom, time: String) -> Option<Made> {
        let stored = json!({"messageId": self.message(), "role": "user",
            "parts": [{"type": "text", "text": self.word("text")}]});
        let stored: Message = serde_json::from_value(stored).ok()?;
        let prompt = excerpt::prompt(&stored, from, time)?;
        // The list has only the beginning of a long text.
        let length = self.content().get("length").and_then(Value::as_u64);
        let is_cut = length.is_some_and(|length| length > self.word("text").len() as u64);
        Some(
            Item::Prompt(items::Prompt {
                id: self.key.clone(),
                more: prompt.more || is_cut,
                ..prompt
            })
            .into(),
        )
    }

    /// The card of what a wake brought, or of some of it.
    pub(super) fn brought(
        &self,
        id: String,
        wake: &WakeRecord,
        came: &Came,
        shows: impl Fn(usize) -> bool,
    ) -> Made {
        let rows = wake.items.iter().enumerate();
        let rows = rows.filter(|(at, _)| shows(*at));
        let rows = rows.map(|(at, item)| self.arrived(at, item, wake, came));
        self.together(id, rows.collect(), came)
    }

    /// The card of everything that came at once.
    fn together(&self, id: String, mut rows: Vec<Arrival>, came: &Came) -> Made {
        let time = self.time();
        if came.woke() && !time.is_empty() {
            let woke = words::woke_line(&self.setting.speaker, &time, self.setting.language);
            for row in &mut rows {
                if matches!(row.from, Party::Mark(Mark::Mail, _)) {
                    continue;
                }
                Arc::make_mut(&mut row.reading).woke = Some(woke.clone());
            }
        }
        Item::Arrivals(Arrivals {
            id,
            delivery: Some(came.delivery(time)),
            rows,
        })
        .into()
    }

    /// A row with nothing said yet but who it is from and what it reads.
    fn row(&self, id: String, from: Party, body: impl Into<Option<Body>>) -> Arrival {
        Arrival {
            id,
            reading: Arc::new(ArrivalReading {
                body: body.into(),
                ..ArrivalReading::default()
            }),
            from,
            to: None,
            subject: None,
            lead: None,
            text: String::new(),
            time: self.time(),
            urgent: false,
            ended: None,
            status: None,
        }
    }

    /// A Fonso by the name that came with it, or else the one the app knows.
    fn fonso(&self, agent: &str, name: Option<&str>) -> Party {
        let name = name.map(str::to_owned);
        Party::Alfonso {
            name: name
                .or_else(|| self.outside.name(agent))
                .unwrap_or_else(|| text(&list::sender_unknown(self.setting.language))),
            id: Some(agent.to_owned()).filter(|agent| !agent.is_empty()),
        }
    }

    /// One thing a wake brought.
    fn arrived(&self, at: usize, item: &WakeItem, wake: &WakeRecord, came: &Came) -> Arrival {
        let id = format!("{}:{at}", self.key);
        if let WakeRefs::Mail(details) = &item.refs {
            let language = self.setting.language;
            let line = details.as_ref().map_or_else(
                || Mark::Mail.name(language),
                |mail| chat_words::mail_line(language, mail.count, &mail.address),
            );
            let mut row = self.row(id, Party::Mark(Mark::Mail, None), None);
            row.text = line;
            row.time = self.setting.clock(Some(item.at));
            return row;
        }
        let body = Body::Text(Words::for_wake(item, wake, came.words.as_ref()));
        let mut row = self.row(id, Party::Mark(Mark::Notice, None), body);
        let reading = Arc::make_mut(&mut row.reading);
        reading.opens = opens::opens(item, None);
        row.time = self.setting.clock(Some(item.at));
        row.text = preview(&item.excerpt);
        let mark = |mark| Party::Mark(mark, None);
        match &item.refs {
            WakeRefs::PeerMessage { .. } => {
                let party = |party: &crate::wake::Party| {
                    self.fonso(&party.agent_id, party.display_name.as_deref())
                };
                let named = |party: &Option<Party>| match party {
                    Some(Party::Alfonso { name, .. }) => Some(name.clone()),
                    _ => None,
                };
                let (from, to) = (item.from.as_ref().map(party), item.to.as_ref().map(party));
                if from.is_none() || to.is_none() {
                    let name = named(&from).or_else(|| named(&to));
                    reading.title =
                        Some(name.unwrap_or_else(|| Mark::Message.name(self.setting.language)));
                }
                row.from = from.unwrap_or_else(|| Party::Alfonso {
                    name: text(&list::sender_unknown(self.setting.language)),
                    id: None,
                });
                row.to = Some(to.unwrap_or_else(|| self.setting.addressee.clone()));
            }
            WakeRefs::RoomPost {
                room,
                first_seq,
                last_seq,
            } => {
                row.from = mark(Mark::Rooms);
                row.subject = came.words.as_ref().and_then(|words| room_name(words, room));
                // The excerpt starts with who wrote the newest post. Of
                // several, how many there are says more.
                let posts = last_seq.saturating_sub(*first_seq).saturating_add(1);
                if let Some((who, said)) = row.text.split_once(": ")
                    && is_handle(who)
                {
                    row.lead = Some(who.to_owned());
                    row.text = said.to_owned();
                }
                if posts > 1 {
                    row.lead = Some(text(&list::room_posts(self.setting.language, posts)));
                }
            }
            WakeRefs::WorkerQuestion { .. } => row.from = mark(Mark::WorkerAsks),
            WakeRefs::WorkResult { .. } => {
                row.from = mark(Mark::Worker);
                // The short work result names the work before its state.
                if let Some((title, how)) = row.text.rsplit_once(" \u{2014} ")
                    && !how.contains(' ')
                {
                    row.subject = Some(title.to_owned());
                    row.text = work_label(how, self.setting.language);
                }
            }
            WakeRefs::SidekickAnswer { .. } => {
                row.from = mark(Mark::Sidekick);
                if let Some(said) = row.text.strip_prefix("[SIDEKICK ANSWER]") {
                    row.text = said.trim_start_matches([' ', ':']).to_owned();
                }
            }
            WakeRefs::ApprovalCard { .. } => row.from = mark(Mark::Approval),
            WakeRefs::AskAnswer {
                question,
                by_person,
                ..
            } => {
                row.from = mark(Mark::Ask);
                if !by_person {
                    row.subject = Some(text(&list::ask_no_answer(self.setting.language)));
                    row.lead = Some(text(&list::ask_default_applied(self.setting.language)));
                    row.text = question.clone();
                }
            }
            WakeRefs::Notice { family, title } if family == "flow_digest" => {
                row.from = mark(Mark::Flow);
                // "<the flow's name> v3: <what it says>"
                if let Some((flow, said)) = row.text.split_once(": ") {
                    let flow = flow.split(" v").next().unwrap_or(flow);
                    let is_name =
                        |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
                    if !flow.is_empty() && flow.chars().all(is_name) {
                        row.subject = Some(flow.to_owned());
                        row.text = said.to_owned();
                    }
                } else if !title.is_empty() {
                    row.subject = Some(title.clone());
                }
            }
            WakeRefs::Notice { title, .. } => {
                row.subject = Some(title.clone()).filter(|title| !title.is_empty());
            }
            WakeRefs::Mail(_) | WakeRefs::Unknown { .. } => {}
        }
        row
    }

    /// A module's notice before its record is here. It stands where the record's card will stand, under the same id and with as many lines, so
    /// that nothing in the chat moves when the record comes. If none comes, it stays like this.
    fn unrecorded(&self, came: &Came) -> Arrival {
        let name = sender(&came.module, self.setting.language);
        let words = came
            .words
            .clone()
            .map(|words| Body::Text(Words::whole(words)));
        let mut row = self.row(
            format!("{}:0", self.key),
            Party::Mark(Mark::Notice, None),
            words,
        );
        Arc::make_mut(&mut row.reading).title = Some(name.clone());
        row.subject = Some(name);
        row.text = text(&list::notice_sent(self.setting.language));
        row
    }

    /// A module's notice with a record of its own. The one about a command
    /// left in the background is that command's card. Any other is named for
    /// its module and says its own first line.
    fn recorded(&self, record: &NoticeRecord, came: &Came) -> Arrival {
        // The wake that brought it, if it brought nothing else.
        let wake = came.wake.as_ref().and_then(|wake| {
            let alone = wake.omitted_items.unwrap_or_default() == 0;
            match wake.items.as_slice() {
                [item] if alone => Some((item, wake)),
                _ => None,
            }
        });
        let opens = wake.map_or_else(
            || opens::opens_notice(record),
            |(item, _)| opens::opens(item, Some(record)),
        );
        let id = format!("{}:0", self.key);
        let Some(command) = Command::from_record(record, self.setting.language) else {
            let said = record.data.get("text").and_then(Value::as_str);
            let words = match (&came.words, said, wake) {
                (Some(words), ..) => Words::whole(words.clone()),
                (None, Some(said), _) => Words::whole(said),
                (None, None, Some((item, wake))) => Words::for_wake(item, wake, None),
                (None, None, None) => Words::whole(""),
            };
            let name = sender(&record.sender, self.setting.language);
            let text = first_line(&words.text).to_owned();
            let from = Party::Mark(Mark::Notice, None);
            let mut row = self.row(id, from, Body::Text(words));
            let reading = Arc::make_mut(&mut row.reading);
            reading.opens = opens;
            reading.title = Some(name.clone());
            row.subject = Some(name);
            row.text = text;
            return row;
        };
        let said = |name: &str| record.data.get(name).and_then(Value::as_str);
        let number = |name: &str| record.data.get(name).and_then(Value::as_i64);
        // A watch that saw what it waited for reports while its command goes
        // on.
        let matched = said("watch_reason") == Some("pattern_match");
        let running = record.view.contains("still_running")
            || said("kind") == Some("still_running")
            || said("status") == Some("running");
        let about = command.description.clone();
        let about = about.unwrap_or_else(|| first_line(&command.command).to_owned());
        let took = |name: &str| record.data.get(name).and_then(millis);
        let took = took("duration_ms").or_else(|| took("elapsed_ms"));
        let language = self.setting.language;
        let took = took.map(|ms| {
            let duration = lasted(ms, language);
            if running {
                text(&list::elapsed_so_far(language, name(&duration, Of::Other)))
            } else {
                duration
            }
        });
        let seen = said("watch_match").filter(|seen| matched && !seen.is_empty());
        let seen = seen
            .and_then(|seen| Filling::quote(language, seen, None))
            .map(|output| text(&list::command_printed(language, output)));
        let title = command.description.clone();
        let from = Party::Mark(Mark::Command, None);
        let mut row = self.row(id, from, Body::Command(command));
        let reading = Arc::make_mut(&mut row.reading);
        reading.opens = opens;
        reading.title = Some(title.unwrap_or_else(|| Mark::Command.name(self.setting.language)));
        row.subject = Some(text(&match (matched, running) {
            (true, _) => list::watch_matched(language),
            (false, true) => list::still_running(language),
            (false, false) => list::command_ended(language),
        }));
        let parts = [Some(about), took, seen].into_iter().flatten();
        let parts: Vec<String> = parts.filter(|part| !part.is_empty()).collect();
        row.text = parts.join(" \u{b7} ");
        row.ended = number("exit_code").map(|code| {
            let tone = match code {
                0 => Tone::Success,
                _ => Tone::Danger,
            };
            Note::new(text(&list::command_exit(language, digits(code))), tone)
        });
        row
    }
}

/// A module's name as the sender of a notice.
fn sender(module: &str, language: crate::Language) -> String {
    match module_names::plain(module, language) {
        Some(name) => name,
        None if module.is_empty() => Mark::Notice.name(language),
        None => capital(module),
    }
}

fn work_label(state: &str, language: Language) -> String {
    text(&match state {
        "running" | "detached_running" | "completing" => list::worker_running(language),
        "pending" | "detached_pending" => list::worker_pending(language),
        "failed" | "error" => list::worker_failed(language),
        "cancelled" | "interrupt" | "interrupted" => list::worker_stopped(language),
        _ => return capital(state),
    })
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// Whether a post starts with this as its writer's name: "BEN".
fn is_handle(who: &str) -> bool {
    let fits = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-';
    !who.is_empty() && who.chars().all(fits)
}

/// The name of a room, from the heading its posts stand under in the notice
/// that brought them: "## #release (rm_1)".
fn room_name(words: &str, room: &str) -> Option<String> {
    let id = format!(" ({room})");
    words.lines().find_map(|line| {
        let (name, _) = line.split_once(&id)?;
        let name = name.trim().strip_prefix('#')?;
        let name = name.trim_start_matches(['#', ' ']);
        (!name.is_empty()).then(|| format!("#{name}"))
    })
}

/// Words without the tags that a module puts around them for the Fonso.
fn unwrapped(words: &str) -> String {
    let words = words.replace("<system-reminder>", "");
    words.replace("</system-reminder>", "").trim().to_owned()
}

fn first_line(words: &str) -> &str {
    let mut lines = words.lines().map(str::trim);
    lines.find(|line| !line.is_empty()).unwrap_or_default()
}
