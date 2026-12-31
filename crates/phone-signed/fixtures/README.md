# Recorded cards, answers and statements of signed approvals

Unchanged copies from four repositories. There they are made by the real services in their own tests. Each folder here has
the name that it has there, below `test-vectors/`, where a README says what each file is about. All names, texts, ids, keys
and devices in them are invented.

| Folder | Repository | Commit |
|---|---|---|
| `config-consent-v3`, `config-consent-vectors-v8.1` | `callosum` | `7633fe72348f6151be479c1ab94a40daf26a31ba` |
| `tap-key-v1` | `callosum` | `04621f309b2718e4810211c44a8e07902524a862`, the tag `tap-key-vectors-v1.0`, whole |
| `vault-statements-v1.1` | `cingulate` | `7b2da66d`, the tag of the same name |
| `vault-recovery-transfer-statements-v1` | `cingulate` | `f2daef80` (v0.95.0), four JSON files for `cingulate-statements` 0.4.0. The source `SHA256SUMS` digest starts with `8154dee8`. |
| `vault-recovery-transfer-served-v1` | `cingulate` | `f2daef80` (v0.95.0), seven JSON files with test computers, phones and keys. The source `SHA256SUMS` digest starts with `b3593f56`. They test how the reader handles served cards, not whether a phone can approve a transfer. |
| `secret-use-approval-v1`, `secret-use-approval-v2`, `local-secret-cards-served-v1.3`, `secret-use-fleet-statements-v1`, `vault-access-cards-served-v1`, `vault-access-approval-vectors-v1`, `flow-install-entry-statements-v1`, `flow-install-grants-v1` | `cingulate` | `2829584e06670fc8f0e918f01ac55c2c1360fca5` |
| `config-plan-files-v1`, `config-plan-v5`, `flow-install-secrets-v1`, `flow-install-secrets-v2` | `cingulate` | `v0.98.0`; card labels and prompts were updated without changing the signed inputs |
| `flow-install-grants-v1-0.98.0`, `grant-card-alternatives-v1-0.98.0`, `secret-hour-v1-0.98.0` | `cingulate` | `v0.98.0`, beside the earlier sets: install examples with a saved key and a connection, alternatives with no hour, and the worker's hour card |
| `connect-flow-v2.1` | `cingulate`, there below `crates/cingulate-vectors/tests/inputs/`, made by the vault | the same |
| `vault-wire-contract-v1` | `claustrum` | see below |
| `grant-card-batch-v2` | `cingulate` | the tag `grant-card-batch-v2.3`, including `plugins.json`; `both-forms.json` has what Approvals from 0.82.0 on answers to an app that signs each permission by itself |
| `grant-card-batch-v2.1-pretag` | `cingulate` | taken **before its tag**: only `most-records.json`, a card with 64 permissions and its answer. Approvals takes so many from 0.100.0 on, everything else in the set is what `grant-card-batch-v2` has |
| `keep-permissions-64-pretag` | `plexus` | taken **before its tag**: the longest of these cards, with 64 permissions, from the handler of Service Connections 0.1.24. Its answer isn't here |
| `keep-permissions-v1` | `plexus` | taken **before its tag**: the cards of Service Connections, made at `ad8715dc5` or shortly before it, without the answers and the lists |
| `flow-install-grants-v2` | `cingulate` | the tag `flow-install-grants-v2.3`, the same |
| `secret-approve-digests-v1` | `claustrum` | taken **before its tag**. Its own `SHA256SUMS` begins with `88aab5a4` |
| `secret-card-day-v1` | `claustrum` | taken **before its tag**, whole. Its own `SHA256SUMS` has a SHA-256 that begins with `28523321` |
| `secret-delete-elsewhere-v1` | `claustrum` | tag `secret-delete-elsewhere-v1`, from `crates/credentials-module/tests/fixtures`, whole. Its own `SHA256SUMS` has a SHA-256 that begins with `6220d2e3` |
| `option-grant-v1` | `cingulate` | `20c59d5babc4f2f2eb3ccdc9e07652d890853299`, with the stories of a tap. Its own `SHA256SUMS` has a SHA-256 that begins with `d9f99f20` |
| `secret-rule-port-v1` | `cingulate` | the tag of the same name. Its own `SHA256SUMS` has a SHA-256 that begins with `4fd447fc` |
| `secret-hour-v1`, `secret-sign-in-v1` | `cingulate` | the tags of the same names, whole |
| `grant-hour-v1` | `cingulate` | `v0.98.0`, whole; unchanged from `v0.92.0`. Its own `SHA256SUMS` has a SHA-256 that begins with `ed236949` |
| `grant-project-folders-v1` | `cingulate` | made at `cb2a8b5e`, the commit of `cingulate-grant` 0.6.1, and taken before the tag of the same name. Its own `SHA256SUMS` has a SHA-256 that begins with `8bcd099f` |
| `catalog-option-grants-v1` | `entorhinal` | `94df0195`, the tag of the same name. `phone-install` reads these files, too |
| `grant-payload-v1` | `cingulate` | `9a34ca4e9a380bccd27a76f0275909130a160baa` |
| `config-plan-waiting-v1` | `cingulate` | `v0.98.0`; its own `SHA256SUMS` begins with `e9a1df1e` and also names files that are missing here |
| `permissions-sign-v1` | `cingulate` | `bcfc7d15`, the tag `permissions-sign-v1.4`; two of its files |
| `shared-permissions-writing-v1` | `plexus`, there in `crates/plexus-module/tests/fixtures` | `652f4214f`, taken **before its tag**; three of its files |
| `rules-prepare-v1` | `plexus`, in `crates/plexus-module/tests/fixtures` | `rules-prepare-v1.2` (`c5d541424e`), four preparations and the signed tool rule |
| all others | `cingulate` | `95b9306043446f6e6d8b9bfdc506a751d4c3e541` |

`vault-wire-contract-v1` has the block `golden:approve.request` of the vault's contract, `docs/wire-contract-v1.md`. The
contract had the SHA-256 `5fa8357ab947be18c3d6a8cdcf7bc9008a014f0f4f064afbf509e9cbd0a57d8c` when it was taken out.

Only the files that the tests read are here, except for the sets noted as whole above. `SHA256SUMS` has their checksums: `shasum -a 256 -c SHA256SUMS` in this folder.

When a service records new ones, copy the files anew and make `SHA256SUMS` anew. `tests/behaviour/recorded.rs` answers each
card as it was answered there, with the signature that was recorded, and compares the answers word for word.
