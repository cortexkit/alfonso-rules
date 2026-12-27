glance_from = { $home ->
    [unnamed] Depuis l’ordinateur
   *[other] Depuis { $home }
}
glance_media = { $fonso ->
    [unnamed] { $cost } · Un Fonso : « { $output } »
   *[other] { $cost } · { $fonso } : « { $output } »
}
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · Un Fonso
   *[other] { $cost } · { $fonso }
}
glance_recovery_file = Créer un fichier de récupération avec clé d’accès
glance_spending = Limite de dépenses atteinte.
glance_unreadable = Cette version d’Alfonso ne peut pas lire cette demande.
module_asks = { $module ->
    [aft] « { -agent-foundational-toolkit } » vous demande
    [astrocyte] « { -spending-tracker } » vous demande
    [basal] « { -automations } » vous demande
    [broca] « { -model-runner } » vous demande
    [callosum] « { -connected-devices } » vous demande
    [cerebellum] « { -browser-and-computer-use } » vous demande
    [cingulate] « { -approvals } » vous demande
    [ckbus] « { -message-bus } » vous demande
    [claustrum] « { -credential-vault } » vous demande
    [colliculus] « { -voice-and-media } » vous demande
    [core] { -cortexkit } vous demande
    [engram] « { -backup-and-restore } » vous demande
    [entorhinal] « { -fonsos-and-projects } » vous demande
    [fusiform] « { -model-catalog } » vous demande
    [inspect] « { -process-inspector } » vous demande
    [insula] « { -usage-limits } » vous demande
    [magic_context] « { -context-and-memory-manager } » vous demande
    [motor] « { -remote-builds } » vous demande
    [nats_hub] « { -message-bus-hub } » vous demande
    [nats_server] « { -message-bus-server } » vous demande
    [occipital] « { -chat-views } » vous demande
   *[other_service] { -unnamed-service(form: "first") } vous demande
    [plexus] « { -service-connections } » vous demande
    [prefrontal] « { -agent-coordination } » vous demande
    [striatum] « { -ai-model-routing } » vous demande
    [mcp] « { -mcp-gateway } » vous demande
    [synapse] « { -local-ai-engine } » vous demande
    [thalamus] « { -third-party-harnesses } » vous demande
    [wernicke] « { -chat-bots } » vous demande
}
