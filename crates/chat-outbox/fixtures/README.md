# Recorded requests and answers

Each folder is a copy, byte for byte, of samples that the service itself has made. All names and texts in them are
invented. Don't edit a file to make a test pass: copy a newer one and update the checksum list.
`retry-unsent` contains the `session.retry_unsent` recordings from Chat Views (`occipital`,
`chat-retry-unsent-v2`, manifest SHA-256 prefix `34426f0d`). Compare `05-file-only.request.json`
with `08-desktop.request.json` in this folder to see the two request forms.
Manual requests identify both messages in the same chat. Only the automatic retry names the selected model.
`tests/behaviour/retry.rs` checks the requests, stale choices and lost receipts.
The ordinary send replies are covered by `tests/behaviour/answers.rs`.

| Folder | Repository | Commit | Path there |
|---|---|---|---|
| `phone-message-idempotency-v1`, `phone-reader-…`, `phone-uploads-prompt-v4` | `occipital` | `f243e478dc7214c0636106e3dca0c268704ad309` | `crates/occipital-app-reader/test-vectors/<folder>` |
| `phone-reader-queued-sends-v1`, the same samples with neutral texts and ids | `alfonso-desktop` | `3a3b486bf7615559427b40a8d3df5639e7f9e899` | `fixtures/<folder>` |
| `phone-reader-send-moved-v2` | `occipital` | `f680522ee7ba40f31dbd910dd07316b5903153f7` | `crates/occipital-app-reader/test-vectors/<folder>` |
| `phone-reader-harness-not-installed-v1` | `occipital` | `0c8e6496ceb7d0cddd31abfadee8542f77ec17c4` | the same |
| `phone-reader-send-runner-moving-v2` | `occipital` | `e8c75ced65139560f3a4d11313de971b0439e1b5` | the same |
| `chat-list-asleep-v1`, `chat-list-holds-v1` | `occipital` | `723cb59771935d7c3ff9b653bc492a96015fda76` | the same |
| `chat-list-folder-gone-v1` | `occipital` | `702e0705b4375072311a0bebd3341f3b089e8af0` | the same |
| `chat-list-kept-ends-v2` | `occipital` | `b1e30ac83b7aa730c1de4ea928487379084e129a` | the same |
| `chat-list-queued-refusals-v1` | `occipital` | `409c889befc17916b7a690e1d54df9320c7eee84` | the same |
| `chat-list-restoring-v1` | `occipital` | `147eb3d8df657b8bcd6702e7718113887d305986` | the same |
| `chat-restore-outcomes-v1`: `sends.json` | `occipital` | `ee2fbfe6`, before its release | made by its replay of the runner's restores: a direct answer, a queued and a held message for each |
| `chat-restore-runner-v1` | — | — | `broca-restore-944dd1e9.json`: what Model Runner answers for a message in a chat that a restore has replaced, and the turn that the backup cut off |
| `chat-restore-waiters-v1.2` | — | — | `thal-waiters-v1.2-468628ae.json`: full and simple pages after restoring and undoing a restore for chats with held or queued messages |
| `chat-list-spending-placement-v1` | `occipital` | `2cbb56f63a7035ac24c2dc5f01ed0efbfb3c6d93` | the same |
| `phone-chat-take-back-v1` | `occipital` | `b2745111bf275a133cabfe422c646ef86e6a2cd0` | the same |
| `desktop-operator-v1` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/desktop-operator-v1` |
| `desktop-operator-v1-33d0b7c7` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/desktop-operator-v1/rooms-posts-watch-pending.json`, the rate-limit rejection |
| `rooms-operator-v1`, `rooms-operator-hub-v1` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/<folder>` |

Occipital's folders and `rooms-operator-hub-v1` are whole. The other operator sets have only the files that say something about
posts. Many files are answers that this crate never gets, such as those about uploads. `answers.rs` leaves them out by a
rule.

`records-1.jsonl` isn't recorded by a service. Its lines are what version 1 of a record looks like without its first
byte. Records hold somebody's words, so every later version of the crate has to read them.

`record-with-files-1.json` is what version 1 of a record looks like for a message with files, also without its first
byte: one that the model got, one in the project, and an earlier upload that the computer had lost.

`SHA256SUMS` has the checksums of all other files but this one. Make it anew whenever a file comes or goes.
