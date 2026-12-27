# Recorded approvals and notices

`card-words-v1/cards.json` is the served recording for Approvals' `card-words/v1` capability. It comes from the Approvals service's [`generate_card_words_vectors`](https://github.com/cortexkit/cingulate/tree/main/test-vectors) example in `cingulate-vectors`. The ids, names and addresses are invented. The recording includes app and requester views, the two views of the mail choice, and filings Approvals refused.

The contract is in the Approvals [requester](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-requester-v2.md#the-facts-of-a-cards-texts-0890) and [app](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-phone-v2.md#the-facts-of-a-cards-texts-0890) documentation.

`spending-words-v1/` is the Spending Tracker's 15 recorded `consent.request` filings, from before the release tag for these test vectors. Their own checksums are kept unchanged. Their words are in `cause-words/words/astrocyte`, and `tests/pages/spending.*.txt` has each card as a person reads it.

`service-cards-v1/cards.json` has 15 whole `consent.request` filings of Service Connections and three replies of its check before an installation, from before the release tag for them. The replies say in `card_section_words` and in the `words` of each section what their English means. The names of the Fonsos to pick have no `words`: whoever files the card adds `"as_written"` for them. The words are in `cause-words/words/plexus`, and `tests/pages/service-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/service_cards/own.json`.

`media-spending-v1/` has five of its requests about generated media, recorded before it sent words with them. `tests/media_spending.rs` gives them the words that their facts call for.

`returned-computer-card-v2/` is from Connected Devices: the requests of a computer that is back in the account, and the answers to them.

`notice-words-v1/` is from Agent Coordination: 30 rows of its list of notices, and two alerts with their opened contents. Its own README says how they were recorded. `tests/notices.rs` names the texts whose English isn't yet what their words say.

`approvals-cards-v1/` has 12 whole cards that Approvals writes itself, as an app gets them: a file, a folder or a command that somebody asks for, a folder that macOS keeps closed, and a command outside the sandbox. They come from the same generator as `card-words-v1/cards.json`, in its later version for Approvals 0.89.0. The reason and the text for no answer belong to the module that asks and are `"as_written"` here. The words are in `cause-words/words/cingulate`, and `tests/pages/approvals-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/filings/approvals-cards.json`.

`sandbox-escape-v1.5/` has two files of the folder `test-vectors/sandbox-escape-v1` of the Approvals repository, as they were before the tag `sandbox-escape-v1.5`: `always.json` with the answer that lasts for some programs, and `partly-read.json` with a command that couldn't be read in full.
