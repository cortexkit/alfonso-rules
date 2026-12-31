//! The row of a call before anybody knows what it was asked to do. A Fonso writes a call for several seconds, first the tool's name and then
//! its input. Most tools do quite different things, so words that suppose one of them would be wrong until then, and the row would change its
//! meaning under the reader's eyes. These only say what kind of thing it is.

use chat_words::{Language, Sentence, steps, text};

use super::Row;
use crate::{rows::items::Sign, tool_label::view_key};

/// `None` for a tool that does the same whatever it's asked, or that this app doesn't know. `is_over` is for a call that has ended and whose input is
/// kept apart from the chat because it's long: the three dots, which promise more in a moment, are left out.
pub(super) fn row(tool: &str, is_over: bool, language: Language) -> Option<Row> {
    let (sign, says): (Sign, fn(Language) -> Sentence) = match view_key(tool) {
        "bash" | "powershell" => (Sign::Terminal, steps::unwritten_command),
        "bash_write" => (Sign::Keyboard, steps::unwritten_command),
        "edit" | "write" | "patch" | "apply_patch" | "aft_import" | "aft_move" | "aft_delete"
        | "ast_grep_replace" => (Sign::Pencil, steps::unwritten_file_change),
        "read" => (Sign::FileText, steps::unwritten_file),
        "aft_outline" => (Sign::Outline, steps::unwritten_file),
        "aft_safety" => (Sign::Bookmark, steps::unwritten_file),
        "grep" | "aft_search" | "code_search" | "ast_grep_search" => {
            (Sign::Search, steps::unwritten_search)
        }
        "glob" => (Sign::FolderSearch, steps::unwritten_search),
        "ctx_search" => (Sign::FileSearch, steps::unwritten_search),
        "aft_callgraph" => (Sign::Outline, steps::unwritten_search),
        "web_search" => (Sign::Globe, steps::unwritten_search),
        "sidekick" => (Sign::Telescope, steps::unwritten_research),
        "work" => (Sign::Hammer, steps::unwritten_worker),
        "board" => (Sign::Board, steps::unwritten_board),
        "ctx_memory" => (Sign::Bookmark, steps::unwritten_memory),
        "ctx_note" => (Sign::Bookmark, steps::unwritten_note),
        "room" => (Sign::Messages, steps::unwritten_room),
        "peer_inbox" | "inbox" => (Sign::Messages, steps::unwritten_messages),
        "ask" => (Sign::Question, steps::unwritten_question),
        "computer_use" => (Sign::Monitor, steps::unwritten_computer),
        "browser_use" => (Sign::Globe, steps::unwritten_browser),
        "codemode" => (Sign::Braces, steps::unwritten_program),
        "flow" => (Sign::Timer, steps::unwritten_automation),
        "athena" => (Sign::People, steps::unwritten_panel),
        "review" => (Sign::FileText, steps::unwritten_review),
        _ => return None,
    };
    let title = text(&says(language));
    let title = match is_over {
        true => title.trim_end_matches('…'),
        false => &title,
    };
    let mut row = Row::new(sign, title);
    row.named_by_tool = true;
    Some(row)
}
