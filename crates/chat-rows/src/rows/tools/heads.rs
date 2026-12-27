//! The words of a row whose tool has none in [`super::row`]: those at the head
//! of the page that opens behind it, from the crate that all three apps make
//! these pages with. A tool that it gives a page later gets its row's words
//! here, too, with a line in [`TOOLS`].

use chat_words::{Language, Of, name, steps, text};
use occipital_call_view::{Call, RawValue, Shown, choose};

use super::{Input, Row, first_line, word};
use crate::{rows::items::Sign, tool_label::view_key};

/// The tools whose row takes its words from the page's head, by the names that
/// [`view_key`] gives them, each with the sign before the row.
const TOOLS: &[(&str, Sign)] = &[
    ("aft_callgraph", Sign::Outline),
    ("aft_conflicts", Sign::Search),
    ("aft_delete", Sign::Pencil),
    ("aft_import", Sign::Pencil),
    ("aft_inspect", Sign::Search),
    ("aft_move", Sign::Pencil),
    ("aft_safety", Sign::Bookmark),
    ("ast_grep_replace", Sign::Pencil),
    ("ast_grep_search", Sign::Search),
    ("athena_view", Sign::People),
    ("bash_write", Sign::Keyboard),
    ("browser_use", Sign::Globe),
    ("hire", Sign::People),
    ("inbox", Sign::Messages),
    ("review", Sign::FileText),
    ("submit_result", Sign::Hammer),
];

/// How the titles of the tools above start, and what a call says instead while
/// it runs: "Move" of "Move daily.rs", and "Moving daily.rs".
const WORKING: &[(&str, &str)] = &[
    ("Add", "Adding"),
    ("Check", "Checking"),
    ("Delete", "Deleting"),
    ("Enter", "Entering"),
    ("Health", "Checking the health"),
    ("List", "Listing"),
    ("Move", "Moving"),
    ("Organize", "Organizing"),
    ("Press", "Pressing"),
    ("Preview", "Previewing"),
    ("Propose", "Proposing"),
    ("Read", "Reading"),
    ("Remove", "Removing"),
    ("Replace", "Replacing"),
    ("Restore", "Restoring"),
    ("Review", "Reviewing"),
    ("Save", "Saving"),
    ("Show", "Reading"),
    ("Submitted", "Submitting"),
    ("Take", "Taking"),
    ("The", "Listing the"),
    ("Undo", "Undoing"),
    ("Use", "Using"),
    ("Write", "Writing"),
];

/// The row of a call as the page behind it is headed. None for a tool that has
/// its own words in the chat or that nobody has words for, and for a call that
/// doesn't say yet what it is about.
///
/// It goes by the input alone, so the row says the same while the call runs and
/// after it. `name_of` is a Fonso's name by its id.
pub(super) fn row(
    tool: &str,
    input: &Input,
    name_of: &dyn Fn(&str) -> Option<String>,
    language: Language,
) -> Option<Row> {
    let key = view_key(tool);
    let (_, sign) = TOOLS.iter().find(|(named, _)| *named == key)?;
    let given = RawValue {
        text: Some(serde_json::to_string(input).ok()?.into()),
        ..RawValue::default()
    };
    // An id says nothing to a person.
    let named =
        |id: &str| Some(name_of(id).unwrap_or_else(|| text(&steps::name_missing(language))));
    let nothing = RawValue::default();
    let call = Call {
        runs: true,
        name_of: &named,
        ..Call::new(tool, &given, &nothing)
    };
    let Shown::Built { view } = choose(&call) else {
        return None;
    };
    let head = view.head?;
    // A title can be the Fonso's own words, which go on for several lines in its
    // reply to a note.
    let title = first_line(&head.title).to_owned();
    // The dependency doesn't identify its own titles yet. If it returned a
    // supplied description verbatim, keep the description as given.
    let said = [word(input, "description"), word(input, "title")].contains(&head.title.as_str());
    let code = !said && matches!(key, "aft_callgraph" | "ast_grep_search");
    let mut row = Row::new(*sign, title)
        .subtitle(head.beside.unwrap_or_default())
        .mono(code);
    row.working = working(key, &row.title, said, input, language);
    Some(row)
}

/// What the call says while it runs, if its title can't stand for it.
fn working(
    key: &str,
    title: &str,
    said: bool,
    input: &Input,
    language: Language,
) -> Option<String> {
    match key {
        _ if said => return Some(title.to_owned()),
        "aft_callgraph" => {
            return Some(text(&steps::trace_symbol_now(
                language,
                name(title, Of::Other),
            )));
        }
        "ast_grep_search" => {
            return Some(text(&steps::search_pattern_now(
                language,
                name(title, Of::Other),
            )));
        }
        "review" if word(input, "action") == "reply" => {
            return Some(text(&steps::answer_review_now(language)));
        }
        _ => {}
    }
    let (first, rest) = title.split_once(' ')?;
    let (_, now) = WORKING.iter().find(|(word, _)| *word == first)?;
    Some(format!("{now} {rest}"))
}

#[cfg(test)]
#[path = "../../../tests/unit/rows/tools/heads/tests.rs"]
mod tests;
