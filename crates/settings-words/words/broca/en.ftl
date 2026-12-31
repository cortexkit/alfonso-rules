# The settings of the Model Runner: it sends what a Fonso says to a model and stores the chats.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading above some of these settings on their page.
group---routing = Routing

# Heading above some of these settings on their page.
group---providers = Providers

# Heading above some of these settings on their page.
group---storage = Storage

# Heading above some of these settings on their page.
group---prompt_cache = Prompt cache

# Heading above some of these settings on their page.
group---context = Context

# Heading above some of these settings on their page.
group---importing_chats = Importing chats

# Heading above some of these settings on their page.
group---privacy = Privacy

# Choose how runs select a provider account.
account_selection = Account selection

# Choose which installed routing module selects an account. Leave blank to use the only installed routing module.
account_selection--routing_module = Routing module to use when several are installed

# Choose what happens when Claude refuses to answer.
anthropic_fallbacks = Claude refusal handling

# What happens when Claude refuses to answer: this part tries again, Anthropic tries again, or nothing. The brackets name the three choices. “Model Runner” is the name of this part.
anthropic_fallbacks--mode = When Claude refuses a reply (Model Runner retries / Anthropic retries / off)

# Which kinds of chats go into the backups. The brackets give examples.
backup_classes = Chats kept in backups (Fonso chats, workers, sidekicks...)

# Choose how long providers can reuse cached prompts.
cache = Prompt cache

# Choose how long each provider may reuse a cached prompt. Providers without an entry keep their usual cache lifetime.
cache--provider_ttl = Cache lifetime by provider

# Heading for the cache settings of one provider.
cache--provider_ttl--any = Provider

# How long a provider keeps the part of its prompt cache that is meant for a short time.
cache--provider_ttl--any--ephemeral = Short cache lifetime

# Which of the possible options is used. “Choice” is the thing chosen, not the act of choosing.
cache--provider_ttl--any--kind = What to use

# The name before Model Runner 0.4.305. Remove it when nobody has an older version any more.
cache--provider_ttl--any--kind---older = Choice

# How long a provider keeps the main part of its prompt cache.
cache--provider_ttl--any--primary = Main cache lifetime

# How long the provider is asked to keep what is in the cache. It’s a wish. Empty means as usual for this provider.
cache--provider_ttl--any--retention = How long the provider should keep it

# The name before Model Runner 0.4.305. Remove it when nobody has an older version any more.
cache--provider_ttl--any--retention---older = Provider retention preference

# Use HTTPS instead of the usual WebSocket when ChatGPT connections have trouble.
chatgpt_force_https = Send ChatGPT requests over HTTPS (troubleshooting)

# Set context management for all projects or override it by project folder. Existing chats keep the choice they started with.
context_management = Context management (Magic Context or none), by project

# Use this choice for every project without its own entry.
context_management--default = Default for every project

# Which of the possible options is used. “Choice” is the thing chosen, not the act of choosing.
context_management--default--kind = What to use

# The name before Model Runner 0.4.305. Remove it when nobody has an older version any more.
context_management--default--kind---older = Choice

# The installed part of CortexKit that keeps the context small, such as Magic Context.
context_management--default--provider = Module

# Choose a different context manager by absolute project folder (a Unix path, or a Windows path with a drive letter or a network share).
context_management--projects = Project overrides

# Heading for the choice of one project.
context_management--projects--any = Project

# Which of the possible options is used. “Choice” is the thing chosen, not the act of choosing.
context_management--projects--any--kind = What to use

# The name before Model Runner 0.4.305. Remove it when nobody has an older version any more.
context_management--projects--any--kind---older = Choice

# The installed part of CortexKit that keeps the context small, such as Magic Context.
context_management--projects--any--provider = Module

# Accepted for older settings files. Model Runner always offers chat transfers. Not in the pages of settings; only a card shows it.
harness_switch = Chat transfer compatibility

# Choose where imported chats may be read from.
import = Chat imports

# Choose which folders chat imports may read. With no folders listed, imports read only Model Runner’s own import folder.
import--roots = Folders imports may read

# Wait this many minutes when the current account reaches its usage limit, which can preserve its prompt cache. Use 0 to switch accounts immediately or 60 to wait as long as the cache lasts.
max_same_account_wait = Wait for an account’s limit to reset (minutes)

# List providers that may receive private browser content without asking. Local providers are always trusted.
private_content_providers = Providers trusted with private browser content

# Sends the requests to a provider to another address than its usual one.
providers = Provider address overrides

# Heading for the address of one provider.
providers--any = Provider

# The whole address, with http or https, to which the requests for this provider go.
providers--any--base_url = Provider address

# Choose whether new chats are encrypted.
session_storage = Chat storage

# Encrypt new chats when they are saved. Existing chats keep their current encryption.
session_storage--encryption = Encrypt saved chats

# Choose how strictly chats are saved to the drive.
storage_sync = Drive writes

# For a Mac that can lose power: each time a chat is saved, everything is written all the way to the drive. Nothing is thrown away, so “empty the cache” would be wrong.
storage_sync--full_flush = Flush the drive’s cache on every save (macOS)
