# What a Fonso may do on GitHub, v1.7

`github-vocabulary.json` is the unchanged file that [`cortexkit/claustrum`](https://github.com/cortexkit/claustrum), the Credential Vault, publishes under the tag `github-vocabulary-v1.7`. It lists each action and each group of actions that a permission for a GitHub bot can have. A permission holds the `id`, the `label` and the `effect` of each one, so the label is part of what a person signs.

Every version so far keeps what the one before had, and no label has changed for its id. `tests/actions.rs` checks that each entry has a translation in every language, and that the English is the label. After a newer version replaces this file, that test names what is missing.
