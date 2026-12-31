# The settings of Agent Coordination: Fonsos, their workers, their questions and their chats.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# The web address of the file that tells an editor which settings this part has. Not in the pages of settings; only a card shows it.
dollar-schema = Schema URI

# Limit the size of files a Fonso can share with you.
artifacts = Files from Fonsos

# Applies to each file or picture a Fonso shares.
artifacts--max_mb = Maximum shared file size (MB)

# Set the most verification a new campaign can require.
athena = Spec campaigns

# Heading for how thoroughly a large piece of work is checked.
athena--rigor = Verification

# Check each part after it is merged, or also review the complete result before closing the campaign.
athena--rigor--user_ceiling = Maximum verification

# A choice of “Maximum verification”.
athena--rigor--user_ceiling---choice-r1 = No extra checks

# A choice of “Maximum verification”.
athena--rigor--user_ceiling---choice-r2 = Check each part

# A choice of “Maximum verification”.
athena--rigor--user_ceiling---choice-r3 = Check each part and the complete result

# Limit the size of each file uploaded from a phone.
attachments = Phone uploads

# Files over this size cannot be uploaded from your phone.
attachments--max_mb = Maximum phone upload (MB)

# Choose when a Fonso must wait for your answer.
autonomy = Questions

# What a Fonso does when a question to the person stays without an answer. It stands above a number, so it’s the beginning of a sentence.
autonomy--level = If you don’t answer

# Warming can make the next reply faster but may use extra quota. Coding workers normally warm only during tool calls.
cache = Prompt cache

# The schedule can cross midnight. Enter both times and a time zone.
cache--hours = Daily schedule

# Use a 24-hour time, for example 09:00.
cache--hours--from = Start time

# Warming stops at this time, for example 18:00.
cache--hours--to = End time

# Use a region and city, for example Europe/Madrid.
cache--hours--tz = Time zone

# Keeps what the provider holds ready for a chat, so that the next reply comes faster. It can use up more of the limit.
cache--keep_warm = Keep chats ready between messages

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
cache--keep_warm---older = Keep conversations ready between messages

# A choice of “Keep chats ready between messages”.
cache--keep_warm---choice-auto = Automatic

# A choice of “Keep chats ready between messages”.
cache--keep_warm---choice-always = Always

# A choice of “Keep chats ready between messages”.
cache--keep_warm---choice-hours = Scheduled hours

# A choice of “Keep chats ready between messages”.
cache--keep_warm---choice-off = Off

# Fonsos can find skills by matching words and meaning.
knowhow = Skill search

# Choose the credential for the service from the vault.
knowhow--api_key = API key

# The address of the service that creates embeddings.
knowhow--endpoint = Embeddings URL

# Longer skill text is shortened to fit this limit.
knowhow--max_input_tokens = Maximum input per request (tokens)

# The model name accepted by the service.
knowhow--model = Embedding model

# Synapse searches on this computer. If you choose an external service, it receives search terms and skill text. Off uses word matching only.
knowhow--provider = Search by meaning

# A choice of “Search by meaning”.
knowhow--provider---choice-synapse = { -local-ai-engine } (Synapse)

# A choice of “Search by meaning”.
knowhow--provider---choice-openai-compatible = OpenAI-compatible endpoint

# A choice of “Search by meaning”.
knowhow--provider---choice-off = Off

# Whether skills are also found by what they mean. When it’s off, the searches and skills of this project don’t go to the embedding service.
knowhow--semantic_ranking = Search by meaning in this project

# The name before Agent Coordination 0.1.20. Remove it when nobody has an older version any more.
knowhow--semantic_ranking---older = Use meaning-based search

# Manage reminders about open questions and delayed work.
notices = Reminders

# How long to wait before reminding you. This does not set a deadline for your answer.
notices--decision_wait_minutes = Unanswered question reminder (minutes)

# Hold routine reminders until the end of this period. Leave both times blank for no quiet hours.
notices--quiet_hours = Quiet hours

# The period can end the next day, for example at 07:00.
notices--quiet_hours--end = End time

# Use this computer’s local time, for example 22:00.
notices--quiet_hours--start = Start time

# A waiting change can apply early if the prompt cache is already being rebuilt.
plans = Tool and instruction changes

# After the delay, apply the change the next time the conversation is shortened. Turn this off to wait for a cache rebuild instead.
plans--apply_at_next_view = Apply during context reduction

# Use 0 to apply at the next reduction. The delay alone never triggers a reduction.
plans--apply_at_next_view_after_hours = Delay before applying (hours)

# Count work merged into these branches as shipped, in addition to the default branch.
release_branches = Release branches

# Heading for commands of workers that run on a build server and not on this computer. What a Fonso itself runs has settings elsewhere.
remote_exec = Remote runs for workers

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
remote_exec---older = Remote builds for workers

# The build server that a worker’s command goes to when the worker names none, for example one with Linux.
remote_exec--default_demand = Default build server

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
remote_exec--default_demand---older = Default server requirements

# Whether workers may send a copy of the project to a build server and run commands there.
remote_exec--enabled = Allow remote runs

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
remote_exec--enabled---older = Allow remote builds and tests

# Controls access to tools on other computers, separately from build servers.
remote_tools = Paired computers

# Allow Fonsos to use tools shared by your other paired computers.
remote_tools--enabled = Use tools on paired computers

# Choose how long to keep finished chats. Use 0 to discard them when work ends.
session_retention = Worker chat history

# Includes chats used to gather evidence for a review.
session_retention--athena = Reviews and spec campaigns (days)

# Below the heading “Worker chat history”: how many days the chat of a finished worker is kept.
session_retention--masons = Workers (days)

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
session_retention--masons---older = Coding workers (days)

# Chats used for read-only research and comment reviews.
session_retention--sidekicks = Sidekicks (days)

# A Fonso can assign parts of a task to temporary workers.
workers = Workers

# Development only. Limits concurrent Rust compilations across worker checkouts. Zero or no value disables the limit. Not in the pages of settings; only a card shows it.
workers--build_jobs = Local Rust compiler slots

# Whether workers may shorten a long chat and look up what was cut. Magic Context is the name of the program that does it.
workers--compaction = Use Magic Context for workers

# The name before Agent Coordination 0.1.19. Remove it when nobody has an older version any more.
workers--compaction---older = Use Magic Context for coding workers

# At 1, only the Fonso can start workers. At 2, those workers can also start workers.
workers--max_depth = Delegation levels

# Leave blank for no limit. When the limit is reached, new workers wait.
workers--max_running = Concurrent workers per project

# These notices alert the Fonso without stopping the worker.
workers--stall = Progress notices

# The Fonso is told if a worker does nothing for this long.
workers--stall--no_progress_minutes = No progress (minutes)

# Minimum time between notices about the same delay.
workers--stall--renotify_minutes = Repeat after (minutes)

# The Fonso is told if one use of a tool takes longer than this.
workers--stall--tool_call_minutes = Long tool call (minutes)

# Development only. Limits Rust tests to at most 256 threads per worker. Zero or no value uses two thirds of the compiler slots, or leaves the test runner unchanged if there is no slot limit. Not in the pages of settings; only a card shows it.
workers--test_threads = Local Rust test threads per worker

# Each coding worker gets a separate copy of the repository.
worktrees = Worker checkouts

# Choose when to free space used by worker checkouts.
worktrees--cleanup = Disk space

# Resuming work may require a new build or dependency install.
worktrees--cleanup--build_output = Generated files

# Free space by deleting generated folders such as target and node_modules.
worktrees--cleanup--build_output--enabled = Delete finished workers’ build output

# Applies to stopped workers that delivered nothing. The branch is kept. Use 0 to disable this timer.
worktrees--cleanup--inactive_minutes = Remove inactive checkouts after (minutes)

# The project’s .worktreeinclude file can specify additional files to copy.
worktrees--hydrate = Dependencies

# Reuse installed dependencies from the original checkout so workers can skip installing them again.
worktrees--hydrate--enabled = Copy local dependencies

# Spare checkouts let workers start sooner but use more disk space.
worktrees--pool = Advance preparation

# Use 0 to prepare checkouts only when needed.
worktrees--pool--size = Checkouts to keep ready

# Run these commands before work starts. Reset to detect setup automatically. An empty list skips setup.
worktrees--prepare = Setup commands

# How long to keep a worker’s checkout after it delivers the work.
worktrees--review_grace_hours = Keep finished checkouts for review (hours)

# Leave blank to use the default data folder on this computer.
worktrees--root = Checkout folder
