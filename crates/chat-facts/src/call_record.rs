//! What Voice and Media recorded of a voice call once it had ended: when it
//! was, how long it took and what was said. A chat shows it as the call's
//! card, and the card opens everything that was said.
//!
//! The words of a call never go into the log, so a record that can't be read
//! is logged by the name of what is wrong with it, and never by its value.

use serde_json::Value;

use chat_words::{Filling, Language, Of, Sentence, digits, facts, text, times};

use crate::clock::{Zone, date, day_of, time};

/// The module that writes the record, and its view in the one version read
/// here. Another version can mean something else by the same names.
const WRITER: &str = "colliculus";
const VIEW: &str = "nv1:colliculus:call:1";

/// Stands above the first words of a call whose beginning is missing.
pub fn start_missing(language: Language) -> String {
    text(&facts::voice_call_start_missing(language))
}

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
    fn length(&self, language: Language) -> Sentence {
        let seconds = self.duration_ms / 1_000;
        let minutes = seconds / 60;
        match (minutes / 60, minutes % 60) {
            (0, 0) => times::span_seconds(language, digits(seconds)),
            (0, minutes) => times::voice_minutes(language, minutes),
            (hours, 0) => times::voice_hours(language, hours),
            (hours, minutes) => times::voice_hours_minutes(language, hours, minutes),
        }
    }

    /// Whether there is anything to read.
    pub fn has_words(&self) -> bool {
        !self.lines.is_empty()
    }

    /// The card's first line.
    pub fn title(&self, language: Language) -> String {
        text(&facts::voice_call_title(
            language,
            Filling::words(self.length(language)),
        ))
    }

    /// The card's second line. `began` is when the call began, as the chat
    /// says the time of a message.
    pub fn under(&self, began: String, language: Language) -> String {
        let began = Filling::name(&began, Of::Other, None);
        text(&if self.has_words() {
            facts::voice_call_opens(language, began)
        } else {
            facts::voice_call_not_kept(language, began)
        })
    }

    /// The line under the title of the page that holds what was said:
    /// "Today, 14:06 · 6 min · Camera on".
    pub fn heading(&self, now: i64, zone: Zone, language: Language) -> String {
        use facts::VoiceCallHeadingCamera;

        let at = self.started_at_ms;
        let began = zone.at(at).map(|time_of_day| {
            let clock = time(&time_of_day, false, language);
            if let Some(day) = day_name(at, now, zone, language) {
                times::call_dated_clock(language, Filling::words(clock), Filling::words(day))
            } else {
                clock
            }
        });
        let camera = if self.camera == Some(true) {
            VoiceCallHeadingCamera::On
        } else {
            VoiceCallHeadingCamera::Other
        };
        text(&facts::voice_call_heading(
            language,
            began.map(Filling::words),
            camera,
            Filling::words(self.length(language)),
        ))
    }
}

/// "Today", "Yesterday", or the date, with its year when that isn't this one.
fn day_name(ms: i64, now: i64, zone: Zone, language: Language) -> Option<Sentence> {
    use chrono::Datelike as _;
    let (then, today) = (day_of(ms, zone)?, day_of(now, zone)?);
    Some(if then == today {
        times::today(language)
    } else if Some(then) == today.pred_opt() {
        times::yesterday(language)
    } else {
        let year = (then.year() != today.year()).then(|| digits(then.year()));
        date(then, year, language)
    })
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
