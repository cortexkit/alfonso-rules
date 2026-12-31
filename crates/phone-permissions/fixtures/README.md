# Recorded permissions

The Approvals JSON below is copied unchanged from `cingulate`'s `test-vectors/` at tag `v0.92.0` (`a3362115`).
Approvals records these with its real handlers and invented names, addresses and IDs. The older `v0.86.0`
last-read set is kept separately to exercise rows recorded before `words` was added. The `v0.90.0` last-read
set is not copied separately: its only JSON difference from `v0.86.0` is an operator confirmation summary
in `revoke-unknown-single.json`, and that case is already present in the current set.

## Approvals

| Folder | What is in it |
|---|---|
| `permissions-went-back-v1` | permissions from an earlier date after restoring a computer, and how the person acknowledges them |
| `permissions-v1` | the lists of all kinds of holders, modules that can't be read, and every outcome of a revoke |
| `permissions-fleet-v1` | permissions that count on several computers, and how far their removal is |
| `permissions-secret-fleet-served-v1` | the same for keys, with and without the workers of a Fonso |
| `permissions-last-read-v1` | the last rows of a module that is off, including rows with `words` |
| `permissions-linked-rows-v1` | live and last-read lists and nine rejected links, copied unchanged from Approvals (`cingulate`) 0.94.0's `permissions-linked-rows-v1` recording before it was tagged. The source `SHA256SUMS` hash is `319d238814d630beb6edb619e722cbb26b4524db5336b2d5343c49d08d31d6f6` |
| `permissions-legacy-last-read-v1-cingulate-v0.86.0` | the complete older `permissions-last-read-v1` set, without `words` on its rows |
| `permissions-incomplete-v1` | modules that couldn't read all of their own, and sentences after a revoke |
| `permissions-save-unconfirmed-v1` | a revoke that waits for work to end |
| `permissions-entry-row-v1` | a key of an automation |
| `permissions-email-scope-v1` | rules about mail, also broken ones |
| `permissions-deny-revoke-v1` | refusals, and what their removal asks for |
| `permissions-installed-module-v1` | a module that the person has installed as the holder, with and without a name |
| `permissions-sign-v1` | permissions that wait for the person, refusals of several computers, and what is prepared and signed for them |
| `permissions-no-bus-v1` | a computer that can't keep a revoke |

`pages.txt` marks these files as having no phone page. They are kept for completeness, not treated as phone replies:

| File | What it records instead |
|---|---|
| `permissions-entry-row-v1/inputs/cases.json` | Vault replies used to produce the served entry-row cases |
| `permissions-secret-fleet-served-v1/inputs/cases.json` | Vault calls and replies used to produce the served fleet secret cases |
| `permissions-secret-fleet-served-v1/inputs/removals.json` | Vault removal calls and replies used to produce the served fleet secret cases |
| `permissions-v1/federated-precedence.json` | Standing grant and denial inputs and expected evaluator answers |
| `permissions-v1/provider-revoke-expired.json` | The provider's reply for an expired grant |
| `permissions-v1/provider-revoke-not-found.json` | The provider's reply for an unknown grant |
| `permissions-v1/provider-revoke-refused-agent.json` | The provider's refusal of the caller |
| `permissions-v1/provider-revoke-revoked.json` | The provider's reply after revoking a grant |
| `permissions-v1/provider-revoke-stopping.json` | The provider's reply when revoked work is still stopping |

Some existing headings in `pages.txt` also have no standalone output:

- `permissions-fleet-v1/served-revoke-grant-id-required.json` is a batch reply; the snapshot harness only drives removals of one row.
- `permissions-installed-module-v1/provider-list.json` is a direct provider list, not a served list; the served installed-module rows are in `list-all.json` and `list-all-agent-filtered.json` in that set.
- `permissions-sign-v1/confirm.json` and `permissions-sign-v1/lift.json` are exercised by the signing tests rather than the ordinary removal snapshot.
- The `permissions-v1` recordings `list-all-refused-no-operator-surface.json`, `list-all-refused.json`,
  `revoke-refused-no-operator-surface.json`, `revoke-refused-not-operator.json`, `served-list-catalog-unavailable.json`,
  `served-revoke-catalog-unavailable.json`, and `served-revoke-sim-refused.json` contain RPC errors, not list or removal reply bodies.
- The refusals `database_damaged.json`, `modules_unknown.json`, `permission_too_large.json` and `too_many_permissions.json` in
  `causes-cingulate-v1` are RPC errors, `one-of-several-not-saved.json` is a batch reply, and `module-removals.json` has the removals of
  one row. `tests/behaviour/reasons.rs` and `confirming.rs` read them.
- `permissions-v1/list-all-unchanged.json` and `permissions-went-back-v1/unchanged.json` refer to a previous list without repeating its rows.
  `permissions-went-back-v1/seen.json` is an acknowledgment with no rows. The behaviour tests cover unchanged lists and acknowledgments with the preceding state in place.

## Other recordings

`permissions-catalog-state-v1/cases.json` is from Approvals `v0.98.0`. It records the replies when modules are missing from the catalog,
including an unchanged reply that still says the list is incomplete. `tests/behaviour/starting.rs` hears each case step by step.

| Folder | Source and what it records |
|---|---|
| `causes-cingulate-v1` | Why Approvals (`cingulate`) refused something, or couldn't read it: a refused list, a module without its list, removals, and both size refusals of `permissions.prepare`. Unchanged files of the set `causes-cingulate-v1.1`, taken from the finished files before Approvals gave them that tag. The SHA-256 of that set's own `SHA256SUMS` is `25916c276efaf9cc2ad907871017833f0523a40686dbcb7505c6b33746474937` |
| `permissions-github-links-v1` | The vault (`claustrum`), copied unchanged from its set of that name before it was tagged: a bot's access to a repository with three extras that end with it, before and after removing the access or one extra. The lists are direct module replies, not Approvals' answers. The source `SHA256SUMS` hash is `2a2f3e3718bda23e738370f76341ae46c23bd82424a8a21ac9468bd07b9350fe` |
| `ability-changes-v1` | Browser and Computer Use (`cerebellum`) 0.5.0, before it was public: `permissions.json` has the module's own lists with a lasting permission for one kind of change in one calendar (`scope` is `ability_change`), and its answers to a revoke. Approvals passes them on with two other words: `save_unconfirmed` as `pending`, `not_found` as `already_gone`. `tests/behaviour/change_rules.rs` reads each case. The README in the folder is the one of the whole recording; `SHA256SUMS` names only what is here |
| `permission-rows-v1` | Permission labels supplied by the Agent Foundational Toolkit |
| `secret-sign-in-release-v1` | The vault's `permissions.list` scope labels for signing in and for only filling a login |
| `permission-identity-plexus-0.1.14` | Three direct `permissions.list` recordings copied byte for byte from Service Connections 0.1.14: `permission-words-v1.2/list.json` for GitHub, Catalog plugins, and rows without either; `shared-always-allow-v1/permissions-list.json` and `shared-dont-allow-v1/permissions-list.json` for plugins on shared allowances and refusals. The latter files match their source manifests (SHA-256 of the manifests: `0f67d588522efbdfef85733cd0c18ea046bb05f9a39e3fedfe60ab76307f4218` and `214f407ca6385d3494279c52ce7b3ed9e0f6093a0325b6da4e76cadadd78ccc7`). The identity tests wrap the module replies as Approvals lists and check the typed identity directly; they aren't part of the text snapshots. |
| `permissions-deny-revoke-plexus-v1` | Service Connections (`plexus`), 0.1.12 preview: refusals and removals, including mail |
| `person-action-rules-v1` | Service Connections (`plexus`), tag `person-action-rules-v1.17`: rules as permission rows and their matching connection-page IDs |
| `rules-prepare-v1` | The list of permissions from Service Connections (`plexus`), tag `rules-prepare-v1.1` |
| `module-hooks-permission-v1` | `prefrontal`, tag `module-hooks-permission-v1` (`ad7e0ca293506ed418803b1e40f4cda92b46473d`): the two lists of what a module may do in chats, including when it has a problem |

## Synthetic rows

`made-up-stopped-v1` is made up, because no service has recorded `stopped_by` in a list of permissions yet. Its
rows are those of `person-action-rules-v1/permissions-list.json` and `permissions-installed-module-v1/list-all.json`. Changed are only
the three `stopped_by`, the `removal_note`, and the sentence of the refusal, so that it covers what it stops. Replace it as soon as there
are recorded ones.

`SHA256SUMS` covers every fixture file, including the nested READMEs and manifests, except this root README and
the root `SHA256SUMS`. Check with `shasum -a 256 -c SHA256SUMS` in this folder. When a service records new cases,
copy the files anew, update the checksums and change the source version here. Don't edit a sample to make a test pass.
`tests/behaviour/pages.txt` shows what the phone makes of the recorded replies.
