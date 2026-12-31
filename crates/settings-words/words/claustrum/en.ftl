# The settings of the Credential Vault: it keeps keys, logins and passwords.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# When off, this computer no longer shares its logins at providers with the person’s other computers, and removes those it got from them.
login_sharing = Share logins with paired computers

# Whether a new key of a provider may at once pay for voice, pictures and videos, or asks first.
media_keys_for_new_keys = Voice and media keys

# Beside the safety levels balanced, careful and open: what the level means for “Voice and media keys”.
media_keys_for_new_keys---safety-balanced = New provider keys can pay for voice and media

# Beside the safety level locked: what the level means for “Voice and media keys”.
media_keys_for_new_keys---safety-locked = Each new provider key asks before it pays for voice and media

# Turn off to stop sending and receiving updates to saved keys and secrets without turning off login sharing.
secrets_sync = Sync saved keys and secrets between your computers

# Whether a change made in the terminal that gives something new access counts at once, or waits until the person verifies that it’s them. `ck auth` is a command and stays as it is.
terminal_widening = Approval for ck auth changes that widen access

# Beside the safety levels balanced and open: what the level means for “Approval for ck auth changes that widen access”.
terminal_widening---safety-balanced = Access changes from ck auth apply at once

# Beside the safety level careful: what the level means for “Approval for ck auth changes that widen access”.
terminal_widening---safety-careful = Access changes from ck auth wait until you verify it’s you

# Beside the safety level locked: what the level means for “Approval for ck auth changes that widen access”.
terminal_widening---safety-locked = Access changes from ck auth are refused; only the Alfonso app can make them
