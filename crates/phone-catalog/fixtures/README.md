# Recorded packages

Unchanged samples from the registry and Fonsos and Projects (the service `entorhinal`). The number at the end of a name is the version of the folder.
Check each folder with `shasum -a 256 -c SHA256SUMS`. Names, titles, addresses and ids in
them are invented there.

| Folder | What is in it | Made by |
|---|---|---|
| `catalog-browse-category-v1` | two skill rows, one with a category and one without, checked in `tests/behaviour/walking.rs` | the registry itself |
| `catalog-browse-icon-v1` | answers of the public list, `GET /v1/browse`, with every refusal, and two pictures | the registry itself |
| `catalog-installed-v1.11` | answers of `catalog.installed`, and what its watch says | the real handlers of a computer |
| `catalog-auto-updates-v1.1` | the switch for automatic updates, `catalog.auto_updates_set`, and why an update waits | the real handlers of a computer |

`tests/behaviour/recorded.rs` reads the other three folders, and `tests/behaviour/pages.txt` has what the pages make of each. In
`catalog-installed-v1.11/update-check.json` are also answers of `catalog.check_updates`, and in
`catalog-auto-updates-v1.1/memory-profile-package-asks.json` calls between two services of a computer. This crate makes neither.
The pictures are for whoever fetches them.

`catalog-installed-v1.11/pending-error.json` is newer than the rest of its folder: it was recorded before the release of the
next version of the service, which names the package in `pending_error`. The `README.md` of that folder doesn't describe this
member yet. The file also has an answer of `catalog.install_status`, which this crate doesn't ask for.

When there are newer samples, copy the folder anew. Don't edit a file to make a test pass.
