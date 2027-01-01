//! A chat for samples and tests, told as Chat Views tells one.
//!
//! Samples have their chats as replies of `session.transcript_page`: stored
//! messages with parts. [`Sample`] tells such a page as the one list, and
//! whatever happens in the chat after it as what the watch of it would say:
//! [`Sample::opening`] goes to [`Held::opened`], what [`Sample::reads_above`]
//! gives to [`Held::read`], and every other answer to [`Held::noticed`], all of
//! them in the order they were made in.
//!
//! # The rules
//!
//! 1. **The names, places and contents** are those of the recorded lists in
//!    `fixtures/chat-list-played-draft-6` and `fixtures/chat-list-draft-6`.
//! 2. **An entry keeps its name and its first place** when its step gets
//!    stored. Where the runner stores a step under another name than it was
//!    written under, the stored row says the earlier one in `liveID`. A page
//!    has that in its `liveIDs`.
//! 3. **Only what changed is told,** each time under a higher version. Words that
//!    are added to a text come as growth.
//! 4. **A turn** begins with what the Fonso is given after a reply, or behind a
//!    message that the page's `turnEnds` name. No page names the turns
//!    themselves.
//! 5. **Rows without a number** are counted on from the row before them, or back
//!    from the first one with a number. The first message is number one, and a
//!    page's rows that have no number left above it are left out: Chat Views has
//!    no entries for the history from before a chat moved to its runner either.
//! 6. **Whatever else goes beside a page** in reads of its own can be handed in
//!    with [`Sample::knows`], or can stand on the row or the part itself: `wake`
//!    and `noticeRecord` on a message, `record`, `start`, `completion`, `detail`
//!    and `notices` on a call. So can `turnSaid: false`, for a reply that ended
//!    its turn, no message of which was sent to the person.
//!
//! What a page can't say isn't made up: the words of a message that waits
//! (`queuedSends` has only its name), when a message through `say` began, the
//! output of a call, and which message its result is in.
//!
//! [`Held::opened`]: super::shared::Held::opened
//! [`Held::read`]: super::shared::Held::read
//! [`Held::noticed`]: super::shared::Held::noticed

mod left_out;
mod rows;
#[cfg(test)]
#[path = "../../tests/unit/list/sample/tests.rs"]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use occipital_chat_list::{Answer, Entry, Growth, Kind, State, Stretch};
use serde_json::{Map, Value, json};

pub use left_out::{LeftOut, LeftOutKind};
use left_out::{
    LeftOutKind::{Message, Page, WaitingEntry},
    Omissions,
};
use rows::{Row, first_place, is_given, parts, riders, word};

/// What a page says of the chat as a whole, by the names that the entry `chat`
/// has for it, too.
const OF_THE_CHAT: [&str; 15] = [
    "lastRun",
    "sender",
    "model",
    "modelChange",
    "serviceTier",
    "fallback",
    "acceptsAttachments",
    "acceptedMimeTypes",
    "acceptedModalities",
    "attachments",
    "messageTool",
    "historyIntake",
    "host",
    "harness",
    "incarnation",
];

/// The first number of a page that has none but goes on above, with room for
/// what is read there.
const WITH_ROOM_ABOVE: u64 = 1_000_001;

type EntrySource = (String, Option<String>);

/// A chat for samples and tests, told as Chat Views tells one.
#[derive(Clone, Debug)]
pub struct Sample {
    log: String,
    as_of: u64,
    /// The newest moment that any row names, for the computer's clock.
    at_ms: i64,
    rows: Vec<Row>,
    /// The content of the entry `chat`.
    chat: Map<String, Value>,
    /// The replies given to [`Self::knows`], for rows that come later.
    beside: Vec<Value>,
    /// The first place that was told. None when the chat begins there.
    from: Option<String>,
    /// Where each entry stood first.
    places: HashMap<String, String>,
    /// Everything as it was told last, by place.
    told: Vec<Entry>,
    /// Messages that aren't stored, because they wait or were refused.
    waiting: Vec<Entry>,
    omissions: Omissions,
    /// Duplicate rendered entries are noted when they first collide, not on
    /// every later notice that happens to redraw them.
    duplicate_entries: HashMap<EntrySource, usize>,
}

/// A body without the `result` around it.
fn bare(reply: &Value) -> &Value {
    reply.get("result").unwrap_or(reply)
}

fn messages<'a>(page: &'a Value, omissions: &mut Omissions) -> Option<&'a [Value]> {
    let rows = page.get("messages").and_then(Value::as_array);
    if rows.is_none() {
        omissions.note(Page, None, None, "no messages array");
    }
    rows.map(Vec::as_slice)
}

fn message_id(row: &Value) -> Option<&str> {
    word(row, "messageId").filter(|id| !id.is_empty())
}

fn goes_on_above(page: &Value) -> bool {
    let before = ["nextBeforeOrdinal", "nextBeforeCursor"];
    before.iter().any(|name| !page[*name].is_null())
}

/// What a page says of its rows beside them.
struct About<'a>(&'a Value);

impl About<'_> {
    fn first_name(&self, message: &str) -> Option<String> {
        let ids = self.0["liveIDs"].as_array()?;
        let own = ids.iter().find(|id| id["messageID"] == message)?;
        word(own, "liveID").map(str::to_owned)
    }

    fn ended(&self, message: &str) -> Option<bool> {
        let ends = self.0["turnEnds"].as_array()?;
        Some(ends.iter().any(|id| id == message))
    }

    fn row(&self, value: Value, ordinal: u64) -> Option<Row> {
        let message = message_id(&value)?;
        let first = word(&value, "liveID").map(str::to_owned);
        let first = first.or_else(|| self.first_name(message));
        let ended = self.ended(message);
        let is_silent = value.get("turnSaid").and_then(Value::as_bool) == Some(false);
        let not_said = self
            .0
            .get("turnSaid")
            .and_then(|said| said.get(message))
            .and_then(Value::as_bool)
            == Some(false);
        Some(Row {
            name: first.unwrap_or_else(|| message.to_owned()),
            ordinal,
            turn: String::new(),
            closes: is_silent || ended == Some(true) && not_said,
            ended: ended.or(is_silent.then_some(true)),
            is_stored: true,
            value,
        })
    }

    /// The page's rows, with a number for each. `below` is the number of the
    /// row that follows them.
    fn rows<'a>(
        &self,
        values: &'a [Value],
        below: Option<u64>,
        mut ids: HashSet<&'a str>,
        omissions: &mut Omissions,
    ) -> Vec<Row> {
        let own = |row: &Value| row["ordinal"].as_u64();
        let numbered = values.iter().position(|row| own(row).is_some());
        let (at, first) = match (numbered, below) {
            (Some(at), _) => (at, values.get(at).and_then(own).unwrap_or_default()),
            (None, Some(below)) => (values.len(), below),
            (None, None) if goes_on_above(self.0) => (0, WITH_ROOM_ABOVE),
            (None, None) => (0, 1),
        };
        let mut next = Some(0);
        let rows = values.iter().enumerate().filter_map(|(index, value)| {
            let id = message_id(value);
            let ordinal = match own(value) {
                Some(own) => Some(own),
                // The first message is number one.
                None if index < at => first
                    .checked_sub((at - index) as u64)
                    .filter(|back| *back > 0),
                None => next.map(|next| next.max(first)),
            };
            if let Some(ordinal) = ordinal {
                next = ordinal.checked_add(1);
            }
            match (id, ordinal) {
                (None, _) => omissions.note(Message, None, Some(index), "no message ID"),
                (Some(id), None) => {
                    let reason = if index < at {
                        "no ordinal before the first numbered message"
                    } else {
                        "no next ordinal"
                    };
                    omissions.note(Message, Some(id), Some(index), reason);
                }
                (Some(id), Some(_)) if !ids.insert(id) => {
                    omissions.note(Message, Some(id), Some(index), "duplicate message ID");
                }
                (Some(_), Some(ordinal)) => return self.row(value.clone(), ordinal),
            }
            None
        });
        rows.collect()
    }
}

/// Whether a turn begins with `row`, which stands behind `before`.
fn begins_a_turn(before: &Row, row: &Row) -> bool {
    if let Some(ended) = before.ended {
        return ended;
    }
    let mut own = parts(&row.value).iter();
    // What the host writes on its own belongs to the turn it speaks of, and so
    // does a notice that came into a running one.
    let is_a_note = own.len() > 0 && own.all(|part| part["host"] == true);
    let came = row
        .value
        .get("notice")
        .and_then(|notice| word(notice, "deliveredAs"));
    is_given(&row.value)
        && !is_given(&before.value)
        && !is_a_note
        && came.is_none_or(|came| came == "idle_start")
}

/// Gives each row its turn. `before` stands above them.
fn turn(before: Option<&Row>, rows: &mut [Row]) {
    for at in 0..rows.len() {
        let (above, rest) = rows.split_at_mut(at);
        let before = above.last().or(before);
        let Some(row) = rest.first_mut() else { break };
        let goes_on = before.filter(|before| !begins_a_turn(before, row));
        row.turn = match goes_on {
            Some(before) => before.turn.clone(),
            None => format!("turn/{}", row.name),
        };
    }
}

impl Sample {
    /// From a reply of `session.transcript_page`, with or without the
    /// `result` around it.
    #[track_caller]
    pub fn of_page(page: &Value) -> Self {
        // A list that takes another's place is counted by someone else, as
        // when a chat moves to another computer.
        static LAST: AtomicU64 = AtomicU64::new(0);
        let page = bare(page);
        let mut omissions = Omissions::default();
        let mut rows = messages(page, &mut omissions)
            .map(|messages| About(page).rows(messages, None, HashSet::new(), &mut omissions))
            .unwrap_or_default();
        turn(None, &mut rows);
        let mut chat = Map::new();
        for name in OF_THE_CHAT {
            if !page[name].is_null() {
                chat.insert(name.into(), page[name].clone());
            }
        }
        if let Some(state) = word(page, "activity") {
            let activity = json!({"state": state, "atMs": page["activityAtMs"]});
            chat.insert("activity".into(), activity);
        }
        if page["running"].is_object() {
            // The one member that has another name in an entry.
            let mut running = page["running"].clone();
            if let Some(call) = running.as_object_mut()
                && let Some(pin) = call.remove("pin")
            {
                call.insert("schemaPin".into(), pin);
            }
            chat.insert("running".into(), running);
        }
        let first = rows.first().map(|row| row.ordinal);
        let first = first.or_else(|| page["nextBeforeOrdinal"].as_u64());
        let mut sample = Self {
            log: format!("sample-{}", LAST.fetch_add(1, Ordering::Relaxed) + 1),
            as_of: 0,
            at_ms: page["activityAtMs"].as_i64().unwrap_or_default(),
            rows,
            chat,
            beside: Vec::new(),
            from: first.filter(|_| goes_on_above(page)).map(first_place),
            places: HashMap::new(),
            told: Vec::new(),
            waiting: Vec::new(),
            omissions,
            duplicate_entries: HashMap::new(),
        };
        sample.tell();
        sample
    }

    /// The first 100 omissions since this sample was opened, oldest first.
    pub fn left_out(&self) -> &[LeftOut] {
        &self.omissions.first
    }

    /// The total number of omissions, including any beyond the retained 100.
    pub fn left_out_count(&self) -> usize {
        self.omissions.count
    }

    /// The whole chat as a watch opens with it.
    pub fn opening(&self) -> Answer {
        let mut opening = self.answer();
        opening.stretches = vec![Stretch::new(self.from.clone(), None)];
        opening.entries.clone_from(&self.told);
        opening
    }

    /// The rows' things that the chat of a Fonso named Alma has for it, from the top.
    pub fn things(&self, language: alfonso_chat_facts::Language) -> Vec<crate::rows::steps::Thing> {
        self.things_at(0, crate::clock::Zone::Utc, language)
    }

    /// The same as somebody reads it at `now`: times of another day have their
    /// day.
    pub fn things_at(
        &self,
        now: i64,
        zone: crate::clock::Zone,
        language: alfonso_chat_facts::Language,
    ) -> Vec<crate::rows::steps::Thing> {
        use super::shared::{Drawn, Held, View};
        use super::thing::{Outside, SentHere, Setting};
        use crate::ask_calls::Standing;
        use crate::rows::items::Party;

        struct Nobody;
        impl Outside for Nobody {
            fn name(&self, _: &str) -> Option<String> {
                None
            }
            fn standing(&self, _: &str) -> Standing {
                Standing::Checking
            }
            fn mark(&self, _: &str) -> Option<&crate::context::MessageState> {
                None
            }
            fn summary(&self, _: &str) -> Option<&Value> {
                None
            }
            fn sent(&self, _: &str) -> Option<SentHere> {
                None
            }
        }
        let setting = Setting {
            speaker: "Alma".into(),
            whose: alfonso_chat_facts::transcript::Whose::Fonso,
            waits_for: "Alma".into(),
            takes_back: false,
            withdraws_waiting: false,
            retries_unsent: false,
            addressee: Party::Alfonso {
                name: "Alma".into(),
                id: None,
            },
            ask_to: crate::rows::tools::AskTo::Person,
            ask_cards: true,
            call_cards: true,
            names_commands: true,
            prompts: false,
            chat: None,
            zone,
            language,
            now,
        };
        let mut held = Held::new();
        held.opened(&self.opening());
        let cut = Drawn::new().next(&held, &held.runs(View::Full));
        let mut making = super::making::Making::default();
        let seen = super::making::Seen {
            held: &held,
            setting: &setting,
            outside: &Nobody,
        };
        let news = super::making::News {
            cut: cut.as_ref(),
            ..Default::default()
        };
        making.update(seen, news);
        let parts = making.parts().iter();
        parts.map(|part| part.what.clone()).collect()
    }

    /// More stored rows, in the page's form. A row whose message is there
    /// already takes its place, as when a step gets stored.
    #[track_caller]
    pub fn stores(&mut self, rows: &[Value]) -> Answer {
        let mut ids = HashSet::new();
        for (position, value) in rows.iter().enumerate() {
            if let Some(id) = message_id(value)
                && !ids.insert(id)
            {
                self.omissions
                    .note(Message, Some(id), Some(position), "duplicate message ID");
                continue;
            }
            self.put(value, true, position);
        }
        self.tell()
    }

    /// A step that isn't stored yet: a row in the same form without an
    /// ordinal, with all that is there of it by now. When its last part is
    /// text or thinking, that is still being written, unless a later step has
    /// begun. Its calls run unless the row has their results.
    #[track_caller]
    pub fn writes(&mut self, row: &Value) -> Answer {
        if word(row, "role") == Some("assistant") {
            self.put(row, false, 0);
        } else {
            self.omissions.note(
                Message,
                message_id(row),
                Some(0),
                "not an assistant message",
            );
        }
        self.tell()
    }

    /// How the chat stands: whether the Fonso works
    /// (`{"activity": {"state": "busy"}}`), and the other members of the entry
    /// `chat`. Those not named stay as they are, and `null` takes one away.
    #[track_caller]
    pub fn stands(&mut self, content: Value) -> Answer {
        let Value::Object(content) = content else {
            self.omissions
                .note(LeftOutKind::State, None, None, "state is not an object");
            return self.tell();
        };
        self.chat.extend(content);
        self.chat.retain(|_, value| !value.is_null());
        self.tell()
    }

    /// These of the person's messages wait or were refused, and no others. Each is
    /// an entry as a watch tells one; its version and its place may be left out,
    /// as they stand in this order below everything that is stored.
    #[track_caller]
    pub fn waits(&mut self, entries: &[Value]) -> Answer {
        let mut ids = HashSet::new();
        self.waiting = entries
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| {
                let id = word(entry, "id").filter(|id| !id.is_empty());
                let Some(mut entry) = entry.as_object().cloned() else {
                    self.omissions.note(
                        WaitingEntry,
                        None,
                        Some(at),
                        "waiting entry is not an object",
                    );
                    return None;
                };
                let Some(id) = id else {
                    self.omissions
                        .note(WaitingEntry, None, Some(at), "no entry ID");
                    return None;
                };
                entry.insert("rev".into(), 0.into());
                if entry.get("place").is_none_or(Value::is_null) {
                    entry.insert("place".into(), format!("~{at:015}").into());
                }
                match serde_json::from_value(Value::Object(entry)) {
                    Ok(entry) if ids.insert(id) => return Some(entry),
                    Ok(_) => {
                        self.omissions
                            .note(WaitingEntry, Some(id), Some(at), "duplicate entry ID")
                    }
                    Err(_) => self.omissions.note(
                        WaitingEntry,
                        Some(id),
                        Some(at),
                        "unreadable waiting entry",
                    ),
                }
                None
            })
            .collect();
        self.tell()
    }

    /// An older page, as a read above what is held brings it.
    #[track_caller]
    pub fn reads_above(&mut self, page: &Value) -> Answer {
        let page = bare(page);
        let Some(before) = self.from.clone() else {
            self.omissions
                .note(Page, None, None, "the chat has no earlier page");
            return self.answer();
        };
        let Ok(held) = before.parse::<u64>() else {
            self.omissions.note(Page, None, None, "invalid upper bound");
            return self.answer();
        };
        let Some(messages) = messages(page, &mut self.omissions) else {
            return self.answer();
        };
        let ids = self
            .rows
            .iter()
            .filter_map(|row| message_id(&row.value))
            .collect();
        let mut rows = About(page).rows(messages, Some(held), ids, &mut self.omissions);
        if rows.iter().any(|row| row.ordinal >= held) {
            self.omissions
                .note(Page, None, None, "page is not above the held messages");
            return self.answer();
        }
        if rows.len() != messages.len() {
            self.omissions
                .note(Page, None, None, "not all messages could be placed");
            return self.answer();
        }
        turn(None, &mut rows);
        // The turn that goes on in what is held has its name there.
        if let (Some(last), Some(first)) = (rows.last(), self.rows.first())
            && !begins_a_turn(last, first)
        {
            let own = last.turn.clone();
            for row in rows.iter_mut().filter(|row| row.turn == own) {
                row.turn.clone_from(&first.turn);
            }
        }
        for row in &mut rows {
            self.annotate(&mut row.value);
        }
        let from = match goes_on_above(page) {
            true => rows.first().map_or(held, |row| row.ordinal),
            false => 0,
        };
        self.from = (from > 0).then(|| first_place(from));
        self.rows.splice(0..0, rows);
        // They were there all along, so nothing is new and the watch has
        // nothing to say.
        let mut answer = self.answer();
        let held: HashSet<String> = self.told.iter().map(|told| told.id.clone()).collect();
        for mut entry in self.entries() {
            if entry.place < before && !held.contains(&entry.id) {
                entry.rev = self.as_of;
                answer.entries.push(entry);
            }
        }
        self.told.splice(0..0, answer.entries.iter().cloned());
        answer.stretches = vec![Stretch::new(self.from.clone(), Some(before))];
        answer
    }

    /// What reads beside the page brought: recorded replies with a chat's
    /// wakes, its notices or the records of its calls. It holds for rows that come
    /// later, too.
    pub fn knows(&mut self, reply: &Value) -> Answer {
        self.beside.push(bare(reply).clone());
        let mut rows = std::mem::take(&mut self.rows);
        for row in &mut rows {
            self.annotate(&mut row.value);
        }
        self.rows = rows;
        self.tell()
    }

    /// Puts what was read beside the page where Chat Views has it: on the
    /// message or the call itself.
    fn annotate(&self, row: &mut Value) {
        let Some(message) = message_id(row).map(str::to_owned) else {
            return;
        };
        let Some(row) = row.as_object_mut() else {
            return;
        };
        for reply in &self.beside {
            for (read, member) in [("messages", "wake"), ("notices", "noticeRecord")] {
                if let Some(record) = reply[read].get(&message) {
                    row.insert(member.into(), record.clone());
                }
            }
            for part in row
                .get_mut("parts")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                let call = word(part, "callKey").and_then(|key| reply["calls"].get(key));
                match call {
                    Some(notices @ Value::Array(_)) => part["notices"] = notices.clone(),
                    Some(records) => {
                        for member in ["record", "start", "completion", "detail"] {
                            if !records[member].is_null() {
                                part[member] = records[member].clone();
                            }
                        }
                    }
                    None => {}
                }
            }
        }
    }

    /// Takes a row in, in place of the one with its name.
    fn put(&mut self, value: &Value, is_stored: bool, position: usize) {
        let nothing = Value::Null;
        let Some(mut row) = About(&nothing).row(value.clone(), 0) else {
            self.omissions
                .note(Message, None, Some(position), "no message ID");
            return;
        };
        self.annotate(&mut row.value);
        row.is_stored = is_stored;
        let message = word(&row.value, "messageId").map(str::to_owned);
        let is_it = |held: &Row| {
            held.name == row.name || word(&held.value, "messageId") == message.as_deref()
        };
        let was = self.rows.iter().position(is_it);
        let ordinal = row
            .value
            .get("ordinal")
            .and_then(Value::as_u64)
            .or_else(|| was.and_then(|at| self.rows.get(at)).map(|was| was.ordinal))
            .or_else(|| {
                self.rows
                    .iter()
                    .map(|row| row.ordinal)
                    .max()
                    .unwrap_or_default()
                    .checked_add(1)
            });
        let Some(ordinal) = ordinal else {
            self.omissions.note(
                Message,
                message.as_deref(),
                Some(position),
                "no next ordinal",
            );
            return;
        };
        row.ordinal = ordinal;
        let was = was.map(|at| self.rows.remove(at));
        let is_above = |held: &Row| (held.ordinal, !held.is_stored) <= (row.ordinal, !is_stored);
        let at = self.rows.partition_point(is_above);
        match was {
            Some(was) => {
                row.name = was.name;
                row.turn = was.turn;
                row.ended = row.ended.or(was.ended);
                row.closes |= was.closes;
            }
            None => {
                let before = at.checked_sub(1).and_then(|before| self.rows.get(before));
                turn(before, std::slice::from_mut(&mut row));
            }
        }
        self.rows.insert(at, row);
    }

    /// The chat's entries by place, without versions.
    fn entries(&mut self) -> Vec<Entry> {
        let mut entries = Vec::new();
        for (at, row) in self.rows.iter().enumerate() {
            let passed = self.rows.iter().skip(at + 1).any(|later| !later.is_stored);
            entries.extend(row.entries(passed));
        }
        let mut stand = |entries: &mut [Entry]| {
            for entry in entries {
                let place = self.places.entry(entry.id.clone());
                entry.place = place.or_insert_with(|| entry.place.clone()).clone();
            }
        };
        stand(&mut entries);
        let own = entries.len();
        riders(&mut entries);
        if let Some(riders) = entries.get_mut(own..) {
            stand(riders);
        }
        // A message has one entry all along: once it is stored, that is the one.
        let stored: HashSet<String> = entries.iter().map(|entry| entry.id.clone()).collect();
        let waiting = self.waiting.iter();
        entries.extend(waiting.filter(|entry| !stored.contains(&entry.id)).cloned());
        entries.sort_by(|a, b| (&a.place, &a.id).cmp(&(&b.place, &b.id)));
        let mut chat = Entry::new("chat", Kind::Chat);
        chat.place = "~~".into();
        chat.simple = true;
        chat.content.clone_from(&self.chat);
        let mut names = HashSet::from([chat.id.clone()]);
        let mut duplicates = HashMap::<EntrySource, usize>::new();
        entries.retain(|entry| {
            if names.insert(entry.id.clone()) {
                return true;
            }
            let source = (entry.id.clone(), entry.message.clone());
            let count = duplicates.entry(source.clone()).or_default();
            *count += 1;
            if self
                .duplicate_entries
                .get(&source)
                .is_none_or(|prior| *prior < *count)
            {
                self.omissions.note(
                    Message,
                    Some(&entry.id),
                    None,
                    "duplicate rendered entry ID",
                );
            }
            false
        });
        self.duplicate_entries = duplicates;
        entries.push(chat);
        entries
    }

    fn answer(&self) -> Answer {
        let mut answer = Answer::default();
        answer.log.clone_from(&self.log);
        answer.as_of = self.as_of;
        answer.at_ms = self.at_ms;
        answer
    }

    /// The notice of what is different from what was told last.
    #[track_caller]
    fn tell(&mut self) -> Answer {
        for row in &self.rows {
            for member in ["createdAtMs", "completedAtMs"] {
                let at = row
                    .value
                    .get(member)
                    .and_then(Value::as_i64)
                    .unwrap_or_default();
                self.at_ms = self.at_ms.max(at);
            }
        }
        let after = self.as_of;
        let mut now = self.entries();
        let was = std::mem::take(&mut self.told);
        let (mut entries, mut growth) = (Vec::new(), Vec::new());
        let stays: HashSet<&str> = now.iter().map(|entry| &*entry.id).collect();
        for old in &was {
            if !stays.contains(&*old.id) {
                self.as_of += 1;
                let mut gone = Entry::new(old.id.as_str(), old.kind);
                gone.rev = self.as_of;
                gone.state = State::Withdrawn;
                entries.push(gone);
            }
        }
        let was: HashMap<&str, &Entry> = was.iter().map(|old| (&*old.id, old)).collect();
        for entry in &mut now {
            let old = was.get(&*entry.id);
            if let Some(old) = old {
                entry.rev = old.rev;
                if *entry == **old {
                    continue;
                }
            }
            self.as_of += 1;
            entry.rev = self.as_of;
            match old.and_then(|old| Some((old, more_words(old, entry)?))) {
                Some((old, words)) => {
                    growth.push(Growth::new(&*entry.id, entry.rev, old.rev, words));
                }
                None => entries.push(entry.clone()),
            }
        }
        self.told = now;
        // A notice has a number of its own, also when nothing is different.
        self.as_of = self.as_of.max(after + 1);
        let mut notice = self.answer();
        notice.after = Some(after);
        notice.entries = entries;
        notice.growth = growth;
        notice
    }
}

/// The words that were added to `old`, when nothing else makes it `new`.
fn more_words<'a>(old: &Entry, new: &'a Entry) -> Option<&'a str> {
    let more = new.text()?.strip_prefix(old.text()?)?;
    let mut grown = old.clone();
    grown.rev = new.rev;
    grown
        .content
        .insert("text".into(), new.content.get("text")?.clone());
    (grown == *new).then_some(more)
}
