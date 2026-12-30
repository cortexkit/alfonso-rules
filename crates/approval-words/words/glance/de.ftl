glance_from = { $home ->
    [unnamed] Vom Computer
   *[other] Von { $home }
}
glance_media = { $fonso ->
    [unnamed] { $cost } · Ein Fonso: „{ $output }“
   *[other] { $cost } · { $fonso }: „{ $output }“
}
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · Ein Fonso
   *[other] { $cost } · { $fonso }
}
glance_recovery_file = Wiederherstellungsdatei mit Passkey erstellen
glance_settings = Änderung an den Einstellungen von CortexKit

glance_spending = Ausgabenlimit erreicht.
glance_unreadable = Diese Version von Alfonso kann diese Anfrage nicht lesen.
module_asks = { $module ->
    [aft] „{ -agent-foundational-toolkit }“ fragt
    [astrocyte] „{ -spending-tracker }“ fragt
    [basal] „{ -automations }“ fragt
    [broca] „{ -model-runner }“ fragt
    [callosum] „{ -connected-devices }“ fragt
    [cerebellum] „{ -browser-and-computer-use }“ fragt
    [cingulate] „{ -approvals }“ fragt
    [ckbus] „{ -message-bus }“ fragt
    [claustrum] Der „{ -credential-vault }“ fragt
    [colliculus] „{ -voice-and-media }“ fragt
    [core] { -cortexkit } fragt
    [engram] „{ -backup-and-restore }“ fragt
    [entorhinal] „{ -fonsos-and-projects }“ fragt
    [fusiform] „{ -model-catalog }“ fragt
    [inspect] „{ -process-inspector }“ fragt
    [insula] „{ -usage-limits }“ fragt
    [magic_context] „{ -context-and-memory-manager }“ fragt
    [motor] „{ -remote-builds }“ fragt
    [nats_hub] „{ -message-bus-hub }“ fragt
    [nats_server] „{ -message-bus-server }“ fragt
    [occipital] „{ -chat-views }“ fragt
   *[other_service] { -unnamed-service(case: "first") } fragt
    [plexus] „{ -service-connections }“ fragt
    [prefrontal] „{ -agent-coordination }“ fragt
    [striatum] „{ -ai-model-routing }“ fragt
    [mcp] „{ -mcp-gateway }“ fragt
    [synapse] „{ -local-ai-engine }“ fragt
    [thalamus] „{ -third-party-harnesses }“ fragt
    [wernicke] „{ -chat-bots }“ fragt
}
