# Computer Devices

Shared computer-page facts and phone actions, with no text, network, key storage,
or local device removal. The caller supplies authenticated connection facts and
executes effects. The SDK owns the interactive approval key prompt and transport
effect IDs; the crate's tickets are only for correlating callbacks locally.

## Driving the page

- Allocate a fresh `PageId` for each opening and a fresh `SessionId` for each
  authenticated connection. The app supplies configured pairing fingerprints;
  the SDK authenticates the session fingerprints against its configured pin.
  Feed session changes before processing effects or callbacks for that session.
- Keep the machine for the same pairing and session after `close`. Use `reopen`
  with a fresh page ID to read the devices again. Discarding the machine on every
  visit would erase a previous requirement for a signature or an uncertain result.
- Feed read replies and watch notices as raw JSON, with the receipt sample from
  a steady clock and notices in stream order. Do not copy identities out of these
  bodies into the session facts. Use the same steady clock for confirmation,
  signing and dispatch, changing its epoch if it resets. Keep the latest accepted
  page read-only when its session stops being current.
- Return the exact `ActionKey` from the last displayed control. For checked
  unpairing, use the SDK's registered interactive key for the emitted statement,
  at most once and only while `may_sign` holds. Honor cancellation effects and
  deliver terminal callbacks even after closing the page.
- `Effect::Mutation` announces a queued call; it is not permission to send.
  If the queue refuses the call before dispatch, use `mutation_not_sent`.
  Immediately before issue, `dispatch` consumes the ticket and returns the
  authoritative method and params. Submit them once on that session with a new
  SDK transport effect ID, and return the terminal result with the queued call's ticket.
- An unknown result is not resolved by readback, and the same action is blocked
  on that session. Only SDK recovery can reconcile an unsettled change.

## Recordings

`fixtures/computer-page-v1-pretag/` preserves the Callosum service team's
pre-tag computer-page-v1 recording bundle, as supplied with the frozen
2026-12-29 Computer Devices contract. Its README identifies the producer and
regeneration commands. These are synthetic excerpts, not a replay of a live
account or golden app text. The copied checksum file pins the unchanged
producer files. The top-level fixtures checksum covers the vendored bundle.

The recorded leave case supplies evidence about pairing generations only;
this crate never issues `phone_leave` or owns its storage or recovery.
