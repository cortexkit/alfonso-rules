//! What each tool's row says, what a call counts as in a stretch's line,
//! and which of the settings' kinds it is.
//!
//! Some modules publish them with their tool, as some already publish a
//! row's template. For the others this app has its own words for the tools
//! it knows (`fixtures/rune-chat/README.md` shows every form). A tool not
//! listed here takes the words at the head of the page behind its row
//! ([`heads`]), or shows by its name where nobody has words for it. In a
//! stretch's line, a call whose view serves a `summary` is worded by the
//! shared chat library instead ([`summarised`]).
//!
//! A call's row is made from what the Alfonso asked of the tool (the call's
//! input). How a call ended beyond failing or not (a command's exit code,
//! the lines an edit changed) is in the call's record, which this app
//! doesn't read yet. The one record a row takes words from is a resumed
//! web search's, whose input names no query ([`web_search`]).

use std::borrow::Cow;

use chat_words::{Filling, Language, Of, name, steps, text};
use serde_json::{Map, Value};

use crate::paths::{self, Root};
use crate::resumed;
use crate::summed::{self, Words, WorkKind};
use crate::tool_label::view_key;
use crate::transcript::CallFacts;

use super::items::{Body, Call, Note, Sign, Sum, Tone, Trailing};
use crate::chat_levels::Kind;

mod did;
mod heads;
mod unwritten;

pub use did::Did;

/// A call's input, as its tool was given it.
pub type Input = Map<String, Value>;

/// The title of a web search whose input names no query: one resumed
/// after its spending was approved, until its own stored record names the
/// query.
pub fn web_search(language: Language) -> String {
    text(&steps::web_search_title(language))
}

/// What a call's row says.
pub struct Row {
    pub icon: Sign,
    pub title: String,
    /// What the row says while its call runs, for a row whose title is an
    /// action ("Start a worker") rather than a name.
    working: Option<String>,
    /// The call gave no title applicable to it. Its tool name fills the row.
    named_by_tool: bool,
    pub subtitle: String,
    /// The title is code.
    pub mono: bool,
    /// The title is a file's name.
    pub cut_middle: bool,
    pub trailing: Option<Trailing>,
    pub body: Option<Body>,
}

impl Row {
    fn new(icon: Sign, title: impl Into<String>) -> Row {
        Row {
            icon,
            title: title.into(),
            working: None,
            named_by_tool: false,
            subtitle: String::new(),
            mono: false,
            cut_middle: false,
            trailing: None,
            body: None,
        }
    }

    fn working(mut self, words: impl Into<String>) -> Row {
        self.working = Some(words.into());
        self
    }

    fn subtitle(mut self, subtitle: impl Into<String>) -> Row {
        self.subtitle = subtitle.into();
        self
    }

    fn mono(mut self, mono: bool) -> Row {
        self.mono = mono;
        self
    }

    /// A quiet note at the row's end, when there is one to make.
    fn note(mut self, words: String) -> Row {
        if !words.is_empty() {
            self.trailing = Some(Trailing::Text(Note::new(words, Tone::Muted)));
        }
        self
    }

    fn words(icon: Sign, title: chat_words::Sentence, working: chat_words::Sentence) -> Row {
        Row::new(icon, text(&title)).working(text(&working))
    }
}

/// A string member of `input`, or nothing.
fn word<'a>(input: &'a Input, key: &str) -> &'a str {
    input.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Whether a `codemode` call ran no program and only read on in the result
/// of one that ran before, which it names.
fn reads_on(input: &Input) -> bool {
    input.get("code").is_none() && input.get("run_id").is_some()
}

/// A path with the person's home folder written `~`, whichever system the path
/// is from.
pub fn home(path: &str) -> String {
    for root in ["/Users/", "/home/"] {
        if let Some(rest) = path.strip_prefix(root)
            && let Some((_, inside)) = rest.split_once('/')
        {
            return format!("~/{inside}");
        }
    }
    // `C:\Users\ada\…`
    if paths::root(path) == Some(Root::Drive) {
        let (drive, inside) = path.split_at(3);
        let mut parts = inside.splitn(3, ['/', '\\']);
        if parts
            .next()
            .is_some_and(|users| users.eq_ignore_ascii_case("Users"))
            && parts.next().is_some_and(|name| !name.is_empty())
            && let Some(inside) = parts.next()
        {
            return format!("~{}{inside}", &drive[2..]);
        }
    }
    path.to_string()
}

fn file_name(path: &str) -> String {
    paths::name(path).to_string()
}

/// The folder a file is in, with the person's home folder written `~`.
fn folder(path: &str) -> String {
    let (Some(folder), name) = paths::split(path) else {
        return String::new();
    };
    // The home folder itself is only known by what lies in it.
    let shown = home(path);
    match shown[..shown.len() - name.len()].strip_suffix(['/', '\\']) {
        Some(shown) if shown.starts_with('~') => shown.to_string(),
        _ => folder.to_string(),
    }
}

/// The first line of `text` that holds anything.
pub(super) fn first_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}

/// How many outputs a list such as "3-5,8,12-15" names.
fn named(list: &str) -> usize {
    list.split(',')
        .filter(|piece| !piece.is_empty())
        .map(|piece| match piece.split_once('-') {
            Some((from, to)) => match (from.trim().parse::<usize>(), to.trim().parse::<usize>()) {
                (Ok(from), Ok(to)) if to >= from => to - from + 1,
                _ => 1,
            },
            None => 1,
        })
        .sum()
}

/// The path a file tool was given.
fn path(input: &Input) -> &str {
    PATH_FIELDS
        .into_iter()
        .map(|key| word(input, key))
        .find(|path| !path.is_empty())
        .unwrap_or_default()
}

const PATH_FIELDS: [&str; 3] = ["filePath", "path", "target"];
const PATCH_FIELDS: [&str; 3] = ["patchText", "patch", "input"];

/// A file's row: its name, then its folder.
fn file(icon: Sign, path: &str) -> Row {
    let mut row = Row::new(icon, file_name(path)).subtitle(folder(path));
    row.cut_middle = true;
    row
}

/// The files a patch names, in its order. AFT's `patch` takes the text as
/// `patchText`; other runners' `apply_patch` as `patch` or `input`. A moved
/// file counts once, by the name it had.
fn patched_files(input: &Input) -> Vec<String> {
    let text = PATCH_FIELDS
        .into_iter()
        .map(|key| word(input, key))
        .find(|text| !text.is_empty())
        .unwrap_or_default();
    let mut files: Vec<String> = Vec::new();
    for line in text.lines() {
        let named = ["*** Update File:", "*** Add File:", "*** Delete File:"]
            .into_iter()
            .find_map(|mark| line.strip_prefix(mark))
            .map(str::trim);
        if let Some(path) = named
            && !path.is_empty()
            && !files.iter().any(|held| held == path)
        {
            files.push(path.to_string());
        }
    }
    files
}

/// The unshortened path behind a heading that names one file.
pub fn file_path<'a>(tool: &str, input: &'a Input, truncated: &[String]) -> Option<Cow<'a, str>> {
    let tool = view_key(tool);
    let fields: &[&str] = match tool {
        "read" | "edit" | "write" => &PATH_FIELDS,
        "patch" | "apply_patch" => &PATCH_FIELDS,
        "aft_outline" => &["target"],
        "aft_import" => &["path"],
        _ => return None,
    };
    if truncated.iter().any(|field| {
        field
            .strip_prefix('/')
            .is_some_and(|field| fields.contains(&field))
    }) {
        return None;
    }
    let path = match tool {
        "read" | "edit" | "write" => Cow::Borrowed(path(input)),
        "aft_outline" => Cow::Borrowed(word(input, "target")),
        "aft_import" => Cow::Borrowed(word(input, "path")),
        _ => {
            let [path]: [String; 1] = patched_files(input).try_into().ok()?;
            Cow::Owned(path)
        }
    };
    (!matches!(path.as_ref(), "" | "." | "..") && !path.ends_with(['/', '\\'])).then_some(path)
}

/// A patch's row, the same as an edit's: one file by its name and folder,
/// several by their count and the folder they share.
fn patch(files: &[String], language: Language) -> Row {
    match files {
        [] => Row::words(
            Sign::Pencil,
            steps::patch_title(language),
            steps::patch_now(language),
        ),
        [only] => file(Sign::Pencil, only),
        [first, rest @ ..] => {
            let first_folder = folder(first);
            let separators = paths::separators(first);
            let mut shared: Vec<&str> = first_folder.split(separators).collect();
            for other in rest.iter().map(|path| folder(path)) {
                let parts: Vec<&str> = other.split(separators).collect();
                let same = shared
                    .iter()
                    .zip(&parts)
                    .take_while(|(a, b)| a == b)
                    .count();
                shared.truncate(same);
            }
            // Joined as the first path writes it.
            let between = first_folder.matches(separators).next().unwrap_or("/");
            let count = files.len() as u64;
            let mut row = Row::words(
                Sign::Pencil,
                steps::patch_many_title(language, count),
                steps::patch_many_now(language, count),
            )
            .subtitle(shared.join(between));
            row.cut_middle = true;
            row
        }
    }
}

/// Whom the `ask` calls in a chat go to, which the rows of those calls
/// name. An Alfonso's own chat asks the person, so its rows say "you". A
/// worker's transcript asks the Alfonso that launched the worker (a
/// Fonso), by its name, or as "its Fonso" while that name isn't known.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum AskTo {
    #[default]
    Person,
    Fonso(String),
    UnknownFonso,
}

impl AskTo {
    fn question(&self, language: Language) -> Row {
        match self {
            Self::Person => Row::words(
                Sign::Question,
                steps::ask_person_title(language),
                steps::ask_person_now(language),
            ),
            asked => {
                let recipient = asked.recipient();
                Row::words(
                    Sign::Question,
                    steps::ask_fonso_title(language, recipient.clone()),
                    steps::ask_fonso_now(language, recipient),
                )
            }
        }
    }

    fn answered_note(&self, language: Language) -> Row {
        match self {
            Self::Person => Row::words(
                Sign::Question,
                steps::ask_person_replied_title(language),
                steps::ask_person_replied_now(language),
            ),
            asked => {
                let recipient = asked.recipient();
                Row::words(
                    Sign::Question,
                    steps::ask_fonso_replied_title(language, recipient.clone()),
                    steps::ask_fonso_replied_now(language, recipient),
                )
            }
        }
    }

    fn recipient(&self) -> Option<Filling> {
        match self {
            Self::Fonso(agent) => Some(name(agent, Of::Fonso)),
            _ => None,
        }
    }
}

/// Whether the input of a call of `tool` decides what kind of thing it does.
pub fn needs_input(tool: &str) -> bool {
    unwritten::row(tool, false, Language::English).is_some()
}

/// The row of a call of `tool` whose input isn't here: it's still being written, or it's too long for the list. It never supposes what the call
/// does. `is_over`: the call has ended.
pub fn row_without_input(tool: &str, is_over: bool, ask_to: &AskTo, language: Language) -> Row {
    unwritten::row(tool, is_over, language).unwrap_or_else(|| {
        let row = row(tool, &Input::default(), ask_to, &|_| None, language);
        // Its note counts what nobody has written yet.
        Row {
            trailing: None,
            named_by_tool: true,
            ..row
        }
    })
}

/// The row of a call of `tool` with `input`, in a chat whose asks go to
/// `ask_to`. `name_of` is a Fonso's name by its id.
pub fn row(
    tool: &str,
    input: &Input,
    ask_to: &AskTo,
    name_of: &dyn Fn(&str) -> Option<String>,
    language: Language,
) -> Row {
    let action = word(input, "action");
    let words = |icon,
                 title: fn(Language) -> chat_words::Sentence,
                 now: fn(Language) -> chat_words::Sentence| {
        Row::words(icon, title(language), now(language))
    };
    let row = match view_key(tool) {
        "bash" => {
            let described = word(input, "description");
            Row::new(
                Sign::Terminal,
                if described.is_empty() {
                    first_line(word(input, "command"))
                } else {
                    described
                },
            )
            .mono(described.is_empty())
        }
        "edit" | "write" => file(Sign::Pencil, path(input)),
        "patch" | "apply_patch" => patch(&patched_files(input), language),
        "read" => {
            let lines = match (
                input.get("startLine").and_then(Value::as_u64),
                input.get("endLine").and_then(Value::as_u64),
            ) {
                (Some(from), to) => text(&steps::read_lines(language, from, to)),
                _ => String::new(),
            };
            file(Sign::FileText, path(input)).note(lines)
        }
        "grep" => {
            let within = match word(input, "include") {
                "" => file_name(word(input, "path")),
                include => include.to_string(),
            };
            Row::new(Sign::Search, word(input, "pattern"))
                .mono(true)
                .subtitle(within)
        }
        "glob" => Row::new(Sign::FolderSearch, word(input, "pattern")).mono(true),
        "aft_search" => match word(input, "query") {
            "" => Row::new(Sign::Search, word(input, "pattern")).mono(true),
            query => Row::new(Sign::Search, query),
        },
        "aft_outline" => {
            // One target, or several, of which the row names the first.
            let target = match input.get("target") {
                Some(Value::Array(several)) => {
                    several.first().and_then(Value::as_str).unwrap_or_default()
                }
                Some(Value::String(one)) => one,
                _ => "",
            };
            file(Sign::Outline, target)
        }
        "aft_zoom" => words(
            Sign::Outline,
            steps::read_symbol_title,
            steps::read_symbol_now,
        ),
        "code_search" => Row::new(Sign::Search, word(input, "query"))
            .mono(true)
            .subtitle(word(input, "repo")),
        "web_search" if resumed::resumes_only(input) => Row::new(Sign::Globe, web_search(language)),
        "web_search" => Row::new(Sign::Globe, word(input, "query")),
        "sidekick" => {
            let tasks = input
                .get("tasks")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let title = match word(input, "title") {
                "" => text(&steps::research_title(language)),
                title => title.to_owned(),
            };
            Row::new(Sign::Telescope, title)
                .note(text(&steps::research_tasks(language, tasks as u64)))
        }
        "work" => {
            let work = |title, now| words(Sign::Hammer, title, now);
            let row = match action {
                "run" => work(steps::work_run_title, steps::work_run_now),
                "settle" => work(steps::work_accept_title, steps::work_accept_now),
                "reject" => work(steps::work_reject_title, steps::work_reject_now),
                "show" => work(steps::work_read_title, steps::work_read_now),
                "prompt" => work(steps::work_answer_title, steps::work_answer_now),
                "wait" => work(steps::work_wait_title, steps::work_wait_now),
                "cancel" => work(steps::work_stop_title, steps::work_stop_now),
                "list" => work(steps::work_list_title, steps::work_list_now),
                other => Row::words(
                    Sign::Hammer,
                    steps::work_other_title(language, name(other, Of::Other)),
                    steps::work_other_now(language),
                ),
            };
            row.subtitle(match word(input, "title") {
                "" => word(input, "id"),
                title => title,
            })
        }
        "board" => {
            let changes = input.get("ops").and_then(Value::as_array).map(Vec::len);
            let row = if word(input, "verb") == "show" {
                words(Sign::Board, steps::board_read_title, steps::board_read_now)
            } else {
                words(
                    Sign::Board,
                    steps::board_update_title,
                    steps::board_update_now,
                )
            };
            row.note(changes.map_or_else(String::new, |n| {
                text(&steps::board_changes(language, n as u64))
            }))
        }
        "ctx_reduce" => words(
            Sign::Stamp,
            steps::outputs_stamp_title,
            steps::outputs_stamp_now,
        )
        .note(text(&steps::outputs_stamp_count(
            language,
            named(word(input, "drop")) as u64,
        ))),
        "ctx_memory" => {
            let memory = |title, now| words(Sign::Bookmark, title, now);
            let row = match action {
                "write" => memory(steps::memory_write_title, steps::memory_write_now),
                "accept" => memory(steps::memory_accept_title, steps::memory_accept_now),
                "keep" => memory(steps::memory_keep_title, steps::memory_keep_now),
                "update" => memory(steps::memory_update_title, steps::memory_update_now),
                "archive" => memory(steps::memory_archive_title, steps::memory_archive_now),
                "merge" => memory(steps::memory_merge_title, steps::memory_merge_now),
                "get" => memory(steps::memory_read_title, steps::memory_read_now),
                // An action this build doesn't know. Its name is the tool's
                // own word, not one a person reads, so the row doesn't show it.
                _ => memory(steps::memory_other_title, steps::memory_other_now),
            };
            row.subtitle(first_line(word(input, "content")))
        }
        "ctx_search" => Row::new(Sign::FileSearch, word(input, "query")),
        "ctx_expand" => Row {
            named_by_tool: true,
            ..words(
                Sign::FileSearch,
                steps::read_history_title,
                steps::read_history_now,
            )
        },
        "ctx_note" => {
            // One tool reads, writes, rewrites and dismisses notes, so the
            // words follow the action the call names.
            let note = |title, now| words(Sign::Bookmark, title, now);
            let row = match action {
                "read" => note(steps::note_read_title, steps::note_read_now),
                "update" => note(steps::note_update_title, steps::note_update_now),
                "dismiss" => note(steps::note_dismiss_title, steps::note_dismiss_now),
                _ => note(steps::note_write_title, steps::note_write_now),
            };
            row.subtitle(first_line(word(input, "content")))
        }
        "bash_status" => words(
            Sign::Terminal,
            steps::command_check_title,
            steps::command_check_now,
        )
        .subtitle(word(input, "taskId")),
        "bash_watch" => words(
            Sign::Terminal,
            steps::command_wait_title,
            steps::command_wait_now,
        )
        .subtitle(word(input, "taskId")),
        "bash_kill" => words(
            Sign::Terminal,
            steps::command_stop_title,
            steps::command_stop_now,
        )
        .subtitle(word(input, "taskId")),
        "room" => {
            let room = |title, now| words(Sign::Messages, title, now);
            let mut row = match action {
                "post" if input.get("urgent").and_then(Value::as_bool) == Some(true) => {
                    room(steps::room_urgent_title, steps::room_urgent_now)
                }
                "post" => room(steps::room_post_title, steps::room_post_now),
                "create" => room(steps::room_create_title, steps::room_create_now),
                "invite" => room(steps::room_invite_title, steps::room_invite_now),
                "join" => room(steps::room_join_title, steps::room_join_now),
                "leave" => room(steps::room_leave_title, steps::room_leave_now),
                "adjourn" => room(steps::room_close_title, steps::room_close_now),
                "mute" => room(steps::room_mute_title, steps::room_mute_now),
                "unmute" => room(steps::room_unmute_title, steps::room_unmute_now),
                _ => room(steps::room_list_title, steps::room_list_now),
            };
            if action == "create" {
                row = row.subtitle(word(input, "title"));
            }
            if action == "post" {
                row.body = Some(Body {
                    text: word(input, "text").to_string(),
                    ..Body::default()
                });
            }
            row
        }
        "room_wait" => words(Sign::Messages, steps::room_read_title, steps::room_read_now),
        "ask" => match action {
            "update" => words(
                Sign::Question,
                steps::ask_updated_title,
                steps::ask_updated_now,
            ),
            "append" => ask_to.answered_note(language),
            "dismiss" => words(
                Sign::Question,
                steps::ask_closed_title,
                steps::ask_closed_now,
            ),
            "list" => words(
                Sign::Question,
                steps::ask_listed_title,
                steps::ask_listed_now,
            ),
            "read" => words(Sign::Question, steps::ask_read_title, steps::ask_read_now),
            _ => ask_to.question(language),
        },
        "computer_use" => {
            let computer = |icon, title| words(icon, title, steps::computer_now);
            let row = match action {
                "read_state" => words(
                    Sign::AppWindow,
                    steps::computer_read_title,
                    steps::computer_read_now,
                ),
                "press_element" | "press_point" => {
                    computer(Sign::Pointer, steps::computer_press_title)
                }
                "write_text" | "type" => computer(Sign::Keyboard, steps::computer_type_title),
                "keys" => computer(Sign::Keyboard, steps::computer_keys_title),
                "takeover_move" => computer(Sign::Pointer, steps::computer_move_title),
                "takeover_drag" => computer(Sign::Pointer, steps::computer_drag_title),
                "takeover_scroll" => computer(Sign::Pointer, steps::computer_scroll_title),
                "wait" => computer(Sign::Timer, steps::computer_wait_title),
                "list_apps" => computer(Sign::AppWindow, steps::computer_list_title),
                "open_app" => computer(Sign::AppWindow, steps::computer_open_title),
                other => Row::new(Sign::Monitor, other.replace('_', " ")),
            };
            let target = match word(input, "target") {
                "" => word(input, "app"),
                target => target,
            };
            // An app named by its identifier shows the identifier's last word.
            let app = if !target.contains(' ') && target.contains('.') {
                target.rsplit('.').next().unwrap_or_default()
            } else {
                target
            };
            row.subtitle(app)
        }
        "codemode" => match word(input, "description") {
            "" if reads_on(input) => words(
                Sign::Braces,
                steps::program_more_title,
                steps::program_more_now,
            ),
            "" => words(
                Sign::Braces,
                steps::program_run_title,
                steps::program_run_now,
            ),
            described => Row::new(Sign::Braces, described).working(described),
        },
        "flow" => {
            let about = input
                .get("params")
                .and_then(|params| params.get("at"))
                .and_then(Value::as_str)
                .into_iter()
                .chain([word(input, "flow_id"), word(input, "template")])
                .find(|about| !about.is_empty())
                .unwrap_or_default();
            let row = if sets_a_reminder(input) {
                words(Sign::Timer, steps::reminder_title, steps::reminder_now)
            } else {
                Row::words(
                    Sign::Timer,
                    steps::automation_title(language, name(action, Of::Other)),
                    steps::automation_now(language),
                )
            };
            row.subtitle(about)
        }
        "notify" => words(Sign::Bell, steps::notice_send_title, steps::notice_send_now)
            .subtitle(word(input, "title")),
        "knowhow" => words(Sign::Book, steps::how_to_title, steps::how_to_now).subtitle(
            match word(input, "query") {
                "" => word(input, "id"),
                query => query,
            },
        ),
        "peer_inbox" => match action {
            "discard" => words(
                Sign::Messages,
                steps::message_discard_title,
                steps::message_discard_now,
            ),
            _ => Row {
                named_by_tool: true,
                ..words(
                    Sign::Messages,
                    steps::messages_read_title,
                    steps::messages_read_now,
                )
            },
        },
        "peer_list" => words(
            Sign::People,
            steps::fonsos_list_title,
            steps::fonsos_list_now,
        ),
        // One tool starts a consult and manages the ones running, so the
        // words follow the action the call names.
        "athena" => {
            let panel = |title, now| words(Sign::People, title, now);
            let row = match action {
                "list" => panel(steps::panel_list_title, steps::panel_list_now),
                "show" => panel(steps::panel_read_title, steps::panel_read_now),
                "pause" => panel(steps::panel_pause_title, steps::panel_pause_now),
                "resume" => panel(steps::panel_resume_title, steps::panel_resume_now),
                "cancel" => panel(steps::panel_stop_title, steps::panel_stop_now),
                _ => panel(steps::panel_ask_title, steps::panel_ask_now),
            };
            row.subtitle(first_line(word(input, "prompt")))
        }
        // The words of the page behind the row, or for a tool that nobody has
        // words for its name and the first thing it was given that is words.
        _ => heads::row(tool, input, name_of, language).unwrap_or_else(|| {
            Row::new(Sign::Wrench, tool).subtitle(first_line(
                input.values().find_map(Value::as_str).unwrap_or_default(),
            ))
        }),
    };
    // No row is without a title.
    if row.title.is_empty() {
        Row {
            title: tool.to_string(),
            named_by_tool: true,
            ..row
        }
    } else {
        row
    }
}

/// When a rule sorts one tool's calls by what they were asked to do: the
/// input field the rule reads, and the values that take the rule's kind.
/// A rule with no condition takes every call of its tool.
pub(super) struct KindWhen {
    pub field: &'static str,
    pub any_of: &'static [&'static str],
}

/// One rule sorting tool calls into a kind. Rules are tried in order: the
/// first rule whose tool matches and whose condition holds wins, then a
/// rule for the same tool with no condition, then Other tools. A tool
/// whose kind changes with what it is asked to do has its conditional
/// rule just before its unconditional one.
pub(super) struct KindRule {
    pub tool: &'static str,
    pub when: Option<KindWhen>,
    pub kind: Kind,
}

/// The kind each tool's calls take. The shell and file tools and the
/// worker and room tools take the kinds their owners named; the kinds of
/// the remaining tools are this app's guess. The phone app pins a copy of
/// this table (`fixtures/chat-levels-v1/tool-kinds.json`) and sorts its
/// own calls with it, so a change here regenerates that file. It looks each
/// name up as it comes, so a renamed tool has a row under both names, where
/// this app asks for the first name only ([`view_key`]).
pub(super) const KIND_RULES: &[KindRule] = &[
    KindRule {
        tool: "bash",
        when: None,
        kind: Kind::Shell,
    },
    KindRule {
        tool: "bash_watch",
        when: None,
        kind: Kind::Shell,
    },
    KindRule {
        tool: "bash_kill",
        when: None,
        kind: Kind::Shell,
    },
    KindRule {
        tool: "bash_write",
        when: None,
        kind: Kind::Shell,
    },
    KindRule {
        tool: "edit",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "write",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "patch",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "apply_patch",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "aft_delete",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "delete",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "aft_move",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "move",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "ast_grep_replace",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "ast_replace",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "aft_import",
        when: None,
        kind: Kind::Edits,
    },
    KindRule {
        tool: "read",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "grep",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "glob",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_outline",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "outline",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_zoom",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "zoom",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_callgraph",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "callgraph",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_inspect",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "inspect",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "aft_conflicts",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "conflicts",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "ast_grep_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "ast_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "web_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "code_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "github_code_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "ctx_search",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "ctx_expand",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "knowhow",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "room_wait",
        when: None,
        kind: Kind::Reads,
    },
    KindRule {
        tool: "sidekick",
        when: None,
        kind: Kind::Workers,
    },
    KindRule {
        tool: "athena",
        when: None,
        kind: Kind::Workers,
    },
    KindRule {
        tool: "bash_status",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "ctx_reduce",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "ctx_memory",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "ctx_note",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "board",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "inbox",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "peer_list",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "athena_view",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "ask",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "work",
        when: Some(KindWhen {
            field: "action",
            any_of: &["run", "prompt", "resume", "pause", "cancel", "wait"],
        }),
        kind: Kind::Workers,
    },
    KindRule {
        tool: "work",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "peer_inbox",
        when: Some(KindWhen {
            field: "action",
            any_of: &["read"],
        }),
        kind: Kind::Reads,
    },
    KindRule {
        tool: "peer_inbox",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "aft_safety",
        when: Some(KindWhen {
            field: "op",
            any_of: &["undo", "restore"],
        }),
        kind: Kind::Edits,
    },
    KindRule {
        tool: "safety",
        when: Some(KindWhen {
            field: "op",
            any_of: &["undo", "restore"],
        }),
        kind: Kind::Edits,
    },
    KindRule {
        tool: "aft_safety",
        when: None,
        kind: Kind::Housekeeping,
    },
    KindRule {
        tool: "safety",
        when: None,
        kind: Kind::Housekeeping,
    },
];

impl KindRule {
    fn holds(&self, input: &Input) -> bool {
        match &self.when {
            None => true,
            Some(when) => when.any_of.contains(&word(input, when.field)),
        }
    }
}

/// Which of the settings' kinds a call of `tool` with `input` is: the
/// first table rule whose tool matches and whose condition holds, or
/// Other tools when no rule matches.
pub fn kind(tool: &str, input: &Input) -> Kind {
    let tool = view_key(tool);
    KIND_RULES
        .iter()
        .find(|rule| rule.tool == tool && rule.holds(input))
        .map(|rule| rule.kind)
        .unwrap_or(Kind::Other)
}

/// The shared chat library's words for `call`, when `facts` hold a
/// `summary` of the view its runner named ([`summed::words`]). A call with
/// no key or pin, or whose view serves no summary, has none, and is worded
/// by [`sum`] and sorted by [`kind`].
pub fn summarised(call: &Call, facts: &dyn CallFacts) -> Option<Words> {
    let pinned = call.pinned.as_deref()?;
    summed::words(&pinned.tool, &pinned.key, &pinned.pin, facts)
}

/// The settings' kind for the library's kind of work: the level table
/// names the same kinds, the library's "command" being its Commands.
pub fn level_kind(work: WorkKind) -> Kind {
    match work {
        WorkKind::Command => Kind::Shell,
        WorkKind::Edit => Kind::Edits,
        WorkKind::Read => Kind::Reads,
        WorkKind::Worker => Kind::Workers,
        WorkKind::Message => Kind::Sent,
        WorkKind::Housekeeping => Kind::Housekeeping,
        WorkKind::Other => Kind::Other,
    }
}

/// Whether a call of `flow` starts the automation that wakes a Fonso at a time. Newer templates carry the name of their package.
fn sets_a_reminder(input: &Input) -> bool {
    let template = word(input, "template");
    template
        .strip_prefix("cortexkit--flow-")
        .unwrap_or(template)
        == "remind-at"
}

/// What a call of `tool` with `input` counts as when a stretch is folded
/// into one line.
pub fn sum(tool: &str, input: &Input) -> Sum {
    let action = word(input, "action");
    let of = |key: &str, did: Did, thing: Option<&str>| Sum {
        key: key.to_string(),
        did,
        once: false,
        thing: thing.filter(|thing| !thing.is_empty()).map(str::to_string),
    };
    let files = |key, did| of(key, did, Some(path(input)));
    let other = |key, did| of(key, did, None);
    let once = |key, did| Sum {
        once: true,
        ..other(key, did)
    };
    match view_key(tool) {
        "read" | "aft_outline" | "aft_zoom" => files("read", Did::ReadFiles),
        "edit" | "patch" | "apply_patch" => files("edit", Did::EditFiles),
        "write" => files("write", Did::WriteFiles),
        "grep" | "glob" | "aft_search" | "code_search" | "ctx_search" => {
            other("search", Did::Search)
        }
        "board" if word(input, "verb") == "show" => other("board-read", Did::BoardRead),
        "room" if action == "post" => of("room", Did::RoomPost, Some(word(input, "room_id"))),
        "room_wait" => of("room-read", Did::RoomRead, Some(word(input, "room_id"))),
        "ask" if action.is_empty() || action == "create" => other("ask", Did::AskMade),
        "ask" => of("ask-update", Did::AskUpdated, Some(word(input, "id"))),
        "work" if action == "run" => other("work", Did::WorkRun),
        // Only a write saves a memory. Other actions count as what they did.
        "ctx_memory" => match action {
            "write" => other("memory", Did::MemoryWrite),
            "update" => other("memory-update", Did::MemoryUpdate),
            "archive" => other("memory-archive", Did::MemoryArchive),
            "accept" => other("memory-accept", Did::MemoryAccept),
            "keep" => other("memory-keep", Did::MemoryKeep),
            "merge" => once("memory-merge", Did::MemoryMerge),
            "get" => once("memory-read", Did::MemoryRead),
            _ => once("memory-manage", Did::MemoryOther),
        },
        "bash_watch" | "bash_status" => of("wait", Did::CommandWait, Some(word(input, "taskId"))),
        "bash_kill" => of("stop", Did::CommandStop, Some(word(input, "taskId"))),
        "codemode" if reads_on(input) => other("read", Did::ProgramMore),
        "bash" => other("bash", Did::RunCommands),
        "web_search" => other("web", Did::SearchWeb),
        "computer_use" => other("screen", Did::UseComputer),
        "browser_use" => other("browser", Did::UseBrowser),
        "board" => other("board", Did::BoardUpdate),
        "room" => once("rooms", Did::RoomsManage),
        "work" => once("work-manage", Did::WorkOther),
        "sidekick" => other("sidekick", Did::Sidekick),
        "ctx_reduce" => once("stamp", Did::OutputsStamp),
        "codemode" => other("program", Did::ProgramRun),
        "flow" if sets_a_reminder(input) => other("flow", Did::Reminder),
        "flow" => once("flow-manage", Did::AutomationsManage),
        "notify" => other("notify", Did::NoticeSend),
        _ => other(tool, Did::Unknown(tool.to_owned())),
    }
}

/// The running line can be improved by a served summary when there is no useful
/// input to name or the app knows only the tool’s name.
pub fn only_names(row: &Row, sum: &Sum) -> bool {
    row.named_by_tool || (row.working.is_none() && matches!(sum.did, Did::Unknown(_)))
}

/// The short line showing what the Fonso is doing now, when the chat hides its work.
pub fn doing(tool: &str, row: &Row, sum: &Sum, language: Language) -> String {
    if tool == "bash" {
        return row.title.clone();
    }
    if let Some(working) = &row.working {
        return working.clone();
    }
    let subject = |of| name(&row.title, of);
    text(&match &sum.did {
        Did::ReadFiles => steps::read_file_now(language, subject(Of::Address)),
        Did::EditFiles => steps::edit_file_now(language, subject(Of::Address)),
        Did::WriteFiles => steps::write_file_now(language, subject(Of::Address)),
        Did::Search => steps::search_now(language, subject(Of::Other)),
        Did::SearchWeb => steps::web_search_now(language),
        Did::UseComputer => steps::computer_now(language),
        Did::UseBrowser => steps::browser_now(language),
        Did::Sidekick => steps::research_now(language),
        _ => steps::unknown_tool_now(language, name(tool, Of::Other)),
    })
}

#[cfg(test)]
#[path = "../../tests/unit/rows/tools/tests.rs"]
mod tests;
