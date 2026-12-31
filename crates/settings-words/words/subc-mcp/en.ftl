# The settings of the MCP Gateway: apps such as Claude Code use CortexKit’s tools through it. MCP is a name.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for settings that count only for one app, such as Claude Code.
harness = App overlays

# Heading for the settings that count only for one app, such as Claude Code.
harness--any = App

# Which groups of an app’s own tools are taken away, because CortexKit’s tools do that work.
harness--any--replace_groups = App tools that CortexKit replaces

# The name before MCP Gateway 0.2.75. Remove it when nobody has an older version any more.
harness--any--replace_groups---older = Groups to replace

# Heading for the ready-made prompts that apps can show.
prompts = Prompts

# Whether apps show a ready-made prompt that has no setting of its own.
prompts--default_enabled = Show prompts by default

# Settings for single ready-made prompts, by their names.
prompts--overrides = Prompt overrides

# Heading for one ready-made prompt.
prompts--overrides--any = Prompt

# Whether apps show this ready-made prompt.
prompts--overrides--any--enabled = Show

# Settings for the parts that provide tools, by their ids.
providers = Providers

# Heading for one part that provides tools.
providers--any = Provider

# Whether apps get the tools of this provider.
providers--any--enabled = Enabled

# What stands in front of the names of this provider’s tools, so that two tools never have the same name.
providers--any--namespace = Tool name prefix

# Heading for the tools of one provider.
providers--any--tools = Tools

# Whether apps get a tool that has no setting of its own.
providers--any--tools--default_enabled = Expose tools by default

# Settings for single tools, by their names.
providers--any--tools--overrides = Tool overrides

# Heading for one tool.
providers--any--tools--overrides--any = Tool

# The person’s own words in place of what the provider says about the tool. A model reads them.
providers--any--tools--overrides--any--description = Description

# Whether apps get this tool.
providers--any--tools--overrides--any--enabled = Offer to apps

# The name before MCP Gateway 0.2.75. Remove it when nobody has an older version any more.
providers--any--tools--overrides--any--enabled---older = Expose

# What happens when an app uses the tool: CortexKit passes it on to the provider, or only says that it was received.
providers--any--tools--overrides--any--mode = What happens when it is used

# The name before MCP Gateway 0.2.75. Remove it when nobody has an older version any more.
providers--any--tools--overrides--any--mode---older = Call handling

# Whether an app sees this tool from the beginning, also when it has to search for the others.
providers--any--tools--overrides--any--upfront = Show before search

# When a change of the settings reaches the apps that are connected already.
refresh = When changes apply

# Whether apps see all tools at once, or find them by a search.
surface_mode = Tool exposure
