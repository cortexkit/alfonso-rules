# The settings of the MCP Gateway: apps such as Claude Code use CortexKit’s tools through it. MCP is a name.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for settings that count only for one app, such as Claude Code.
harness = App overlays

# Heading for the ready-made prompts that apps can show.
prompts = Prompts

# Whether apps show a ready-made prompt that has no setting of its own.
prompts--default_enabled = Show prompts by default

# Settings for single ready-made prompts, by their names.
prompts--overrides = Prompt overrides

# Settings for the parts that provide tools, by their ids.
providers = Providers

# When a change of the settings reaches the apps that are connected already.
refresh = When changes apply

# Whether apps see all tools at once, or find them by a search.
surface_mode = Tool exposure
