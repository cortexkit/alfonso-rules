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
//! web search's, whose input names no query ([`WEB_SEARCH`]).

use std::borrow::Cow;

use serde_json::{Map, Value};

use crate::paths::{self, Root};
use crate::resumed;
use crate::summed::{self, Words, WorkKind};
use crate::tool_label::view_key;
use crate::transcript::CallFacts;

use super::items::{Body, Call, Note, Sign, Sum, Tone, Trailing};
use crate::chat_levels::Kind;

mod heads;

/// A call's input, as its tool was given it.
pub type Input = Map<String, Value>;

/// The title of a web search whose input names no query: one resumed
/// after its spending was approved, until its own stored record names the
/// query.
pub const WEB_SEARCH: &str = "Web search";

/// What a call's row says.
pub struct Row {
    pub icon: Sign,
    pub title: String,
    /// What the row says while its call runs, for a row whose title is an
    /// action ("Start a worker") rather than a name; `None` makes the words
    /// from `sum.verb` and the title.
    working: Option<String>,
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
            subtitle: String::new(),
            mono: false,
            cut_middle: false,
            trailing: None,
            body: None,
        }
    }

    fn working(mut self, words: &str) -> Row {
        self.working = Some(words.to_string());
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

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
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
fn patch(files: &[String]) -> Row {
    match files {
        [] => Row::new(Sign::Pencil, "Patch"),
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
            let mut row = Row::new(Sign::Pencil, count(files.len(), "file", "files"))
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
    /// Who is asked, as a row names them after a verb: "Asked {who}".
    fn who(&self) -> &str {
        match self {
            Self::Person => "you",
            Self::Fonso(name) => name,
            Self::UnknownFonso => "its Fonso",
        }
    }

    /// The title of an answer appended to an ask: a note on it came from
    /// whoever was asked, and the call answers that note.
    fn answered_note(&self) -> String {
        match self {
            Self::Person => "Answered your note on the ask".into(),
            asked => format!("Answered {}'s note", asked.who()),
        }
    }
}

/// The row of a call of `tool` with `input`, in a chat whose asks go to
/// `ask_to`. `name_of` is a Fonso's name by its id.
pub fn row(
    tool: &str,
    input: &Input,
    ask_to: &AskTo,
    name_of: &dyn Fn(&str) -> Option<String>,
) -> Row {
    let action = word(input, "action");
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
        "patch" | "apply_patch" => patch(&patched_files(input)),
        "read" => {
            let lines = match (
                input.get("startLine").and_then(Value::as_u64),
                input.get("endLine").and_then(Value::as_u64),
            ) {
                (Some(from), Some(to)) => format!("lines {from}\u{2013}{to}"),
                (Some(from), None) => format!("lines {from}\u{2013}"),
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
        "aft_zoom" => Row::new(Sign::Outline, "Read a symbol"),
        "code_search" => Row::new(Sign::Search, word(input, "query"))
            .mono(true)
            .subtitle(word(input, "repo")),
        "web_search" if resumed::resumes_only(input) => Row::new(Sign::Globe, WEB_SEARCH),
        "web_search" => Row::new(Sign::Globe, word(input, "query")),
        "sidekick" => {
            let tasks = input
                .get("tasks")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            Row::new(
                Sign::Telescope,
                match word(input, "title") {
                    "" => "Research",
                    title => title,
                },
            )
            .note(count(tasks, "task", "tasks"))
        }
        "work" => {
            let (title, working) = match action {
                "run" => ("Start a worker".into(), "Starting a worker"),
                "settle" => (
                    "Accept a worker's delivery".into(),
                    "Accepting a worker's delivery",
                ),
                "reject" => (
                    "Reject a worker's delivery".into(),
                    "Rejecting a worker's delivery",
                ),
                "show" => (
                    "Read a worker's delivery".into(),
                    "Reading a worker's delivery",
                ),
                "prompt" => ("Answer a worker".into(), "Answering a worker"),
                "wait" => ("Wait for a worker".into(), "Waiting for a worker"),
                "cancel" => ("Stop a worker".into(), "Stopping a worker"),
                "list" => ("List delegated work".into(), "Listing delegated work"),
                other => (format!("Work: {other}"), "Managing workers"),
            };
            Row::new(Sign::Hammer, title)
                .working(working)
                .subtitle(match word(input, "title") {
                    "" => word(input, "id"),
                    title => title,
                })
        }
        "board" => {
            let changes = input.get("ops").and_then(Value::as_array).map(Vec::len);
            Row::new(
                Sign::Board,
                if word(input, "verb") == "show" {
                    "Read the board"
                } else {
                    "Update the board"
                },
            )
            .note(changes.map_or(String::new(), |n| count(n, "change", "changes")))
        }
        "ctx_reduce" => Row::new(Sign::Stamp, "Stamp old outputs").note(count(
            named(word(input, "drop")),
            "output",
            "outputs",
        )),
        "ctx_memory" => {
            let (title, working) = match action {
                "write" => ("Save a memory", "Saving a memory"),
                "accept" => (
                    "Accept a proposed memory change",
                    "Accepting a proposed memory change",
                ),
                "keep" => ("Keep a memory unchanged", "Keeping a memory unchanged"),
                "update" => ("Update a memory", "Updating a memory"),
                "archive" => ("Archive a memory", "Archiving a memory"),
                "merge" => ("Merge memories", "Merging memories"),
                "get" => ("Look up memories", "Looking up memories"),
                // An action this build doesn't know. Its name is the tool's
                // own word, not one a person reads, so the row doesn't show it.
                _ => ("Manage memories", "Managing memories"),
            };
            Row::new(Sign::Bookmark, title)
                .working(working)
                .subtitle(first_line(word(input, "content")))
        }
        "ctx_search" => Row::new(Sign::FileSearch, word(input, "query")),
        "ctx_expand" => Row::new(Sign::FileSearch, "Read older history"),
        "ctx_note" => {
            // One tool reads, writes, rewrites and dismisses notes, so the
            // words follow the action the call names.
            let (title, working) = match action {
                "read" => ("Read notes", "Reading notes"),
                "update" => ("Update a note", "Updating a note"),
                "dismiss" => ("Dismiss notes", "Dismissing notes"),
                _ => ("Note", "Writing a note"),
            };
            Row::new(Sign::Bookmark, title)
                .working(working)
                .subtitle(first_line(word(input, "content")))
        }
        "bash_status" => Row::new(Sign::Terminal, "Check a background command")
            .working("Checking a background command")
            .subtitle(word(input, "taskId")),
        "bash_watch" => Row::new(Sign::Terminal, "Wait for a background command")
            .working("Waiting for a background command")
            .subtitle(word(input, "taskId")),
        "bash_kill" => Row::new(Sign::Terminal, "Stop a background command")
            .working("Stopping a background command")
            .subtitle(word(input, "taskId")),
        "room" => {
            let mut row = Row::new(
                Sign::Messages,
                match action {
                    "post" if input.get("urgent").and_then(Value::as_bool) == Some(true) => {
                        "Room post \u{b7} urgent"
                    }
                    "post" => "Room post",
                    "create" => "Opened a room",
                    "invite" => "Invited to a room",
                    "join" => "Joined a room",
                    "leave" => "Left a room",
                    "adjourn" => "Closed a room",
                    "mute" => "Muted a room",
                    "unmute" => "Unmuted a room",
                    _ => "Listed rooms",
                },
            );
            if action == "create" {
                row = row.subtitle(word(input, "title"));
            }
            if action == "post" {
                row = row.working("Posting in a room");
                row.body = Some(Body {
                    text: word(input, "text").to_string(),
                    ..Body::default()
                });
            }
            row
        }
        "room_wait" => Row::new(Sign::Messages, "Read a room"),
        // The working line comes from the title ([`doing`]): "Asked Clio"
        // reads "Asking Clio" while the call runs.
        "ask" => Row::new(
            Sign::Question,
            match action {
                "update" => "Updated the ask".into(),
                "append" => ask_to.answered_note(),
                "dismiss" => "Closed the ask".into(),
                "list" => "Listed asks".into(),
                "read" => "Read an ask".into(),
                _ => format!("Asked {}", ask_to.who()),
            },
        ),
        "computer_use" => {
            let (icon, title): (Sign, String) = match action {
                "read_state" => (Sign::AppWindow, "Read app".into()),
                "press_element" | "press_point" => (Sign::Pointer, "Press".into()),
                "write_text" | "type" => (Sign::Keyboard, "Type".into()),
                "keys" => (Sign::Keyboard, "Press keys".into()),
                "takeover_move" => (Sign::Pointer, "Move pointer".into()),
                "takeover_drag" => (Sign::Pointer, "Drag".into()),
                "takeover_scroll" => (Sign::Pointer, "Scroll".into()),
                "wait" => (Sign::Timer, "Wait".into()),
                "list_apps" => (Sign::AppWindow, "List apps".into()),
                "open_app" => (Sign::AppWindow, "Open app".into()),
                other => (Sign::Monitor, other.replace('_', " ")),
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
            Row::new(icon, title).subtitle(app)
        }
        "codemode" => {
            let (title, working) = match word(input, "description") {
                "" if reads_on(input) => (
                    "Read more of a program\u{2019}s result",
                    "Reading more of a program\u{2019}s result",
                ),
                "" => ("Run a program", "Running a program"),
                described => (described, described),
            };
            Row::new(Sign::Braces, title).working(working)
        }
        "flow" => {
            let about = input
                .get("params")
                .and_then(|params| params.get("at"))
                .and_then(Value::as_str)
                .into_iter()
                .chain([word(input, "flow_id"), word(input, "template")])
                .find(|about| !about.is_empty())
                .unwrap_or_default();
            let (title, working) = if word(input, "template") == "remind-at" {
                ("Set a reminder".into(), "Setting a reminder")
            } else {
                (format!("Flow: {action}"), "Managing flows")
            };
            Row::new(Sign::Timer, title)
                .working(working)
                .subtitle(about)
        }
        "notify" => Row::new(Sign::Bell, "Notify")
            .working("Sending a notice")
            .subtitle(word(input, "title")),
        "knowhow" => Row::new(Sign::Book, "Look up a how-to")
            .working("Looking up a how-to")
            .subtitle(match word(input, "query") {
                "" => word(input, "id"),
                query => query,
            }),
        "peer_inbox" => match action {
            "discard" => {
                Row::new(Sign::Messages, "Discard a message").working("Discarding a message")
            }
            _ => Row::new(Sign::Messages, "Read messages"),
        },
        "peer_list" => Row::new(Sign::People, "List Fonsos").working("Listing Fonsos"),
        // One tool starts a consult and manages the ones running, so the
        // words follow the action the call names.
        "athena" => {
            let (title, working) = match action {
                "list" => ("List consults", "Listing consults"),
                "show" => ("Read a consult", "Reading a consult"),
                "pause" => ("Pause a consult", "Pausing a consult"),
                "resume" => ("Resume a consult", "Resuming a consult"),
                "cancel" => ("Stop a consult", "Stopping a consult"),
                _ => ("Ask the panel", "Asking the panel"),
            };
            Row::new(Sign::People, title)
                .working(working)
                .subtitle(first_line(word(input, "prompt")))
        }
        // The words of the page behind the row, or for a tool that nobody has
        // words for its name and the first thing it was given that is words.
        _ => heads::row(tool, input, name_of).unwrap_or_else(|| {
            Row::new(Sign::Wrench, tool).subtitle(first_line(
                input.values().find_map(Value::as_str).unwrap_or_default(),
            ))
        }),
    };
    // No row is without a title.
    if row.title.is_empty() {
        Row {
            title: tool.to_string(),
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

/// What a call of `tool` with `input` counts as when a stretch is folded
/// into one line.
pub fn sum(tool: &str, input: &Input) -> Sum {
    let action = word(input, "action");
    let of = |key: &str, verb: &str, noun: Option<(&str, &str)>, thing: Option<&str>| Sum {
        key: key.to_string(),
        verb: verb.to_string(),
        noun: noun.map(|(one, many)| (one.to_string(), many.to_string())),
        once: false,
        thing: thing.filter(|thing| !thing.is_empty()).map(str::to_string),
    };
    let files = |key: &str, verb: &str| of(key, verb, Some(("file", "files")), Some(path(input)));
    let once = |key: &str, verb: &str| Sum {
        once: true,
        ..of(key, verb, None, None)
    };
    match view_key(tool) {
        "read" | "aft_outline" | "aft_zoom" => files("read", "Read"),
        "edit" | "patch" | "apply_patch" => files("edit", "Edited"),
        "write" => files("write", "Wrote"),
        "bash" => of("bash", "Ran", Some(("command", "commands")), None),
        "grep" | "glob" | "aft_search" | "code_search" | "ctx_search" => {
            of("search", "Searched", Some(("time", "times")), None)
        }
        "web_search" => of("web", "Searched the web", None, None),
        "computer_use" => of("screen", "Used the computer", None, None),
        "browser_use" => of("browser", "Used the browser", None, None),
        "board" if word(input, "verb") == "show" => of("board-read", "Read the board", None, None),
        "board" => of("board", "Updated the board", None, None),
        "room" if action == "post" => of(
            "room",
            "Wrote to",
            Some(("channel", "channels")),
            Some(word(input, "room_id")),
        ),
        "room" => once("rooms", "Managed rooms"),
        "room_wait" => of(
            "room-read",
            "Read",
            Some(("channel", "channels")),
            Some(word(input, "room_id")),
        ),
        "ask" if action.is_empty() || action == "create" => {
            of("ask", "Asked", Some(("question", "questions")), None)
        }
        "ask" => of(
            "ask-update",
            "Updated",
            Some(("ask", "asks")),
            Some(word(input, "id")),
        ),
        "work" if action == "run" => of("work", "Started", Some(("worker", "workers")), None),
        "work" => once("work-manage", "Managed workers"),
        "sidekick" => of("sidekick", "Asked sidekick", None, None),
        "ctx_reduce" => once("stamp", "Stamped old outputs"),
        // Only a write saves a memory. Each other action counts as what it
        // did, so a stretch of them never reads "Saved 2 memories".
        "ctx_memory" => {
            let memories = Some(("memory", "memories"));
            match action {
                "write" => of("memory", "Saved", memories, None),
                "update" => of("memory-update", "Updated", memories, None),
                "archive" => of("memory-archive", "Archived", memories, None),
                "accept" => of(
                    "memory-accept",
                    "Accepted",
                    Some(("memory change", "memory changes")),
                    None,
                ),
                "keep" => of(
                    "memory-keep",
                    "Kept",
                    Some(("memory unchanged", "memories unchanged")),
                    None,
                ),
                // One call can merge or look up several, so these give no count.
                "merge" => once("memory-merge", "Merged memories"),
                "get" => once("memory-read", "Looked up memories"),
                _ => once("memory-manage", "Managed memories"),
            }
        }
        "bash_watch" | "bash_status" => of(
            "wait",
            "Waited on",
            Some(("command", "commands")),
            Some(word(input, "taskId")),
        ),
        "bash_kill" => of(
            "stop",
            "Stopped",
            Some(("command", "commands")),
            Some(word(input, "taskId")),
        ),
        "codemode" if reads_on(input) => {
            of("read", "Read", Some(("result part", "result parts")), None)
        }
        "codemode" => of("program", "Ran", Some(("program", "programs")), None),
        "flow" => of("flow", "Set", Some(("timer", "timers")), None),
        "notify" => of("notify", "Sent", Some(("notice", "notices")), None),
        _ => of(tool, &called(tool), None, None),
    }
}

/// What the Alfonso is doing while a call of `tool` runs, for the one line
/// a chat shows when it shows none of the work. A command's row already
/// says what it is for. Any other call says its kind's words in the
/// present, with what it acts on: "Reading layout.rs".
/// A verb in the past, as rows and summaries say it, in the present: "Read"
/// to "Reading", "Edited" to "Editing". None for a word that isn't one.
fn present(done: &str) -> Option<String> {
    let irregular = match done {
        "Ran" => Some("Running"),
        "Read" => Some("Reading"),
        "Wrote" => Some("Writing"),
        "Sent" => Some("Sending"),
        "Set" => Some("Setting"),
        _ => None,
    };
    if let Some(now) = irregular {
        return Some(now.to_string());
    }
    let starts_upper = done.chars().next().is_some_and(char::is_uppercase);
    let stem = done
        .strip_suffix("ed")
        .or_else(|| done.strip_suffix('d').filter(|s| s.ends_with('e')))?;
    starts_upper
        .then(|| format!("{}ing", stem))
        .filter(|_| stem.chars().all(char::is_alphabetic))
}

/// The words of a call to a tool this list doesn't know.
fn called(tool: &str) -> String {
    format!("Called {tool}")
}

/// Whether [`doing`] can only name the tool: because this list doesn't know it
/// ("Calling lookup"), or because what the call is about isn't known yet, and
/// its row is titled with the tool's name ("bash", "Reading read").
pub fn only_names(tool: &str, row: &Row, sum: &Sum) -> bool {
    row.working.is_none() && (row.title == tool || sum.verb == called(tool))
}

pub fn doing(tool: &str, row: &Row, sum: &Sum) -> String {
    if tool == "bash" {
        return row.title.clone();
    }
    // Some row titles describe an action rather than naming a thing. Use
    // their working words instead of adding a verb to the title.
    if let Some(working) = &row.working {
        return working.clone();
    }
    // A row titled with a sentence that starts with what was done (an ask's
    // "Asked you" or "Closed the ask", "Read a room") reads in the present
    // by itself: "Asking you", never "Asking Asked you". A file name's row
    // has no such first word.
    if let Some((done, after)) = row.title.split_once(' ')
        && let Some(now) = present(done)
    {
        return format!("{now} {after}");
    }
    let (first, rest) = sum.verb.split_once(' ').unwrap_or((&sum.verb, ""));
    let now = present(first).unwrap_or_else(|| first.to_string());
    let verb = if rest.is_empty() {
        now
    } else {
        format!("{now} {rest}")
    };
    if sum.noun.is_some() && !row.title.is_empty() {
        format!("{verb} {}", row.title)
    } else {
        verb
    }
}

#[cfg(test)]
#[path = "../../tests/unit/rows/tools/tests.rs"]
mod tests;
