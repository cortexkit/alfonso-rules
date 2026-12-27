//! What Voice and Media recorded of a voice call once it had ended: when it
//! was, how long it took and what was said. A chat shows it as the call's
//! card, and the card opens everything that was said.
//!
//! The words of a call never go into the log, so a record that can't be read
//! is logged by the name of what is wrong with it, and never by its value.

use serde_json::Value;

use crate::clock::{Zone, clock, day, day_of};

/// The module that writes the record, and its view in the one version read
/// here. Another version can mean something else by the same names.
const WRITER: &str = "colliculus";
const VIEW: &str = "nv1:colliculus:call:1";

const NOT_KEPT: &str = "What was said on this call wasn\u{2019}t kept.";
const OPENS: &str = "Read the whole conversation";
/// Stands above the first words of a call whose beginning is missing.
pub const START_MISSING: &str =
    "The start of this call isn\u{2019}t here. Only the last part of a long call is kept.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Person,
    /// The voice that spoke for the Fonso.
    Fonso,
}

/// One thing somebody said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spoken {
    pub who: Who,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallRecord {
    pub call_id: String,
    pub started_at_ms: i64,
    pub duration_ms: u64,
    /// None where the record doesn't say.
    pub camera: Option<bool>,
    /// In the order it was spoken. Empty when nothing was kept.
    pub lines: Vec<Spoken>,
    /// How many lines are missing before the first one.
    pub omitted_lines: u64,
    /// The names under which the call sent the Fonso its messages.
    pub passed_on: Vec<String>,
}

impl CallRecord {
    /// Reads the notice record that stands on the entry named `entry`. None for
    /// the record of something else, and for one that can't be read, which is
    /// logged once.
    pub fn of(record: &Value, entry: &str) -> Option<Self> {
        if record["sender"] != WRITER || record["view"] != VIEW {
            return None;
        }
        let mut unknown = 0;
        match Self::read(&record["data"], &mut unknown) {
            Ok(call) => {
                if unknown > 0 {
                    log(
                        entry,
                        &format!("left out, by an unknown speaker: {unknown}"),
                    );
                }
                Some(call)
            }
            Err(member) => {
                log(entry, &format!("missing or of another type: {member}"));
                None
            }
        }
    }

    /// The error is the name of the member that is missing or of another type.
    fn read(data: &Value, unknown: &mut usize) -> Result<Self, &'static str> {
        let whole = |name: &'static str| data[name].as_u64().ok_or(name);
        let list = |name: &'static str| data[name].as_array().ok_or(name);
        let mut lines = Vec::new();
        for line in list("lines")? {
            let who = match line["who"].as_str() {
                Some("person") => Who::Person,
                Some("fonso") => Who::Fonso,
                _ => {
                    *unknown += 1;
                    continue;
                }
            };
            let text = line["text"].as_str().ok_or("text")?.trim();
            if !text.is_empty() {
                let text = text.to_owned();
                lines.push(Spoken { who, text });
            }
        }
        let passed_on = list("passed_on")?.iter();
        let passed_on = passed_on.map(|id| id.as_str().map(str::to_owned));
        Ok(Self {
            call_id: data["call_id"].as_str().ok_or("call_id")?.to_owned(),
            started_at_ms: data["started_at_ms"].as_i64().ok_or("started_at_ms")?,
            duration_ms: whole("duration_ms")?,
            camera: match &data["camera"] {
                Value::Null => None,
                camera => Some(camera.as_bool().ok_or("camera")?),
            },
            lines,
            omitted_lines: whole("omitted_lines")?,
            passed_on: passed_on.collect::<Option<_>>().ok_or("passed_on")?,
        })
    }

    /// How long it took: "45 s", "6 min", "1 h 12 min".
    fn length(&self) -> String {
        let seconds = self.duration_ms / 1_000;
        let minutes = seconds / 60;
        match (minutes / 60, minutes % 60) {
            (0, 0) => format!("{seconds} s"),
            (0, minutes) => format!("{minutes} min"),
            (hours, 0) => format!("{hours} h"),
            (hours, minutes) => format!("{hours} h {minutes} min"),
        }
    }

    /// Whether there is anything to read.
    pub fn has_words(&self) -> bool {
        !self.lines.is_empty()
    }

    /// The card's first line.
    pub fn title(&self) -> String {
        joined(["Call".into(), self.length()])
    }

    /// The card's second line. `began` is when the call began, as the chat
    /// says the time of a message.
    pub fn under(&self, began: String) -> String {
        let says = if self.has_words() { OPENS } else { NOT_KEPT };
        joined([began, says.into()])
    }

    /// The line under the title of the page that holds what was said:
    /// "Today, 14:06 · 6 min · Camera on".
    pub fn heading(&self, now: i64, zone: Zone) -> String {
        let at = self.started_at_ms;
        let began = [day_name(at, now, zone), clock(at, zone)];
        let began = began.into_iter().filter(|words| !words.is_empty());
        let began = began.collect::<Vec<_>>().join(", ");
        let camera = match self.camera {
            Some(true) => "Camera on",
            _ => "",
        };
        joined([began, self.length(), camera.into()])
    }
}

/// "Today", "Yesterday", or the date, with its year when that isn't this one.
fn day_name(ms: i64, now: i64, zone: Zone) -> String {
    use chrono::Datelike as _;
    let (Some(then), Some(today)) = (day_of(ms, zone), day_of(now, zone)) else {
        return String::new();
    };
    if then == today {
        "Today".into()
    } else if Some(then) == today.pred_opt() {
        "Yesterday".into()
    } else if then.year() == today.year() {
        day(ms, zone)
    } else {
        format!("{} {}", day(ms, zone), then.year())
    }
}

/// The parts that say something, with a dot between them.
fn joined<const N: usize>(parts: [String; N]) -> String {
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" \u{b7} ")
}

/// Logs what is wrong with a record. It is read again whenever its row is
/// made again, so the same words about one entry are logged once.
fn log(entry: &str, wrong: &str) {
    if crate::log::is_news(&format!("call record {entry}"), wrong) {
        crate::log_line!("the call record of {entry}: {wrong}");
    }
}

#[cfg(test)]
#[path = "../tests/unit/call_record/tests.rs"]
mod tests;
