# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = Agent Coordination
-agent-foundational-toolkit = Agent Foundational Toolkit
-ai-model-routing = AI Model Routing
-approvals = Approvals
-automations = Automations
-backup-and-restore = Backup and Restore
-browser-and-computer-use = Browser and Computer Use
-chat-bots = Chat Bots
-chat-views = Chat Views
-connected-devices = Connected Devices
-context-and-memory-manager = Context and Memory Manager
-cortexkit = CortexKit
-credential-vault = Credential Vault
-fonsos-and-projects = Fonsos and Projects
-local-ai-engine = Local AI Engine
-mcp-gateway = MCP Gateway
-message-bus = Message Bus
-message-bus-hub = Message Bus Hub
-message-bus-server = Message Bus Server
-model-catalog = Model Catalog
-model-runner = Model Runner
-process-inspector = Process Inspector
-remote-builds = Remote Builds
-service-connections = Service Connections
-spending-tracker = Spending Tracker
-third-party-harnesses = Third-Party Harnesses
-usage-limits = Usage Limits
-voice-and-media = Voice and Media

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] this phone
    [iphone] this iPhone
    [ipad] this iPad
   *[computer] this computer
}

# Value after “with” on buttons such as “Allow all 3 with Face ID”. $word: the identity check expected after the tap.
# The icon and then_verify choices have full separate button forms (“… then verify it’s you”); their terms are only a fallback.
-check-method = { $word ->
    [icon] the system check
    [fingerprint] your fingerprint
    [face] your face
    [screen_lock] your screen lock
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] your password
   *[then_verify] the system check
}

# The same device at the start of a sentence.
-this-device-first = { $word ->
    [android_phone] This phone
    [iphone] This iPhone
    [ipad] This iPad
   *[computer] This computer
}
