# Recorded reviews of installations

`catalog-review-v2.20` is an unchanged copy from Agents and Projects (the repository `entorhinal`, folder
`test-vectors/catalog-review-v2`, tag `catalog-review-v2.20`, commit `ee9843e3`), given out on 24 December 2026. There these exchanges
are made by the real service in its own tests, and its `README.md` says what each file is about. The service keeps to these
exchanges, so an app that reads them all can read what a computer sends. All names, texts, ids and addresses are invented.

Four files aren't here, because no phone ever has to do with them: `old-client.json`, `hire-person.json`,
`hire-person-workspace.json` and `plugin-update-picks-note-consumer.json`. `SHA256SUMS` has the checksums of all others:
`shasum -a 256 -c SHA256SUMS` in that folder.

`flow-growth-text.json`, `multi-update-flows.json` and the `README.md` beside them are newer: from the recordings that the service made on
25 December 2026 for `catalog-review-v2.21` (commit `03a28a91`), before that tag was set.

`review-changelog.json` is newer, too: from `catalog-review-v2.24` (commit `686979c6`), unchanged. It has the notes that publishers write
about new versions, and the same reviews without them.

`flow-template-text.json` and `flow-template-words.json` are from the recordings of 1 January 2027 for the service's version 0.1.190, before its
tag was set. They have the update of an automation that may do more than the version before, with the English text about it and then with the
phrases for other languages, each once for an app that reads them and once for one that doesn't.

`lifted-dependency.json` is from another set of the service, `catalog-hire-v1` (tag `catalog-hire-v1.8`, commit `2e7a54c5`): a hire and
an installation that both make a package newer that is there already and that others use.

The service puts names such as `<review-1>` or `<review-digest-1>` in the place of what is random. A digest has 64 hex digits, so the
tests put such ones there when they read a file.

When the service records new ones, copy the files and make `SHA256SUMS` anew. `tests/behaviour/recorded.rs` reads every file here and
has the page of each review as a whole in `tests/behaviour/pages.txt`.
