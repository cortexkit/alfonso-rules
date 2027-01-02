# Chat Bots page samples

`operations.json` records page requests with `method` and `params`, and what Chat Bots returns, including
the SDK's error envelope and the watch stream's frames. The test drives the caller
bind and request paths with synthetic identities, confirmed or declined prompts,
local capture servers and a private temporary store. Some list rows are seeded
at particular setup checkpoints rather than making connections to the services.

Bot IDs, timestamps and link codes are replaced with fixed examples after recording;
the test checks their real formats before substitution. No credentials in this
directory contain a token, and no chat user's raw platform ID is recorded.

To regenerate from the repository root on the build server:

```sh
CK_EMIT_BOT_LINK_SAMPLES=1 cargo test --locked -p ck-wernicke --bin ck-wernicke bot_links_recorded_samples_match_the_real_management_handler
(cd crates/ck-wernicke/fixtures/bot-links-v1 && LC_ALL=C shasum -a 256 README.md operations.json > SHA256SUMS)
```
