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
glance_settings = Modification des réglages de CortexKit

glance_spending = Limite de dépenses atteinte.
glance_unreadable = Cette version d’Alfonso ne peut pas lire cette demande.
module_asks = { $module ->
    [aft] Demande présentée par « { -agent-foundational-toolkit } »
    [astrocyte] Demande présentée par « { -spending-tracker } »
    [basal] Demande présentée par « { -automations } »
    [broca] Demande présentée par « { -model-runner } »
    [callosum] Demande présentée par « { -connected-devices } »
    [cerebellum] Demande présentée par « { -browser-and-computer-use } »
    [cingulate] Demande présentée par « { -approvals } »
    [ckbus] Demande présentée par « { -message-bus } »
    [claustrum] Demande présentée par « { -credential-vault } »
    [colliculus] Demande présentée par « { -voice-and-media } »
    [core] Demande présentée par { -cortexkit }
    [engram] Demande présentée par « { -backup-and-restore } »
    [entorhinal] Demande présentée par « { -fonsos-and-projects } »
    [fusiform] Demande présentée par « { -model-catalog } »
    [inspect] Demande présentée par « { -process-inspector } »
    [insula] Demande présentée par « { -usage-limits } »
    [magic_context] Demande présentée par « { -context-and-memory-manager } »
    [motor] Demande présentée par « { -remote-builds } »
    [nats_hub] Demande présentée par « { -message-bus-hub } »
    [nats_server] Demande présentée par « { -message-bus-server } »
    [occipital] Demande présentée par « { -chat-views } »
   *[other_service] Demande présentée par { -unnamed-service(form: "inside") }
    [plexus] Demande présentée par « { -service-connections } »
    [prefrontal] Demande présentée par « { -agent-coordination } »
    [striatum] Demande présentée par « { -ai-model-routing } »
    [mcp] Demande présentée par « { -mcp-gateway } »
    [synapse] Demande présentée par « { -local-ai-engine } »
    [thalamus] Demande présentée par « { -third-party-harnesses } »
    [wernicke] Demande présentée par « { -chat-bots } »
}
