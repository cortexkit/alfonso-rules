glance_from = { $home ->
    [unnamed] Desde el equipo
   *[other] Desde { $home }
}
glance_media = { $fonso ->
    [unnamed] { $cost } · Un Fonso: «{ $output }»
   *[other] { $cost } · { $fonso }: «{ $output }»
}
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · Un Fonso
   *[other] { $cost } · { $fonso }
}
glance_recovery_file = Crear un archivo de recuperación con llave de acceso
glance_settings = Cambio en los ajustes de CortexKit

glance_spending = Se alcanzó el límite de gasto.
glance_unreadable = Esta versión de Alfonso no puede leer esta solicitud.
module_asks = { $module ->
    [aft] «{ -agent-foundational-toolkit }» pregunta
    [astrocyte] «{ -spending-tracker }» pregunta
    [basal] «{ -automations }» pregunta
    [broca] «{ -model-runner }» pregunta
    [callosum] «{ -connected-devices }» pregunta
    [cerebellum] «{ -browser-and-computer-use }» pregunta
    [cingulate] «{ -approvals }» pregunta
    [ckbus] «{ -message-bus }» pregunta
    [claustrum] «{ -credential-vault }» pregunta
    [colliculus] «{ -voice-and-media }» pregunta
    [core] { -cortexkit } pregunta
    [engram] «{ -backup-and-restore }» pregunta
    [entorhinal] «{ -fonsos-and-projects }» pregunta
    [fusiform] «{ -model-catalog }» pregunta
    [inspect] «{ -process-inspector }» pregunta
    [insula] «{ -usage-limits }» pregunta
    [magic_context] «{ -context-and-memory-manager }» pregunta
    [motor] «{ -remote-builds }» pregunta
    [nats_hub] «{ -message-bus-hub }» pregunta
    [nats_server] «{ -message-bus-server }» pregunta
    [occipital] «{ -chat-views }» pregunta
   *[other_service] { -unnamed-service(case: "a_first") } pregunta
    [plexus] «{ -service-connections }» pregunta
    [prefrontal] «{ -agent-coordination }» pregunta
    [striatum] «{ -ai-model-routing }» pregunta
    [mcp] «{ -mcp-gateway }» pregunta
    [synapse] «{ -local-ai-engine }» pregunta
    [thalamus] «{ -third-party-harnesses }» pregunta
    [wernicke] «{ -chat-bots }» pregunta
}
