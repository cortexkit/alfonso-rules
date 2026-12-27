# Chat levels, as the phone pins them

The phone app builds the same chat and must show the same levels, so it
pins a copy of this folder's JSON and tests its own tables against that
copy. Nothing here is edited by hand.

- `chat-levels.json` is the chat's table of kinds, levels, stretches and
  widths, generated from `crates/chat-facts/src/chat_levels.rs` by the test
  `exported_chat_levels_match_the_pinned_json`. Its kinds are in the
  table's order; each level holds its default values keyed by kind id, and
  each width says which is the default. `default_level` is the level a new
  chat pane opens with. A kind's `short` says whether the settings keep it
  to its short form; a level's `sentence` uses the literal placeholder
  `{agent}` where it names the chat's Fonso (the Activity sentence
  names none). The Shell kind has the id `commands`, from its label;
  every other kind id lowercases its variant.
- `tool-kinds.json` is the table that sorts tool calls into those kinds,
  generated from the `KIND_RULES` table in `crates/chat-rows/src/rows/tools.rs` by
  the test `exported_tool_kinds_match_the_pinned_json`. Its rules are in
  matching order: the first rule whose tool matches and whose condition
  holds wins, then a rule for the same tool with no condition, then the
  `fallback` kind `other` for a tool no rule names. A rule's `when` names
  the input field it reads and the values that take the rule's kind, or is
  null when the rule takes every call of its tool.

To regenerate after changing either table:

```sh
REGENERATE_CHAT_LEVELS=1 cargo test --locked -p alfonso-chat-rows exported_
REGENERATE_CHAT_LEVELS=1 cargo test --locked -p alfonso-chat-facts exported_
```

Run the tool kinds test first. The levels test writes `SHA256SUMS` for
both JSON files and this README after writing its own table.

Kinds the tables don't name stay in code and are not pinned here: a
chat's reasoning takes Thinking, its commentary takes Commentary, a sent
message takes Sent, arrivals take Arrivals, and a notice takes Rides,
going wherever its call goes (`crates/chat-rows/src/rows/fold.rs`).
