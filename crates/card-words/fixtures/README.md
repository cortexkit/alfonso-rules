# Recorded approvals and notices

`card-words-v1/cards.json` is the served recording for Approvals' `card-words/v1` capability. It comes from the Approvals service's [`generate_card_words_vectors`](https://github.com/cortexkit/cingulate/tree/main/test-vectors) example in `cingulate-vectors`. The ids, names and addresses are invented. The recording includes app and requester views, the two views of the mail choice, and filings Approvals refused.

The contract is in the Approvals [requester](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-requester-v2.md#the-facts-of-a-cards-texts-0890) and [app](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-phone-v2.md#the-facts-of-a-cards-texts-0890) documentation.

`spending-words-v1/` is the Spending Tracker's 15 recorded `consent.request` filings, from before the release tag for these test vectors. Their own checksums are kept unchanged. Their words are in `cause-words/words/astrocyte`, and `tests/pages/spending.*.txt` has each card as a person reads it. The English of `limit_remaining` has changed since, and `tests/spending.rs` allows for that one sentence.

`spending-words-v2/` has the same 15 requests with the phrases that say from where the extra money counts, such as “above $7.00”, also from before the release tag for them. Their own checksums are kept unchanged, and `tests/pages/spending-v2.*.txt` has each card as a person reads it. The first recording stays, because its phrases still have to be readable.

`service-cards-v1/cards.json` has 15 whole `consent.request` filings of Service Connections and three replies of its check before an installation, from before the release tag for them. The replies say in `card_section_words` and in the `words` of each section what their English means. The names of the Fonsos to pick have no `words`: whoever files the card adds `"as_written"` for them. The words are in `cause-words/words/plexus`, and `tests/pages/service-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/service_cards/own.json`.

`media-spending-v1/` has five of its requests about generated media, recorded before it sent words with them. `tests/media_spending.rs` gives them the words that their facts call for, and the English that the title and the labels of the limits have today.

`returned-computer-card-v2/` is from Connected Devices: the requests of a computer that is back in the account, and the answers to them.

`notice-words-v1/` is from Agent Coordination 0.1.3 (the tag `v0.1.3` of its repository, `test-vectors/`): 43 rows of its list of notices, two alerts with their opened contents, and the notices of a room. Its own README says how they were recorded. `tests/notices.rs` names the texts whose English isn't yet what their words say.

`approvals-cards-v1/` has 12 whole cards that Approvals writes itself, as an app gets them: a file, a folder or a command that somebody asks for, a folder that macOS keeps closed, and a command outside the sandbox. They come from the same generator as `card-words-v1/cards.json`, in its later version for Approvals 0.89.0. The reason and the text for no answer belong to the module that asks and are `"as_written"` here. The words are in `cause-words/words/cingulate`, and `tests/pages/approvals-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/filings/approvals-cards.json`.

`sandbox-escape-v1.5/` has two files of the folder `test-vectors/sandbox-escape-v1` of the Approvals repository, as they were before the tag `sandbox-escape-v1.5`: `always.json` with the answer that lasts for some programs, and `partly-read.json` with a command that couldn't be read in full.

These six folders are recordings of Approvals 0.90.0, copied before the Approvals repository had release tags for them. Only the files that have cards with `words` are here, unchanged. Each folder has the name of its recording, and the `SHA256SUMS` of that recording begins with:

| Folder | `SHA256SUMS` | What it has |
|---|---|---|
| `card-words-v1.1` | `a44457ae` | One file, a folder, several places, a command and an unnamed file, asked for by a Fonso, a worker or a quick session, and the cards of `card-words-v1` again |
| `phone-ordinary-cards-v1.7` | `8a08a24a` | Commands outside the sandbox: allowed, declined and expired |
| `sandbox-escape-v1.6` | `2def2c08` | The same with the answer that lasts for some programs, and with a command that couldn't be read in full |
| `sandbox-escape-desktop-v1.4` | `15483ff1` | The same, answered on the computer itself |
| `sandbox-escape-worker-title-v1.1` | `91c45b88` | The same from a worker with a task of its own |
| `session-cards-v1.5` | `8b27c161` | The same from a quick session |

In `card-words-v1.1` the asking module has filed its reasons with phrases that were invented for the recording. No list has them, so `tests/approvals_cards.rs` reads them as `"as_written"`. The older recordings stay, because cards of the older version still come.

`permission-rows/` has one invented row for each kind of permission that a service keeps, as it serves them for the page of the permissions: `aft.json` is Agent Foundational Toolkit’s, for its version after 0.76.0, `prefrontal.json` is Agent Coordination’s own list, for its version after 0.1.3, and `plexus.json` is a whole reply of Service Connections with 95 rows, for its version 0.1.7 and before that was released. Three of these have no `words` on purpose and stay English: a name that was cut, a bot whose name nobody knows, and a row with too many repositories. `tests/rows.rs` reads each of them in every language.

`browser-cards-v1/` has 80 cards of Browser and Computer Use as Approvals sends them, for its version after 0.2.0, built from its commit `b53af3958` before that was public. 79 have `words`. `websites-too-many.json` has none on purpose: it names more than 20 sites, and an app would say “and 3 more” where the person has to see what they allow. The words are in `cause-words/words/cerebellum`, and `tests/pages/browser-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/filings/browser-cards.json`.

`browser-cards-v2/` has the 82 cards recorded for Browser and Computer Use 0.3.0. The earlier cards are kept unchanged; `tests/filings/browser-cards-v1-differences.json` lists exactly where their recorded English differs from the current wording. In both recordings, the card with too many sites has no `words` member, so the app shows the original English and the full list of sites. `browser-permission-rows-v1/rows.json` records 30 rows from the same version's permission list, including which sites and forms a permission covers and why some permissions are not in effect yet.

`answer-history-words-v1/` and `answer-history-v1.5/` are replies of the history of answers, for the version of Approvals after 0.90.0 and before that was public. Their `SHA256SUMS` begin with `e7f39cfa` and `3e59d66d`; the second also names two files without entries, which aren't here: refusals and an empty history. Permissions that ended before their words were kept have none and stay English. `tests/entries.rs` reads every entry.

`permissions-last-read-v1.3/row-words.json` is from the same version (`SHA256SUMS` begins with `cdf6fe44`; its other files have no words and aren't here): rows of three invented services on the page of the permissions, with the two sentences that Approvals adds to a row itself. `tests/rows.rs` reads them.

`deny-words-v1/samples.json` is from the library of Approvals for permissions, for its version 0.6.7 and before that was released: 24 refusals that count on all computers, each with its English line and the phrase that says it.
