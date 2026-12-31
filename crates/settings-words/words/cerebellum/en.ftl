# The settings of Browser and Computer Use: a Fonso uses websites and apps. “Browse”, “Edit” and “Full site access” are names of how much it may do on a website, and they’re the same on the cards.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for how much one approval allows.
approvals = Approvals

# Former setting. Approvals decides now whether approving needs a check; this value counts only with an older version of Approvals. Not in the pages of settings; only a card shows it.
approvals--device_check = Verify it’s you for approvals

# Choose how much access to offer when a Fonso asks to use a website.
approvals--website_access = Website access per approval

# A choice of “Website access per approval”. One approval covers lasting changes and submitting forms, including sign-in and payment forms.
approvals--website_access---choice-full_site = Full site access

# A choice of “Website access per approval”. Ask for Browse, Edit or Full site access as needed.
approvals--website_access---choice-by_level = Ask by level

# Beside the safety levels balanced and open: what the level means for “Website access per approval”.
approvals--website_access---safety-balanced = One approval gives Full site access on named sites

# Beside the safety levels careful and locked: what the level means for “Website access per approval”.
approvals--website_access---safety-careful = Approve Browse, Edit or Full site access as needed

# Heading for the browser that a Fonso has for itself, apart from the person’s own.
browser = Fonso browser

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
browser--browser_exit_observation_deadline_ms = Browser exit check time limit

# After so many minutes in which nothing happens in it, the browser of a Fonso closes.
browser--browser_idle_timeout_minutes = Close an unused browser after (minutes)

# The name before Browser and Computer Use 0.5.0. Remove it when nobody has an older version any more.
browser--browser_idle_timeout_minutes---older = Close an unused browser after

# Former setting, replaced by the minutes setting. Used, rounded up to whole minutes, only when the minutes setting is not set. Not in the pages of settings; only a card shows it.
browser--browser_idle_timeout_ms = Close an unused browser after (milliseconds)

# Legacy browser program path, retained for settings validation only. Not in the pages of settings; only a card shows it.
browser--executable_path = Browser program

# Legacy browser program identity, retained for settings validation only. Not in the pages of settings; only a card shows it.
browser--expected_identity = Expected browser identity

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
browser--launch_handshake_deadline_ms = Browser start time limit

# Whether each Fonso gets a browser of its own when it needs one, apart from the person’s. It uses the Google Chrome of this computer.
browser--mode = Own browser for each Fonso

# The name before Browser and Computer Use 0.5.0. Remove it when nobody has an older version any more.
browser--mode---older = Fonso browser

# A choice of “Own browser for each Fonso”.
browser--mode---choice-automatic = Automatic

# A choice of “Own browser for each Fonso”.
browser--mode---choice-off = Off

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
browser--navigation_settle_deadline_ms = Page load time limit

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
browser--termination_grace_period_ms = Browser close time limit

# Choose whether one approval covers public websites or each website asks separately.
browser--website_approval = Website approval

# Beside the safety levels balanced, careful and locked: what the level means for “Website approval”.
browser--website_approval---safety-balanced = Each new website asks you

# Beside the safety level open: what the level means for “Website approval”.
browser--website_approval---safety-open = All public websites up to Edit; Full site access only on named sites

# Heading for how a Fonso works in the apps of this computer, with a mouse and a keyboard.
computer_use = Desktop control

# Show the Fonso’s cursor and preview while it works in an app.
computer_use--agent_cursor = Show the Fonso’s cursor

# Choose whether each app asks or signed apps are allowed without asking. Terminal apps always ask.
computer_use--app_approval = App approval

# Beside the safety levels balanced, careful and locked: what the level means for “App approval”.
computer_use--app_approval---safety-balanced = Each new app asks you

# Beside the safety level open: what the level means for “App approval”.
computer_use--app_approval---safety-open = Signed apps don’t ask

# Whether work in apps stays in the background or brings them to the front.
computer_use--app_use = How apps are used

# Sends a notice to the person’s phone when macOS waits for an answer and nobody sits at the Mac.
computer_use--permission_notices = Tell you when your Mac asks for a permission

# Whether the person is asked each time, or once for 30 minutes, before a Fonso uses the person’s own mouse in an app.
computer_use--takeover_approval = Approval for using your mouse

# The name before Browser and Computer Use 0.5.0. Remove it when nobody has an older version any more.
computer_use--takeover_approval---older = Takeover approval

# Beside the safety levels balanced, careful and open: what the level means for “Approval for using your mouse”.
computer_use--takeover_approval---safety-balanced = One approval allows use of your mouse in an app for 30 minutes

# Beside the safety level locked: what the level means for “Approval for using your mouse”.
computer_use--takeover_approval---safety-locked = Each use of your mouse asks you

# Heading for how the browser and the apps are watched, so that something stuck is noticed. Not in the pages of settings; only a card shows it.
health = Health checks

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
health--dispatch_heartbeat_stale_ms = Report a stuck action after

# Former setting, now fixed. Kept only so existing settings files still load; its value is ignored. Not in the pages of settings; only a card shows it.
health--queue_age_stale_ms = Report a waiting action after

# Heading for the tabs of the person’s own Chrome that they hand over to a Fonso.
user_browser = Your Chrome tabs

# Choose whether one approval covers public websites in tabs you hand over or each website asks separately.
user_browser--website_approval = Website approval in your Chrome tabs

# Beside the safety levels balanced, careful and locked: what the level means for “Website approval in your Chrome tabs”.
user_browser--website_approval---safety-balanced = Each new website in your Chrome asks you

# Beside the safety level open: what the level means for “Website approval in your Chrome tabs”.
user_browser--website_approval---safety-open = Your Chrome: all public websites up to Edit; Full only on named sites
