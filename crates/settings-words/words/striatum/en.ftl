# The settings of AI Model Routing: it chooses the model and the account for each request. Most of it is for experts.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# These rules apply unless you set different ones for a provider.
accounts = Default account settings

# How much of single limits of a subscription always stays free. Such a limit is, for example, the one for a week.
accounts--floors = Reserve per limit

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--floors---older = Minimum quotas by pool

# A reserve can be meant for one model only. Without it, the reserve counts for every model that uses the limit.
accounts--floors--item--model = Model that this reserve is for

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--floors--item--model---older = Model covered by this minimum

# Which limit of the subscription the reserve is for, by its name.
accounts--floors--item--pool = Name of the limit

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--floors--item--pool---older = Quota pool

# The share of the limit that has to stay free.
accounts--floors--item--remaining_percent = Reserve to keep (%)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--floors--item--remaining_percent---older = Minimum remaining quota (%)

# Which limit of the subscription the reserve is for, by the time after which it begins anew: 300 for the one of five hours. It isn’t a time limit.
accounts--floors--item--window_minutes = Limit resets after (minutes)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--floors--item--window_minutes---older = Quota window (minutes)

# A request waits for an account only if the account’s limit begins anew within this time.
accounts--hold_when_reset_within = Longest time to wait for a limit’s reset

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--hold_when_reset_within---older = Longest time to wait for a quota reset

# Set the longest time a request may wait for an account.
accounts--max_hold = Maximum wait for an account

# Fixed order uses this list for new chats and when a chat must change accounts.
accounts--order = Preferred account order

# For the ordered strategy, whether your preferred account order is tried from the first account or from the last.
accounts--ordered = Main or fallback accounts first

# A choice of “Main or fallback accounts first”. Try accounts in the preferred order.
accounts--ordered---choice-main-first = Main accounts first

# A choice of “Main or fallback accounts first”. Try accounts in reverse preferred order.
accounts--ordered---choice-fallback-first = Fallback accounts first

# Allow requests to draw on the account’s paid credits. When off, a chat that already uses them leaves the account at its next run, or waits for the plan’s reset.
accounts--paid_credits = Allow paid credits

# Accounts that still have at least this share of their limits left are taken first.
accounts--soft_quota_remaining_percent = Prefer accounts with at least this left (%)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--soft_quota_remaining_percent---older = Preferred remaining quota (%)

# How routing chooses which of your accounts serves each chat.
accounts--strategy = Account selection

# A choice of “Account selection”. Each chat stays on its account, and a new one starts on the account with the most room.
accounts--strategy---choice-sticky = Keep chats on their account

# These words stood here before AI Model Routing 0.1.9. Remove them when nobody has an older version any more.
accounts--strategy---choice-sticky---older = Keep conversations on their account

# A choice of “Account selection”. Each chat stays on its account, and a new one starts on the account that does the least at the moment.
accounts--strategy---choice-hybrid = Keep chats, spread new ones

# These words stood here before AI Model Routing 0.1.9. Remove them when nobody has an older version any more.
accounts--strategy---choice-hybrid---older = Keep conversations, spread new ones

# A choice of “Account selection”. Put each run on the account with the fewest runs in progress, without keeping conversations together.
accounts--strategy---choice-round_robin = Spread every run

# A choice of “Account selection”. Use the first available account in the list for new chats and keep each chat on its account until it must move.
accounts--strategy---choice-ordered = Fixed order

# This setting has no effect any more: an account whose limit has no known reset time is tried again after 15 minutes. You can remove it.
accounts--unknown_reset_retry = Retry delay when reset time is unknown (no longer used)

# The share of each weekly limit that new chats leave free. Chats that run already may use it.
accounts--weekly_reserve_percent = Weekly reserve, not for new chats (%)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
accounts--weekly_reserve_percent---older = Weekly quota kept from new conversations (%)

# Settings for refreshing the model catalog.
catalog = Model catalog refresh

# Set how often to refresh the model catalog.
catalog--poll_ms = Refresh interval (milliseconds)

# Limits on the number of requests running at once.
concurrency = Concurrent request limits

# How many requests may run at once with one account at a provider.
concurrency--accounts = Limits by account

# How many requests may run at once here.
concurrency--accounts--any--limit = Maximum simultaneous requests

# Whether the requests of an account are counted together, or for each of its models separately.
concurrency--accounts--any--scope = How to group requests for the limit

# Choose whether requests over these limits are blocked or only counted.
concurrency--enforcement_enabled = Enforce request limits

# How many requests may run at once with one model of a provider.
concurrency--models = Limits by model

# How many requests to this model may run at once.
concurrency--models--any--limit = Maximum simultaneous requests

# How many requests may run at once with one kind of subscription at a provider.
concurrency--plans = Limits by plan

# How many requests may run at once here.
concurrency--plans--any--limit = Maximum simultaneous requests

# Whether the requests of an account are counted together, or for each of its models separately.
concurrency--plans--any--scope = How to group requests for the limit

# How many requests may run at once with one provider.
concurrency--providers = Limits by provider

# How many requests may run at once here.
concurrency--providers--any--limit = Maximum simultaneous requests

# Whether the requests of an account are counted together, or for each of its models separately.
concurrency--providers--any--scope = How to group requests for the limit

# Avoid a route temporarily after this many failed sends in a row.
consecutive_terminal_failure_threshold = Failures before a route is avoided

# Whose request goes first when many wait. A task here is a kind of work that asks for a model, such as writing a summary.
consumer_priorities = Which tasks go first

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
consumer_priorities---older = Consumer priorities

# Heading for the preferences of single tasks. A task here is a kind of work that asks for a model, such as writing a summary.
consumers = Tasks

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
consumers---older = Consumers

# What happens when no model is good enough: the request is refused, or the best one there is does it.
consumers--any--below_bar = When no model meets the quality target

# A model for this task must be able to take in at least so many tokens.
consumers--any--context_tokens = Minimum context (tokens)

# A model has points from 0 to 100 for how well it works together with people and judges what they need. A model for this task needs at least so many.
consumers--any--eq = Minimum judgment level

# A model has points from 0 to 100 for how well it reasons. A model for this task needs at least so many.
consumers--any--iq = Minimum reasoning level

# The models that are tried for this task, from top to bottom.
consumers--any--ladder = Model preference order

# A model for this task must be able to write at least so many tokens in one go.
consumers--any--max_output_tokens = Minimum output capacity (tokens)

# Whether the best model is found for each request, or a list is gone through from the top.
consumers--any--mode = Model selection method

# Which part of CortexKit this task belongs to.
consumers--any--owner = Responsible module

# Only accounts that are paid for each token do this task, never a subscription.
consumers--any--pay_per_token = Only use pay-per-token routes

# This task always uses this model. While the model isn’t available, the request is refused.
consumers--any--pin = Fixed model

# Which model the task always uses, as provider/model.
consumers--any--pin--model = Model to use

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
consumers--any--pin--model---older = Pinned model

# Some models come in several variants, for example one that thinks for longer. This one is used.
consumers--any--pin--variant = Model variant

# Which model this task uses in single projects.
consumers--any--projects = Model preferences by project

# In this project the task always uses this model. While the model isn’t available, the request is refused.
consumers--any--projects--any--pin = Fixed model

# A runner is a part of CortexKit that runs models. This one is taken first for the task.
consumers--any--runner = Preferred runner

# A runner is a part of CortexKit that runs models. Only these are used for the task, in this order.
consumers--any--runners = Runners for this task

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
consumers--any--runners---older = Runner list override

# How fast the provider is asked to work. Some providers offer a faster service for more money.
consumers--any--service_tier = Service speed

# How fast a provider is asked to work for this task, for single providers or models.
consumers--any--service_tiers = Service speeds by provider or model

# What the tools of a runner must be able to do for this task.
consumers--any--tool_capabilities = Required tool capabilities

# A workload is a group of tasks that belong together. This is its name.
consumers--any--workload = Name of the task group

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
consumers--any--workload---older = Workload name

# Limit delegated work to these providers for this project; an empty list blocks all providers.
delegated_providers = Providers for delegated work

# Set how quickly the reasoning quality target rises as a request asks for more.
demand_exponent = How quickly the reasoning target rises

# The names of the agents that a person chats with and that may use what is kept free of the weekly limit.
head_agents = Agents that may use the weekly reserve

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
head_agents---older = Agents allowed to use reserved quota

# Set the minimum fit score, from 0 to 1, for a fallback model when none meets the quality target.
min_best_effort_adequacy = Minimum fit for a fallback model

# Limit tokens by provider, model, task or Fonso. Workspace and project limits take priority over your general limits, even when higher. No limit can exceed the Model Catalog maximum.
model_limits = Model token limits

# Token limits that count only for the work of a single Fonso. They go before the others.
model_limits--alfonsos = Fonso overrides

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos---older = Alfonso overrides

# Heading for the token limits of one Fonso.
model_limits--alfonsos--any = Fonso limits

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any---older = Alfonso limits

# Heading for the token limits of one Fonso for one provider or one model.
model_limits--alfonsos--any--any = Provider or model limit

# A limit: the most tokens that a model may take in at once.
model_limits--alfonsos--any--any--context_tokens = Most context (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--context_tokens---older = Context tokens

# A limit: the most tokens that a model may write in one go.
model_limits--alfonsos--any--any--output_tokens = Longest answer (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--output_tokens---older = Output tokens

# Heading for the token limits of single tasks. A task here is a kind of work that asks for a model, such as writing a summary.
model_limits--alfonsos--any--any--workloads = Limits per task

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--workloads---older = Workload overrides

# Heading for the token limits of one task.
model_limits--alfonsos--any--any--workloads--any = Limit for this task

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--workloads--any---older = Workload limit

# A limit for one task: the most tokens that a model may take in at once.
model_limits--alfonsos--any--any--workloads--any--context_tokens = Most context (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--workloads--any--context_tokens---older = Context tokens

# A limit for one task: the most tokens that a model may write in one go.
model_limits--alfonsos--any--any--workloads--any--output_tokens = Longest answer (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--alfonsos--any--any--workloads--any--output_tokens---older = Output tokens

# Heading for the token limits for one provider or one model.
model_limits--any = Provider or model limit

# A limit: the most tokens that a model may take in at once.
model_limits--any--context_tokens = Most context (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--context_tokens---older = Context tokens

# A limit: the most tokens that a model may write in one go.
model_limits--any--output_tokens = Longest answer (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--output_tokens---older = Output tokens

# Heading for the token limits of single tasks. A task here is a kind of work that asks for a model, such as writing a summary.
model_limits--any--workloads = Limits per task

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--workloads---older = Workload overrides

# Heading for the token limits of one task.
model_limits--any--workloads--any = Limit for this task

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--workloads--any---older = Workload limit

# A limit for one task: the most tokens that a model may take in at once.
model_limits--any--workloads--any--context_tokens = Most context (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--workloads--any--context_tokens---older = Context tokens

# A limit for one task: the most tokens that a model may write in one go.
model_limits--any--workloads--any--output_tokens = Longest answer (tokens)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
model_limits--any--workloads--any--output_tokens---older = Output tokens

# Override catalog values or routing rules by provider/model or provider/model/variant.
models = Model overrides

# The model is normally used only when somebody names it. These tasks may choose it by themselves. “It” is the model.
models--any--automatic_for = Tasks that may choose it automatically

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
models--any--automatic_for---older = Consumers that may choose automatically

# What a million tokens cost that the model writes, in US dollars. This number counts in place of the one in the Model Catalog.
models--any--cost_per_mtok_out = Price per million output tokens (USD)

# The person’s own points for how well the model reasons. They count in place of those in the Model Catalog.
models--any--elo = Reasoning score override

# The person’s own points for how well the model judges what people need. They count in place of those in the Model Catalog.
models--any--eq = Judgment score override

# These tasks can’t use the model.
models--any--not_for = Blocked tasks

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
models--any--not_for---older = Blocked consumers

# Only these tasks can use the model.
models--any--only_for = Allowed tasks

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
models--any--only_for---older = Allowed consumers

# How fast the model writes. This number counts in place of the measured one.
models--any--output_tokens_per_second = Generation speed (tokens per second)

# The model is used only when somebody has named a model, and never chosen automatically.
models--any--pin_only = Require an explicitly named model

# Only for these tasks nothing is chosen automatically: they have to say which model they want.
models--any--pin_only_for = Tasks that must name a model

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
models--any--pin_only_for---older = Consumers that must name a model

# How fast the provider is asked to work. Some providers offer a faster service for more money.
models--any--service_tier = Service speed

# The speed of the model is multiplied with this number when models are compared. Above 1 it counts as faster than it is.
models--any--speed_multiplier = Speed comparison multiplier

# Whether using it costs nothing more, because a subscription with a fixed price pays for it.
models--any--subscription = Treat as a flat-rate subscription

# A number by which the cost of a subscription was divided once. It has no effect here any more; the one of the provider counts.
models--any--subscription_multiplier = Subscription cost divisor (ignored)

# Whether the model can look at pictures.
models--any--vision = Image support

# Makes a model that is much stronger than needed count as more expensive, so that it’s chosen less often. The “weight” is only a number, and nobody pays it.
overqualification = Extra weight against stronger models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
overqualification---older = Penalty for using stronger models

# The extra weight that counts as soon as a model is stronger than needed.
overqualification--base = Starting weight

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
overqualification--base---older = Starting penalty

# A model has points for how well it reasons. With so many points more than needed, the extra weight is twice as large.
overqualification--doubling = Extra reasoning score that doubles the weight

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
overqualification--doubling---older = Extra reasoning score to double the penalty

# Whether the extra weight is added to the estimated cost or multiplied with it.
overqualification--mode = How the weight counts

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
overqualification--mode---older = Penalty method

# A model has points for how well it reasons. It can have so many points more than needed before any extra weight counts.
overqualification--threshold = Extra reasoning score without extra weight

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
overqualification--threshold---older = Extra reasoning score allowed without penalty

# Use a pay-per-use key only when no plan can do the job, or whenever the key costs less. With plans first, Routing waits for a busy plan and tries a larger model on a plan before using a paid key.
paid_keys = When to use pay-per-use keys

# Heading for how several models are chosen that work on one question together. Such a group is a “panel”.
panels = Model selection for panels

# Customize model selection for audit panels.
panels--audit = Audit panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--audit--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--audit--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--audit--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--audit--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--audit--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--audit--top_k = Number of leading models

# Customize model selection for design review panels.
panels--design_review = Design review panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--design_review--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--design_review--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--design_review--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--design_review--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--design_review--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--design_review--top_k = Number of leading models

# Customize model selection for diagnosis panels.
panels--diagnose = Diagnosis panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--diagnose--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--diagnose--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--diagnose--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--diagnose--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--diagnose--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--diagnose--top_k = Number of leading models

# Customize model selection for evaluation panels.
panels--evaluate = Evaluation panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--evaluate--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--evaluate--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--evaluate--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--evaluate--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--evaluate--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--evaluate--top_k = Number of leading models

# Customize model selection for explanation panels.
panels--explain = Explanation panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--explain--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--explain--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--explain--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--explain--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--explain--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--explain--top_k = Number of leading models

# Customize model selection for lab panels.
panels--lab = Lab panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--lab--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--lab--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--lab--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--lab--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--lab--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--lab--top_k = Number of leading models

# Customize model selection for specification panels.
panels--spec = Specification panel

# Rank the leading models by reasoning quality, collaboration quality, or cost.
panels--spec--by = Ranking for leading models

# Number of additional models to select, from 0 to 8 minus the leading count.
panels--spec--extra = Number of additional models

# Choose how additional models are selected when the additional count is above zero.
panels--spec--extra_by = Selection of additional models

# A panel is a group of models that answer the same question. Each model in it needs at least this many points for its quality.
panels--spec--floor = Lowest quality score of a panel’s models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
panels--spec--floor---older = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--spec--top_k = Number of leading models

# Models to use for Magic Context summaries and nightly work, by app profile on this computer.
personal_models = Personal model orders

# These programs may say that a model was chosen by name. Such a job may then use what is kept free of the weekly limit for the person’s chats.
pin_origin_callers = Programs that may say a model was chosen by name

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
pin_origin_callers---older = Callers allowed to mark user choices

# Routing and account settings by provider ID.
providers = Providers

# Heading for rules about the accounts at this provider. They count in place of “Default account settings”.
providers--any--accounts = Account settings override

# When no subscription is free, an account may do the work that is paid for each token.
providers--any--accounts--metered_fallback = Allow pay-per-token fallback

# The provider is normally used only when somebody names it. These tasks may choose it by themselves. “It” is the provider.
providers--any--automatic_for = Tasks that may choose it automatically

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--automatic_for---older = Consumers that may choose automatically

# A saved reset sets the limit of a subscription back. The setting says when such resets count as room that is still left.
providers--any--banked_resets = When to count saved resets

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--banked_resets---older = When to count saved quota resets

# The share of the weekly limit that background work leaves free for the person’s chats.
providers--any--keep_free_percent = Weekly reserve for your chats (%)

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--keep_free_percent---older = Weekly quota kept free for agents (%)

# The only models that are used from this provider.
providers--any--models = Allowed models

# These tasks can’t use the provider.
providers--any--not_for = Blocked tasks

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--not_for---older = Blocked consumers

# Only these tasks can use the provider.
providers--any--only_for = Allowed tasks

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--only_for---older = Allowed consumers

# The provider is used only when somebody has named a model, and never chosen automatically.
providers--any--pin_only = Require an explicitly named model

# Only for these tasks nothing is chosen automatically: they have to say which model they want.
providers--any--pin_only_for = Tasks that must name a model

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
providers--any--pin_only_for---older = Consumers that must name a model

# Whether this provider may keep a prompt for a while and use it again, which is faster and costs less.
providers--any--prompt_cache = Allow prompt caching

# How fast the provider is asked to work. Some providers offer a faster service for more money.
providers--any--service_tier = Service speed

# Whether using it costs nothing more, because a subscription with a fixed price pays for it.
providers--any--subscription = Treat as a flat-rate subscription

# The estimated cost of a subscription is divided by this number.
providers--any--subscription_multiplier = Subscription cost divisor

# Which tasks may spend the credit that the person has bought at a provider. An empty list means none.
purchased_credit_for = Tasks allowed to spend bought API credit

# Set the quality score that counts as difficulty 100, or leave it unset to follow the strongest model a request may use.
quality_at_100 = Quality score for difficulty 100

# Some subscriptions have one more limit that counts only for some of their models. This is the list of such limits.
quota_model_pools = Limits for certain models

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
quota_model_pools---older = Additional model quota pools

# The limit counts for all models whose name begins with these letters.
quota_model_pools--item--model_prefix = Beginning of the model name

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
quota_model_pools--item--model_prefix---older = Model name prefix

# What the limit is called that counts only for some models.
quota_model_pools--item--pool = Name of the extra limit

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
quota_model_pools--item--pool---older = Additional quota pool

# How long to keep routing and account history, and how much scoring detail to keep.
retention = Routing history retention

# Set how many days to keep reports from model runners.
retention--account_observation_days = Runner reports (days)

# Set how many days to keep account selections after their last activity.
retention--account_selection_days = Account selections (days)

# Set how many days to keep routing decision summaries.
retention--model_route_decisions_days = Routing decision summaries (days)

# Set how many days to keep full scores and details of the limits for routing decisions.
retention--model_route_decisions_full_detail_days = Full routing decision details (days)

# Keep full scoring details for one decision in this many until its summary expires.
retention--model_route_decisions_full_detail_sample_one_in = Long-term detail sampling (one in N)

# Set how many days to keep usage records for individual requests.
retention--model_route_usage_days = Request usage records (days)

# Modules that can run models, in order of preference.
runners = Runners routing may use

# One of the apps in which an agent can run, such as Claude Code. Only that one is meant by this entry.
runners--item--harness = App

# The name before AI Model Routing 0.1.9. Remove it when nobody has an older version any more.
runners--item--harness---older = Harness

# Name of the module that runs the selected model.
runners--item--module = Runner module

# Choose the providers, models, or variants this runner may use, or omit this setting to allow every route it supports.
runners--item--routes = Allowed routes

# Tools this runner can provide, named by capability tags.
runners--item--tool_capabilities = Available tool capabilities

# Require an available account credential before choosing this runner.
runners--item--via_vault = Require an account credential

# A number for each provider by which the estimated cost of a subscription is divided.
subscription_multipliers = Subscription cost divisors
