# The published texts of all settings

`settings-texts.json` comes from CortexKit’s service: the English of every setting of every part, as the parts publish it. It’s copied here unchanged and made anew after each release.

| Member | What it is |
|---|---|
| `part` | The id of a part, such as `aft` |
| `groups` | The headings on its page of settings |
| `path` | Where a setting stands, with dots. `*` stands for a name that the person chooses, and `[]` for an entry of a list |
| `title`, `description` | What the setting is called and what it does. A setting without a title is an old one |
| `options` | The choices, each with its `value`, its `label` and sometimes a `description` |
| `safety` | For each safety level a sentence that says what the level means for this setting |
| `hidden` | The pages of settings don’t list it. A card can still show it |

The build of this crate reads the file: a title, a label of a choice, a group and a line of a safety level need a sentence in `words`, and its English has to be the one that stands here.

## After a release

1. See what is new, changed or gone. Nothing is written:

       NEWER=/path/to/settings-texts.json cargo test -p settings-words newer_texts -- --ignored --nocapture

2. Copy the new file over this one, and write `SHA256SUMS` anew: `shasum -a 256 settings-texts.json > SHA256SUMS`.
3. Correct the files in `words`. The build names each sentence that is missing, that nobody needs any more, or whose English is another one now. Where the English has changed, read all five translations again.
4. Write the pages anew with `UPDATE=1 cargo test -p settings-words pages`, and read what changed.
