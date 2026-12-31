# The settings of Third-Party Harnesses: programs of others in which a Fonso can run, such as Claude Code.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Configure how CortexKit runs Antigravity sessions.
antigravity = Antigravity

# Run Antigravity when it is installed.
antigravity--enabled = Run Antigravity

# Let quick questions that opt in use read-only tools.
antigravity--fork_tools = Quick-question tools

# A “host” is the program in which a Fonso runs. It goes on running while this part restarts.
carry_containment = Keep hosts across restarts

# Configure how CortexKit runs Claude Code sessions.
claude_code = Claude Code

# Run Claude Code when it is installed.
claude_code--enabled = Run Claude Code

# Let quick questions that opt in use read-only tools.
claude_code--fork_tools = Quick-question tools

# Configure how CortexKit runs OpenCode 2 sessions.
opencode2 = OpenCode 2

# Wait from 0 to 60 minutes for a host kept across restarts to finish work before replacement; 0 replaces it immediately.
opencode2--drain_max_minutes = Host drain time

# Run OpenCode 2 when it is installed.
opencode2--enabled = Run OpenCode 2

# Enable only these OpenCode providers, or omit this setting to use installed logins and launcher defaults.
opencode2--enabled_providers = Enabled providers

# Add environment variables for this host; CortexKit’s host values take precedence.
opencode2--env = Environment variables

# Let quick questions that opt in use read-only tools.
opencode2--fork_tools = Quick-question tools

# Use a separate OpenCode 2 server for new worker sessions.
opencode2--worker_server = Separate server for workers

# Heading for telling the cost control which subscription or key pays for a chat.
payer = Session billing declarations

# Which programs tell the cost control what pays for their chats.
payer--declare = Declared billing hosts

# Configure how CortexKit runs Pi sessions.
pi = Pi

# Wait from 0 to 60 minutes for a host kept across restarts to finish work before replacement; 0 replaces it immediately.
pi--drain_max_minutes = Host drain time

# Run Pi when it is installed.
pi--enabled = Run Pi

# Add environment variables for this host; CortexKit’s host values take precedence.
pi--env = Environment variables

# Let quick questions that opt in use read-only tools.
pi--fork_tools = Quick-question tools

# Stop an on-demand Pi with no active run or waiting message after 1 to 4,294,967,295 idle minutes.
pi--idle_stop_minutes = Pi idle timeout

# Allow from 1 to 4,294,967,295 on-demand Pi processes at once.
pi--sessions_max = Concurrent Pi sessions
