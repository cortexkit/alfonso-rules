# Recorded lists and approvals of folders

Unchanged copies from the service `entorhinal`, tag `projects-place-v1.16`, folder `test-vectors/projects-place-v1`, which it has made with its real
handler. All names, ids and paths in them are invented there. Its own README is part of the contract; what a phone needs of it:

- `approve_root_confirmed` takes exactly `root` and `expected_registration_epoch`, `approve_workspace_root_confirmed`
  `workspaceId` and `expected_file_id`. Another number is refused with `operator_approval_stale` before anybody is asked.
- With `workspace-expected-root/v1` the latter takes `expected_root`, too, and refuses another path in the same way. Before that, it
  refuses the member itself with `invalid_params`, also before anybody is asked.
- Cancelled and too late are the same: `operator_declined`.
- No watch says that the list of `enumerate` has changed.

Only the files with a list or an approval in them are here. `SHA256SUMS` has their checksums, as they stand in the source:
`shasum -a 256 -c SHA256SUMS` in this folder. When the service records new ones, copy the files anew, make the sums anew and change the
name of the folder. Don't edit a file to make a test pass.
