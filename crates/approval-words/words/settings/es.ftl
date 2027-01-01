applies_core = { $home ->
    [unnamed] Se aplica al reiniciarse CortexKit en el equipo
   *[other] Se aplica al reiniciarse CortexKit en { $home }
}
applies_new_chats = Se aplica a los chats nuevos
applies_next = { $module ->
    [aft] Se aplica la próxima vez que se inicie «{ -agent-foundational-toolkit }»
    [astrocyte] Se aplica la próxima vez que se inicie «{ -spending-tracker }»
    [basal] Se aplica la próxima vez que se inicie «{ -automations }»
    [broca] Se aplica la próxima vez que se inicie «{ -model-runner }»
    [callosum] Se aplica la próxima vez que se inicie «{ -connected-devices }»
    [cerebellum] Se aplica la próxima vez que se inicie «{ -browser-and-computer-use }»
    [cingulate] Se aplica la próxima vez que se inicie «{ -approvals }»
    [ckbus] Se aplica la próxima vez que se inicie «{ -message-bus }»
    [claustrum] Se aplica la próxima vez que se inicie «{ -credential-vault }»
    [colliculus] Se aplica la próxima vez que se inicie «{ -voice-and-media }»
    [core] Se aplica la próxima vez que se inicie { -cortexkit }
    [engram] Se aplica la próxima vez que se inicie «{ -backup-and-restore }»
    [entorhinal] Se aplica la próxima vez que se inicie «{ -fonsos-and-projects }»
    [fusiform] Se aplica la próxima vez que se inicie «{ -model-catalog }»
    [inspect] Se aplica la próxima vez que se inicie «{ -process-inspector }»
    [insula] Se aplica la próxima vez que se inicie «{ -usage-limits }»
    [magic_context] Se aplica la próxima vez que se inicie «{ -context-and-memory-manager }»
    [motor] Se aplica la próxima vez que se inicie «{ -remote-builds }»
    [nats_hub] Se aplica la próxima vez que se inicie «{ -message-bus-hub }»
    [nats_server] Se aplica la próxima vez que se inicie «{ -message-bus-server }»
    [occipital] Se aplica la próxima vez que se inicie «{ -chat-views }»
   *[other_service] { $service ->
            [unnamed] Se aplica la próxima vez que se inicie { -unnamed-service(case: "the") }
           *[other] Se aplica la próxima vez que se inicie «{ $service }»
        }
    [plexus] Se aplica la próxima vez que se inicie «{ -service-connections }»
    [prefrontal] Se aplica la próxima vez que se inicie «{ -agent-coordination }»
    [striatum] Se aplica la próxima vez que se inicie «{ -ai-model-routing }»
    [mcp] Se aplica la próxima vez que se inicie «{ -mcp-gateway }»
    [synapse] Se aplica la próxima vez que se inicie «{ -local-ai-engine }»
    [thalamus] Se aplica la próxima vez que se inicie «{ -third-party-harnesses }»
    [wernicke] Se aplica la próxima vez que se inicie «{ -chat-bots }»
}
applies_now = Se aplica de inmediato
applies_reconnect = { $module ->
    [aft] Se aplica cuando «{ -agent-foundational-toolkit }» vuelva a conectarse
    [astrocyte] Se aplica cuando «{ -spending-tracker }» vuelva a conectarse
    [basal] Se aplica cuando «{ -automations }» vuelva a conectarse
    [broca] Se aplica cuando «{ -model-runner }» vuelva a conectarse
    [callosum] Se aplica cuando «{ -connected-devices }» vuelva a conectarse
    [cerebellum] Se aplica cuando «{ -browser-and-computer-use }» vuelva a conectarse
    [cingulate] Se aplica cuando «{ -approvals }» vuelva a conectarse
    [ckbus] Se aplica cuando «{ -message-bus }» vuelva a conectarse
    [claustrum] Se aplica cuando «{ -credential-vault }» vuelva a conectarse
    [colliculus] Se aplica cuando «{ -voice-and-media }» vuelva a conectarse
    [core] Se aplica cuando { -cortexkit } vuelva a conectarse
    [engram] Se aplica cuando «{ -backup-and-restore }» vuelva a conectarse
    [entorhinal] Se aplica cuando «{ -fonsos-and-projects }» vuelva a conectarse
    [fusiform] Se aplica cuando «{ -model-catalog }» vuelva a conectarse
    [inspect] Se aplica cuando «{ -process-inspector }» vuelva a conectarse
    [insula] Se aplica cuando «{ -usage-limits }» vuelva a conectarse
    [magic_context] Se aplica cuando «{ -context-and-memory-manager }» vuelva a conectarse
    [motor] Se aplica cuando «{ -remote-builds }» vuelva a conectarse
    [nats_hub] Se aplica cuando «{ -message-bus-hub }» vuelva a conectarse
    [nats_server] Se aplica cuando «{ -message-bus-server }» vuelva a conectarse
    [occipital] Se aplica cuando «{ -chat-views }» vuelva a conectarse
   *[other_service] { $service ->
            [unnamed] Se aplica cuando { -unnamed-service(case: "the") } vuelva a conectarse
           *[other] Se aplica cuando «{ $service }» vuelva a conectarse
        }
    [plexus] Se aplica cuando «{ -service-connections }» vuelva a conectarse
    [prefrontal] Se aplica cuando «{ -agent-coordination }» vuelva a conectarse
    [striatum] Se aplica cuando «{ -ai-model-routing }» vuelva a conectarse
    [mcp] Se aplica cuando «{ -mcp-gateway }» vuelva a conectarse
    [synapse] Se aplica cuando «{ -local-ai-engine }» vuelva a conectarse
    [thalamus] Se aplica cuando «{ -third-party-harnesses }» vuelva a conectarse
    [wernicke] Se aplica cuando «{ -chat-bots }» vuelva a conectarse
}
applies_restart = { $module ->
    [aft] Se aplica cuando «{ -agent-foundational-toolkit }» se reinicie
    [astrocyte] Se aplica cuando «{ -spending-tracker }» se reinicie
    [basal] Se aplica cuando «{ -automations }» se reinicie
    [broca] Se aplica cuando «{ -model-runner }» se reinicie
    [callosum] Se aplica cuando «{ -connected-devices }» se reinicie
    [cerebellum] Se aplica cuando «{ -browser-and-computer-use }» se reinicie
    [cingulate] Se aplica cuando «{ -approvals }» se reinicie
    [ckbus] Se aplica cuando «{ -message-bus }» se reinicie
    [claustrum] Se aplica cuando «{ -credential-vault }» se reinicie
    [colliculus] Se aplica cuando «{ -voice-and-media }» se reinicie
    [core] Se aplica cuando { -cortexkit } se reinicie
    [engram] Se aplica cuando «{ -backup-and-restore }» se reinicie
    [entorhinal] Se aplica cuando «{ -fonsos-and-projects }» se reinicie
    [fusiform] Se aplica cuando «{ -model-catalog }» se reinicie
    [inspect] Se aplica cuando «{ -process-inspector }» se reinicie
    [insula] Se aplica cuando «{ -usage-limits }» se reinicie
    [magic_context] Se aplica cuando «{ -context-and-memory-manager }» se reinicie
    [motor] Se aplica cuando «{ -remote-builds }» se reinicie
    [nats_hub] Se aplica cuando «{ -message-bus-hub }» se reinicie
    [nats_server] Se aplica cuando «{ -message-bus-server }» se reinicie
    [occipital] Se aplica cuando «{ -chat-views }» se reinicie
   *[other_service] { $service ->
            [unnamed] Se aplica cuando { -unnamed-service(case: "the") } se reinicie
           *[other] Se aplica cuando «{ $service }» se reinicie
        }
    [plexus] Se aplica cuando «{ -service-connections }» se reinicie
    [prefrontal] Se aplica cuando «{ -agent-coordination }» se reinicie
    [striatum] Se aplica cuando «{ -ai-model-routing }» se reinicie
    [mcp] Se aplica cuando «{ -mcp-gateway }» se reinicie
    [synapse] Se aplica cuando «{ -local-ai-engine }» se reinicie
    [thalamus] Se aplica cuando «{ -third-party-harnesses }» se reinicie
    [wernicke] Se aplica cuando «{ -chat-bots }» se reinicie
}
applies_unknown = No se sabe cuándo se aplica
changed_by = { $asker ->
    [worker] { $fonso ->
        [unnamed] Modificado por un agente auxiliar de un Fonso
       *[other] Modificado por un agente auxiliar de { $fonso }
    }
    [quick] Modificado en un chat rápido
   *[other] { $fonso ->
        [unnamed] Modificado por un Fonso
       *[other] Modificado por { $fonso }
    }
}
changed_others = También lo modificó una persona u otro programa.
changed_unknown = No se sabe quién lo modificó.
changed_while = { $asker ->
    [worker] { $fonso ->
        [unnamed] Se modificó mientras se ejecutaba un comando de un agente auxiliar de un Fonso.
       *[other] Se modificó mientras se ejecutaba un comando de un agente auxiliar de { $fonso }.
    }
    [quick] Se modificó mientras se ejecutaba un comando de un chat rápido.
   *[other] { $fonso ->
        [unnamed] Se modificó mientras se ejecutaba un comando de un Fonso.
       *[other] Se modificó mientras se ejecutaba un comando de { $fonso }.
    }
}
changed_wrote = { $asker ->
    [worker] El agente auxiliar escribió: «{ $text }»
    [quick] El chat rápido escribió: «{ $text }»
   *[other] { $fonso ->
        [unnamed] Un Fonso escribió: «{ $text }»
       *[other] { $fonso } escribió: «{ $text }»
    }
}
effect_core = { $home ->
    [unnamed] Se reinicia CortexKit en el equipo
   *[other] Se reinicia CortexKit en { $home }
}
effect_goes_back = Los ajustes vuelven a una versión anterior.
effect_matches = Después, el equipo aplica los ajustes nuevos. Para ello, puede que algunas partes de CortexKit se inicien, se detengan o se reinicien.
effect_reconnect = { $module ->
    [aft] Las conexiones abiertas de «{ -agent-foundational-toolkit }» se cierran y se vuelven a abrir.
    [astrocyte] Las conexiones abiertas de «{ -spending-tracker }» se cierran y se vuelven a abrir.
    [basal] Las conexiones abiertas de «{ -automations }» se cierran y se vuelven a abrir.
    [broca] Las conexiones abiertas de «{ -model-runner }» se cierran y se vuelven a abrir.
    [callosum] Las conexiones abiertas de «{ -connected-devices }» se cierran y se vuelven a abrir.
    [cerebellum] Las conexiones abiertas de «{ -browser-and-computer-use }» se cierran y se vuelven a abrir.
    [cingulate] Las conexiones abiertas de «{ -approvals }» se cierran y se vuelven a abrir.
    [ckbus] Las conexiones abiertas de «{ -message-bus }» se cierran y se vuelven a abrir.
    [claustrum] Las conexiones abiertas de «{ -credential-vault }» se cierran y se vuelven a abrir.
    [colliculus] Las conexiones abiertas de «{ -voice-and-media }» se cierran y se vuelven a abrir.
    [core] Las conexiones abiertas de { -cortexkit } se cierran y se vuelven a abrir.
    [engram] Las conexiones abiertas de «{ -backup-and-restore }» se cierran y se vuelven a abrir.
    [entorhinal] Las conexiones abiertas de «{ -fonsos-and-projects }» se cierran y se vuelven a abrir.
    [fusiform] Las conexiones abiertas de «{ -model-catalog }» se cierran y se vuelven a abrir.
    [inspect] Las conexiones abiertas de «{ -process-inspector }» se cierran y se vuelven a abrir.
    [insula] Las conexiones abiertas de «{ -usage-limits }» se cierran y se vuelven a abrir.
    [magic_context] Las conexiones abiertas de «{ -context-and-memory-manager }» se cierran y se vuelven a abrir.
    [motor] Las conexiones abiertas de «{ -remote-builds }» se cierran y se vuelven a abrir.
    [nats_hub] Las conexiones abiertas de «{ -message-bus-hub }» se cierran y se vuelven a abrir.
    [nats_server] Las conexiones abiertas de «{ -message-bus-server }» se cierran y se vuelven a abrir.
    [occipital] Las conexiones abiertas de «{ -chat-views }» se cierran y se vuelven a abrir.
   *[other_service] { $service ->
            [unnamed] Las conexiones abiertas { -unnamed-service(case: "of_the") } se cierran y se vuelven a abrir.
           *[other] Las conexiones abiertas de «{ $service }» se cierran y se vuelven a abrir.
        }
    [plexus] Las conexiones abiertas de «{ -service-connections }» se cierran y se vuelven a abrir.
    [prefrontal] Las conexiones abiertas de «{ -agent-coordination }» se cierran y se vuelven a abrir.
    [striatum] Las conexiones abiertas de «{ -ai-model-routing }» se cierran y se vuelven a abrir.
    [mcp] Las conexiones abiertas de «{ -mcp-gateway }» se cierran y se vuelven a abrir.
    [synapse] Las conexiones abiertas de «{ -local-ai-engine }» se cierran y se vuelven a abrir.
    [thalamus] Las conexiones abiertas de «{ -third-party-harnesses }» se cierran y se vuelven a abrir.
    [wernicke] Las conexiones abiertas de «{ -chat-bots }» se cierran y se vuelven a abrir.
}
effect_restart = { $module ->
    [aft] Se reinicia «{ -agent-foundational-toolkit }»
    [astrocyte] Se reinicia «{ -spending-tracker }»
    [basal] Se reinicia «{ -automations }»
    [broca] Se reinicia «{ -model-runner }»
    [callosum] Se reinicia «{ -connected-devices }»
    [cerebellum] Se reinicia «{ -browser-and-computer-use }»
    [cingulate] Se reinicia «{ -approvals }»
    [ckbus] Se reinicia «{ -message-bus }»
    [claustrum] Se reinicia «{ -credential-vault }»
    [colliculus] Se reinicia «{ -voice-and-media }»
    [core] Se reinicia { -cortexkit }
    [engram] Se reinicia «{ -backup-and-restore }»
    [entorhinal] Se reinicia «{ -fonsos-and-projects }»
    [fusiform] Se reinicia «{ -model-catalog }»
    [inspect] Se reinicia «{ -process-inspector }»
    [insula] Se reinicia «{ -usage-limits }»
    [magic_context] Se reinicia «{ -context-and-memory-manager }»
    [motor] Se reinicia «{ -remote-builds }»
    [nats_hub] Se reinicia «{ -message-bus-hub }»
    [nats_server] Se reinicia «{ -message-bus-server }»
    [occipital] Se reinicia «{ -chat-views }»
   *[other_service] { $service ->
            [unnamed] Se reinicia { -unnamed-service(case: "the") }
           *[other] Se reinicia «{ $service }»
        }
    [plexus] Se reinicia «{ -service-connections }»
    [prefrontal] Se reinicia «{ -agent-coordination }»
    [striatum] Se reinicia «{ -ai-model-routing }»
    [mcp] Se reinicia «{ -mcp-gateway }»
    [synapse] Se reinicia «{ -local-ai-engine }»
    [thalamus] Se reinicia «{ -third-party-harnesses }»
    [wernicke] Se reinicia «{ -chat-bots }»
}
effect_together = { $module ->
    [aft] Todos los ajustes nuevos de «{ -agent-foundational-toolkit }» se aplican a la vez.
    [astrocyte] Todos los ajustes nuevos de «{ -spending-tracker }» se aplican a la vez.
    [basal] Todos los ajustes nuevos de «{ -automations }» se aplican a la vez.
    [broca] Todos los ajustes nuevos de «{ -model-runner }» se aplican a la vez.
    [callosum] Todos los ajustes nuevos de «{ -connected-devices }» se aplican a la vez.
    [cerebellum] Todos los ajustes nuevos de «{ -browser-and-computer-use }» se aplican a la vez.
    [cingulate] Todos los ajustes nuevos de «{ -approvals }» se aplican a la vez.
    [ckbus] Todos los ajustes nuevos de «{ -message-bus }» se aplican a la vez.
    [claustrum] Todos los ajustes nuevos de «{ -credential-vault }» se aplican a la vez.
    [colliculus] Todos los ajustes nuevos de «{ -voice-and-media }» se aplican a la vez.
    [core] Todos los ajustes nuevos de { -cortexkit } se aplican a la vez.
    [engram] Todos los ajustes nuevos de «{ -backup-and-restore }» se aplican a la vez.
    [entorhinal] Todos los ajustes nuevos de «{ -fonsos-and-projects }» se aplican a la vez.
    [fusiform] Todos los ajustes nuevos de «{ -model-catalog }» se aplican a la vez.
    [inspect] Todos los ajustes nuevos de «{ -process-inspector }» se aplican a la vez.
    [insula] Todos los ajustes nuevos de «{ -usage-limits }» se aplican a la vez.
    [magic_context] Todos los ajustes nuevos de «{ -context-and-memory-manager }» se aplican a la vez.
    [motor] Todos los ajustes nuevos de «{ -remote-builds }» se aplican a la vez.
    [nats_hub] Todos los ajustes nuevos de «{ -message-bus-hub }» se aplican a la vez.
    [nats_server] Todos los ajustes nuevos de «{ -message-bus-server }» se aplican a la vez.
    [occipital] Todos los ajustes nuevos de «{ -chat-views }» se aplican a la vez.
   *[other_service] { $service ->
            [unnamed] Todos los ajustes nuevos { -unnamed-service(case: "of_the") } se aplican a la vez.
           *[other] Todos los ajustes nuevos de «{ $service }» se aplican a la vez.
        }
    [plexus] Todos los ajustes nuevos de «{ -service-connections }» se aplican a la vez.
    [prefrontal] Todos los ajustes nuevos de «{ -agent-coordination }» se aplican a la vez.
    [striatum] Todos los ajustes nuevos de «{ -ai-model-routing }» se aplican a la vez.
    [mcp] Todos los ajustes nuevos de «{ -mcp-gateway }» se aplican a la vez.
    [synapse] Todos los ajustes nuevos de «{ -local-ai-engine }» se aplican a la vez.
    [thalamus] Todos los ajustes nuevos de «{ -third-party-harnesses }» se aplican a la vez.
    [wernicke] Todos los ajustes nuevos de «{ -chat-bots }» se aplican a la vez.
}
effect_waits_core = { $home ->
    [unnamed] No se aplica hasta que CortexKit se reinicie en el equipo.
   *[other] No se aplica hasta que CortexKit se reinicie en { $home }.
}
effect_waits_start = { $module ->
    [aft] «{ -agent-foundational-toolkit }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [astrocyte] «{ -spending-tracker }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [basal] «{ -automations }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [broca] «{ -model-runner }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [callosum] «{ -connected-devices }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [cerebellum] «{ -browser-and-computer-use }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [cingulate] «{ -approvals }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [ckbus] «{ -message-bus }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [claustrum] «{ -credential-vault }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [colliculus] «{ -voice-and-media }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [core] { -cortexkit } no está en marcha, así que esto no se aplica hasta que se inicie.
    [engram] «{ -backup-and-restore }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [entorhinal] «{ -fonsos-and-projects }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [fusiform] «{ -model-catalog }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [inspect] «{ -process-inspector }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [insula] «{ -usage-limits }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [magic_context] «{ -context-and-memory-manager }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [motor] «{ -remote-builds }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [nats_hub] «{ -message-bus-hub }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [nats_server] «{ -message-bus-server }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [occipital] «{ -chat-views }» no está en marcha, así que esto no se aplica hasta que se inicie.
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "the_first") } no está en marcha, así que esto no se aplica hasta que se inicie.
           *[other] «{ $service }» no está en marcha, así que esto no se aplica hasta que se inicie.
        }
    [plexus] «{ -service-connections }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [prefrontal] «{ -agent-coordination }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [striatum] «{ -ai-model-routing }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [mcp] «{ -mcp-gateway }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [synapse] «{ -local-ai-engine }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [thalamus] «{ -third-party-harnesses }» no está en marcha, así que esto no se aplica hasta que se inicie.
    [wernicke] «{ -chat-bots }» no está en marcha, así que esto no se aplica hasta que se inicie.
}
file_adopts = Se acepta este archivo tal como está ahora
file_gone = Se acepta que este archivo ya no está
file_writes = Se modifica este archivo
folders_projects = Proyectos
policy_file = { $module ->
    [aft] El archivo de ajustes de «{ -agent-foundational-toolkit }»
    [astrocyte] El archivo de ajustes de «{ -spending-tracker }»
    [basal] El archivo de ajustes de «{ -automations }»
    [broca] El archivo de ajustes de «{ -model-runner }»
    [callosum] El archivo de ajustes de «{ -connected-devices }»
    [cerebellum] El archivo de ajustes de «{ -browser-and-computer-use }»
    [cingulate] El archivo de ajustes de «{ -approvals }»
    [ckbus] El archivo de ajustes de «{ -message-bus }»
    [claustrum] El archivo de ajustes de «{ -credential-vault }»
    [colliculus] El archivo de ajustes de «{ -voice-and-media }»
    [core] El archivo de ajustes de { -cortexkit }
    [engram] El archivo de ajustes de «{ -backup-and-restore }»
    [entorhinal] El archivo de ajustes de «{ -fonsos-and-projects }»
    [fusiform] El archivo de ajustes de «{ -model-catalog }»
    [inspect] El archivo de ajustes de «{ -process-inspector }»
    [insula] El archivo de ajustes de «{ -usage-limits }»
    [magic_context] El archivo de ajustes de «{ -context-and-memory-manager }»
    [motor] El archivo de ajustes de «{ -remote-builds }»
    [nats_hub] El archivo de ajustes de «{ -message-bus-hub }»
    [nats_server] El archivo de ajustes de «{ -message-bus-server }»
    [occipital] El archivo de ajustes de «{ -chat-views }»
   *[other_service] { $service ->
            [unnamed] El archivo de ajustes { -unnamed-service(case: "of_the") }
           *[other] El archivo de ajustes de «{ $service }»
        }
    [plexus] El archivo de ajustes de «{ -service-connections }»
    [prefrontal] El archivo de ajustes de «{ -agent-coordination }»
    [striatum] El archivo de ajustes de «{ -ai-model-routing }»
    [mcp] El archivo de ajustes de «{ -mcp-gateway }»
    [synapse] El archivo de ajustes de «{ -local-ai-engine }»
    [thalamus] El archivo de ajustes de «{ -third-party-harnesses }»
    [wernicke] El archivo de ajustes de «{ -chat-bots }»
}
policy_hidden = Esto cambia, pero su contenido está oculto, así que no se puede mostrar aquí.
policy_own = Los ajustes propios de CortexKit
policy_permissions = { $module ->
    [aft] Lo que «{ -agent-foundational-toolkit }» dice que necesita
    [astrocyte] Lo que «{ -spending-tracker }» dice que necesita
    [basal] Lo que «{ -automations }» dice que necesita
    [broca] Lo que «{ -model-runner }» dice que necesita
    [callosum] Lo que «{ -connected-devices }» dice que necesita
    [cerebellum] Lo que «{ -browser-and-computer-use }» dice que necesita
    [cingulate] Lo que «{ -approvals }» dice que necesita
    [ckbus] Lo que «{ -message-bus }» dice que necesita
    [claustrum] Lo que «{ -credential-vault }» dice que necesita
    [colliculus] Lo que «{ -voice-and-media }» dice que necesita
    [core] Lo que { -cortexkit } dice que necesita
    [engram] Lo que «{ -backup-and-restore }» dice que necesita
    [entorhinal] Lo que «{ -fonsos-and-projects }» dice que necesita
    [fusiform] Lo que «{ -model-catalog }» dice que necesita
    [inspect] Lo que «{ -process-inspector }» dice que necesita
    [insula] Lo que «{ -usage-limits }» dice que necesita
    [magic_context] Lo que «{ -context-and-memory-manager }» dice que necesita
    [motor] Lo que «{ -remote-builds }» dice que necesita
    [nats_hub] Lo que «{ -message-bus-hub }» dice que necesita
    [nats_server] Lo que «{ -message-bus-server }» dice que necesita
    [occipital] Lo que «{ -chat-views }» dice que necesita
   *[other_service] { $service ->
            [unnamed] Lo que { -unnamed-service(case: "the") } dice que necesita
           *[other] Lo que «{ $service }» dice que necesita
        }
    [plexus] Lo que «{ -service-connections }» dice que necesita
    [prefrontal] Lo que «{ -agent-coordination }» dice que necesita
    [striatum] Lo que «{ -ai-model-routing }» dice que necesita
    [mcp] Lo que «{ -mcp-gateway }» dice que necesita
    [synapse] Lo que «{ -local-ai-engine }» dice que necesita
    [thalamus] Lo que «{ -third-party-harnesses }» dice que necesita
    [wernicke] Lo que «{ -chat-bots }» dice que necesita
}
policy_program = { $module ->
    [aft] El programa aprobado de «{ -agent-foundational-toolkit }»
    [astrocyte] El programa aprobado de «{ -spending-tracker }»
    [basal] El programa aprobado de «{ -automations }»
    [broca] El programa aprobado de «{ -model-runner }»
    [callosum] El programa aprobado de «{ -connected-devices }»
    [cerebellum] El programa aprobado de «{ -browser-and-computer-use }»
    [cingulate] El programa aprobado de «{ -approvals }»
    [ckbus] El programa aprobado de «{ -message-bus }»
    [claustrum] El programa aprobado de «{ -credential-vault }»
    [colliculus] El programa aprobado de «{ -voice-and-media }»
    [core] El programa aprobado de { -cortexkit }
    [engram] El programa aprobado de «{ -backup-and-restore }»
    [entorhinal] El programa aprobado de «{ -fonsos-and-projects }»
    [fusiform] El programa aprobado de «{ -model-catalog }»
    [inspect] El programa aprobado de «{ -process-inspector }»
    [insula] El programa aprobado de «{ -usage-limits }»
    [magic_context] El programa aprobado de «{ -context-and-memory-manager }»
    [motor] El programa aprobado de «{ -remote-builds }»
    [nats_hub] El programa aprobado de «{ -message-bus-hub }»
    [nats_server] El programa aprobado de «{ -message-bus-server }»
    [occipital] El programa aprobado de «{ -chat-views }»
   *[other_service] { $service ->
            [unnamed] El programa aprobado { -unnamed-service(case: "of_the") }
           *[other] El programa aprobado de «{ $service }»
        }
    [plexus] El programa aprobado de «{ -service-connections }»
    [prefrontal] El programa aprobado de «{ -agent-coordination }»
    [striatum] El programa aprobado de «{ -ai-model-routing }»
    [mcp] El programa aprobado de «{ -mcp-gateway }»
    [synapse] El programa aprobado de «{ -local-ai-engine }»
    [thalamus] El programa aprobado de «{ -third-party-harnesses }»
    [wernicke] El programa aprobado de «{ -chat-bots }»
}
policy_same = No cambia ningún ajuste.
program_none = Ningún programa
program_unreadable = Algo que esta aplicación no puede mostrar
replaces_unreadable = { $module ->
    [aft] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -agent-foundational-toolkit }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -agent-foundational-toolkit }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [astrocyte] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -spending-tracker }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -spending-tracker }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [basal] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -automations }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -automations }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [broca] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -model-runner }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -model-runner }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [callosum] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -connected-devices }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -connected-devices }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [cerebellum] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -browser-and-computer-use }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -browser-and-computer-use }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [cingulate] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -approvals }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -approvals }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [ckbus] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -message-bus }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -message-bus }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [claustrum] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -credential-vault }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -credential-vault }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [colliculus] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -voice-and-media }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -voice-and-media }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [core] { $home ->
        [unnamed] No se pueden leer los ajustes de { -cortexkit } en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de { -cortexkit } en { $home }. Si apruebas, se reemplazan por completo.
    }
    [engram] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -backup-and-restore }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -backup-and-restore }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [entorhinal] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -fonsos-and-projects }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -fonsos-and-projects }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [fusiform] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -model-catalog }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -model-catalog }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [inspect] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -process-inspector }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -process-inspector }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [insula] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -usage-limits }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -usage-limits }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [magic_context] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -context-and-memory-manager }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -context-and-memory-manager }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [motor] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -remote-builds }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -remote-builds }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [nats_hub] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -message-bus-hub }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -message-bus-hub }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [nats_server] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -message-bus-server }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -message-bus-server }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [occipital] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -chat-views }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -chat-views }» en { $home }. Si apruebas, se reemplazan por completo.
    }
   *[other_service] { $service ->
            [unnamed] { $home ->
                [unnamed] No se pueden leer los ajustes { -unnamed-service(case: "of_the") } en el equipo. Si apruebas, se reemplazan por completo.
               *[other] No se pueden leer los ajustes { -unnamed-service(case: "of_the") } en { $home }. Si apruebas, se reemplazan por completo.
            }
           *[other] { $home ->
                [unnamed] No se pueden leer los ajustes de «{ $service }» en el equipo. Si apruebas, se reemplazan por completo.
               *[other] No se pueden leer los ajustes de «{ $service }» en { $home }. Si apruebas, se reemplazan por completo.
            }
        }
    [plexus] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -service-connections }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -service-connections }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [prefrontal] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -agent-coordination }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -agent-coordination }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [striatum] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -ai-model-routing }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -ai-model-routing }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [mcp] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -mcp-gateway }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -mcp-gateway }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [synapse] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -local-ai-engine }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -local-ai-engine }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [thalamus] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -third-party-harnesses }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -third-party-harnesses }» en { $home }. Si apruebas, se reemplazan por completo.
    }
    [wernicke] { $home ->
        [unnamed] No se pueden leer los ajustes de «{ -chat-bots }» en el equipo. Si apruebas, se reemplazan por completo.
       *[other] No se pueden leer los ajustes de «{ -chat-bots }» en { $home }. Si apruebas, se reemplazan por completo.
    }
}
safety_from_to = { WORDS($before, -safety-level) } → { WORDS($after, -safety-level) }
safety_value = { WORDS($after, -safety-level) }
scope_project = Proyecto
scope_workspace = Espacio de trabajo
settings_empty = vacío
settings_exact = Valores exactos
settings_files = Archivos de ajustes
settings_hidden = un valor oculto
settings_hidden_other = un valor oculto distinto
settings_hidden_same = el mismo valor oculto
settings_hidden_unknown = oculto, no se sabe si es distinto del anterior
settings_in_group = { $group }: { $setting }
settings_keep_note = Si conservas los ajustes aprobados, el archivo se queda como está y sus valores nuevos no tienen efecto.
settings_loosens = Debilita una protección
settings_no = desactivado
settings_not_set = sin definir
settings_not_shown = Partes que esta aplicación no puede mostrar
settings_programs = Programas que se ejecutarán
settings_safety = Nivel de seguridad

settings_value_after = Después

settings_value_before = Antes

settings_value_no_entries = sin entradas

settings_value_off = Desactivado

settings_value_on = Activado

settings_when = Cuándo se aplica
settings_yes = activado
source = Código fuente
source_default = Valor predeterminado
source_project = Ajuste del proyecto
source_unknown = Definido por algo que esta aplicación no conoce
source_workspace = Ajuste del espacio de trabajo
source_yours = Tu ajuste
starts_changed_active = Está usando un programa más antiguo. Se reinicia con el programa de este plan.
starts_changed_target = Su programa cambió después de esa versión. Se reinicia con el programa que hay ahora en el disco.
module_title = { $module ->
    [aft] { -agent-foundational-toolkit }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [broca] { -model-runner }
    [callosum] { -connected-devices }
    [cerebellum] { -browser-and-computer-use }
    [cingulate] { -approvals }
    [ckbus] { -message-bus }
    [claustrum] { -credential-vault }
    [colliculus] { -voice-and-media }
    [core] { -cortexkit }
    [engram] { -backup-and-restore }
    [entorhinal] { -fonsos-and-projects }
    [fusiform] { -model-catalog }
    [inspect] { -process-inspector }
    [insula] { -usage-limits }
    [magic_context] { -context-and-memory-manager }
    [motor] { -remote-builds }
    [nats_hub] { -message-bus-hub }
    [nats_server] { -message-bus-server }
    [occipital] { -chat-views }
   *[other_service] { $service ->
            [unnamed] { -unnamed-service }
           *[other] { $service }
        }
    [plexus] { -service-connections }
    [prefrontal] { -agent-coordination }
    [striatum] { -ai-model-routing }
    [mcp] { -mcp-gateway }
    [synapse] { -local-ai-engine }
    [thalamus] { -third-party-harnesses }
    [wernicke] { -chat-bots }
}
