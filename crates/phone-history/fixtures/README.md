# Recorded answers of the history

The versioned `answer-history-v1` folders are unchanged copies of `test-vectors/answer-history-v1`
from Approvals (repository `cingulate`). The service recorded them with its real handlers and
invented names, addresses and IDs. Each copy's README describes its steps.

| Folder | Approvals tag | SHA-256 of `SHA256SUMS` |
| --- | --- | --- |
| `answer-history-v1-0.86.0` | `v0.86.0` | `ab32f9756ee155d16137060d19f6ed39f4b0b13542c023e56cecf3c99a6128d3` |
| `answer-history-v1-0.90.0` | `v0.90.0` | `b2134e9238fb5684f6819b61baf97cf422ac6e3af36d110ec606becc60adc3d8` |
| `answer-history-v1-0.92.0` | `v0.92.0` (`a3362115`) | `3e59d66dc29f1d05d4e80a6529aba7ea89af63054f4c8f8613086e2f900d2247` |
| `answer-history-words-v1` | `v0.92.0` (`a3362115`) | `e7f39cfa172ae83146d7e05ca76141f5cdacc2019e83c51c539679247a0e7319` |
| `answer-history-v1` | `v0.98.0` | `80bfba3b9a4ed5a918d8d616a90ce6feb1ba52265c3c2ee2b6d47e0756a42cd6` |
| `answer-history-words-v1-0.98.0` | `v0.98.0` | `76b7413550d4947a49160f9df0f8df139ecd9a0b4fdd67ddc079e1bfb45d8097` |
| `answer-history-words-v1-0.99.0` | `v0.99.0` | `9c65a7e697621ebd6f0cda2349ffbc91bc36d5b1d6098bcbf324cb1ca409ae28` |

Check each folder with `shasum -a 256 -c SHA256SUMS`. When Approvals records new files, copy
the folder as published and record its tag and manifest hash here. Don't edit a recording to
make a test pass.

All versions have facts. In v0.86.0, the removals don't say what ended (`was`) and use
“Removed” for both permissions and denials. In v0.90.0, `was` distinguishes an ended allow
(“Revoked”) from an ended deny (“Removed”). Starting with v0.92.0, some of the recorded
entries also carry words for translation.

`answer-history-words-v1` is the unchanged copy of `test-vectors/answer-history-words-v1`.
It includes saved answers that name the computer keeping them and reports of ended permissions.

The v0.98.0 replies keep shorter facts for permission requests and include two more reports of ended permissions before the history is
read again. The older pages stay so the reader still sees how history looked before the update.
From v0.99.0 on, an entry also keeps the warnings that its card showed, as the first facts (`warned.json`).

`tests/behaviour/pages.txt` has what the page makes of each step in the versioned `answer-history-v1` recordings. Not
recorded are a paired computer (`deviceKind: "computer"`), a lasting yes for somebody who didn't
ask, a device that is gone without a name, and a kind that nobody knows. The tests make those up
themselves.

`approvals-history-removals-v1` has five of the service's recordings of what a press in a module took away, from before the release that has
them. Only the part `history` of each file is for an app; `reports` is what the module told the service. New about them is only that
one entry can be about several permissions and several Fonsos.

`ability-removals-v1` has the four reports of Browser and Computer Use 0.5.0, before it was public, about calendars and reminder lists that a person took away from a Fonso. They are what
the service tells Approvals, so an app never gets them. The test puts the entries together that Approvals makes of them, and `tests/behaviour/ability-removals.txt` has those in every
language. The files are unchanged, with their own README and `SHA256SUMS`.

`causes-cingulate-v1` has two refusals that say why: a damaged database, and a delete without a check of the person. They are unchanged
files of the set `causes-cingulate-v1.1` of Approvals (repository `cingulate`), taken from the finished files before Approvals gave them that tag. The SHA-256 of that set's
own `SHA256SUMS` is `25916c276efaf9cc2ad907871017833f0523a40686dbcb7505c6b33746474937`. The list here names only these two.
