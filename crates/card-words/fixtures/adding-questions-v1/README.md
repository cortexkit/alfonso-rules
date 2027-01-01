# Questions of Connected Devices when a computer is added to an account

Version 0.1.19 asks five new questions of “Verify it’s you”: for showing the code of a new computer, for adding that computer, for pairing with it on
the person's other computers, and for leaving the account. `en.ftl` has the five phrases, copied unchanged from the English that Connected Devices
keeps beside its list of reasons and questions (SHA-256 of the whole English file: `e18a45662b86ca7522ac4f020ec9c358297929daa67fa10c3fe57f2387010a12`).

`questions.json` has the English of `en.ftl` for every combination of the values with invented names, each with the `words` that belong to it. It's
written from `en.ftl` and not recorded from a running service. The key has the form in which the service writes it.

From version 0.1.22 on, leaving the account asks `leave_account_keeps_keys` in place of `leave_account_on_this_computer`, because saved keys stay on the
computer. Its phrase was added to `en.ftl` by hand from the text that the service’s maintainers gave, and the older one stays for the versions that ask it.
