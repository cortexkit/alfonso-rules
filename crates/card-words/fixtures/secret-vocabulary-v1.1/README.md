# What a Fonso may do with a saved secret, v1.1

`secret-vocabulary.json` is the unchanged file that [`cortexkit/claustrum`](https://github.com/cortexkit/claustrum), the Credential Vault, publishes under the tag `secret-vocabulary-v1.1`. It lists what a permission for a saved secret can allow: using it, or signing in with it. A permission holds the `id`, the `label` and the `effect` of the action, so the label is part of what a person signs.

`tests/actions.rs` checks that each entry has a translation in every language, and that the English is the label.
