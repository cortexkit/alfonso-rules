# Recorded approvals and notices

`card-words-v1/cards.json` is the served recording for Approvals' `card-words/v1` capability. It comes from the Approvals service's [`generate_card_words_vectors`](https://github.com/cortexkit/cingulate/tree/main/test-vectors) example in `cingulate-vectors`. The ids, names and addresses are invented. The recording includes app and requester views, the two views of the mail choice, and filings Approvals refused.

The contract is in the Approvals [requester](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-requester-v2.md#the-facts-of-a-cards-texts-0890) and [app](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-phone-v2.md#the-facts-of-a-cards-texts-0890) documentation.

`spending-words-v1/` is the Spending Tracker's 15 recorded `consent.request` filings, from before the release tag for these test vectors. Their own checksums are kept unchanged. Their words are in `cause-words/words/astrocyte`, and `tests/pages/spending.*.txt` has each card as a person reads it. The English of `limit_remaining` has changed since, and `tests/spending.rs` allows for that one sentence.

`spending-words-v2/` has the same 15 requests with the phrases that say from where the extra money counts, such as “above $7.00”, also from before the release tag for them. Their own checksums are kept unchanged, and `tests/pages/spending-v2.*.txt` has each card as a person reads it. The first recording stays, because its phrases still have to be readable.

`service-cards-v1/cards.json` has 16 whole `consent.request` filings of Service Connections 0.1.23 and three replies of its check before an installation, from before the release tag for them. The replies say in `card_section_words` and in the `words` of each section what their English means. The names of the Fonsos to pick have no `words`: whoever files the card adds `"as_written"` for them. The words are in `cause-words/words/plexus`, and `tests/pages/service-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/service_cards/own.json`.

`media-spending-v1/` has five of its requests about generated media, recorded before it sent words with them. `tests/media_spending.rs` gives them the words that their facts call for, and the English that the title and the labels of the limits have today.

`spending-media-words-v1/` has eight recorded filings from Spending Tracker. Seven carry translations and one keeps the older English form. The translated question states the price separately. The Output row can include dimensions and a format that only the original request records. `tests/recorded_media.rs` checks both against the supplied facts and compares the remaining fields to the filed English.

`phone-questions-v1/questions.json` has 24 questions of “Verify it’s you” that Fonsos and Projects 0.1.193 asks on a paired phone, for example before a project is created or a Fonso may read the mail of an address. They were recorded before that version had a release tag. In half of them the service has shortened long names. 22 are unchanged from version 0.1.190, and the other two let a Fonso read all the mail again that it’s allowed to.

`project-move-v1/project-move.json` is from the same version and also from before its release tag: what Fonsos and Projects answers when a project moves to another workspace. Three of its records are questions for a phone, for one, two and four Fonsos of the project that report to one who stays behind. `tests/beside.rs` reads them together with those about mail, and `tests/pages/moves-and-mail.*.txt` has them as a person reads them.

`returned-computer-card-v2/` is from Connected Devices: the requests of a computer that is back in the account, and the answers to them.

`notice-words-v1/` contains recordings of Agent Coordination: 59 rows from the notice list of 0.1.21, and from 0.1.11 two alerts with their opened contents, and the notices of a room. Its README explains how they were recorded. `tests/notices.rs` compares the recorded English with the text rendered from the supplied facts.

`approvals-cards-v1/` has 12 whole cards that Approvals writes itself, as an app gets them: a file, a folder or a command that somebody asks for, a folder that macOS keeps closed, and a command outside the sandbox. They come from the same generator as `card-words-v1/cards.json`, in its later version for Approvals 0.89.0. The reason and the text for no answer belong to the module that asks and are `"as_written"` here. The words are in `cause-words/words/cingulate`, and `tests/pages/approvals-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/filings/approvals-cards.json`.

`sandbox-escape-v1.8/asked-each-time.json` matches `test-vectors/sandbox-escape-v1/asked-each-time.json` in `cingulate` v0.95.0 (`f2daef80`).
It shows why a command can be allowed only once. The longer example joins this note to the sentence that only one program runs outside the sandbox. The code of that sentence was invented for this
file. Agent Foundational Toolkit has the same sentence now, so this card is translated, too.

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

`card-words-v1-0.98.0/cards.json` is the unchanged recording from `cingulate/test-vectors/card-words-v1` at `v0.98.0`.
The SHA-256 of the source set's `SHA256SUMS` is `2b116bd5518dec5e86f6439f1993058e575eb1e67acff9091776ad12db496e85`.
Other v0.98.0 cards are shared from `phone-approval/fixtures`; the v0.98.0 history replies are shared from `phone-history/fixtures`.

`permission-rows/` contains example replies for the Permissions page. `aft.json` comes from Agent Foundational Toolkit after 0.76.0 and `prefrontal.json` from Agent Coordination after 0.1.3. `plexus.json` is the `list.json` recording that Service Connections 0.1.12 published under the tag `permission-words-v1.1`. Three of its 95 rows intentionally omit `words` and stay in English: a shortened name, an unnamed bot and a row with too many repositories. `tests/rows.rs` reads each row in every language.

`browser-cards-v1/` has 80 cards of Browser and Computer Use as Approvals sends them, for its version after 0.2.0, built from its commit `b53af3958` before that was public. 79 have `words`. `websites-too-many.json` has none on purpose: it names more than 20 sites, and an app would say “and 3 more” where the person has to see what they allow. The words are in `cause-words/words/cerebellum`, and `tests/pages/browser-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/filings/browser-cards.json`.

`browser-cards-v2/` has the 82 cards recorded for Browser and Computer Use 0.3.0. The earlier cards are kept unchanged; `tests/filings/browser-cards-v1-differences.json` lists exactly where their recorded English differs from the current wording. In both recordings, the card with too many sites has no `words` member, so the app shows the original English and the full list of sites.

`calm-cards-1/` has 81 cards of Browser and Computer Use as Approvals sends them, for its version after 0.5.0, built from its commit `a5f1a21f4` before that was public. The `SHA256SUMS` of the recording begins with `1cffed57`. Its cards about websites, apps, the mouse, logins and the Fonso browser have shorter titles and, below them, one running text of several sentences in place of most rows. `websites-too-many.json` has no `words`, as in the older recordings. The eight cards about sending an email aren’t here: only a build on a Mac makes them, and nothing on them has changed since the recording in `browser-cards-v2/`. The cards about abilities haven’t changed either and are part of the recording. `tests/pages/calm-cards-1.*.txt` has each card as a person reads it, and `approval-words/tests/pages/card-text/calm-cards-*.txt` the ones with new texts on the whole page of an approval. The older recordings stay, because cards of older versions still come.

`calm-cards-2/` has the 22 cards that are new or different in the version after 0.6.0, recorded before that was public (`SHA256SUMS` of the whole recording: `d3473757`). Slack, Discord and Telegram ask before every writing there, so a card for one of them says what writing there means, and the two permanent answers, for the whole computer and for all public websites, name these three as exceptions. The other 63 cards are those of `calm-cards-1/`, byte for byte.

`mail-writing-cards-1/` has the two cards with which a person allows a Fonso to use Apple Mail, as Browser and Computer Use asks them now that a Fonso can write emails only from the accounts that it may read. They were recorded before the version with that limit was public. The one about reading says, if writing is on already, that the Fonso can also write from the accounts picked there. The one about writing says that it writes only from accounts it may read. They come from one file, whose SHA-256 begins with `c616de6f`; each card has a file of its own here, with nothing else changed. `tests/pages/mail-writing-cards-1.*.txt` has each card as a person reads it.

`ability-changes-v1/change-cards.json` has seven requests of Browser and Computer Use 0.5.0 for one change in Calendar, Contacts or Reminders, and `note-cards.json` beside it five for one in Notes, recorded before that version was public. The complete text of the change is English and stays so; `preview_notes` say in the person's language what protects them. `tests/change_cards.rs` reads them, and `tests/pages/change-cards.*.txt` has each card as a person reads it. Invented cards for the other kinds of change are in `tests/filings/change-cards.json`, and invented rows in `tests/filings/change-rows.json`. The README in the folder is the one of the whole recording. Of its other files, `permissions.json` is in `phone-permissions/fixtures`, and the rest has no texts for this crate, so `SHA256SUMS` names only what is here.

`browser-permission-rows-v1/rows.json` records 30 Browser and Computer Use permissions. Three are on hold while the computer checks for changes. Their explanations apply even when the person has only one computer.

`answer-history-words-v1/` and `answer-history-v1.5/` are replies of the history of answers, for the version of Approvals after 0.90.0 and before that was public. Their `SHA256SUMS` begin with `e7f39cfa` and `3e59d66d`; the second also names two files without entries, which aren't here: refusals and an empty history. Permissions that ended before their words were kept have none and stay English. `tests/entries.rs` reads every entry.

`permissions-last-read-v1.3/row-words.json` is from the same version (`SHA256SUMS` begins with `cdf6fe44`; its other files have no words and aren't here): rows of three invented services on the page of the permissions, with the two sentences that Approvals adds to a row itself. `tests/rows.rs` reads them.

`deny-words-v1/vectors.json` is from `cingulate/test-vectors/deny-words-v1` at `v0.98.0`: the same 24 refusals that count on all computers, each with its English line and the structured phrase for translation.

`tests/folders.rs` uses the tagged `folder-choice-v1` cards shared from `phone-approval/fixtures`, alongside the invented cards in `tests/filings/folders.json`. `tests/pages/folders.*.txt` has each of them as a person reads it.

`operator-questions-v1/` has the 23 questions of “Verify it’s you” that Service Connections 0.1.23 asks with `words`, one request for each, recorded before the release tag for them. Their own checksums are kept unchanged. `tests/beside.rs` reads each one as a phone does, and `tests/pages/operator-questions.*.txt` has them as a person reads them. The words are in `cause-words/words/plexus`. A question with a name that had to be cut comes without `words` and stays in English.

`adding-questions-v1/` has the questions of “Verify it’s you” that Connected Devices asks from version 0.1.19 on when a computer is added to an account, is paired with the person’s others, or leaves. `tests/beside.rs` reads each one, and `tests/pages/adding-questions.*.txt` has them as a person reads them, first on the computer itself and then on a phone. The words are in `cause-words/words/callosum`.

`pairing-questions-v1/` has the questions of “Verify it’s you” with which Connected Devices from version 0.1.17 on pairs a computer that was set up again and ends the pairing with its old entry. `tests/beside.rs` reads each one, and `tests/pages/pairing-questions.*.txt` has them as a person reads them, first on the computer itself and then on a phone. The words are in `cause-words/words/callosum`.

`bot-questions-v1/questions.json` has the questions of “Verify it’s you” that Chat Bots asks before somebody may write to a Fonso in Slack, Discord or Telegram, before the person's own account is linked, and before a bot is connected, set up or switched on. Each of the seven stands beside the request of the page that leads to it. They were recorded before a version of Chat Bots that asks them was public. The `SHA256SUMS` of the whole recording begins with `1e98ba50`; its README and `operations.json`, the answers for the page “Bot links”, aren't here. `tests/bot_questions.rs` reads each one, also in the forms that weren't recorded, and `tests/pages/bot-questions.*.txt` has them as a person reads them: the English that came, what continues it in a sentence of macOS, and the question that stands alone. The words are in `cause-words/words/wernicke`.

`github-vocabulary-v1.7/` and `secret-vocabulary-v1.1/` are the published lists of what a signed permission can allow, from the Credential Vault. `tests/actions.rs` compares each English name with ours, because the name is part of what a person signs.

`project-cards-v1` has fourteen requests of Fonsos and Projects 0.1.192: a Fonso wants to create a workspace, add a project or install packages. They were recorded before that version was public. The `-legacy` ones are for an Approvals that knows no `words`, and `catalog-install-consumer-words-missing.json` has a text of a part that sends none yet, so those cards stay in English as a whole. `tests/project_cards.rs` reads them, and `tests/pages/project-cards.*.txt` has the others as a person reads them.

`plugin-levels-v1/` has two replies of the history of answers, for Approvals 0.104.0 and from before that was public: somebody has chosen "Only read" or "Read and write" on the page of a plugin, and a permission went or came with that. They belong to two recordings, whose `SHA256SUMS` begin with `43543eb8` and `ea311030`. Their other files are older ones without new texts.
