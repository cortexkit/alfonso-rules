# Recorded answers about projects

Unchanged copies from the repository `entorhinal`, commit `7d7a41504c8e017d854b5210feebddafd9cfe09b`, folder `test-vectors/`. The
service has made them with its real handlers, and all names, paths and ids in them are invented there.

| Folder | Release | What is in it |
|---|---|---|
| `catalog-installed-v1` | `catalog-installed-v1.11` | the packages on a computer, with the memory packs among them |
| `memory-pack-v1` | `memory-pack-v1.9` | choosing a pack and taking it back, what a change means, refusals |
| `project-kinds-v1` | `project-kinds-v1.1` | the kinds to choose from, and the kind of a project |
| `project-pack-v1` | `project-pack-v1.3` | the same changes from a paired phone, and what another kind means |
| `projects-place-v1` | `0116a63edf67f2af25a53b59c5b0b572c0b16ef3` | the list of projects with their folders, changing the kind, reused keys |

Only the files with calls that this page makes are here. The rest of each folder is about other pages: adding folders, renaming,
approving. What `context.session` and `context.project` say is said to this page by `project.get_pack` and `project.get_domain`.

`SHA256SUMS` has the checksums, as they stand in the source: `shasum -a 256 -c SHA256SUMS` in this folder. When the service records
new ones, copy the files anew, make the sums anew and change the commit here. Don't edit a file to make a test pass.
`tests/behaviour/pages.txt` has what the page makes of each of them, and `tests/behaviour/recorded.rs` says how it's written anew.
