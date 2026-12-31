# The settings of Chat Bots: people write to a Fonso in Slack or Microsoft Teams.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# The HTTPS base URL of the service that links chat identities to CortexKit accounts. Not in the pages of settings; only a card shows it.
account_service_url = Account service URL

# The CortexKit organization this gateway serves. Not in the pages of settings; only a card shows it.
org = Organization

# The gateway’s account for authenticating to the account service. Not in the pages of settings; only a card shows it.
service_account = Service account

# The vault Ed25519 key used to sign account-service challenges. Not in the pages of settings; only a card shows it.
service_signing_key = Service signing key

# The vault item holding the Slack manager app’s user, bot, and Socket Mode tokens. Not in the pages of settings; only a card shows it.
slack_manager = Slack manager app

# The local port to listen on when a Microsoft Teams bot is registered. Not in the pages of settings; only a card shows it.
teams_port = Microsoft Teams port

# Who can make a Fonso act through a chat bot, by naming it or writing to it. Everybody else gets no answer.
who_can_ask = Who can ask chat bots

# A choice of “Who can ask chat bots”.
who_can_ask---choice-members = Any linked member of your organization

# A choice of “Who can ask chat bots”.
who_can_ask---choice-owner = Only the account this computer is signed into

# Beside the safety levels balanced, careful and open: what the level means for “Who can ask chat bots”.
who_can_ask---safety-balanced = Chat bots answer any linked member of your organization.

# Beside the safety level locked: what the level means for “Who can ask chat bots”.
who_can_ask---safety-locked = Chat bots answer only the account this computer is signed into.
