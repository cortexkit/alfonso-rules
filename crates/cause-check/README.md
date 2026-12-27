# Check a list of words

Run the program from the checkout that has the words the app will use:

```sh
cargo run --locked -p cause-check -- /path/to/causes.json
cargo run --locked -p cause-check -- --translations
```

## Prove the English of approval cards

Put each served `consent.get` result (the card itself, not the reply around it) in its own `.json` file in a folder. Include every view you serve, such as a view without a choice that needs signing. Before building, put `causes.json` and `en.ftl` for the module that sent the card into `crates/cause-words/words/<module>`. The list's `owner` gives the module id. Run:

```sh
cargo run --locked -p cause-check -- --cards ./served-cards ./causes.json \
  --now-ms 1767225600000 --offset-minutes 0
```

The list given on the command line identifies the module that sent the card and must have the same phrase definitions as the built words. An explicit `module` on a phrase selects that other module's words. `--now-ms` is the reference instant (Unix milliseconds); choose the instant used to write the recorded cards. `--offset-minutes` is a fixed offset east of UTC. No system time, time-zone database or app name lookup is used.

The program reports the first differing text of each card, with the path in `words`, the character number, and the two texts. Straight and curly English apostrophes and quotation marks count as the same character; nothing else is normalized. `as_written` needs no comparison. Preview notes have no text of their own to compare: check their content against the preview yourself. If a card cannot be read, the program says where and why.

Exit status: `0` if all comparable English matches; `1` for an unreadable card or a difference; `2` if a file, folder or command can't be read, or if the list doesn't match the built words.
