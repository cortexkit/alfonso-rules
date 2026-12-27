//! Commands that a Fonso left running in the background, as the calls of a
//! chat name them.
//!
//! The reply to the call that began one gives the id of its task, and later
//! calls wait for the command, look at it, write to it or stop it by that id
//! alone. To a person the id says nothing, so such a call is named by the
//! description that the first one gave the command.

use occipital_chat_list::{Entry, Kind};
use serde_json::Value;

use super::thing::record;
use crate::rows::tools::Input;
use crate::tool_label::unqualified;

/// A command in the background, by the call that began it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Command {
    /// The id of its task.
    pub task: String,
    /// What the Fonso called it.
    pub name: String,
}

/// The command that this call began. None until its reply gave the task's id,
/// and for a command without a description.
pub(super) fn began(entry: &Entry) -> Option<Command> {
    let word = |value: Option<&Value>| {
        let word = value.and_then(Value::as_str).map(str::trim);
        word.filter(|word| !word.is_empty()).map(str::to_owned)
    };
    let tool = entry.content.get("tool").and_then(Value::as_str)?;
    if entry.kind != Kind::Call || unqualified(tool) != "bash" {
        return None;
    }
    let task = word(record(entry)?.get("taskId"))?;
    let name = match entry.content.get("input") {
        Some(input) => word(input.get("description")),
        None => {
            let arguments = entry.content.get("arguments").and_then(Value::as_str)?;
            let input = serde_json::from_str::<Input>(arguments).ok()?;
            word(input.get("description"))
        }
    };
    Some(Command { task, name: name? })
}

/// The task that a call is about: it waits for that command, looks at it,
/// writes to it or stops it.
pub(super) fn about<'a>(tool: &str, input: &'a Input) -> Option<&'a str> {
    let is_about = matches!(
        unqualified(tool),
        "bash_status" | "bash_watch" | "bash_kill" | "bash_write"
    );
    let task = input.get("taskId").filter(|_| is_about)?;
    task.as_str().filter(|task| !task.is_empty())
}
