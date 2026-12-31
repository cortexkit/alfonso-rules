# The settings of CortexKit itself: when it asks the person, and how it reaches the internet.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# A protection: the person is asked before a part of CortexKit, a “module”, is started, stopped, restarted or replaced.
confirm_module_control = Ask before restarting or stopping modules

# Beside the safety levels balanced, careful and open: what the level means for “Ask before restarting or stopping modules”.
confirm_module_control---safety-balanced = Restarting or stopping a module doesn’t ask

# Beside the safety level locked: what the level means for “Ask before restarting or stopping modules”.
confirm_module_control---safety-locked = Restarting, stopping or reloading a module asks you

# A protection: the person is asked before CortexKit goes back to the version before an update.
confirm_update_undo = Ask before undoing an update

# Beside the safety levels balanced and open: what the level means for “Ask before undoing an update”.
confirm_update_undo---safety-balanced = Undoing an update doesn’t ask

# Beside the safety levels careful and locked: what the level means for “Ask before undoing an update”.
confirm_update_undo---safety-careful = Undoing an update asks you

# What happens when something dangerous is started in a terminal: the person is asked, or it’s refused and works only in the Alfonso app.
dangerous_from_terminal = Dangerous actions from the terminal

# A choice of “Dangerous actions from the terminal”.
dangerous_from_terminal---choice-prompt = Ask

# A choice of “Dangerous actions from the terminal”.
dangerous_from_terminal---choice-refuse = Refuse, use the Alfonso app

# Beside the safety levels balanced, careful and open: what the level means for “Dangerous actions from the terminal”.
dangerous_from_terminal---safety-balanced = Dangerous actions ask you, from the app or from ck

# Beside the safety level locked: what the level means for “Dangerous actions from the terminal”.
dangerous_from_terminal---safety-locked = Dangerous actions work only from the Alfonso app

# The proxy that CortexKit’s parts use to reach the internet. Some company networks need one. Each part uses a change after its next start. `ck stack restart` restarts them all.
proxy = Proxy

# http:// or socks5://, the proxy’s name or address, and its port, such as http://proxy.example:8080. A name and password can’t be saved here. Leave it empty to use no proxy setting.
proxy--address = Proxy address

# Servers that CortexKit’s parts reach without the proxy, such as intranet.example, .example, 192.0.2.7 or 10.0.0.0/8, with a port if only that one counts. This computer and .local names never use the proxy.
proxy--direct = Servers without the proxy

# Whether questions also show details for experts, such as the checksum of a new program.
question_details = Show technical details in questions

# When the person is asked before small everyday changes, such as another name for a Fonso.
routine_actions = Routine actions

# A choice of “Routine actions”.
routine_actions---choice-no_prompt = Don’t ask

# A choice of “Routine actions”.
routine_actions---choice-app_only = Don’t ask in the Alfonso app

# A choice of “Routine actions”.
routine_actions---choice-prompt = Always ask

# Beside the safety levels balanced and careful: what the level means for “Routine actions”.
routine_actions---safety-balanced = Routine actions like renaming a Fonso ask only outside the Alfonso app

# Beside the safety level locked: what the level means for “Routine actions”.
routine_actions---safety-locked = Routine actions like renaming a Fonso ask you, even in the app

# Beside the safety level open: what the level means for “Routine actions”.
routine_actions---safety-open = Routine actions like renaming a Fonso don’t ask

# When somebody who can’t see the screen uses the Alfonso app with a screen reader: whether they verify that it’s them for each action, or once for 15 minutes.
screen_reader_actions = Screen-reader actions

# A choice of “Screen-reader actions”.
screen_reader_actions---choice-one_check_per_window = Allow one check for 15 minutes

# A choice of “Screen-reader actions”.
screen_reader_actions---choice-check_each_action = Check each action

# Beside the safety levels balanced, careful and open: what the level means for “Screen-reader actions”.
screen_reader_actions---safety-balanced = Screen-reader actions: one check per 15 min in the Alfonso app on this computer

# Beside the safety level locked: what the level means for “Screen-reader actions”.
screen_reader_actions---safety-locked = Every screen-reader action in the Alfonso app on this computer asks you

# When the person is asked before changed settings count.
settings_changes = Settings changes

# A choice of “Settings changes”.
settings_changes---choice-no_prompt = Apply without asking

# A choice of “Settings changes”.
settings_changes---choice-prompt_loosening = Ask when a change loosens a rule

# A choice of “Settings changes”.
settings_changes---choice-prompt_always = Always ask

# Beside the safety level balanced: what the level means for “Settings changes”.
settings_changes---safety-balanced = A settings change that loosens a rule asks you

# Beside the safety levels careful and locked: what the level means for “Settings changes”.
settings_changes---safety-careful = Every settings change asks you

# Beside the safety level open: what the level means for “Settings changes”.
settings_changes---safety-open = Settings changes apply without asking
