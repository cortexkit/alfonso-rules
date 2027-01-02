//! What one computer says about itself, read member by member.

use std::{collections::BTreeMap, fmt};

use sentences::{Millis, outside, outside_up_to};
use serde_json::value::RawValue;
use service_answers::answer::{Fields, plain, reason};

use crate::{causes::Listed, notes::notes_in, rules::Which, version::Version};

/// The form of the answer that this crate reads.
const SCHEMA: &str = "ck.computer/v1";
/// The form of the report on updates in it.
const REPORT_SCHEMA: &str = "ck.upgrade.check/v1";

/// A whole answer in bytes. An ordinary one has some hundred kilobytes.
const BODY: usize = 4 * 1024 * 1024;
/// The parts of CortexKit on one computer, the rows of its updates, and the devices that have confirmed one. There are about twenty.
const ENTRIES: usize = 1_000;
/// An id, a name or a version in bytes. One that is longer isn't read at all, because a cut one would be another one.
pub(crate) const SHORT: usize = 1_024;
/// A sentence from a computer in bytes.
const SENTENCE: usize = 16 * 1024;
/// The parts that a part comes with.
const WITH: usize = 16;
/// How far a line of a text with several lines can be indented, in spaces. That's enough for a list in a list in a list.
const INDENTED: usize = 16;

/// Why an answer can't be read at all. Its text never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable(String);

impl Unreadable {
    pub(crate) fn new(reason: &str) -> Self {
        Self(reason.to_owned())
    }

    /// What is wrong, in one line.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Unreadable {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not a computer's answer: {}", self.0)
    }
}

impl std::error::Error for Unreadable {}

/// A sentence that another computer has written, in English. An app draws it as somebody else's words, apart from its own.
///
/// It's whole. Only what nobody can see isn't in it any more, nor what turns the direction of writing, and line breaks are spaces. One
/// with letters from right to left begins and ends with an invisible mark (U+2068 and U+2069), so that it doesn't turn the text around it.
///
/// The text of [`VersionNotes`](crate::VersionNotes) keeps its line breaks. It has no such marks, because a line never turns the next one.
#[derive(Clone, PartialEq, Eq)]
pub struct Served(String);

impl Served {
    fn read(text: &str) -> Option<Self> {
        (text.len() <= SENTENCE)
            .then(|| outside_up_to(text, usize::MAX))
            .flatten()
            .map(Self)
    }

    /// A text with several lines in Markdown. Each line is cleaned like a sentence, and what Markdown reads from the spaces at its beginning
    /// and its end is kept: how far something is indented, and that a line ends there. Several empty lines are one, because many of them could
    /// push something out of sight.
    pub(crate) fn with_lines(text: &str) -> Option<Self> {
        let mut lines: Vec<String> = Vec::new();
        for line in text.lines() {
            match clean_line(line) {
                Some(line) => lines.push(line),
                None if lines.last().is_some_and(|last| !last.is_empty()) => {
                    lines.push(String::new());
                }
                None => {}
            }
        }
        let text = lines.join("\n");
        let text = text.trim_end();
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// The words.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

/// One line of a text, or `None` if nothing of it can be seen.
fn clean_line(line: &str) -> Option<String> {
    let seen = outside_up_to(line, usize::MAX)?;
    // The marks around letters from right to left. Before a dash or a number sign they would take its meaning away.
    let seen = seen.trim_matches(['\u{2068}', '\u{2069}']);
    let indented: usize = line
        .chars()
        .take_while(|ch| ch.is_whitespace())
        .map(|ch| if ch == '\t' { 4 } else { 1 })
        .sum();
    let breaks_here = if line.ends_with("  ") { "  " } else { "" };
    let indent = " ".repeat(indented.min(INDENTED));
    Some(format!("{indent}{seen}{breaks_here}"))
}

/// Only its length, so that it stays out of every log.
impl fmt::Debug for Served {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Served({} bytes)", self.0.len())
    }
}

/// What one computer says about itself: its CortexKit, the parts and the updates. It owns everything in it.
///
/// A member that can't be read costs only itself and counts as unknown. So does a word that this version doesn't know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    read_at_ms: Option<Millis>,
    pub(crate) cortexkit: Option<Version>,
    /// By the part's id.
    pub(crate) parts: BTreeMap<String, Part>,
    /// How many entries of the list of parts couldn't be read. `None` if there was no list.
    left_out: Option<usize>,
    pub(crate) report: Option<Report>,
    /// The update that goes on there, or the last one.
    pub(crate) apply: Option<Apply>,
    pub(crate) its_word: ItsWord,
    /// The yeses with which other devices can still start an update there, one for each device. A new plan ends them all, and so does every update
    /// that begins there, whoever started it.
    pub(crate) kept: Vec<Yes>,
}

/// One part of CortexKit on a computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) name: Option<String>,
    /// The version that runs, or that is installed if the computer names no other.
    pub(crate) version: Option<Version>,
    /// The version on the disk. It differs from the one that runs when the part was updated and not restarted yet.
    pub(crate) installed: Option<Version>,
    /// The ids of the parts that bring this one along. Then it has no version of its own.
    pub(crate) comes_with: Vec<String>,
    pub(crate) state: State,
    /// It stands still for a while, and the computer itself starts it again: for an update, or because its start was put off.
    pub(crate) goes_on: bool,
    pub(crate) enabled: Option<bool>,
    pub(crate) live: Option<bool>,
    pub(crate) health: Health,
    pub(crate) health_line: Option<Served>,
    /// Why it isn't well. It's only for the words: whether the part needs attention, its health says.
    pub(crate) causes: Listed,
}

/// How a part runs. The words are those of the computer's list of its parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum State {
    Starting,
    Running,
    Unresponsive,
    Restarting,
    Draining,
    /// Its data is being brought back from a backup.
    Restoring,
    Stopped,
    Failed,
    Disabled,
    #[default]
    Unknown,
}

/// What a part says about its health.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Health {
    Ok,
    Degraded,
    Failing,
    Unresponsive,
    /// The part can't say anything about its health and is never asked, such as the message bus server.
    NotReported,
    /// It hasn't been asked yet, or the computer says a word that this version doesn't know, or nothing.
    #[default]
    Unknown,
}

/// The computer's own check for updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    /// How many rows it has, those that can't be read among them.
    pub(crate) count: usize,
    pub(crate) rows: Vec<Row>,
    /// Whether the list of releases could be read. Without it, a report without rows says nothing.
    pub(crate) is_complete: bool,
    pub(crate) digest: Option<String>,
    /// The version of Alfonso on that computer.
    pub(crate) app: Option<Version>,
}

/// One part that can be updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) id: String,
    pub(crate) name: Option<String>,
    pub(crate) from: Option<Version>,
    pub(crate) to: Version,
    /// The part whose row has the notes of this one, too.
    pub(crate) notes_in: Option<Which>,
}

/// An update that goes on, or the last one that ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Apply {
    pub(crate) digest: Option<String>,
    pub(crate) came_to: CameTo,
    /// By that computer's clock.
    pub(crate) started_at_ms: Option<Millis>,
    /// The device whose yes began it. `None` if somebody began it at that computer.
    pub(crate) by: Option<String>,
    /// When the yes was signed, by the clock of the device that signed it.
    pub(crate) issued_at_ms: Option<Millis>,
    /// What it says about its end.
    pub(crate) says: Option<Served>,
    /// The parts that were well before it and weren't after it. `None` if the computer is too old to say so.
    pub(crate) worse: Option<Vec<String>>,
    /// How long it was over when the computer said this.
    pub(crate) over_for_ms: Option<Millis>,
}

/// What became of an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CameTo {
    GoesOn(Progress),
    Succeeded,
    /// It didn't begin, because the computer had found another list of updates by then than the one that was confirmed. If it finished or undid an
    /// earlier update first that was cut off, it says the same.
    PlanChanged,
    /// Only if the computer says exactly that. Every other failure can have left something half done.
    NothingChanged,
    NotFinished {
        /// Some parts are updated and nothing is worse than before. Starting the update once more finishes it.
        once_more: bool,
    },
}

/// What a computer keeps after somebody has confirmed an update on another device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Yes {
    pub(crate) digest: String,
    pub(crate) by: String,
    /// By that computer's clock.
    pub(crate) good_until_ms: Option<Millis>,
    /// By the clock of the device that signed it.
    pub(crate) issued_at_ms: Option<Millis>,
}

/// How far an update is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// What it's doing.
    pub phase: Phase,
    /// How much of a download has arrived, from 0 to 100.
    pub percent: Option<u8>,
}

/// What an update is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// It fetches the new versions.
    Download,
    /// It makes the backup that comes before the update.
    Backup,
    /// It puts the new versions in place.
    Install,
    /// The parts start again.
    Restart,
    /// It looks whether everything works.
    Check,
    /// Something else, or nobody knows.
    #[default]
    Other,
}

/// Whether an update can be started without somebody at that computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum ItsWord {
    Possible,
    Not {
        code: Option<String>,
        sentence: Option<Served>,
    },
    #[default]
    Unknown,
}

impl Snapshot {
    /// Reads one computer's answer, `ck.computer/v1`.
    ///
    /// # Errors
    ///
    /// Only if it isn't such an answer at all: no JSON, too large, or of another form. Everything else that can't be read is unknown.
    pub fn read(body: &[u8]) -> Result<Self, Unreadable> {
        Self::of(object(body, BODY)?)
    }

    /// Reads `{"computer": …}`, which is how the service for paired devices passes a computer's answer on.
    ///
    /// # Errors
    ///
    /// If it isn't such an answer, or if [`Snapshot::read`] couldn't read the computer in it.
    pub fn read_answer(body: &[u8]) -> Result<Self, Unreadable> {
        let computer = Fields::of(object(body, BODY)?)
            .one("computer")
            .ok_or_else(|| Unreadable::new("no computer in it"))?;
        Self::of(computer)
    }

    /// When the computer said all this, by its own clock.
    #[must_use]
    pub fn read_at_ms(&self) -> Option<Millis> {
        self.read_at_ms
    }

    /// How many parts aren't in the table because their entry couldn't be read, for a log. `None` if the whole list couldn't be read.
    #[must_use]
    pub fn left_out(&self) -> Option<usize> {
        self.left_out
    }

    /// The update that is under way there.
    pub(crate) fn goes_on(&self) -> Option<Progress> {
        match self.apply.as_ref()?.came_to {
            CameTo::GoesOn(progress) => Some(progress),
            _ => None,
        }
    }

    /// Whether every part that the computer named is known here. Otherwise a part that's missing may be there all the same.
    pub(crate) fn has_all_parts(&self) -> bool {
        self.left_out == Some(0)
    }

    fn of(raw: &RawValue) -> Result<Self, Unreadable> {
        let fields = Fields::of(raw);
        if fields.text("schema").as_deref() != Some(SCHEMA) {
            return Err(Unreadable(format!("its form isn't {SCHEMA}")));
        }
        let member = |name| fields.one(name).map(Fields::of);
        let list = fields.one("parts").and_then(list);
        let (parts, left_out) = match list {
            Some(list) => {
                let (parts, left_out) = read_parts(&list);
                (parts, Some(left_out))
            }
            None => (BTreeMap::new(), None),
        };
        let updates = member("updates");
        let update = |name| updates.as_ref().and_then(|updates| updates.one(name));
        let from_here = member("update_from_here");
        let read_at_ms = fields.one("read_at_ms").and_then(|raw| plain(raw).ok());
        Ok(Self {
            read_at_ms,
            cortexkit: member("cortexkit").and_then(|cortexkit| version(&cortexkit, "version")),
            parts,
            left_out,
            report: update("report").and_then(read_report),
            apply: update("apply").and_then(|raw| read_apply(raw, read_at_ms)),
            its_word: from_here.as_ref().map(read_its_word).unwrap_or_default(),
            kept: from_here
                .map(|from_here| read_yeses(&from_here, read_at_ms))
                .unwrap_or_default(),
        })
    }
}

/// The body as one JSON object, still unread. It may have so many bytes.
pub(crate) fn object(body: &[u8], most: usize) -> Result<&RawValue, Unreadable> {
    if body.len() > most {
        return Err(Unreadable(format!("{} bytes long", body.len())));
    }
    let raw: &RawValue =
        serde_json::from_slice(body).map_err(|error| Unreadable(reason(&error)))?;
    if raw.get().starts_with('{') {
        Ok(raw)
    } else {
        Err(Unreadable::new("not an object"))
    }
}

pub(crate) fn list(raw: &RawValue) -> Option<Vec<&RawValue>> {
    serde_json::from_str(raw.get()).ok()
}

pub(crate) fn flag(fields: &Fields<'_>, name: &str) -> Option<bool> {
    plain(fields.one(name)?).ok()
}

pub(crate) fn short(fields: &Fields<'_>, name: &str) -> Option<String> {
    fields.text(name).filter(|text| text.len() <= SHORT)
}

/// An id as it came. One of which nothing can be seen is none, because it has to stand in for a missing name.
fn id(fields: &Fields<'_>, name: &str) -> Option<String> {
    short(fields, name).filter(|id| outside(id).is_some())
}

pub(crate) fn version(fields: &Fields<'_>, name: &str) -> Option<Version> {
    Version::read(&short(fields, name)?)
}

fn served(fields: &Fields<'_>, name: &str) -> Option<Served> {
    Served::read(&fields.text(name)?)
}

/// The parts, and how many entries were left out.
fn read_parts(list: &[&RawValue]) -> (BTreeMap<String, Part>, usize) {
    let mut parts = BTreeMap::new();
    let mut left_out = list.len().saturating_sub(ENTRIES);
    for raw in list.iter().take(ENTRIES) {
        let fields = Fields::of(raw);
        let Some(id) = id(&fields, "module_id") else {
            left_out += 1;
            continue;
        };
        let part = read_part(&fields, &id);
        parts
            .entry(id)
            // Nobody can say which of two entries counts, so nothing is known about that part.
            .and_modify(|part| *part = Part::default())
            .or_insert(part);
    }
    (parts, left_out)
}

fn read_part(fields: &Fields<'_>, id: &str) -> Part {
    let stopped = fields.one("stopped").map(Fields::of);
    let code = stopped.and_then(|stopped| short(&stopped, "code"));
    let installed = version(fields, "installed_version");
    Part {
        name: short(fields, "name").and_then(|name| outside(&name)),
        version: version(fields, "version").or_else(|| installed.clone()),
        installed,
        comes_with: fields.one("comes_with").map(read_with).unwrap_or_default(),
        state: fields
            .text("state")
            .map_or(State::Unknown, |word| State::read(&word)),
        goes_on: matches!(code.as_deref(), Some("updating" | "start_waits"))
            || flag(fields, "waits_for_previous") == Some(true),
        enabled: flag(fields, "enabled"),
        live: flag(fields, "live"),
        health: fields
            .text("health")
            .map_or(Health::Unknown, |word| Health::read(&word)),
        health_line: served(fields, "health_line"),
        causes: fields
            .one("causes")
            .map(|raw| Listed::read(raw, id))
            .unwrap_or_default(),
    }
}

/// One id or a list of them.
fn read_with(raw: &RawValue) -> Vec<String> {
    let ids: Vec<String> = match plain::<String>(raw) {
        Ok(one) => vec![one],
        Err(_) => plain(raw).unwrap_or_default(),
    };
    ids.into_iter()
        .filter(|id| id.len() <= SHORT && outside(id).is_some())
        .take(WITH)
        .collect()
}

impl State {
    fn read(word: &str) -> Self {
        match word {
            "starting" => Self::Starting,
            "running" => Self::Running,
            "unresponsive" => Self::Unresponsive,
            "restarting" => Self::Restarting,
            "draining" => Self::Draining,
            "restoring" => Self::Restoring,
            "stopped" => Self::Stopped,
            "failed" => Self::Failed,
            "disabled" => Self::Disabled,
            _ => Self::Unknown,
        }
    }
}

impl Health {
    fn read(word: &str) -> Self {
        match word {
            "ok" => Self::Ok,
            "degraded" => Self::Degraded,
            "failing" => Self::Failing,
            "unresponsive" => Self::Unresponsive,
            "not_reported" => Self::NotReported,
            _ => Self::Unknown,
        }
    }
}

fn read_report(raw: &RawValue) -> Option<Report> {
    let fields = Fields::of(raw);
    if fields.has("schema") && fields.text("schema").as_deref() != Some(REPORT_SCHEMA) {
        return None;
    }
    let list = fields.one("updates").and_then(list)?;
    let index = fields.one("index").map(Fields::of);
    let app = fields.one("app").map(Fields::of);
    Some(Report {
        count: list.len(),
        rows: list
            .iter()
            .take(ENTRIES)
            .filter_map(|raw| {
                let fields = Fields::of(raw);
                let id = id(&fields, "id")?;
                Some(Row {
                    notes_in: notes_in(&fields, &Which::named(&id)),
                    id,
                    name: short(&fields, "name").and_then(|name| outside(&name)),
                    from: version(&fields, "from"),
                    to: version(&fields, "to")?,
                })
            })
            .collect(),
        is_complete: index.and_then(|index| index.text("state")).as_deref() == Some("ok"),
        digest: digest(&fields),
        app: app.and_then(|app| version(&app, "installed")),
    })
}

/// A SHA-256 as the service writes it. Nothing else is ever put before the person to be signed.
fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `None` if there never was an update.
fn read_apply(raw: &RawValue, read_at_ms: Option<Millis>) -> Option<Apply> {
    let fields = Fields::of(raw);
    let state = fields.text("state")?;
    let result = fields.text("result");
    let error = fields.one("error").map(Fields::of);
    let code = error.as_ref().and_then(|error| error.text("code"));
    let came_to = match (state.as_str(), result.as_deref()) {
        ("running", _) => CameTo::GoesOn(read_progress(&fields)),
        ("succeeded", result) if result != Some("partly") => CameTo::Succeeded,
        ("failed", Some("failed" | "nothing_changed")) if code.as_deref() == Some("plan_stale") => {
            CameTo::PlanChanged
        }
        (_, Some("nothing_changed")) => CameTo::NothingChanged,
        (_, result) => CameTo::NotFinished {
            once_more: result == Some("partly")
                && fields
                    .one("worse")
                    .and_then(|raw| plain::<Vec<String>>(raw).ok())
                    .is_some_and(|worse| worse.is_empty()),
        },
    };
    Some(Apply {
        digest: digest(&fields),
        came_to,
        started_at_ms: moment(&fields, "started_at_ms"),
        by: short(&fields, "by"),
        issued_at_ms: moment(&fields, "issued_at_ms"),
        says: error
            .and_then(|error| served(&error, "sentence"))
            .or_else(|| served(&fields, "sentence")),
        worse: fields.one("worse").and_then(|raw| plain(raw).ok()),
        over_for_ms: moment(&fields, "finished_at_ms")
            .zip(read_at_ms)
            .map(|(end, now)| now.saturating_sub(end)),
    })
}

/// Those that were still good when the computer said so. One that can't be read doesn't hide the others.
fn read_yeses(from_here: &Fields<'_>, read_at_ms: Option<Millis>) -> Vec<Yes> {
    let rows = from_here.one("approvals").and_then(list);
    rows.unwrap_or_default()
        .into_iter()
        .take(ENTRIES)
        .filter_map(read_yes)
        // Both moments are by the same clock.
        .filter(|yes| {
            yes.good_until_ms
                .zip(read_at_ms)
                .is_none_or(|(end, now)| now < end)
        })
        .collect()
}

fn read_yes(raw: &RawValue) -> Option<Yes> {
    let fields = Fields::of(raw);
    Some(Yes {
        digest: digest(&fields)?,
        by: short(&fields, "by")?,
        good_until_ms: moment(&fields, "good_until_ms"),
        issued_at_ms: moment(&fields, "issued_at_ms"),
    })
}

fn digest(fields: &Fields<'_>) -> Option<String> {
    fields.text("plan_digest").filter(|text| is_digest(text))
}

/// A number, or the same number as text: in what a person signs, every value is text.
fn moment(fields: &Fields<'_>, name: &str) -> Option<Millis> {
    let number = plain(fields.one(name)?).ok();
    number.or_else(|| fields.text(name)?.parse().ok())
}

fn read_progress(apply: &Fields<'_>) -> Progress {
    let Some(progress) = apply.one("progress").map(Fields::of) else {
        return Progress::default();
    };
    let number = |name| plain::<u64>(progress.one(name)?).ok();
    let phase = match progress.text("phase").as_deref() {
        Some("download") => Phase::Download,
        Some("backup") => Phase::Backup,
        Some("install") => Phase::Install,
        Some("restart") => Phase::Restart,
        Some("check") => Phase::Check,
        _ => Phase::Other,
    };
    let percent = number("done_bytes")
        .zip(number("total_bytes"))
        .filter(|(done, total)| phase == Phase::Download && done <= total)
        .and_then(|(done, total)| {
            let percent = (u128::from(done) * 100).checked_div(u128::from(total))?;
            u8::try_from(percent).ok()
        });
    Progress { phase, percent }
}

fn read_its_word(fields: &Fields<'_>) -> ItsWord {
    match flag(fields, "possible") {
        Some(true) => ItsWord::Possible,
        Some(false) => ItsWord::Not {
            code: short(fields, "code"),
            sentence: served(fields, "sentence"),
        },
        None => ItsWord::Unknown,
    }
}
