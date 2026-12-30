use serde_json::value::RawValue;
use service_answers::answer::{Fields, body, object, plain};

use crate::{Causes, Choice, Outcome, Reminder, Row};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Summary {
    pub run: String,
    pub review_id: String,
    pub count: usize,
    pub missed: usize,
}

impl Summary {
    fn read(raw: &RawValue) -> Option<Self> {
        let fields: Fields<'_> = object(raw).ok()?;
        // A pending review cannot also carry a release decision.
        if !without_release(&fields) {
            return None;
        }
        Some(Self {
            run: fields.text("run")?,
            review_id: fields.text("review_id")?,
            count: plain(fields.one("count")?).ok()?,
            missed: plain(fields.one("missed")?).ok()?,
        })
    }
}

#[derive(Debug)]
pub(crate) struct Receipt {
    pub run: String,
    pub review_id: String,
    pub choice: Option<Choice>,
}

impl Receipt {
    fn read(fields: &Fields<'_>) -> Option<Self> {
        let choice = match fields.text("choice")?.as_str() {
            "switch_back_on" => Some(Choice::SwitchBackOn),
            "keep_all_off" => Some(Choice::KeepAllOff),
            _ => None,
        };
        Some(Self {
            run: fields.text("run")?,
            review_id: fields.text("review_id")?,
            choice,
        })
    }
}

pub(crate) enum Snapshot {
    Null,
    Pending(Summary),
    Released(Receipt),
}

pub(crate) fn snapshot(bytes: &[u8]) -> Option<(Snapshot, Fields<'_>)> {
    let fields: Fields<'_> = object(body(bytes).ok()?).ok()?;
    for name in ["run", "review_id", "count", "missed", "choice", "released"] {
        at_most_one(&fields, name).ok()?;
    }
    let restore = at_most_one(&fields, "restore").ok()??;
    let status = if restore.get() != "null" {
        if !without_release(&fields) {
            return None;
        }
        Snapshot::Pending(Summary::read(restore)?)
    } else if fields
        .one("released")
        .is_some_and(|raw| raw.get() == "true")
    {
        Snapshot::Released(Receipt::read(&fields)?)
    } else if ["released", "choice", "run", "review_id"]
        .into_iter()
        .any(|name| fields.has(name))
    {
        return None;
    } else {
        Snapshot::Null
    };
    Some((status, fields))
}

fn without_release(fields: &Fields<'_>) -> bool {
    !fields.has("choice")
        && match at_most_one(fields, "released") {
            Ok(None) => true,
            Ok(Some(raw)) => raw.get() == "false",
            Err(()) => false,
        }
}

// Unlike Fields::one, an explicit null must be distinct from an absent or duplicate member.
fn at_most_one<'a>(fields: &Fields<'a>, name: &str) -> Result<Option<&'a RawValue>, ()> {
    let mut matching = fields.all().filter(|(field, _)| *field == name);
    let first = matching.next().map(|(_, raw)| raw);
    if matching.next().is_some() {
        return Err(());
    }
    Ok(first)
}

pub(crate) fn reminder_page(
    fields: &Fields<'_>,
    offset: usize,
    missed: usize,
) -> Option<(Vec<Reminder>, Option<usize>)> {
    let rows: Vec<&RawValue> = serde_json::from_str(fields.one("reminders")?.get()).ok()?;
    let after = offset.checked_add(rows.len())?;
    let next = plain::<Option<usize>>(at_most_one(fields, "next_offset").ok()??).ok()?;
    if after > missed || next.is_some_and(|next| next != after || next <= offset) {
        return None;
    }
    Some((rows.into_iter().map(reminder).collect(), next))
}

fn reminder(raw: &RawValue) -> Reminder {
    let fields = Fields::of(raw);
    let Some(flow_id) = fields.text("flow_id") else {
        return Reminder::Unknown;
    };
    let Some(at_ms) = fields.one("at_ms").and_then(|raw| plain(raw).ok()) else {
        return Reminder::Unknown;
    };
    let outcome = match fields.text("outcome").as_deref() {
        Some("not_started") => Outcome::NotStarted,
        Some("started_unknown") => Outcome::StartedUnknown,
        _ => Outcome::Unknown,
    };
    Reminder::Readable {
        flow_id,
        agent_id: fields.text("agent_id"),
        note: fields.text("note"),
        title: fields.text("title"),
        at_ms,
        outcome,
    }
}

pub(crate) fn row(bytes: &[u8]) -> Row {
    let Some(fields) = serde_json::from_slice::<Fields<'_>>(bytes)
        .ok()
        .and_then(|outer| object::<Fields<'_>>(outer.one("restore")?).ok())
    else {
        return Row::default();
    };
    Row {
        restore_pending: true,
        run: fields.text("run"),
        review_id: fields.text("review_id"),
        would_resume: fields
            .one("would_resume")
            .is_some_and(|raw| raw.get() == "true"),
        causes: fields
            .one("causes")
            .and_then(|raw| Causes::of_json(raw.get())),
    }
}
