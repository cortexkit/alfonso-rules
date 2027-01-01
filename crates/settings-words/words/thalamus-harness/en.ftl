# The settings of Third-Party Harnesses: programs of others in which a Fonso can run, such as Claude Code.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# How CortexKit runs chats in Antigravity.
antigravity = Antigravity

# Run Antigravity when it is installed.
antigravity--enabled = Run Antigravity

# The person can ask a quick question beside a chat. Whether the answer may look something up with tools that change nothing.
antigravity--fork_tools = Tools for quick questions

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
antigravity--fork_tools---older = Quick-question tools

# Whether answers in OpenCode 2 and Pi go on while this part starts anew or gets an update.
carry_containment = Keep chats running during an update

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
carry_containment---older = Keep hosts across restarts

# How CortexKit runs chats in Claude Code.
claude_code = Claude Code

# Run Claude Code when it is installed.
claude_code--enabled = Run Claude Code

# The person can ask a quick question beside a chat. Whether the answer may look something up with tools that change nothing.
claude_code--fork_tools = Tools for quick questions

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
claude_code--fork_tools---older = Quick-question tools

# How CortexKit runs chats in OpenCode 2.
opencode2 = OpenCode 2

# If an update has to start this program anew, answers that are being written get so much time to finish.
opencode2--drain_max_minutes = Longest wait before a restart (minutes)

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
opencode2--drain_max_minutes---older = Host drain time

# Run OpenCode 2 when it is installed.
opencode2--enabled = Run OpenCode 2

# OpenCode 2 offers only the models of these providers, such as OpenAI. Without this setting it offers all.
opencode2--enabled_providers = AI providers in OpenCode 2

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
opencode2--enabled_providers---older = Enabled providers

# The program starts with these variables. Where CortexKit sets the same one, CortexKit’s value counts.
opencode2--env = Environment variables

# The person can ask a quick question beside a chat. Whether the answer may look something up with tools that change nothing.
opencode2--fork_tools = Tools for quick questions

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
opencode2--fork_tools---older = Quick-question tools

# Whether new workers run in a second OpenCode 2 of their own, so that they don’t slow down the Fonsos.
opencode2--worker_server = Separate OpenCode 2 for workers

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
opencode2--worker_server---older = Separate server for workers

# Heading for how the costs of chats in programs such as Claude Code are counted.
payer = Counting costs

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
payer---older = Session billing declarations

# Programs that tell which account paid for a chat. Spending Tracker waits up to ten minutes for that. The costs of other programs are
# counted, too, and at once, so don’t say that only these count.
payer--declare = Programs that report which account pays

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
payer--declare---older = Declared billing hosts

# Heading for the OpenCode and the Pi that the person uses without a Fonso, and for what CortexKit does in them.
personal_apps = Your own OpenCode and Pi

# Extensions are additions to Pi. These are loaded when Pi works in the background and nobody sees it, for example one that signs in.
personal_apps--any--background_extensions = Extensions for background work

# Whether the model is told how to use the tools with which it remembers things.
personal_apps--any--guidance = Memory guidance

# Agents whose own instructions have one of these marks aren’t told how to use the tools with which a model remembers things.
personal_apps--any--guidance_skip_marks = Marks that skip the memory guidance

# Heading for projects in which something else counts than in all others.
personal_apps--any--projects = Settings for single projects

# For one project: whether the model is told how to use the tools with which it remembers things.
personal_apps--any--projects--any--guidance = Memory guidance

# For one project: agents whose own instructions have one of these marks aren’t told how to use the tools with which a model remembers things.
personal_apps--any--projects--any--guidance_skip_marks = Marks that skip the memory guidance

# How CortexKit runs chats in Pi.
pi = Pi

# If an update has to start this program anew, answers that are being written get so much time to finish.
pi--drain_max_minutes = Longest wait before a restart (minutes)

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
pi--drain_max_minutes---older = Host drain time

# Run Pi when it is installed.
pi--enabled = Run Pi

# The program starts with these variables. Where CortexKit sets the same one, CortexKit’s value counts.
pi--env = Environment variables

# The person can ask a quick question beside a chat. Whether the answer may look something up with tools that change nothing.
pi--fork_tools = Tools for quick questions

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
pi--fork_tools---older = Quick-question tools

# A Pi that had nothing to do for so many minutes is stopped. It starts again with the next message.
pi--idle_stop_minutes = Stop an idle Pi after (minutes)

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
pi--idle_stop_minutes---older = Pi idle timeout

# Each chat in Pi has a Pi of its own. If there are more than this, those that were quiet the longest are stopped until their next message.
pi--sessions_max = Most Pi programs at once

# The name before Third-Party Harnesses 0.1.9. Remove it when nobody has an older version any more.
pi--sessions_max---older = Concurrent Pi sessions
