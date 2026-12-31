# Recorded chat replies

The copied replies come from the corresponding `fixtures/` folders in the Alfonso desktop source.
`SHA256SUMS` records the copy here. Where a test checks a producer manifest, the original manifest stays with its set.

| Set | Service | Tag or recording version |
|---|---|---|
| `ask-recipient-v1` | Agent Coordination | `ask-recipient-v1` (`d5250a7831ea9d65243ca4e7301c47f41027a4b3`), `record-open.json` and `record-completed.json` only |
| `call-card-v1` | Voice and Media; Chat Views | `call-card-v1` (recording version) |
| `chat-list-account-wait-v1` | Chat Views | `chat-list-account-wait-v1` |
| `chat-list-asleep-v1-pretag` | Chat Views | `chat-list-asleep-v1` |
| `chat-list-awaits-record-v1` | Chat Views | An invented chat: a module’s notices before and after their records came, and when none came ([recording commit `4075c057`](https://github.com/cortexkit/occipital/commit/4075c057)) |
| `chat-list-changed-by-v1` | Chat Views | `chat-list-changed-by-v1` (recording version) |
| `chat-list-draft-6` | Chat Views | `chat-list-draft-7` |
| `chat-list-kept-ends-v2` | Chat Views | the same |
| `chat-list-model-change-v1` | Chat Views | Recorded from an invented chat: a changed model that waits, one that failed, no change, and only another effort. Tagged `chat-list-model-change-v1` |
| `chat-list-model-preview` | Chat Views | Recorded from an invented chat: a changed model that waits, one that failed, no change, and only another effort. Tagged `chat-list-model-change-v1` |
| `chat-list-played-draft-6` | Chat Views | `chat-list-draft-7` |
| `chat-list-played-draft-7` | Chat Views | `chat-list-played-draft-7`. The same chats, whose entry also names the last call of an open turn while none runs (`lastCall`). Without `claude-code`, which has none |
| `chat-list-queued-refusals-v1-pretag` | Chat Views | `chat-list-queued-refusals-v1` (before tagging) |
| `chat-list-stop-all-v1-pretag` | Chat Views | `chat-list-stop-all-v1` (before tagging) |
| `chat-list-retry-unsent-v2` | Chat Views | The chat offers a retry on opening and withdraws it on the next update. An older sender omits `retryUnsent`. |
| `chat-list-rollback-v1` | Chat Views | `chat-list-rollback-v1` (recording version) |
| `chat-list-stopped-call-v2` | Chat Views | `chat-list-stopped-call-v2` (recording version) |
| `chat-list-stopped-call-v3` | Chat Views | `chat-list-stopped-call-v3`. The same chats with `lastCall` |
| `chat-list-stopped-v2` | Chat Views | `chat-list-stopped-v2` (recording version) |
| `chat-list-switched-v2` | Chat Views | `chat-list-switched-v2` (recording version) |
| `chat-list-vault-wait-v1` | Chat Views | `chat-list-vault-wait-v1` |
| `chat-list-voice-call-v2` | Chat Views | `chat-list-voice-call-v2` |
| `chat-restore-waiters-v1.2` | Chat Views | Recording v1.2: full and simple pages after restoring and undoing a restore for chats with held or queued messages |
| `host-refusal-hint-v1.1-pretag` | Connected Devices | `host-refusal-hint-v1.1` (before tagging) |
| `phone-chat-take-back-v2` | Chat Views | `phone-chat-take-back-v2` (recording version) |
| `phone-reader-aft-read-side-v1` | Chat Views | `phone-reader-aft-read-side-v1` |
| `phone-reader-aft-read-side-v2` | Chat Views | `phone-reader-aft-read-side-v2` (recording version) |
| `phone-reader-antigravity-v2` | Chat Views | `phone-reader-antigravity-v2` |
| `phone-reader-antigravity-v3` | Chat Views | `phone-reader-antigravity-v3` |
| `phone-reader-basal-tool-views-v2` | Chat Views | `phone-reader-basal-tool-views-v2` |
| `phone-reader-basal-tool-views-v4` | Chat Views | `phone-reader-basal-tool-views-v4` |
| `phone-reader-broca-renumber-v1` | Chat Views | `phone-reader-broca-renumber-v1` |
| `phone-reader-chat-arrival-v2` | Chat Views | `phone-reader-chat-arrival-v2` |
| `phone-reader-claude-code-v1` | Chat Views | `phone-reader-claude-code-v1` (recording version) |
| `phone-reader-closing-word-v2` | Chat Views | `phone-reader-closing-word-v2` |
| `phone-reader-closing-word-v3` | Chat Views | `phone-reader-closing-word-v3` |
| `phone-reader-closing-word-v4` | Chat Views | `phone-reader-closing-word-v4` (recording version) |
| `phone-reader-exact-reads-v1` | Chat Views | `phone-reader-exact-reads-v1.1` |
| `phone-reader-head-rich-v3` | Chat Views | `phone-reader-head-rich-v3` |
| `phone-reader-head-rich-v4` | Chat Views | `phone-reader-head-rich-v4` |
| `phone-reader-held-copy-v4` | Chat Views | `phone-reader-held-copy-v4` |
| `phone-reader-held-copy-v5` | Chat Views | `phone-reader-held-copy-v5` (recording version) |
| `phone-reader-history-intake-v1` | Chat Views | `phone-reader-history-intake-v1` |
| `phone-reader-host-frames-v3` | Chat Views | `phone-reader-host-frames-v3` |
| `phone-reader-host-frames-v4` | Chat Views | `phone-reader-host-frames-v4` (recording version) |
| `phone-reader-live-ids-v3` | Chat Views | `phone-reader-live-ids-v3` |
| `phone-reader-mc-tool-views-v1` | Chat Views | `phone-reader-mc-tool-views-v1` |
| `phone-reader-media-video-v3` | Chat Views | `phone-reader-media-video-v3` |
| `phone-reader-ordered-v9` | Chat Views | `phone-reader-ordered-v9` (recording version) |
| `phone-reader-persistent-reasoning-v1` | Chat Views | `phone-reader-persistent-reasoning-v1` |
| `phone-reader-provider-views-v1` | Chat Views | `phone-reader-provider-views-v1` |
| `phone-reader-quick-session-v1` | Chat Views | `phone-reader-quick-session-v1` |
| `phone-reader-quick-session-v2` | Chat Views | `phone-reader-quick-session-v2` |
| `phone-reader-quick-session-v3` | Chat Views | `phone-reader-quick-session-v3` |
| `phone-reader-recovery-v3` | Chat Views | `phone-reader-recovery-v3` |
| `phone-reader-reply-method-v4` | Chat Views | `phone-reader-reply-method-v4` |
| `phone-reader-reply-method-v5` | Chat Views | `phone-reader-reply-method-v5` (recording version) |
| `phone-reader-running-v1` | Chat Views | `phone-reader-running-v1` |
| `phone-reader-running-v2` | Chat Views | `phone-reader-running-v2` |
| `phone-reader-running-v3` | Chat Views | `phone-reader-running-v3` |
| `phone-reader-running-v4` | Chat Views | `phone-reader-running-v4` (recording version) |
| `phone-reader-say-diff-v2` | Chat Views | `phone-reader-say-diff-v2` |
| `phone-reader-say-diff-v3` | Chat Views | `phone-reader-say-diff-v3` |
| `phone-reader-say-v1` | Chat Views | `phone-reader-say-v1` |
| `phone-reader-say-v3` | Chat Views | `phone-reader-say-v3` |
| `phone-reader-say-video-v1` | Chat Views | `phone-reader-say-video-v1` |
| `phone-reader-search-views-v3` | Chat Views | `phone-reader-search-views-v3` (recording version) |
| `phone-reader-send-awaits-v2` | Chat Views | `phone-reader-send-awaits-v2` |
| `phone-reader-send-held-v1` | Chat Views | `phone-reader-send-held-v1` |
| `phone-reader-send-host-refused-v1` | Chat Views | `phone-reader-send-host-refused-v1` |
| `phone-reader-send-not-delivered-v1` | Chat Views | `phone-reader-send-not-delivered-v1` |
| `phone-reader-send-unknown-v1` | Chat Views | `phone-reader-send-unknown-v1` |
| `phone-reader-simple-hand-off-v6` | Chat Views | `phone-reader-simple-hand-off-v6` |
| `phone-reader-simple-hand-off-v7` | Chat Views | `phone-reader-simple-hand-off-v7` |
| `phone-reader-simple-hand-off-v8` | Chat Views | `phone-reader-simple-hand-off-v8` (recording version) |
| `phone-reader-simple-v5` | Chat Views | `phone-reader-simple-v5` |
| `phone-reader-simple-v7` | Chat Views | `phone-reader-simple-v7` |
| `phone-reader-simple-v8` | Chat Views | `phone-reader-simple-v8` (recording version) |
| `phone-reader-stop-v1` | Chat Views | `phone-reader-stop-v1` (recording version) |
| `phone-reader-tool-display-v12` | Chat Views | `phone-reader-tool-display-v12` |
| `phone-reader-tool-live-v1` | Chat Views | `phone-reader-tool-live-v1` |
| `phone-reader-tool-picture-v1` | Chat Views | `phone-reader-tool-picture-v1` |
| `phone-reader-tool-result-cut-hosts-v1` | Chat Views | `phone-reader-tool-result-cut-hosts-v1` |
| `phone-reader-tool-result-cut-hosts-v2` | Chat Views | `phone-reader-tool-result-cut-hosts-v2` |
| `phone-reader-tool-result-cut-v1` | Chat Views | `phone-reader-tool-result-cut-v1` |
| `phone-reader-tool-result-cut-v2` | Chat Views | `phone-reader-tool-result-cut-v2` |
| `phone-reader-tool-tail-v7` | Chat Views | `phone-reader-tool-tail-v7` |
| `phone-reader-tool-versions-v6` | Chat Views | `phone-reader-tool-versions-v6` |
| `phone-reader-view-read-v2` | Chat Views | `phone-reader-view-read-v2` |
| `phone-reader-view-summary-v1` | Chat Views | `phone-reader-view-summary-v1` |
