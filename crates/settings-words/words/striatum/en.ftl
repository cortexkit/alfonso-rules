# The settings of AI Model Routing: it chooses the model and the account for each request. Most of it is for experts.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# These rules apply unless you set different ones for a provider.
accounts = Default account settings

# How much of each quota always has to be left over. A “pool” is one quota of a subscription, such as the weekly one.
accounts--floors = Minimum quotas by pool

# Model this floor applies to. Omit to apply it to every model using the pool.
accounts--floors--item--model = Model covered by this minimum

# Name of the quota pool. Provide a pool name, a window length, or both.
accounts--floors--item--pool = Quota pool

# Minimum quota that must remain in the pool, from 0 to 100 percent.
accounts--floors--item--remaining_percent = Minimum remaining quota (%)

# Length of the quota window in minutes. Provide a window length, a pool name, or both.
accounts--floors--item--window_minutes = Quota window (minutes)

# Wait for an account only when its quota will reset within this time.
accounts--hold_when_reset_within = Longest time to wait for a quota reset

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

# Allow calls to draw on the account’s paid credits. When off, a conversation that already uses them leaves the account at its next run, or waits for the plan’s reset.
accounts--paid_credits = Allow paid credits

# Prefer accounts with at least this percentage of quota remaining, from 0 to 100.
accounts--soft_quota_remaining_percent = Preferred remaining quota (%)

# How routing chooses which of your accounts serves each conversation.
accounts--strategy = Account selection

# A choice of “Account selection”. Keep each conversation on its account and start new conversations on the account with the most headroom.
accounts--strategy---choice-sticky = Keep conversations on their account

# A choice of “Account selection”. Keep each conversation on its account and start new ones on the account with the fewest runs in progress.
accounts--strategy---choice-hybrid = Keep conversations, spread new ones

# A choice of “Account selection”. Put each run on the account with the fewest runs in progress, without keeping conversations together.
accounts--strategy---choice-round_robin = Spread every run

# A choice of “Account selection”. Use the first available account in the list for new chats and keep each chat on its account until it must move.
accounts--strategy---choice-ordered = Fixed order

# This setting has no effect any more: an account whose quota reset time is unknown is tried again after 15 minutes. You can remove it.
accounts--unknown_reset_retry = Retry delay when reset time is unknown (no longer used)

# Share of each weekly quota that new conversations leave free.
accounts--weekly_reserve_percent = Weekly quota kept from new conversations (%)

# Settings for refreshing the model catalog.
catalog = Model catalog refresh

# Set how often to refresh the model catalog.
catalog--poll_ms = Refresh interval (milliseconds)

# Limits on the number of requests running at once.
concurrency = Concurrent request limits

# How many requests may run at once with one account at a provider.
concurrency--accounts = Limits by account

# Choose whether requests over these limits are blocked or only counted.
concurrency--enforcement_enabled = Enforce request limits

# How many requests may run at once with one model of a provider.
concurrency--models = Limits by model

# How many requests may run at once with one kind of subscription at a provider.
concurrency--plans = Limits by plan

# How many requests may run at once with one provider.
concurrency--providers = Limits by provider

# Avoid a route temporarily after this many failed sends in a row.
consecutive_terminal_failure_threshold = Failures before a route is avoided

# Whose request goes first when many wait. A “consumer” is a part or a task that asks for a model.
consumer_priorities = Consumer priorities

# Heading for settings of single “consumers”: the parts and tasks that ask for a model.
consumers = Consumers

# Limit delegated work to these providers for this project; an empty list blocks all providers.
delegated_providers = Providers for delegated work

# Set how quickly the reasoning quality target rises as a request asks for more.
demand_exponent = How quickly the reasoning target rises

# Names of operator-facing agents allowed to use reserved subscription quota, ignoring case. A list here replaces the built-in names; an empty list means no agent.
head_agents = Agents allowed to use reserved quota

# Set the minimum fit score, from 0 to 1, for a fallback model when none meets the quality target.
min_best_effort_adequacy = Minimum fit for a fallback model

# Limit tokens by provider, model, task or Fonso. Workspace and project limits take priority over your general limits, even when higher. No limit can exceed the Model Catalog maximum.
model_limits = Model token limits

# Limits for single Fonsos. The English still has their older name, “Alfonso”.
model_limits--alfonsos = Alfonso overrides

# Override catalog values or routing rules by provider/model or provider/model/variant.
models = Model overrides

# Makes a model that is much stronger than needed count as more expensive, so that it’s chosen less often. The “penalty” is only a number.
overqualification = Penalty for using stronger models

# Set the starting penalty for reasoning quality above the request’s target.
overqualification--base = Starting penalty

# Set how much extra reasoning quality doubles the penalty.
overqualification--doubling = Extra reasoning score to double the penalty

# Add a penalty or multiply the estimated cost. If you leave this unset, Routing multiplies the cost unless you set a starting penalty or either extra reasoning score. Then it adds a penalty.
overqualification--mode = Penalty method

# Allow this much reasoning quality above the target before adding a penalty.
overqualification--threshold = Extra reasoning score allowed without penalty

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--audit--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--design_review--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--diagnose--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--evaluate--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--explain--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--lab--floor = Minimum panel quality score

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

# Set the minimum quality score for a panel seat, or omit it to use the request’s quality rules.
panels--spec--floor = Minimum panel quality score

# Number of leading models to select, from 1 to 8.
panels--spec--top_k = Number of leading models

# Models to use for Magic Context summaries and nightly work, by app profile on this computer.
personal_models = Personal model orders

# Allow these callers to mark a model as explicitly chosen. The job can then use the weekly quota kept free for agents, whether a person or an agent chose the model.
pin_origin_callers = Callers allowed to mark user choices

# Routing and account settings by provider ID.
providers = Providers

# Which tasks may spend the credit that the person has bought at a provider. An empty list means none.
purchased_credit_for = Tasks allowed to spend bought API credit

# Set the quality score that counts as difficulty 100, or leave it unset to follow the strongest model a request may use.
quality_at_100 = Quality score for difficulty 100

# Additional quota pools that apply only to models with a matching name prefix.
quota_model_pools = Additional model quota pools

# Beginning of the model name that this quota rule matches.
quota_model_pools--item--model_prefix = Model name prefix

# Name of the additional quota pool used by matching models.
quota_model_pools--item--pool = Additional quota pool

# How long to keep routing and account history, and how much scoring detail to keep.
retention = Routing history retention

# Set how many days to keep reports from model runners.
retention--account_observation_days = Runner reports (days)

# Set how many days to keep account selections after their last activity.
retention--account_selection_days = Account selections (days)

# Set how many days to keep routing decision summaries.
retention--model_route_decisions_days = Routing decision summaries (days)

# Set how many days to keep full scores and quota details for routing decisions.
retention--model_route_decisions_full_detail_days = Full routing decision details (days)

# Keep full scoring details for one decision in this many until its summary expires.
retention--model_route_decisions_full_detail_sample_one_in = Long-term detail sampling (one in N)

# Set how many days to keep usage records for individual requests.
retention--model_route_usage_days = Request usage records (days)

# Modules that can run models, in order of preference.
runners = Runners routing may use

# One of the programs in which an agent can run, such as Claude Code. Only that one is meant by this entry.
runners--item--harness = Harness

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
