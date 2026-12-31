# The settings of Automations: what a Fonso does by itself, at a time or when something happens.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for which automations may start without asking the person.
flow_install = Automation approvals

# Websites that an automation may reach without asking first. Every other website needs the person’s approval.
flow_install--net_hosts = Websites reachable without approval

# Beside the safety levels careful and locked: what the level means for “Websites reachable without approval”.
flow_install--net_hosts---safety-careful = Automations need your approval to reach any website.

# Whether the person is asked before the automations start that belong to a Fonso’s persona, within a fixed limit.
flow_install--persona = Persona automations

# A choice of “Persona automations”.
flow_install--persona---choice-allow = Don’t ask

# A choice of “Persona automations”.
flow_install--persona---choice-ask = Ask me first

# Beside the safety levels balanced, careful and open: what the level means for “Persona automations”.
flow_install--persona---safety-balanced = Persona automations can start without asking you, up to a limit.

# Beside the safety level locked: what the level means for “Persona automations”.
flow_install--persona---safety-locked = Persona automations need your approval to start.

# Whether a Fonso asks before it starts an automation that reports only to this Fonso itself.
flow_install--self = Own automations

# A choice of “Own automations”.
flow_install--self---choice-allow = Don’t ask

# A choice of “Own automations”.
flow_install--self---choice-ask = Ask me first

# Beside the safety levels balanced, careful and open: what the level means for “Own automations”.
flow_install--self---safety-balanced = Automations that report only to their creator can start without asking you.

# Beside the safety level locked: what the level means for “Own automations”.
flow_install--self---safety-locked = Automations that report only to their creator need your approval to start.

# Whether a Fonso asks you before it starts an automation that reports to the Fonsos of its workspace.
flow_install--workspace = Workspace automations

# A choice of “Workspace automations”.
flow_install--workspace---choice-allow = Don’t ask

# A choice of “Workspace automations”.
flow_install--workspace---choice-ask = Ask me first

# Beside the safety levels balanced and open: what the level means for “Workspace automations”.
flow_install--workspace---safety-balanced = A Fonso can start workspace automations without asking you.

# Beside the safety levels careful and locked: what the level means for “Workspace automations”.
flow_install--workspace---safety-careful = A Fonso asks before starting a workspace automation.
