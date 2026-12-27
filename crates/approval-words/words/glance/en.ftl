### Words for the list of approvals.
### A row names the request, not the result of performing it. Its requester, the asking computer and where the answer counts can be different.

# Glance from — in the scope or requester above a row in the approval list.
# $home: studio or an unnamed computer.
glance_from = { $home ->
    [unnamed] From the computer
   *[other] From { $home }
}

# Glance media — in the status line below the heading.
# $cost: $0.04; $output: one 10-second video, the description from the request; $fonso: Juniper, or unnamed.
glance_media = { $fonso ->
    [unnamed] { $cost } · A Fonso: “{ $output }”
   *[other] { $cost } · { $fonso }: “{ $output }”
}

# Media row in the approval list when the output description cannot be shown.
# $cost is the label for the estimated cost (for example “About $0.04”); $fonso can be Juniper or unnamed.
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · A Fonso
   *[other] { $cost } · { $fonso }
}

# Glance recovery file — in the status line below the heading.
glance_recovery_file = Make a recovery passkey file

# Glance spending — in the status line below the heading.
glance_spending = Spending limit reached.

# Glance unreadable — in the status line below the heading.
glance_unreadable = This version of Alfonso can’t read this request.

# The requester label in a list when a part of CortexKit filed the request. $module selects the part, such as Usage Limits.
module_asks = { $module ->
    [aft] { -agent-foundational-toolkit } asks
    [astrocyte] { -spending-tracker } asks
    [basal] { -automations } asks
    [broca] { -model-runner } asks
    [callosum] { -connected-devices } asks
    [cerebellum] { -browser-and-computer-use } asks
    [cingulate] { -approvals } asks
    [ckbus] { -message-bus } asks
    [claustrum] { -credential-vault } asks
    [colliculus] { -voice-and-media } asks
    [core] { -cortexkit } asks
    [engram] { -backup-and-restore } asks
    [entorhinal] { -fonsos-and-projects } asks
    [fusiform] { -model-catalog } asks
    [inspect] { -process-inspector } asks
    [insula] { -usage-limits } asks
    [magic_context] { -context-and-memory-manager } asks
    [motor] { -remote-builds } asks
    [nats_hub] { -message-bus-hub } asks
    [nats_server] { -message-bus-server } asks
    [occipital] { -chat-views } asks
   *[other_service] { -unnamed-service } asks
    [plexus] { -service-connections } asks
    [prefrontal] { -agent-coordination } asks
    [striatum] { -ai-model-routing } asks
    [mcp] { -mcp-gateway } asks
    [synapse] { -local-ai-engine } asks
    [thalamus] { -third-party-harnesses } asks
    [wernicke] { -chat-bots } asks
}
