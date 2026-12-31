# Recorded cards and answers of approvals

Unchanged copies from the repository `cingulate`, commit `13927a07665636aa395f598e7d5a974b0819276d`, folder
`test-vectors/`. There they are made by the real service in its own tests. Each folder here has the name that it has there,
where a README says what each file is about. All names, texts, ids and devices in them are invented.

`served-time-v1` is younger: the tag of the same name, commit `95b9306043446f6e6d8b9bfdc506a751d4c3e541`.

`sandbox-escape-v1`, `sandbox-escape-worker-title-v1`, `phone-ordinary-cards-v1`, `session-cards-v1`, `card-check-setting-v1` and
`windows-paths-v1` are from commit `b31c671bd0c12deacd62fa3a83b76c9af66b5b0d`, where the tags `sandbox-escape-v1.3`,
`phone-ordinary-cards-v1.3`, `session-cards-v1.2`, `card-check-setting-v1.2` and `windows-paths-v1.1` are. Since then each card about a
command says whether it needs the person's check. Only the files that a phone has to do with are here.
`sandbox-escape-v1/partly-read.json` is younger, from `sandbox-escape-v1.4` **before its tag**: a command of which something couldn't be
read.

`consent-sign-in-v1` and `consent-sign-in-v2` come from Approvals commit `a19a6f359b6bf63bcc56ba73c93c93ac775e7fa6`.
Each has a README and checksums of its own.

`consent-awaits-execution-v1-pretag` is from before its tag; its `SHA256SUMS` begins with `1716f9c1`. It has a README and checksums of its own.
`consent-person-stopped-v1-pretag` is from before its tag; its `SHA256SUMS` begins with `dfe05571`. It has a README and checksums of its own.

`consent-sign-in-asked-by-v1` is the tag of the same name; its `SHA256SUMS` begins with `efb16704`. It has a README and checksums of its own.

`consent-card-picks-v3` is a list in two layers, mail accounts and their mailboxes, **from before its tag:** only what a phone reads and sends.

`config-plan-waiting-v1` and `config-plan-texts-v1` are from Approvals `v0.98.0`; their
`SHA256SUMS` begin with `e9a1df1e` and `207e0cad`. Each has a README and checksums of its own. The manifests also name files that the
phone tests do not read and that are not copied here.

`config-plan-authors-v1` says who changed a setting and what the two answers do, as recorded at `v0.98.0`. Its `SHA256SUMS` begins with
`e051a304` and names two more files: the service's refusals, and an approval request with details that Approvals keeps until the answer.

`config-plan-filed-v1` holds seven settings cards from Approvals `v0.98.0`.
Personal, service and project settings each have a card with and without `declineDoes`. A program waiting
for approval before it writes the file has no change to undo.

`config-field-texts` is from Connected Devices (Callosum), given out on 24 December 2026, before that repository had a tag for it: what it
files for 19 changes of settings, with their words and directions. **It has no served card, so the frame around it is made up:**
`tests/behaviour/in_words.rs` makes one with the rows unchanged. Cards as Approvals serves them are in `config-plan-texts-v1`.

`transient-preview-v1` and `transient-preview-once-v1` are cards with a text to read first: folders of the same names, commit
`b3e9f7e8235029f65e35257417ad33c3a9e3658d`. Only the files that a phone has to do with are here.

`plugin-cards` is from Service Connections (Plexus), as version 0.1.6 has them: what it files for calls of a plugin's
tool. They are filings, so a test makes the card that a phone reads out of them. It has a README and checksums of its own.

`basal-flow-install-cards-v1.10` is from Automations (Basal), the tag of the same name, commit `b6bad26b098c72537fa9af06d2e9c49e598b66ab`:
what it files for the installation of an automation. A test takes the automation's author out of it.

`flow-card-structure-v1` and `basal-flow-install-cards-served-v1.2` are the tags of the same names: automations as Approvals serves them, with what
they can do, what a new version changes, and what is odd about them.

`flow-decision-phone-v1` is from Approvals, the tag of the same name: questions of Automations about an automation, as a phone gets them. Only
the files that a phone has to do with are here; its own README and checksums also name the others.

These are the names of the published recording sets:

| Corpus | Service |
|---|---|
| `bot-grants-served-v1` | Approvals, `v0.98.0` |
| `bot-grants-served-v1.3` | Approvals and Credential Vault, `bot-grants-served-v1.3`: three cards for a bot, one with seven groups for 42 repositories |
| `budget-card-wait-v1` | Spending Tracker, `budget-card-wait-v1` |
| `config-plan-local-v1.1` | Approvals, `config-plan-local-v1.1` |
| `consent-requester-astrocyte-card-wait-v1` | Approvals and Search, `consent-requester-astrocyte-card-wait-v1` |
| `consent-requester-astrocyte-media-v1.3` | Spending Tracker and Approvals, `consent-requester-astrocyte-media-v1.3` |
| `consent-requester-astrocyte-run-v1` | Spending Tracker and Approvals, before the tag of the same name: an extra amount for one step or one run |
| `consent-requester-engram-v1` | Approvals and Knowledge, `consent-requester-engram-v1` |
| `consent-requester-prefrontal-v1` | Approvals and Fonsos, `consent-requester-prefrontal-v1` |
| `consent-session-ended-v1` | Approvals, `consent-session-ended-v1` |
| `gmail-send-card-served-v2` | Approvals and Service Connections, `gmail-send-card-served-v2` |
| `permissions-credential-grants-vectors-v1` | Approvals, `permissions-credential-grants-vectors-v1` |
| `phone-reader-carried-cards-v1` | Chat Views, `phone-reader-carried-cards-v1` |
| `vault-app-approval-vectors-v2.1` | Credential Vault, `vault-app-approval-vectors-v2.1` |
| `local-secret-cards-served-v1.3` | Approvals and Code Tools, `local-secret-cards-served-v1.3` |
| `phone-ordinary-cards-v1.7`, `sandbox-escape-v1.6`, `tool-permission-v1.5` | Approvals 0.90.0, the tags of the same names. The commands outside the sandbox have `words` beside every text. The older sets stay, because older computers send them |
| `sealed-text-v1.2` | Approvals, `ck-cingulate` 0.23.1 |

`consent-requester-astrocyte-media-v1.3` is copied unchanged from the published set of the same name, which the service records in
the `consent_requester_astrocyte` integration test (`cingulate-vectors`) from Spending Tracker filings of tag `budget-media-v1.6`
(commit `bb303b9a92047fb5dd32d275fb5454343222b18b`) and tag `budget-owner-v1.4` (commit `712a7ded9d1e346bda2d7815b40831b7af3d2699`).
Only the phone `get` replies and the `allowance-exhausted` and `rule-ask` phone answers are here.

Only the files that the tests read are here. `SHA256SUMS` has their checksums: `shasum -a 256 -c SHA256SUMS` in this folder.

These are unchanged files from Approvals `v0.98.0` (`cingulate/test-vectors`).
Where the older set already had the unversioned folder name, the tagged copy ends in `-0.98.0` so both can be read.

| Folder | SHA-256 of the source set's `SHA256SUMS` |
| --- | --- |
| `phone-ordinary-cards-v1-0.98.0` | `cecf0eb2be548afa50c8b11c4a6dd0cc175fbac603b94b9324c8f19a094f7f5b` |
| `tool-permission-v1.1-0.98.0` | `ab81bf6940544e72d9f18acda3699822ad195fa4f597f6494587af0eb82541e7` |
| `session-cards-v1-0.98.0` | `c044d759abdcfb8319b07e5bb113556413d8c9bf1a03002d1449d00784bbf83b` |
| `served-time-v1-0.98.0` | `852f02ab35aa7ac96e6ad7877624d2833bc8e72a8342d8030ca898e163d68ea0` |
| `windows-paths-v1-0.98.0` | `5f0158c8624139689b810bf9fd39d66f1c8a518111aa9f140e94a5c6ed795ef7` |

`consent-card-text-v1`, `consent-phone-v1` and `consent-phone-settled-v1` use the card labels in `v0.98.0`.
`folder-choice-v1` has the tagged card and answer recordings described in its own README.
`card-check-setting-v1-0.98.0`, `sandbox-escape-v1-0.98.0` and `sandbox-escape-worker-title-v1-0.98.0` add the tagged cards with words
alongside the older ones. `transient-preview-v1-0.98.0` records restart and two-device outcomes without replacing the earlier stories.
`consent-requester-prefrontal-v1-0.98.0` covers the card as the operator's desktop reads and answers it; the older phone case stays.

| New set at `v0.98.0` | What the selected app replies show |
|---|---|
| `answer-uptime-v1` | Answers and conflicts with elapsed time apart from wall-clock time |
| `apple-mail-send-card-served-v1` | An Apple Mail draft on desktop and phone, reading the text and sending it |
| `automation-cards-v1` | Automations that move, resume, stop or have an unknown outcome |
| `consent-awaits-execution-v1-pretag` | Six cards from their filing to the end, with the time until which a report of what became of the yes can come |
| `consent-person-stopped-v1-pretag` | Cards of three kinds that closed because the person stopped the one who asked, and a yes that came too late |
| `automation-cards-v1-0.99.0` | The same from Approvals `v0.99.0`: the reasons stand among the warnings, no longer among the facts |
| `cerebellum-agent-permission-v1` | Browser and Computer Use permissions asked by a head or a worker |
| `consent-card-explanations-v1` | Explanations on package and automation install cards |
| `consent-requester-astrocyte-withdraw-v1` | The phone answer after Spending Tracker withdraws its question |
| `consent-requester-callosum-v1` | The answer or withdrawal of a question about keeping earlier permissions |
| `desktop-paired-vault-cards-v1`, `desktop-vault-cards-v1` | Vault and settings questions on another computer and on the computer that filed them |
| `local-secret-cards-served-v1.4` | The newer cards for local secrets, including the worker's request |
| `vault-recovery-passkey-served-v1.1` | Credential Vault recovery on the desktop and answers on a phone |

When the service records new ones, copy the files anew and make `SHA256SUMS` anew. `tests/behaviour/recorded.rs` has the
page of each important card as a whole, and looks at every card in this folder for texts that got lost.
