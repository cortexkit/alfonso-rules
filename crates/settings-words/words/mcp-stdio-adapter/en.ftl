# The settings of the MCP Gateway for servers of others. MCP is a name.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Third-party MCP servers available to the adapter.
servers = Servers

# Heading for the settings of one server.
servers--any = Server

# What the server may do on the computer: everything the person may, or write only to some folders, and with the internet or without.
servers--any--access = Access

# What the program gets behind its name when it starts, as in a command.
servers--any--args = Arguments

# Whether CortexKit remembers which tools the server has, so that it needn’t ask each time.
servers--any--cache_tools_list = Cache tool list

# The program that is the server.
servers--any--command = Program

# The folder in which the program starts.
servers--any--cwd = Working folder

# How long the server may take for one request. Zero means the usual time.
servers--any--deadline_ms = Time limit for a request (milliseconds)

# The name before Local MCP Servers 0.12.17. Remove it when nobody has an older version any more.
servers--any--deadline_ms---older = Request deadline (ms)

# Keeps this server from starting without deleting its settings.
servers--any--disabled = Disabled

# Environment variables that the program gets when it starts.
servers--any--env = Environment

# Heading for one environment variable.
servers--any--env--any = Variable

# The variable gets its value from the vault, from this entry.
servers--any--env--any--credential_ref = Vault credential

# What stands in the variable, if it isn’t secret.
servers--any--env--any--value = Value

# The folders to which the server may write when “Access” allows only some.
servers--any--folders = Folders it may write to

# The name before Local MCP Servers 0.12.17. Remove it when nobody has an older version any more.
servers--any--folders---older = Folders

# How large one reply of the server may be.
servers--any--frame_ceiling_bytes = Largest reply (bytes)

# A server that nobody has used for this long is stopped. Zero means the usual time.
servers--any--idle_ttl_ms = Stop when idle for (milliseconds)

# The name before Local MCP Servers 0.12.17. Remove it when nobody has an older version any more.
servers--any--idle_ttl_ms---older = Idle stop (ms)
