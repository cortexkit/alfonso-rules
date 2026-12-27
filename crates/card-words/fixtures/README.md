# Recorded approvals

`card-words-v1/cards.json` is the served recording for Approvals' `card-words/v1` capability. It comes from the Approvals service's [`generate_card_words_vectors`](https://github.com/cortexkit/cingulate/tree/main/test-vectors) example in `cingulate-vectors`. The ids, names and addresses are invented. The recording includes app and requester views, the two views of the mail choice, and filings Approvals refused.

The contract is in the Approvals [requester](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-requester-v2.md#the-facts-of-a-cards-texts-0890) and [app](https://github.com/cortexkit/cingulate/blob/main/docs/contracts/consent-phone-v2.md#the-facts-of-a-cards-texts-0890) documentation.

`spending-words-v1/` is the Spending Tracker's 15 recorded `consent.request` filings, from before the release tag for these test vectors. Their own checksums are kept unchanged. Their words are in `cause-words/words/astrocyte`, and `tests/pages/spending.*.txt` has each card as a person reads it.

`service-cards-v1/cards.json` has 15 whole `consent.request` filings of Service Connections and three replies of its check before an installation, from before the release tag for them. The replies say in `card_section_words` and in the `words` of each section what their English means. The names of the Fonsos to pick have no `words`: whoever files the card adds `"as_written"` for them. The words are in `cause-words/words/plexus`, and `tests/pages/service-cards.*.txt` has each card as a person reads it. Invented cards for what isn't recorded are in `tests/service_cards/own.json`.
