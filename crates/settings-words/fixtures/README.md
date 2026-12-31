# The published texts of all settings

`settings-texts.json` comes from CortexKit’s service: the English of every setting of every part, as the parts publish it. It’s made anew after each release. When parts say before a release what they will call their settings, those names are laid over it at once, so that the apps know them in time.

`older-texts.json` has the same shape. In it is only what a version of a part that is still in use sends and the newest one doesn’t say any more. Computers get their updates on different days, so for some weeks an app gets both.

| Member | What it is |
|---|---|
| `part` | The id of a part, such as `aft` |
| `groups` | The headings on its page of settings |
| `path` | Where a setting stands, with dots. `*` stands for a name that the person chooses, and `[]` for an entry of a list |
| `title`, `description` | What the setting is called and what it does. A setting without a title is an old one |
| `options` | The choices, each with its `value`, its `label` and sometimes a `description` |
| `safety` | For each safety level a sentence that says what the level means for this setting |
| `hidden` | The pages of settings don’t list it. A card can still show it |

The build of this crate reads both files: a title, a label of a choice, a group and a line of a safety level need a sentence in `words`, and its English has to be the one that stands here. The sentence of an older text stands below the newest one and has the same id with `---older` behind it. If a second one comes to the same place before the first can go, it’s `---older-2`, in the order of the file.

A setting can be set again below a name that a person chooses: `harnesses.*.search.enabled` is `search.enabled` for one app. If what stands behind a `*.` is itself a path of the same part and has the same English there, **the setting needs no sentence of its own**, and the build refuses one. This counts for a title, a label of a choice and a line of a safety level, and for older texts, too. If a path has several `*`, the longest rest with the same English counts. As soon as one of the two says something else, the build asks for a sentence. The same English at any other path isn’t enough, because “Enabled” of a search and of a cache can need different words.

## After a release

1. See what is new, changed or gone. Nothing is written:

       NEWER=/path/to/settings-texts.json cargo test -p settings-words newer_texts -- --ignored --nocapture

2. Run it again with `UPDATE=1` before `NEWER`. It puts the new file in the place of the old one and writes `older-texts.json`: what was changed or is gone goes there, and what was there already stays. Do this before you change anything by hand, because afterwards nobody knows any more what was there before.
3. Write `SHA256SUMS` anew, in this folder: `shasum -a 256 settings-texts.json older-texts.json > SHA256SUMS`.
4. Correct the files in `words`. The build names each sentence that is missing, that nobody needs any more, or whose English is another one now.
   - Where the English has changed, the sentence that is there belongs to the older text. In all six files, give it the ending `---older` and write a new one above it. The old translation may fit the new English, but only somebody who has read both knows that.
   - In `en.ftl`, the note above an older sentence says until when it stays: “The name until AFT 0.86. Remove it when nobody has that version any more.”
5. Write the pages anew with `UPDATE=1 cargo test -p settings-words pages`, and read what changed.

## When nobody has the older version any more

Remove its texts from `older-texts.json` and their sentences from the six files. The build names each one that is left on one side only. If an `---older-2` stays behind alone, it becomes `---older`. Then write `SHA256SUMS` and the pages anew.
