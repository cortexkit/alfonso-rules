# Contributing

Open an issue before you begin with something larger: a rule that changes here changes three apps.

1. **Write a test that fails without your change.** For a card or an answer of a service, use a recorded one, or change one member of it.
2. Run `scripts/check.sh`. It needs only Rust; `rustup` takes the version that `rust-toolchain.toml` names.
3. Describe what a person sees differently afterwards. "Nothing" is a good answer.

**A change in `phone-signed` needs a second reader**, because it decides what a yes allows. It lands only when both agree that nothing can be allowed that the person hasn't read.

## Comments

They say why something is so, for somebody who has never seen this code. No numbers of tasks, no names of people.

## Recorded answers

Take them unchanged from the service's own repository, add the line that says where they're from to the `README.md` of the folder, and write `SHA256SUMS` anew. Never put in anything real: no name, address, key or chat.
