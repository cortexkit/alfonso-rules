# The settings of Connected Devices: how the person’s computers and phones find each other and what they may do there.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for the records of who used what on this computer, and how long they are kept.
audit = Audit

# How many days to keep audit records before pruning.
audit--keep_days = Days to keep audit records

# Number of audit records to keep before pruning the oldest records. Not in the pages of settings; only a card shows it.
audit--max_records = Maximum audit records

# Heading for the addresses of the services through which the person’s devices find each other.
cloud = Cloud

# WebSocket base URL used when devices cannot connect directly. Not in the pages of settings; only a card shows it.
cloud--relay_url = Relay URL

# WebSocket URL of the cloud service that coordinates device connections. Not in the pages of settings; only a card shows it.
cloud--service_url = Service URL

# Heading for the connections between the person’s computers and phones.
devices = Devices

# Whether a device can be given access from this computer, too, or only from the Alfonso app.
devices--access_changes_from = Allow device access changes from

# How long one call may take. A “call” is a request from one device to another, not somebody on the phone. Not in the pages of settings; only a card shows it.
devices--call_time_limit_minutes = Call time limit

# How many calls may run at the same time. A “call” is a request from one device to another, not somebody on the phone. Not in the pages of settings; only a card shows it.
devices--calls_at_once = Concurrent calls

# How many hours per device to keep settled change records before pruning. Not in the pages of settings; only a card shows it.
devices--change_records_keep_hours = Hours to keep change records

# Maximum number of change records retained per device. Not in the pages of settings; only a card shows it.
devices--change_records_max = Maximum change records

# Maximum change-record storage per device in megabytes (1,048,576 bytes each). Not in the pages of settings; only a card shows it.
devices--change_records_max_mb = Maximum change-record storage

# A protection: on this computer the person has to verify that it’s them before another computer becomes the message hub. The hub keeps the rooms together.
devices--confirm_hub_change = Verify it’s you to change the message hub

# A protection: on this computer the person has to verify that it’s them before anything of it is shared with other devices.
devices--confirm_sharing_on = Verify it’s you to turn on sharing

# How many things a device may follow at the same time to hear of changes at once. Not in the pages of settings; only a card shows it.
devices--live_watches = Live watches

# Maximum message size in megabytes (1,048,576 bytes each) per device connection. Not in the pages of settings; only a card shows it.
devices--max_message_mb = Maximum message size

# Protect connections between your devices against recordings that a future quantum computer could open. Turn this off only if a device can’t connect after an update.
devices--quantum_safe_link = Quantum-safe connections

# Seconds a device has to resume its connection. Not in the pages of settings; only a card shows it.
devices--reconnect_grace_seconds = Reconnect grace period

# Heading for how other devices reach this computer.
network = Network

# Let other devices on this network discover this computer. The announcement is visible to anyone on the local network. Needs a listen address.
network--announce_on_local_network = Announce on the local network

# IP address and port for incoming device connections. Leave empty to dial out only.
network--listen_address = Listen address

# Ask the router through UPnP to forward the listen port to this computer, so devices outside this network can connect directly. Needs a listen address.
network--router_port_mapping = Router port mapping (UPnP)

# Heading for the use of tools that run on the person’s other computers.
remote_tools = Remote tools

# Let agents on this computer use tools on your other paired computers.
remote_tools--enabled = Use tools on other computers

# Beside the safety level locked: what the level means for “Use tools on other computers”.
remote_tools--enabled---safety-locked = Your tools on other computers are off
