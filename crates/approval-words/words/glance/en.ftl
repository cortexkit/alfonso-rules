### Words for the list of approvals.
### A row names the request, not the result of performing it. Its requester, the asking computer and where the answer counts can be different.

# Requester label above a list row when the computer itself asks, not the scope line showing where permission counts.
# $home: computer that asked, e.g. studio, or unnamed.
glance_from = { $home ->
    [unnamed] From the computer
   *[other] From { $home }
}

# Main line for a typed media request in the approvals list. Put cost first so it survives truncation.
# $cost: complete cost label, e.g. “Cost: $0.04” or “Estimate: $0.04 · To reserve: $0.05”; not a cap.
# $fonso: Juniper or unnamed; $output: quoted requested output, e.g. “one 10-second video”, not a finished result.
glance_media = { $fonso ->
    [unnamed] { $cost } · A Fonso: “{ $output }”
   *[other] { $cost } · { $fonso }: “{ $output }”
}

# Same main line when the output description cannot be shown; don't infer a kind or quantity.
# $cost: complete cost label, e.g. “Cost: $0.04”; $fonso: Juniper or unnamed.
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · A Fonso
   *[other] { $cost } · { $fonso }
}

# Main line of a list row asking to make a recovery passkey file. It has not been made by the act of asking.
glance_recovery_file = Make a recovery passkey file

# Main line of a list row for a settings change. The list knows neither how many settings nor whether a file was changed already.
glance_settings = A change to CortexKit’s settings

# Main line for a spending-limit card when the list does not have a typed amount. Do not add a cost or an allowance.
glance_spending = Spending limit reached.

# Main line in the list when the app cannot safely describe a request. Don't infer its contents or say it was declined.
glance_unreadable = This version of Alfonso can’t read this request.

# Requester label above a list row when a CortexKit part issued a signed record.
# $module: issuing part, e.g. Usage Limits, or an unrecognized service. The issuer is not necessarily the holder getting permission.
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
