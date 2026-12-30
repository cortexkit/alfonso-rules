use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde_json::{Value, value::RawValue};
use service_answers::{
    Unexpected,
    answer::{Fields, body},
    open_words,
};

use crate::{Bytes, Causes, Part, PartState, Phase, Run, State, TaskKey};

// Let the wire reader accept new words without adding display states or losing adjacent facts.
macro_rules! display_words {
    ($wire:ident => $display:ident { $($word:ident => $text:literal),+ $(,)? }) => {
        open_words! { $wire { $($word => $text),+ } }

        impl From<$wire> for $display {
            fn from(word: $wire) -> Self {
                match word.as_str() {
                    $($text => Self::$word,)+
                    _ => Self::Other,
                }
            }
        }
    };
}

display_words! { RunState => State {
    Running => "running", Stopped => "stopped", Partial => "partial",
    Done => "done", Undone => "undone", Expired => "expired",
} }
display_words! { StepPhase => Phase {
    Here => "here", Prepare => "prepare", Check => "check",
    Place => "place", Start => "start", Undo => "undo",
} }
display_words! { ModuleState => PartState {
    Waiting => "waiting", Held => "held", Preparing => "preparing", Prepared => "prepared",
    Placing => "placing", Back => "back", LeftOut => "left_out", AsBefore => "as_before",
} }

pub(crate) enum Member<T> {
    Absent,
    Unreadable,
    Value(T),
}

pub(crate) struct Snapshot {
    pub run: Member<Run>,
    pub todo: Member<Checklist>,
}

#[derive(Debug)]
pub(crate) struct Checklist {
    pub run: Option<String>,
    pub rows: Vec<Task>,
    ids: HashMap<String, usize>,
    unidentified: bool,
}

impl Checklist {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && !self.unidentified
    }

    pub fn key(&self, row: &Task) -> Option<TaskKey> {
        let run = self.run.as_ref()?;
        let id = row.id.as_ref()?;
        (self.ids.get(id) == Some(&1)).then(|| TaskKey {
            run: run.clone(),
            id: id.clone(),
        })
    }

    pub fn row(&self, key: &TaskKey) -> Option<&Task> {
        if self.run.as_ref() != Some(&key.run) || self.ids.get(&key.id) != Some(&1) {
            return None;
        }
        self.rows
            .iter()
            .find(|row| row.id.as_ref() == Some(&key.id))
    }

    pub fn confirms(&self, key: &TaskKey) -> bool {
        if self.ids.contains_key(&key.id) {
            self.row(key).is_some_and(|row| row.done.is_some())
        } else {
            // An unidentifiable row could be the one that was ticked. It does not confirm removal.
            !self.unidentified
        }
    }
}

#[derive(Debug)]
pub(crate) struct Task {
    pub id: Option<String>,
    pub done: Option<bool>,
    pub cause: Option<Causes>,
}

pub(crate) fn read(bytes: &[u8]) -> Result<Option<Snapshot>, Unexpected> {
    let fields = serde_json::from_str::<Fields<'_>>(body(bytes)?.get())?;
    let run = member(&fields, "run", record);
    let todo = member(&fields, "todo", record);
    let recent = fields
        .one("recent")
        .is_some_and(|raw| raw.get().starts_with('['));
    let whole = recent || matches!(run, Member::Value(_)) || matches!(todo, Member::Value(_));
    if matches!(run, Member::Absent) && matches!(todo, Member::Absent) && !whole {
        return Ok(None);
    }
    Ok(Some(Snapshot {
        run: match run {
            Member::Absent if whole => Member::Absent,
            Member::Absent | Member::Unreadable => Member::Unreadable,
            Member::Value(run) => Member::Value(read_run(&run)),
        },
        todo: match todo {
            Member::Absent if whole => Member::Absent,
            Member::Absent | Member::Unreadable => Member::Unreadable,
            Member::Value(todo) => checklist(&todo).map_or(Member::Unreadable, Member::Value),
        },
    }))
}

fn member<'a, T>(
    fields: &Fields<'a>,
    name: &str,
    parse: impl FnOnce(&'a RawValue) -> Option<T>,
) -> Member<T> {
    if !fields.has(name) {
        return Member::Absent;
    }
    fields
        .one(name)
        .and_then(parse)
        .map_or(Member::Unreadable, Member::Value)
}

fn read_run(fields: &Fields<'_>) -> Run {
    let step = fields.one("step").and_then(record);
    let lost = fields.one("lost").and_then(record);
    let phase = step
        .as_ref()
        .and_then(|step| field::<StepPhase>(step, "phase"))
        .map(Phase::from);
    let parts: Vec<_> = list(fields, "modules")
        .unwrap_or_default()
        .into_iter()
        .filter_map(record)
        .map(|row| part(&row))
        .collect();
    let bytes = (phase == Some(Phase::Prepare))
        .then(|| Bytes::sum(&parts))
        .flatten();
    Run {
        id: word(fields, "run"),
        backup_made_at_ms: field(fields, "backup_made_at_ms"),
        state: field::<RunState>(fields, "state").map(State::from),
        phase,
        step_part: step.as_ref().and_then(|step| word(step, "module")),
        undoing: field(fields, "undoing"),
        alive: field(fields, "alive"),
        changed: field(fields, "changed"),
        lost_removed: field(fields, "lost_removed"),
        lost_name: lost.as_ref().and_then(|lost| word(lost, "name")),
        lost_this_computer: lost.as_ref().and_then(|lost| field(lost, "this_computer")),
        parts,
        bytes,
        causes: causes(fields),
    }
}

fn part(fields: &Fields<'_>) -> Part {
    let count = |key| field::<u64>(fields, key).map(|n| i64::try_from(n).unwrap_or(i64::MAX));
    let bytes = || {
        Some(Bytes {
            done: count("done_bytes")?,
            total: count("total_bytes")?,
        })
    };
    Part {
        id: word(fields, "module"),
        state: field::<ModuleState>(fields, "state").map(PartState::from),
        bytes: bytes(),
        causes: causes(fields),
    }
}

fn checklist(fields: &Fields<'_>) -> Option<Checklist> {
    let run = word(fields, "run");
    if fields.has("run")
        && fields
            .one("run")
            .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok())
            .is_none()
    {
        return None;
    }
    let mut todo = Checklist {
        run,
        rows: Vec::new(),
        ids: HashMap::new(),
        unidentified: false,
    };
    for raw in list(fields, "rows")? {
        let Some(row) = record(raw) else {
            todo.unidentified = true;
            continue;
        };
        let task = task(&row);
        todo.unidentified |= task.id.is_none();
        // Even an ambiguous id field may collide with the id of another row.
        for (_, raw) in row.all().filter(|(name, _)| *name == "id") {
            if let Some(id) = read_word(raw) {
                *todo.ids.entry(id).or_default() += 1;
            }
        }
        todo.rows.push(task);
    }
    Some(todo)
}

fn task(fields: &Fields<'_>) -> Task {
    let mut cause: serde_json::Map<String, Value> =
        ["code", "group", "module", "values", "started"]
            .into_iter()
            .filter_map(|key| Some((key.to_owned(), field(fields, key)?)))
            .collect();
    if !fields.has("group") {
        cause.insert("group".into(), Value::String("other".into()));
    }
    Task {
        id: word(fields, "id"),
        done: field(fields, "done"),
        cause: Causes::of_value(&Value::Array(vec![Value::Object(cause)])),
    }
}

fn causes(fields: &Fields<'_>) -> Option<Causes> {
    Causes::of_json(fields.one("causes")?.get())
}

fn field<T: DeserializeOwned>(fields: &Fields<'_>, key: &str) -> Option<T> {
    serde_json::from_str(fields.one(key)?.get()).ok()
}

fn word(fields: &Fields<'_>, key: &str) -> Option<String> {
    read_word(fields.one(key)?)
}

fn read_word(raw: &RawValue) -> Option<String> {
    serde_json::from_str::<String>(raw.get())
        .ok()
        .filter(|word| !word.is_empty())
}

fn record(raw: &RawValue) -> Option<Fields<'_>> {
    serde_json::from_str(raw.get()).ok()
}

fn list<'a>(fields: &Fields<'a>, key: &str) -> Option<Vec<&'a RawValue>> {
    serde_json::from_str(fields.one(key)?.get()).ok()
}
