# Recorded chat replies

The copied replies come from the corresponding `fixtures/` folders in the Alfonso desktop source.
`SHA256SUMS` records the copy here. Where a test checks a producer manifest, the original manifest stays with its set.

| Set | Service | Tag or recording version |
|---|---|---|
| `broca-model-refused-v1-pretag` | Model Runner | `broca-model-refused-v1` (before tagging) |
| `broca-declined-v1-pretag` | Model Runner 0.4.306 | Written by its own code with invented names: messages that ended because of their cost, by a no of the person or at a full limit, and one that a hook refused. `.head` is `session.head`, `.run_result` is `run.result` |
| `chat-levels-v1` | Alfonso desktop chat-level export | `chat-levels-v1` (generated table) |
| `chat-list-declined-v1` | Chat Views | Invented answers after a “Don’t allow” on a spending card: a reply that ended before or after its first request, a message that waited, and a refused send ([recording commit `e7986995`](https://github.com/cortexkit/occipital/commit/e7986995)) |
| `chat-list-holds-v1-pretag` | Chat Views | `chat-list-holds-v1` (before tagging, [recording commit `723cb597`](https://github.com/cortexkit/occipital/commit/723cb597)) |
| `chat-list-key-refused-v1` | Chat Views | `chat-list-key-refused-v1` |
| `chat-list-pool-reset-v2` | Chat Views | An invented chat whose accounts are used up, while its message waits and after it was refused: the first account that is free again is known, it isn't, there is only one account, and an older runner that doesn't say |
| `chat-list-restoring-v1-pretag` | Chat Views | `chat-list-restoring-v1` (before tagging, [recording commit `147eb3d8`](https://github.com/cortexkit/occipital/commit/147eb3d8)) |
| `chat-list-spending-placement-v1` | Chat Views | `chat-list-spending-placement-v1` |
| `ck-setup-stream-v1` | CortexKit Setup | `subconscious` commit `1873219f3e96731a524d5b4258d8f1ee584891e0`, `vectors/ck-setup-stream-v1`: `full-install.jsonl` and `dry-run.jsonl` only |
| `fleet-paused-0115` | Agent Coordination | `response.paused.json` of its fleet status samples: a Fonso whose turn is paused at an account limit |
| `mc-app-read` | Magic Context | `mc-app-read-samples-v2` |
| `mc-app-read-samples-v18` | Magic Context | `mc-app-read-samples-v18` |
| `mc-app-read-samples-v26` | Magic Context | `mc-app-read-samples-v26` |
| `mc-context-states-calls-v1` | Magic Context | `mc-context-states-calls-v1` (untagged recording) |
| `phone-attachments-v3` | Chat Views | `phone-attachments-v3` |
| `phone-reader` | Chat Views | `phone-reader` (untagged recording in the desktop source) |
| `phone-reader-account-pause-v1` | Chat Views | `phone-reader-account-pause-v1` |
| `phone-reader-account-wait-v2` | Chat Views | `phone-reader-account-wait-v2` |
| `phone-reader-capacity-wait-v1` | Chat Views | `phone-reader-capacity-wait-v1` |
| `phone-reader-catalog-withdrawn-v1` | Chat Views | `phone-reader-catalog-withdrawn-v1` |
| `phone-reader-fallback-reason-v2` | Chat Views | `phone-reader-fallback-reason-v2` |
| `phone-reader-fallback-round-v2` | Chat Views | `phone-reader-fallback-round-v2` |
| `phone-reader-files-v1` | Chat Views | `phone-reader-files-v1` |
| `phone-reader-files-v2` | Chat Views | `phone-reader-files-v2` |
| `phone-reader-host-frames-v2` | Chat Views | `phone-reader-host-frames-v2` |
| `phone-reader-host-notes-v3` | Chat Views | `phone-reader-host-notes-v3` |
| `phone-reader-limit-window-v1` | Chat Views | `phone-reader-limit-window-v1` |
| `phone-reader-limit-window-v3` | Chat Views | `phone-reader-limit-window-v3` |
| `phone-reader-media-limit-v1` | Chat Views | `phone-reader-media-limit-v1` |
| `phone-reader-notice-records-aft-v6` | Chat Views | `phone-reader-notice-records-aft-v6` |
| `phone-reader-notices-v1` | Chat Views | `phone-reader-notices-v1` |
| `phone-reader-notices-v2` | Chat Views | `phone-reader-notices-v2` |
| `phone-reader-out-of-credit-v1` | Chat Views | `phone-reader-out-of-credit-v1` |
| `phone-reader-provider-tools-v1` | Chat Views | `phone-reader-provider-tools-v1` |
| `phone-reader-queued-sends-v1` | Chat Views | `phone-reader-queued-sends-v1` (recording version) |
| `phone-reader-read-cause-v1` | Chat Views | `phone-reader-read-cause-v1` |
| `phone-reader-reply-method-v3` | Chat Views | `phone-reader-reply-method-v3` |
| `phone-reader-restart-resume-v1` | Chat Views | `phone-reader-restart-resume-v1` |
| `phone-reader-run-awaits-v2` | Chat Views | `phone-reader-run-awaits-v2` |
| `phone-reader-run-awaits-v3` | Chat Views | `phone-reader-run-awaits-v3` |
| `phone-reader-run-endings-v1` | Chat Views | `phone-reader-run-endings-v1` |
| `phone-reader-run-stopped-v1` | Chat Views | `phone-reader-run-stopped-v1` |
| `phone-reader-runner-entry-v1` | Chat Views | `phone-reader-runner-entry-v1` |
| `phone-reader-say-diff-v1` | Chat Views | `phone-reader-say-diff-v1` (recording version) |
| `phone-reader-say-v4` | Chat Views | `phone-reader-say-v4` |
| `phone-reader-search-views-v2` | Chat Views | `phone-reader-search-views-v2` (recording version) |
| `phone-reader-server-fallback-v1` | Chat Views | `phone-reader-server-fallback-v1` |
| `phone-reader-spend-limit-v1` | Chat Views | `phone-reader-spend-limit-v1` |
| `phone-reader-tool-error-v1` | Chat Views | `phone-reader-tool-error-v1` (recording version) |
| `phone-reader-tool-output-v1` | Chat Views | `phone-reader-tool-output-v1` |
| `phone-reader-tool-times-v1` | Chat Views | `occipital-reader-samples-v1` |
| `phone-reader-tool-times-v2` | Chat Views | `occipital-reader-samples-v2` |
| `phone-reader-unreadable-part-v1` | Chat Views | `phone-reader-unreadable-part-v1` |
| `phone-reader-wake-ask-answer-v1` | Chat Views | `phone-reader-wake-ask-answer-v1` |
| `phone-reader-wake-notice-record-v2` | Chat Views | `phone-reader-wake-notice-record-v2` |
| `phone-reader-wake-records-v1` | Chat Views | `phone-reader-wake-records-v1` |
| `chat-list-spending-unsettled-v1` | Chat Views | Invented chats for the half minute until earlier spending is added up: a paused reply, a queued send, and the end before and after the message was stored |
| `chat-list-folder-gone-v2` | Chat Views | A message refused because its chat's folder is gone, at once and when its turn came, with the folder named and without |
| `chat-list-spend-check-end-v1` | Chat Views | The end of a wait for the spending check, before and after the message was stored |
| `spend-check-wait-v1` | Chat Views | Invented chats from a simulated runner: an open-ended pause, a bounded pause and a queued send |
