# Samples of causes

`browser-permission-hold` is a Browser and Computer Use refusal while this computer checks for changes to shared permissions. The reply does not say whether revocation started.

Unchanged copies from [`cortexkit/commons`](https://github.com/cortexkit/commons), commit `fec0e6d4f21069a14607eedc568fef8272faa6bb`,
folder `test-vectors/causes-v1`. A README there says what each file is about, and it has checksums of its
own. All names and ids in them are invented.

`quota-wire-v7`: what Usage Limits (`insula`) answers with causes, recorded by its own tests with invented accounts. The list of its causes
that lies beside them there is `words/insula/causes.json` here.

`shared-permissions-use-v1-pretag`: what Connected Devices (`callosum`) answers when the person confirms that a computer moved to another account, recorded by
its own tests with invented devices (`shared-permissions-use-v1`, before tagging). The answers have no causes.

`route-account-causes-v1`: what AI Model Routing (`striatum`) answers when no account can be used, recorded by its own tests with invented
accounts. Each pair has the answer as it was without causes (`before`) and with them (`after`). They show what that part itself answers,
and not what a chat program makes of it.

`restore-key-earlier-v1`: what the vault (`claustrum`) answers in a restore when its sign-ins and keys open only with an earlier recovery key, recorded
by its own tests with invented keys. They are unchanged copies from the vault's own repository, as of its commit
`69967f02be0be6db5e3c0057d73a9864a5701f7a`.
