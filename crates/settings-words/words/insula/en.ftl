# The settings of Usage Limits: how much of a subscription is used, and its saved resets.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for the saved resets of the person’s Claude accounts. A saved reset sets a used-up limit back once.
claude = Claude

# No longer used. Choose when to use saved resets instead. Not in the pages of settings; only a card shows it.
claude--auto_use_resets = Automatically use saved resets

# When a saved reset may be used without the person. A saved reset sets a used-up limit back once.
claude--saved_resets = Use saved resets

# A choice of “Use saved resets”.
claude--saved_resets---choice-by_hand = Only by hand

# A choice of “Use saved resets”.
claude--saved_resets---choice-before_expiry = Before it expires

# A choice of “Use saved resets”.
claude--saved_resets---choice-when_work_stops = When work would stop, and before it expires

# Heading for the saved resets of the person’s ChatGPT accounts. A saved reset sets a used-up limit back once.
codex = ChatGPT

# No longer used. Choose when to use saved resets instead. Not in the pages of settings; only a card shows it.
codex--auto_use_resets = Automatically use saved resets

# An old setting without effect: use a saved reset for an account that has reached its limit. Not in the pages of settings; only a card shows it.
codex--redeem_on_account_wall_min_reset_secs = Use a reset on a limited account

# When a saved reset may be used without the person. A saved reset sets a used-up limit back once.
codex--saved_resets = Use saved resets

# A choice of “Use saved resets”.
codex--saved_resets---choice-by_hand = Only by hand

# A choice of “Use saved resets”.
codex--saved_resets---choice-before_expiry = Before it expires

# A choice of “Use saved resets”.
codex--saved_resets---choice-when_work_stops = When work would stop, and before it expires

# Heading for the usage of a LiteLLM proxy that the person runs. It’s the name of a program.
litellm = LiteLLM

# The web address of your LiteLLM proxy. Without it, LiteLLM usage isn’t shown.
litellm--base_url = Proxy URL

# Heading for the usage at Meta Muse. It’s a name.
muse = Meta Muse

# Only needed if more than one of your Meta teams fits your Muse plan.
muse--team_id = Team ID

# Heading for the times at which saved resets are used. Not in the pages of settings; only a card shows it.
saved_resets = Saved resets

# The account is at its limit, and a saved reset would expire within this time: then it’s used at once.
saved_resets--at_limit_before_expiry_secs = A reset that ends soon, at the limit

# A saved reset that would expire within this time is used even if only a part of the limit is used up.
saved_resets--before_expiry_secs = Last chance before a reset ends

# If the limit comes back by itself sooner than this, no saved reset is spent on it.
saved_resets--min_wait_secs = Shortest wait worth a reset
