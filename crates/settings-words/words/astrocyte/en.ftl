# The settings of the Spending Tracker: what the person’s Fonsos spend, and the limits for it. Fonsos are the person’s long-lived AI partners.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Choose which local AI apps contribute to your spending history.
harness_ingest = Local app usage

# Read usage from local AI apps to show spending from those apps in your spending history. Calls that CortexKit makes are always read, because spending limits need them.
harness_ingest--enabled = Read local app usage

# Stop reading selected sources. Usage already recorded stays in your spending history. Calls of a skipped source no longer count toward spending limits.
harness_ingest--exclude = Skip usage sources

# Limit paid usage per day or month.
spend_limits = Spend limits

# Heading for the limits of single Fonsos. They count in place of the default ones.
spend_limits--alfonso = Fonso overrides

# Heading for the limits of one Fonso: one for a day and one for a month.
spend_limits--alfonso--any = Limits by period

# The most that one Fonso may spend in a day, in US dollars.
spend_limits--alfonso--any--day_usd = Daily limit

# The most that one Fonso may spend in a month, in US dollars.
spend_limits--alfonso--any--month_usd = Monthly limit

# Heading for the limits that every Fonso has if it has none of its own.
spend_limits--alfonso_default = Default Fonso limits

# Maximum paid usage in a day, in US dollars.
spend_limits--alfonso_default--day_usd = Daily limit

# Maximum paid usage in a month, in US dollars.
spend_limits--alfonso_default--month_usd = Monthly limit

# What happens when paid usage would go over a limit: it’s refused, or the person is asked first. It stands above the choice, so it’s the beginning of a sentence.
spend_limits--at_limit = At a spend limit

# Beside the safety levels balanced, careful and open: what the level means for “At a spend limit”.
spend_limits--at_limit---safety-balanced = Refuse spending above the limit.

# Beside the safety level locked: what the level means for “At a spend limit”.
spend_limits--at_limit---safety-locked = Ask for approval before spending above the limit.

# Ask for approval or set an allowance for media a Fonso requests.
spend_limits--media = Fonso media rules

# Heading for the limits that count for all paid usage together.
spend_limits--overall = Overall limits

# Maximum paid usage in a day, in US dollars.
spend_limits--overall--day_usd = Daily limit

# Maximum paid usage in a month, in US dollars.
spend_limits--overall--month_usd = Monthly limit

# Heading for the limits of single projects.
spend_limits--project = Project limits

# Heading for the limits of one project: one for a day and one for a month.
spend_limits--project--any = Limits by period

# The most that one project may spend in a day, in US dollars.
spend_limits--project--any--day_usd = Daily limit

# The most that one project may spend in a month, in US dollars.
spend_limits--project--any--month_usd = Monthly limit

# Heading for the limits of single sign-ins at a provider, such as one Claude account.
spend_limits--sign_in = Sign-in limits

# Heading for the limits of one sign-in: one for a day and one for a month.
spend_limits--sign_in--any = Limits by period

# The most that one sign-in may spend in a day, in US dollars.
spend_limits--sign_in--any--day_usd = Daily limit

# The most that one sign-in may spend in a month, in US dollars.
spend_limits--sign_in--any--month_usd = Monthly limit

# Use this IANA time zone for daily and monthly resets. Leave it unset to use this computer’s time zone.
spend_limits--time_zone = Spend limit time zone

# What happens to paid usage while this computer can’t learn from the person’s other computers how much they have spent. It stands above the choice, so it’s the beginning of a sentence.
spend_limits--when_unreachable = When this computer can’t reach the others
