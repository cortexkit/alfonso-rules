//! The name on a tool call in the transcript and context map.

/// Saved Code Tools and GitHub search calls keep their original names.
/// Reuse their renderers for the renamed tools, without changing the name
/// used to request the provider's page or identify the recorded call.
pub fn view_key(tool: &str) -> &str {
    match tool {
        "search" => "aft_search",
        "inspect" => "aft_inspect",
        "zoom" => "aft_zoom",
        "outline" => "aft_outline",
        "callgraph" => "aft_callgraph",
        "conflicts" => "aft_conflicts",
        "delete" => "aft_delete",
        "move" => "aft_move",
        "safety" => "aft_safety",
        "ast_search" => "ast_grep_search",
        "ast_replace" => "ast_grep_replace",
        "github_code_search" => "code_search",
        _ => tool,
    }
}

/// The tool name without the provider prefix a harness can add to it.
pub fn unqualified(tool: &str) -> &str {
    if tool == "aft_bash" {
        return "bash";
    }
    ["mcp__aft__", "aft__", "aft.", "functions."]
        .into_iter()
        .find_map(|prefix| tool.strip_prefix(prefix))
        .unwrap_or(tool)
}

/// What a tool call was about, in a few words: the tool, then the argument
/// that says most for the common tools, or the first text argument.
/// Arguments cut short by the reader are not valid JSON, so then the first
/// quoted value is used.
pub fn tool_label(tool: &str, arguments: Option<&str>) -> String {
    const TELLING: &[&str] = &[
        "description",
        "command",
        "filePath",
        "path",
        "pattern",
        "query",
        "url",
        "prompt",
        "request",
    ];
    let Some(arguments) = arguments else {
        return tool.to_string();
    };
    let parsed = serde_json::from_str::<serde_json::Value>(arguments).ok();
    let telling = parsed.as_ref().and_then(|value| {
        let object = value.as_object()?;
        TELLING
            .iter()
            .find_map(|key| object.get(*key)?.as_str())
            .or_else(|| object.values().find_map(|v| v.as_str()))
            .map(str::to_string)
    });
    let first_quoted = || {
        let rest = arguments.split_once("\":\"")?.1;
        Some(rest.split('"').next().unwrap_or(rest).to_string())
    };
    match telling
        .or_else(first_quoted)
        .and_then(|label| first_line(&label))
    {
        Some(label) => format!("{tool} \u{b7} {label}"),
        None => tool.to_string(),
    }
}

/// The first line of `text` that says something, for a label one line
/// tall. A leading front-matter block between `---` lines is skipped: a
/// prompt's settings say less about it than its first line.
fn first_line(text: &str) -> Option<String> {
    let text = text.trim_start();
    let body = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---").map(|(_, after)| after))
        .unwrap_or(text);
    body.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
#[path = "../tests/unit/tool_label/tests.rs"]
mod tests;
