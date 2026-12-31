# The settings of Agent Foundational Toolkit, in short AFT: with it a Fonso reads and changes files, searches code and runs commands. Fonsos are the person’s long-lived AI partners.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading above some of these settings on their page.
group---edits = Edits

# Heading above some of these settings on their page.
group---tools = Tools

# The web address of the file that tells an editor which settings this part has, so that it can complete and check them. Not in the pages of settings; only a card shows it.
dollar-schema = Editor schema address

# Heading for how a person says yes to the approval cards of this part: a request for a file, a command or a folder. Not in the pages of settings; only a card shows it.
approvals = Approvals

# Choose whether you verify it’s you when you approve file access, a Bash command, a folder request from another computer, or a request to leave the sandbox. Not in the pages of settings; only a card shows it.
approvals--card_check = Verify it’s you for approvals

# A choice of “Verify it’s you for approvals”.
approvals--card_check---choice-tap = Tap to approve

# A choice of “Verify it’s you for approvals”.
approvals--card_check---choice-tap_and_check = Verify it’s you to approve

# In OpenCode, update the AFT plugin automatically when a newer version is published. Not in the pages of settings; only a card shows it.
auto_update = Automatic updates

# Heading for the earlier versions of files that this part keeps on the computer, so that changes by a Fonso can be undone.
backup = Undo and local history

# The name until AFT 0.86. Remove it when nobody has that version any more.
backup---older = Undo backups

# Save earlier versions of files so a Fonso can undo changes or restore a checkpoint. Turning this off stops new copies. It does not delete earlier ones. Changes made while it is off cannot be undone with AFT.
backup--enabled = Local history

# Set how many undo steps AFT keeps for each file.
backup--max_depth = Undo steps per file

# Set the largest file, in bytes, that AFT backs up before an edit; zero turns automatic backups off.
backup--max_file_size = Maximum file size (bytes)

# Control how agents run shell commands and how AFT handles their output.
bash = Shell commands

# Let agents run long shell commands in the background.
bash--background = Allow background commands

# After each shell command, report the project files that the command changed.
bash--changed_files = Report changed files

# A choice of “Report changed files”.
bash--changed_files---choice-off = Off

# A choice of “Report changed files”.
bash--changed_files---choice-list = List of files

# A choice of “Report changed files”.
bash--changed_files---choice-diff = Changes

# Shorten the output of common build, test and Git commands so agents read less noise.
bash--compress = Shorten command output

# Add a database schema hint when a command fails on a missing SQLite table or column.
bash--db_schema_hints = Database schema hints

# Stop waiting on a long shell command when you send a new message. Not in the pages of settings; only a card shows it.
bash--detach_on_user_message = Stop waiting on new message

# A protection. macOS has given the app access to private things such as the camera or the photos. When on, commands of agents don’t get that access. It must sound like withholding, not like granting.
bash--disclaim_privacy = Withhold macOS privacy access

# Let agents run shell commands; when off, AFT refuses every shell command.
bash--enabled = Allow shell commands

# Set environment variables for every local shell command that agents run.
bash--env = Environment variables

# Move a shell command to the background after it runs for this many milliseconds.
bash--foreground_wait_window_ms = Move to background after (milliseconds)

# When AFT’s command service is down, run shell commands directly on this machine after you approve each one. Not in the pages of settings; only a card shows it.
bash--host_fallback = Fall back to host shell

# On Linux, the processes of one command are put into one group, so that they can be limited and stopped together.
bash--linux_scope = Linux command scopes

# On Linux, stop a shell command that runs longer than this many seconds unless it sets its own time limit.
bash--linux_scope_max_runtime_secs = Command scope time limit (seconds)

# Remind the agent from time to time that a background shell command is still running.
bash--long_running_reminder_enabled = Running command reminders

# Remind the agent this often, in milliseconds, that a background command is still running.
bash--long_running_reminder_interval_ms = Reminder interval (milliseconds)

# In OpenCode 2, check a shell command that AFT cannot read against your permission rules by its text instead of always asking you. Not in the pages of settings; only a card shows it.
bash--match_unreadable_text = Check unreadable commands by text

# How much of the computer’s RAM one shell command may use. It has nothing to do with what a Fonso remembers.
bash--memory_limit_mib = RAM limit per command (MiB)

# The name until AFT 0.86. Remove it when nobody has that version any more.
bash--memory_limit_mib---older = Command memory limit (MiB)

# In Pi, add the PowerShell tool when Pi does not report which of its tools are on. Not in the pages of settings; only a card shows it.
bash--powershell_tool = Pi PowerShell tool

# Choose Give way to your apps if builds, tests and other commands of your Fonsos, or the indexing of a new project, slow your own apps down.
bash--priority = Priority of commands and indexing

# A choice of “Priority of commands and indexing”.
bash--priority---choice-low = Give way to your apps

# A choice of “Priority of commands and indexing”.
bash--priority---choice-normal = Normal

# Choose whether Bash uses output filters from projects you have not trusted. This setting has no effect when Bash output compression is off.
bash--project_filters = Project output filters

# A choice of “Project output filters”.
bash--project_filters---choice-always = Always

# A choice of “Project output filters”.
bash--project_filters---choice-trusted_only = Trusted projects only

# Beside the safety levels balanced, careful and locked: what the level means for “Project output filters”.
bash--project_filters---safety-balanced = A project’s output filters run after you trust it

# Beside the safety level open: what the level means for “Project output filters”.
bash--project_filters---safety-open = A project’s output filters run without asking

# Run common commands such as cat, grep, find and ls through AFT’s own tools, for faster and shorter output.
bash--rewrite = Rewrite common commands

# Choose which variables set in bash.env also go to commands on the remote build server.
bash--runon_env = Variables sent to remote runs

# Whether workers may let a shell command run on in the background while they do something else. Not in the pages of settings; only a card shows it.
bash--subagent_background = Background commands for workers

# The name until AFT 0.86. Remove it when nobody has that version any more.
bash--subagent_background---older = Subagent background commands

# An agent can wait for something that a background command writes. This is the longest time for one such wait; until then the agent can do nothing else. Not in the pages of settings; only a card shows it.
bash--watch_sync_max_ms = Longest wait on a background command (milliseconds)

# The name until AFT 0.86. Remove it when nobody has that version any more.
bash--watch_sync_max_ms---older = Maximum watch wait (milliseconds)

# The longest time that a worker waits for one command. Then it can go on, and the command keeps running.
bash--worker_wait_max_ms = Longest wait of a worker (milliseconds)

# The name until AFT 0.86. Remove it when nobody has that version any more.
bash--worker_wait_max_ms---older = Maximum subagent wait (milliseconds)

# Tune the connection between the agent plugin and AFT. Not in the pages of settings; only a card shows it.
bridge = Plugin connection

# Fail a request from the plugin to AFT after this many milliseconds; raise it on slow file systems.
bridge--request_timeout_ms = Request time limit (milliseconds)

# Choose a type checker for each language, instead of AFT’s default.
checker = Type checker per language

# Choose how AFT tells you that a formatter, type checker or language server is missing. Not in the pages of settings; only a card shows it.
configure_warnings_delivery = Missing tool warnings

# A choice of “Missing tool warnings”.
configure_warnings_delivery---choice-toast = Pop-up notice

# A choice of “Missing tool warnings”.
configure_warnings_delivery---choice-log = Log file only

# A choice of “Missing tool warnings”.
configure_warnings_delivery---choice-chat = Message in the chat

# Development settings for AFT benchmarks. Not in the pages of settings; only a card shows it.
dev = Benchmark development settings

# Map benchmark catalog text override names to absolute file paths. Not in the pages of settings; only a card shows it.
dev--text_overrides = Tool catalog text overrides

# List the AFT tools to turn off; by default, the move and delete tools are off. Not in the pages of settings; only a card shows it.
disabled_tools = Disabled tools

# Set how AFT makes sure its own files reach the disk.
durability = Disk write safety

# Make AFT’s file writes survive a power loss, at some cost in speed, when this machine’s operating system supports it.
durability--macos_full_sync = Full macOS disk flush

# Choose how agents read and edit files.
edit_mode = Edit style

# A choice of “Edit style”.
edit_mode---choice-default = Find and replace

# A choice of “Edit style”.
edit_mode---choice-hashline = Tagged lines

# Turn on features that are still experimental and may change between releases.
experimental = Experimental features

# Check Python types with the experimental ty checker as well as Pyright.
experimental--lsp_ty = Run ty alongside Pyright

# Settings for how AFT tools access files and folders.
file_access = File access

# What a Fonso’s file tools may do in folders outside the project: read, write, move, delete. Saved logins stay closed in every case. Shell commands have a setting of their own, the sandbox.
file_access--outside_project = Access outside the project

# A choice of “Access outside the project”.
file_access--outside_project---choice-allow = Allow

# A choice of “Access outside the project”.
file_access--outside_project---choice-ask_to_change = Ask before a change

# A choice of “Access outside the project”.
file_access--outside_project---choice-ask = Ask before reading too

# A choice of “Access outside the project”.
file_access--outside_project---choice-refuse = Refuse

# Beside the safety level balanced: what the level means for “Access outside the project”.
file_access--outside_project---safety-balanced = File tools read outside the project without asking, and ask before a change

# Beside the safety level careful: what the level means for “Access outside the project”.
file_access--outside_project---safety-careful = File tools ask before leaving the project

# Beside the safety level locked: what the level means for “Access outside the project”.
file_access--outside_project---safety-locked = File tools stay inside the project

# Beside the safety level open: what the level means for “Access outside the project”.
file_access--outside_project---safety-open = File tools reach any folder without asking

# Format each file with its language’s formatter after an agent edits it.
format_on_edit = Format after edits

# Choose a formatter for each language, instead of AFT’s default.
formatter = Formatter per language

# Stop a formatter that runs longer than this many seconds and report formatting as skipped.
formatter_timeout_secs = Formatter time limit (seconds)

# Choose which program runs AFT’s managed gh command.
gh_shim = Managed gh program

# Set the absolute path of the AFT program that runs the managed gh command; by default, the running one.
gh_shim--binary_path = Program path

# Choose how commits that agents make name a co-author.
git = Git

# Add a co-author to commits that agents make: off, auto, or a Name <email> that you choose.
git--co_author = Co-author credit

# Choose what agents can do on GitHub.
github = GitHub

# Let agents read issues and pull requests through AFT. Turning on comment posting also turns this on.
github--read = Read issues and pull requests

# Not set: agents write on GitHub as a bot wherever one is connected, and use gh as usual everywhere else. On: they can write only where a bot is connected. Off: they always use your own sign-in.
github--shim = GitHub bots

# Let agents post and edit comments on issues and pull requests, which also lets them read these.
github--write = Post and edit comments

# Heading for settings that count only in one app in which agents run, such as OpenCode or Pi. Not in the pages of settings; only a card shows it.
harnesses = Overrides per app

# The name until AFT 0.86. Remove it when nobody has that version any more.
harnesses---older = Per-agent overrides

# Set how long AFT keeps index data for folders and checkouts that no chat is using.
idle = Idle cleanup

# Delete a checkout’s index after it goes unused for this many hours; the next use builds it again. The default is one week.
idle--checkout_hours = Idle checkout cleanup (hours)

# Free a folder’s search indexes from RAM after this many minutes without tool use.
idle--root_ttl_minutes = Idle folder cleanup (minutes)

# Keep search indexes for folders that you choose, even when no chat is open in them.
index = Always-indexed folders

# List the folders to keep indexed and the indexes to build for each folder.
index--roots = Folders

# Which search indexes are built for this folder. An index makes searching fast; it has nothing to do with a folder.
index--roots--item--indexes = Indexes

# One folder whose search index is always kept ready.
index--roots--item--path = Folder

# Choose which search indexes AFT builds in the background.
indexes = Background indexes

# Build an index of which functions call which, for the call graph tool and search.
indexes--callgraph = Call graph index

# Whether this part prepares an index with which a search finds code by what it means, not only by its letters.
indexes--semantic = Index for search by meaning

# The name until AFT 0.86. Remove it when nobody has that version any more.
indexes--semantic---older = Meaning search index

# Build a text index that makes grep, glob and search faster; when off, they scan the folder.
indexes--trigram = Text index

# Set up code health checks for the project.
inspect = Code health

# Choose which kinds of code health checks run.
inspect--categories = Checks to run

# Find functions that are hard to follow because they are too complex.
inspect--categories--complexity = Complex code

# Find files and modules that depend on each other in a loop.
inspect--categories--cycles = Dependency cycles

# One of the checks: find code that nothing uses.
inspect--categories--dead_code = Unused code

# Report errors and warnings from the project’s language servers.
inspect--categories--diagnostics = Errors and warnings

# Find blocks of code that repeat in more than one place.
inspect--categories--duplicates = Duplicate code

# One of the checks: find comments in the code that say what is still to be done. Programmers write “TODO” there.
inspect--categories--todos = To-do comments

# Find exports that no other file uses.
inspect--categories--unused_exports = Unused exports

# Wait up to this many milliseconds for language servers to report errors during a health check.
inspect--diagnostics_timeout_ms = Error check time limit (milliseconds)

# Settings for the duplicate code check.
inspect--duplicates = Duplicate code options

# List file pairs that are meant to be copies, so the duplicate check does not report them.
inspect--duplicates--expected_mirrors = Expected mirrored files

# A pattern for the paths of the copies, in a pair of files that are meant to be the same.
inspect--duplicates--expected_mirrors--item--mirror = Mirror pattern

# A pattern for the paths of the original files, in a pair of files that are meant to be the same.
inspect--duplicates--expected_mirrors--item--source = Source pattern

# Let agents run code health checks.
inspect--enabled = Allow code health checks

# Stop one deep code scan after this many milliseconds.
inspect--tier2_pass_timeout_ms = Deep scan time limit (milliseconds)

# Set up the language servers that check code for errors.
lsp = Language servers

# Install the language servers a project needs automatically; when off, you install them yourself.
lsp--auto_install = Install servers automatically

# After each edit, wait for language servers to report errors in the file.
lsp--diagnostics_on_edit = Wait for errors after edits

# List the built-in language servers that AFT must not start.
lsp--disabled = Disabled built-in servers

# Install only language server versions that were released at least this many days ago.
lsp--grace_days = Minimum release age (days)

# Stop a language server after its repository goes this many minutes without AFT tool use.
lsp--idle_minutes = Idle shutdown (minutes)

# Stop language servers that sit idle, to free RAM.
lsp--idle_shutdown = Shut down idle servers

# Set the most language servers that can run at once; AFT stops the least recently used one first.
lsp--max_servers = Maximum running servers

# Choose the Python language server. Automatic uses Pyright while ty is experimental.
lsp--python = Python language server

# A choice of “Python language server”.
lsp--python---choice-pyright = Pyright

# A choice of “Python language server”.
lsp--python---choice-ty = ty

# A choice of “Python language server”.
lsp--python---choice-auto = Automatic

# Add language servers of your own, each under a name you choose.
lsp--servers = Custom language servers

# What the program of a language server gets behind its name when it starts, as in a command.
lsp--servers--any--args = Arguments

# The program that a language server is, by its name or its path.
lsp--servers--any--binary = Command

# Switches one language server off without deleting its settings.
lsp--servers--any--disabled = Disabled

# Environment variables that a language server gets when it starts.
lsp--servers--any--env = Environment variables

# A language server is for the files with these endings, such as .tf.
lsp--servers--any--extensions = File extensions

# What a language server is told at its start, as JSON.
lsp--servers--any--initialization_options = Startup options

# The names of files that lie in the topmost folder of a project. By them a language server knows where the project begins.
lsp--servers--any--root_markers = Files that mark the project folder

# The name before Agent Foundational Toolkit 0.87.0. Remove it when nobody has an older version any more.
lsp--servers--any--root_markers---older = Project root markers

# Pin language servers to exact versions.
lsp--versions = Pinned versions

# How many copies of rust-analyzer all workers together may have running. It’s the name of a program that checks code and needs much RAM.
lsp--worker_rust_analyzers = Most rust-analyzers for workers

# The name until AFT 0.86. Remove it when nobody has that version any more.
lsp--worker_rust_analyzers---older = Maximum worker rust-analyzers

# How much of the computer’s RAM this part uses: less with slower builds, or a balance. It isn’t what a Fonso remembers.
memory = RAM use

# The name until AFT 0.86. Remove it when nobody has that version any more.
memory---older = Memory profile

# A choice of “RAM use”.
memory---choice-lean = Lean

# A choice of “RAM use”.
memory---choice-balanced = Balanced

# Settings that apply only to the Pi and OMP agent apps. Not in the pages of settings; only a card shows it.
pi = Pi and OMP

# In Pi, ask before an AFT tool reaches a path outside the project.
pi--external_access_ask = Ask before outside access

# In Pi and OMP, choose whether AFT tools show at the top level or where the host puts them.
pi--tool_presentation = OMP tool placement

# Run commands on a remote build server when an agent asks for it.
remote_exec = Remote runs

# The build server that a remote run goes to when the agent names none, for example one with Linux.
remote_exec--default_demand = Default build server

# The name until AFT 0.86. Remove it when nobody has that version any more.
remote_exec--default_demand---older = Default runner

# Let agents run commands on a Linux, Windows or macOS build server.
remote_exec--enabled = Allow remote runs

# An old setting. When on, the file tools change nothing outside the project. Not in the pages of settings; only a card shows it.
restrict_to_project_root = Keep edits inside project

# Let agents read a file as it was at a past Git revision, such as a branch, tag or commit.
revision_reads = Read past file versions

# Choose how strictly AFT limits what agent shell commands can read and write.
sandbox = Command sandbox

# A protection. The file tools refuse every path in the folder where CortexKit keeps its own data. Commands aren’t meant here, so don’t say that all access is closed.
sandbox--close_cortexkit_data = Keep file tools out of the CortexKit data folder

# Whether a Fonso needs the person’s yes to run a command outside of the sandbox. The sandbox is what keeps commands away from the rest of the computer.
sandbox--escape = Commands outside the sandbox

# The name until AFT 0.86. Remove it when nobody has that version any more.
sandbox--escape---older = Sandbox escape

# A choice of “Commands outside the sandbox”.
sandbox--escape---choice-allow = Allow

# A choice of “Commands outside the sandbox”.
sandbox--escape---choice-ask = Ask me

# Beside the safety levels balanced, careful and locked: what the level means for “Commands outside the sandbox”.
sandbox--escape---safety-balanced = A command that leaves the sandbox asks you

# Beside the safety level open: what the level means for “Commands outside the sandbox”.
sandbox--escape---safety-open = Commands leave the sandbox without asking

# Choose one sandbox level for Fonsos and one for workers.
sandbox--profile = Sandbox levels

# How strictly the shell commands of Fonsos themselves are held back. Their workers have a level of their own.
sandbox--profile--head = Sandbox level for Fonsos

# The name until AFT 0.86. Remove it when nobody has that version any more.
sandbox--profile--head---older = Main agent sandbox level

# A choice of “Sandbox level for Fonsos”.
sandbox--profile--head---choice-off = Off

# A choice of “Sandbox level for Fonsos”.
sandbox--profile--head---choice-credentials = Credentials only

# A choice of “Sandbox level for Fonsos”.
sandbox--profile--head---choice-standard = Standard

# A choice of “Sandbox level for Fonsos”.
sandbox--profile--head---choice-strict = Strict

# Beside the safety levels balanced and careful: what the level means for “Sandbox level for Fonsos”.
sandbox--profile--head---safety-balanced = Fonsos’ commands can’t read passwords or keys

# These words stood here until AFT 0.86. Remove them when nobody has that version any more.
sandbox--profile--head---safety-balanced---older = Main agents’ commands can’t read passwords or keys

# Beside the safety level locked: what the level means for “Sandbox level for Fonsos”.
sandbox--profile--head---safety-locked = Fonsos’ commands write only in the project and other allowed locations

# These words stood here until AFT 0.86. Remove them when nobody has that version any more.
sandbox--profile--head---safety-locked---older = Main agents’ commands write only in the project and other allowed locations

# Beside the safety level open: what the level means for “Sandbox level for Fonsos”.
sandbox--profile--head---safety-open = Fonsos’ commands run without a sandbox

# These words stood here until AFT 0.86. Remove them when nobody has that version any more.
sandbox--profile--head---safety-open---older = Main agents’ commands run without a sandbox

# How strictly the shell commands of workers are held back. Fonsos have a level of their own.
sandbox--profile--worker = Sandbox level for workers

# The name until AFT 0.86. Remove it when nobody has that version any more.
sandbox--profile--worker---older = Worker sandbox level

# A choice of “Sandbox level for workers”.
sandbox--profile--worker---choice-off = Off

# A choice of “Sandbox level for workers”.
sandbox--profile--worker---choice-credentials = Credentials only

# A choice of “Sandbox level for workers”.
sandbox--profile--worker---choice-standard = Standard

# A choice of “Sandbox level for workers”.
sandbox--profile--worker---choice-strict = Strict

# Beside the safety levels balanced and careful: what the level means for “Sandbox level for workers”.
sandbox--profile--worker---safety-balanced = Workers’ commands also can’t touch CortexKit’s data or start-up files

# Beside the safety level locked: what the level means for “Sandbox level for workers”.
sandbox--profile--worker---safety-locked = Workers’ commands write only in the project and other allowed locations

# Beside the safety level open: what the level means for “Sandbox level for workers”.
sandbox--profile--worker---safety-open = Workers’ commands can’t read passwords or keys

# These programs use your logins or work outside the sandbox. When a Fonso’s command starts one, you’re asked. Add your own programs, or let one run inside the sandbox without a question.
sandbox--programs = Programs that ask before they start

# A choice for one program in “Programs that ask before they start”. The person is asked each time when a Fonso’s command starts it.
sandbox--programs--any---choice-ask = Ask me

# A choice for one program in “Programs that ask before they start”. It starts without a question and stays inside the sandbox.
sandbox--programs--any---choice-inside = Run inside the sandbox

# A protection: more paths that agents may not read.
sandbox--read_deny = Extra blocked paths

# Who first gets the request of a worker that wants to run one command outside of its sandbox: the person, or the Fonso that started the worker. The Fonso can never approve it.
sandbox--worker_escape_route = Worker requests to run outside the sandbox

# A choice of “Worker requests to run outside the sandbox”.
sandbox--worker_escape_route---choice-person = Ask you

# A choice of “Worker requests to run outside the sandbox”.
sandbox--worker_escape_route---choice-head = Ask the worker’s Fonso

# List more absolute folders that commands may write to at the Strict level.
sandbox--write_allow = Extra writable folders

# List more absolute folders that sandboxed commands may not change. The project itself and folders that you approved stay writable.
sandbox--write_deny = Extra protected folders

# Heading for the settings of the search in code.
search = Search

# Reorder the top search results with a ranking model.
search--rerank = Result reranking

# Name the CortexKit vault credential for the remote reranking server using a {vault:<credential id>} reference.
search--rerank--api_key = API key credential

# Which service sorts the search results again, by how well they fit.
search--rerank--backend = Provider

# A choice of “Provider”.
search--rerank--backend---choice-off = Off

# A choice of “Provider”.
search--rerank--backend---choice-onnx = Local ONNX model

# A choice of “Provider”.
search--rerank--backend---choice-remote = Remote server

# A choice of “Provider”.
search--rerank--backend---choice-synapse = { -local-ai-engine }

# Set the base address of the remote reranking server.
search--rerank--endpoint = Server address

# The AI model that puts the best results of a search into a better order.
search--rerank--model = Ranking model

# The name until AFT 0.86. Remove it when nobody has that version any more.
search--rerank--model---older = Model

# Keep the original result order when reranking takes longer than this many milliseconds.
search--rerank--timeout_ms = Reranking time limit (milliseconds)

# Set how many of the top search results get reordered.
search--rerank--top_n = Results to rerank

# Heading for how commands of a Fonso use the person’s own sign-ins, such as sudo, SSH and Git.
secrets = Sign-ins

# Cards for sudo, SSH and Git sign-ins.
secrets--local = Sign-in cards

# A protection. When a command needs the password for sudo, the SSH key or the Git login, a card asks the person. The Fonso never sees the password. “Your sign-ins” are those of the person.
secrets--local--enabled = Ask before a Fonso’s command uses your sign-ins

# Heading for the search that finds something by what it means, and for the service that it needs.
semantic = Search by meaning

# The name until AFT 0.86. Remove it when nobody has that version any more.
semantic---older = Meaning search

# Name the CortexKit vault credential for the embedding provider using a {vault:<credential id>} reference.
semantic--api_key = API key credential

# Choose the embedding provider for search by meaning.
semantic--backend = Provider

# A choice of “Provider”.
semantic--backend---choice-fastembed = FastEmbed

# A choice of “Provider”.
semantic--backend---choice-openai_compatible = OpenAI-compatible

# A choice of “Provider”.
semantic--backend---choice-ollama = Ollama

# A choice of “Provider”.
semantic--backend---choice-synapse = { -local-ai-engine }

# Set the base address of the embedding provider’s server; OpenAI-compatible providers need one.
semantic--base_url = Server address

# Set the most items that AFT sends to the embedding provider in one batch.
semantic--max_batch_size = Maximum batch size

# Set the most project files that meaning search indexes.
semantic--max_files = Maximum files

# Set the most tokens a remote embedding provider gets per item; a change rebuilds the index.
semantic--max_input_tokens = Maximum input size (tokens)

# The AI model that turns texts into numbers, so that they can be compared by what they mean. Experts call these numbers “embeddings”.
semantic--model = Embedding model

# The name until AFT 0.86. Remove it when nobody has that version any more.
semantic--model---older = Model

# Choose the instruction that AFT sends to the embedding model with each search query.
semantic--query_instruction = Search instruction

# Wait up to this many milliseconds for the embedding of a search query.
semantic--query_timeout_ms = Search time limit (milliseconds)

# Set the starting time limit, in milliseconds, for each embedding request; AFT raises it for large or slow batches.
semantic--timeout_ms = Indexing request time limit (milliseconds)

# Set up the environment that shell commands start with.
shell = Shell environment

# Load each project’s environment variables before shell commands run.
shell--env_provider = Project environment loader

# Set the command that prints the project’s environment; a custom loader needs one.
shell--env_provider--command = Loader command

# Choose the program that loads the environment: mise, direnv (not on Windows) or your own command.
shell--env_provider--kind = Loader type

# A choice of “Loader type”.
shell--env_provider--kind---choice-mise = mise

# A choice of “Loader type”.
shell--env_provider--kind---choice-direnv = direnv

# A choice of “Loader type”.
shell--env_provider--kind---choice-custom = Your own command

# Stop the environment loader after this many milliseconds.
shell--env_provider--timeout_ms = Loader time limit (milliseconds)

# List the files whose changes make a custom loader run again.
shell--env_provider--watch = Reload trigger files

# Set where AFT keeps its data on this machine.
storage = Storage

# Choose where AFT keeps its disk caches.
storage--cache_dir = Cache folder

# Where AFT keeps its caches when the person has chosen a folder of their own.
storage--cache_dir--path = Folder

# Choose how the agent plugin connects to AFT. Not in the pages of settings; only a card shows it.
subc = Daemon connection

# Disconnect from a checkout after its folder goes missing; off by default. Not in the pages of settings; only a card shows it.
subc--client_reaper = Forget deleted checkouts

# Set the daemon connection file, so the plugin reaches AFT through the daemon instead of starting AFT itself.
subc--connection_file = Connection file

# Stop a type checker that runs longer than this many seconds.
type_checker_timeout_secs = Type checker time limit (seconds)

# Let agents fetch web pages from private network, loopback and link-local addresses.
url_fetch_allow_private = Fetch from private networks

# Check each file after an agent edits it. When this isn’t set, AFT runs no extra check.
validate_on_edit = Validation after edits

# A choice of “Validation after edits”.
validate_on_edit---choice-syntax = Syntax only

# A choice of “Validation after edits”.
validate_on_edit---choice-full = Syntax and types
