# Recorded answers about moving a project

Unchanged copies from the service `entorhinal`, which has made them with its real handlers. All names, addresses and ids in them are invented there.
They were taken **before the release was tagged** (the folder there was called `project-move-0193-pretag`), so that the apps could begin.

| File | What is in it |
|---|---|
| `project-move-v1-pretag/project-move.json` | previews of a move, moves with and without reporting lines that end, repeats with a known key, every refusal of both, and the questions that a phone shows for one, two and four such lines |
| `project-move-v1-pretag/phone-questions.json` | the questions of “Verify it’s you” that this service asks on a phone. Only `ask_move_project_to_workspace` belongs to this crate |

What a reader of the service has to know beside them:

- `blocked_by` names all names that are taken at once, at most ten, each with a `message`.
- The reply to a move has `endedLinks` only if one has ended.
- `operator_approval_stale` can come with the causes that hold by then. They aren't all in the way: `reports_across_workspaces` is there, too, for a
  line that the move would end. So this crate reads a new preview and shows nothing of them.

`SHA256SUMS` has the checksums: `shasum -a 256 -c SHA256SUMS` in this folder. When the release is tagged, compare its `test-vectors` with these files,
take the folder anew with its tag as the name, make the sums anew and write the tag here. Don't edit a file to make a test pass.
`tests/behaviour/recorded.txt` has what the page makes of each case, and `tests/behaviour/recorded.rs` says how it's written anew.

The lists of projects that this crate reads are recorded in the crate `phone-project`.
