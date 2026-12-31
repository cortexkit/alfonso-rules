# Questions of Connected Devices for a computer that was set up again

From version 0.1.17 on, a computer that was set up again can be paired once more, and the same yes ends the pairing with its old entry. `en.ftl` has the
three phrases for it, copied unchanged from the English that Connected Devices keeps beside its list of causes
(SHA-256 of that whole file: `e8e9303d56aff7308867ca507190657e6af3546cba90915794eff9496b995aae`).

`questions.json` has the English of `en.ftl` for every combination of the values with invented names, each with the `words` that the service sends beside
it. It's written from `en.ftl` and not recorded from a running service. The key and the digits have the form in which the service writes them. The
service doesn't ask with a `summary` of more than 200 characters: then it first leaves out how many other computers come along. Those
combinations are here as well, because with shorter names some of them are asked.
