# Saved key edits

Source: `cortexkit/claustrum`, `crates/credentials-module/tests/fixtures/secret-edit-v1`, pre-release recordings for `secret-edit/v1` (source checksum list SHA-256 `a9c5016d7b21ee08a38772b803baf88fff16ddb48a91bec01d1d27620b778042`). `SHA256SUMS` pins the copied files.

The phone recordings name the method, request and result. The phone value recording uses opaque placeholders for the app's encapsulation and ciphertext; `deposit-aad.json` pins the associated data independently. The wait and lag recordings show only the parts of the list entries that concern waiting and replacement, so tests supply the website and incarnation. `no-change.json` records the desktop request that a phone avoids sending. `flow-coverage.json` records the coverage visible on the list before and after a change.

`desktop-login-value.json` records the bytes before sealing: empty user name, the new password, and empty codes' address. A phone seals the same layout. The recording also shows the vault's refusal when all three fields are empty.
