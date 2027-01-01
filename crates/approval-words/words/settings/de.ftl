applies_core = { $home ->
    [unnamed] Gilt, sobald CortexKit auf dem Computer neu startet
   *[other] Gilt, sobald CortexKit auf { $home } neu startet
}
applies_new_chats = Gilt für neue Chats
applies_next = { $module ->
    [aft] Gilt ab dem nächsten Start von „{ -agent-foundational-toolkit }“
    [astrocyte] Gilt ab dem nächsten Start von „{ -spending-tracker }“
    [basal] Gilt ab dem nächsten Start von „{ -automations }“
    [broca] Gilt ab dem nächsten Start von „{ -model-runner }“
    [callosum] Gilt ab dem nächsten Start von „{ -connected-devices }“
    [cerebellum] Gilt ab dem nächsten Start von „{ -browser-and-computer-use }“
    [cingulate] Gilt ab dem nächsten Start von „{ -approvals }“
    [ckbus] Gilt ab dem nächsten Start von „{ -message-bus }“
    [claustrum] Gilt ab dem nächsten Start vom „{ -credential-vault }“
    [colliculus] Gilt ab dem nächsten Start von „{ -voice-and-media }“
    [core] Gilt ab dem nächsten Start von { -cortexkit }
    [engram] Gilt ab dem nächsten Start von „{ -backup-and-restore }“
    [entorhinal] Gilt ab dem nächsten Start von „{ -fonsos-and-projects }“
    [fusiform] Gilt ab dem nächsten Start von „{ -model-catalog }“
    [inspect] Gilt ab dem nächsten Start von „{ -process-inspector }“
    [insula] Gilt ab dem nächsten Start von „{ -usage-limits }“
    [magic_context] Gilt ab dem nächsten Start von „{ -context-and-memory-manager }“
    [motor] Gilt ab dem nächsten Start von „{ -remote-builds }“
    [nats_hub] Gilt ab dem nächsten Start von „{ -message-bus-hub }“
    [nats_server] Gilt ab dem nächsten Start von „{ -message-bus-server }“
    [occipital] Gilt ab dem nächsten Start von „{ -chat-views }“
   *[other_service] { $service ->
            [unnamed] Gilt ab dem nächsten Start { -unnamed-service(case: "genitive") }
           *[other] Gilt ab dem nächsten Start von „{ $service }“
        }
    [plexus] Gilt ab dem nächsten Start von „{ -service-connections }“
    [prefrontal] Gilt ab dem nächsten Start von „{ -agent-coordination }“
    [striatum] Gilt ab dem nächsten Start von „{ -ai-model-routing }“
    [mcp] Gilt ab dem nächsten Start von „{ -mcp-gateway }“
    [synapse] Gilt ab dem nächsten Start von „{ -local-ai-engine }“
    [thalamus] Gilt ab dem nächsten Start von „{ -third-party-harnesses }“
    [wernicke] Gilt ab dem nächsten Start von „{ -chat-bots }“
}
applies_now = Gilt sofort nach deiner Genehmigung
applies_reconnect = { $module ->
    [aft] Gilt, sobald sich „{ -agent-foundational-toolkit }“ neu verbindet
    [astrocyte] Gilt, sobald sich „{ -spending-tracker }“ neu verbindet
    [basal] Gilt, sobald sich „{ -automations }“ neu verbindet
    [broca] Gilt, sobald sich „{ -model-runner }“ neu verbindet
    [callosum] Gilt, sobald sich „{ -connected-devices }“ neu verbindet
    [cerebellum] Gilt, sobald sich „{ -browser-and-computer-use }“ neu verbindet
    [cingulate] Gilt, sobald sich „{ -approvals }“ neu verbindet
    [ckbus] Gilt, sobald sich „{ -message-bus }“ neu verbindet
    [claustrum] Gilt, sobald sich der „{ -credential-vault }“ neu verbindet
    [colliculus] Gilt, sobald sich „{ -voice-and-media }“ neu verbindet
    [core] Gilt, sobald sich { -cortexkit } neu verbindet
    [engram] Gilt, sobald sich „{ -backup-and-restore }“ neu verbindet
    [entorhinal] Gilt, sobald sich „{ -fonsos-and-projects }“ neu verbindet
    [fusiform] Gilt, sobald sich „{ -model-catalog }“ neu verbindet
    [inspect] Gilt, sobald sich „{ -process-inspector }“ neu verbindet
    [insula] Gilt, sobald sich „{ -usage-limits }“ neu verbindet
    [magic_context] Gilt, sobald sich „{ -context-and-memory-manager }“ neu verbindet
    [motor] Gilt, sobald sich „{ -remote-builds }“ neu verbindet
    [nats_hub] Gilt, sobald sich „{ -message-bus-hub }“ neu verbindet
    [nats_server] Gilt, sobald sich „{ -message-bus-server }“ neu verbindet
    [occipital] Gilt, sobald sich „{ -chat-views }“ neu verbindet
   *[other_service] { $service ->
            [unnamed] Gilt, sobald sich { -unnamed-service(case: "nominative") } neu verbindet
           *[other] Gilt, sobald sich „{ $service }“ neu verbindet
        }
    [plexus] Gilt, sobald sich „{ -service-connections }“ neu verbindet
    [prefrontal] Gilt, sobald sich „{ -agent-coordination }“ neu verbindet
    [striatum] Gilt, sobald sich „{ -ai-model-routing }“ neu verbindet
    [mcp] Gilt, sobald sich „{ -mcp-gateway }“ neu verbindet
    [synapse] Gilt, sobald sich „{ -local-ai-engine }“ neu verbindet
    [thalamus] Gilt, sobald sich „{ -third-party-harnesses }“ neu verbindet
    [wernicke] Gilt, sobald sich „{ -chat-bots }“ neu verbindet
}
applies_restart = { $module ->
    [aft] Gilt, sobald „{ -agent-foundational-toolkit }“ neu startet
    [astrocyte] Gilt, sobald „{ -spending-tracker }“ neu startet
    [basal] Gilt, sobald „{ -automations }“ neu startet
    [broca] Gilt, sobald „{ -model-runner }“ neu startet
    [callosum] Gilt, sobald „{ -connected-devices }“ neu startet
    [cerebellum] Gilt, sobald „{ -browser-and-computer-use }“ neu startet
    [cingulate] Gilt, sobald „{ -approvals }“ neu startet
    [ckbus] Gilt, sobald „{ -message-bus }“ neu startet
    [claustrum] Gilt, sobald der „{ -credential-vault }“ neu startet
    [colliculus] Gilt, sobald „{ -voice-and-media }“ neu startet
    [core] Gilt, sobald { -cortexkit } neu startet
    [engram] Gilt, sobald „{ -backup-and-restore }“ neu startet
    [entorhinal] Gilt, sobald „{ -fonsos-and-projects }“ neu startet
    [fusiform] Gilt, sobald „{ -model-catalog }“ neu startet
    [inspect] Gilt, sobald „{ -process-inspector }“ neu startet
    [insula] Gilt, sobald „{ -usage-limits }“ neu startet
    [magic_context] Gilt, sobald „{ -context-and-memory-manager }“ neu startet
    [motor] Gilt, sobald „{ -remote-builds }“ neu startet
    [nats_hub] Gilt, sobald „{ -message-bus-hub }“ neu startet
    [nats_server] Gilt, sobald „{ -message-bus-server }“ neu startet
    [occipital] Gilt, sobald „{ -chat-views }“ neu startet
   *[other_service] { $service ->
            [unnamed] Gilt, sobald { -unnamed-service(case: "nominative") } neu startet
           *[other] Gilt, sobald „{ $service }“ neu startet
        }
    [plexus] Gilt, sobald „{ -service-connections }“ neu startet
    [prefrontal] Gilt, sobald „{ -agent-coordination }“ neu startet
    [striatum] Gilt, sobald „{ -ai-model-routing }“ neu startet
    [mcp] Gilt, sobald „{ -mcp-gateway }“ neu startet
    [synapse] Gilt, sobald „{ -local-ai-engine }“ neu startet
    [thalamus] Gilt, sobald „{ -third-party-harnesses }“ neu startet
    [wernicke] Gilt, sobald „{ -chat-bots }“ neu startet
}
applies_unknown = Es ist nicht bekannt, ab wann das gilt
changed_by = { $asker ->
    [worker] { $fonso ->
        [unnamed] Geändert von einem Hilfsagenten eines Fonsos
       *[other] Geändert von einem Hilfsagenten des Fonsos { $fonso }
    }
    [quick] Geändert in einem Schnellchat
   *[other] { $fonso ->
        [unnamed] Geändert von einem Fonso
       *[other] Geändert von { $fonso }
    }
}
changed_others = Auch eine Person oder ein anderes Programm hat das geändert.
changed_unknown = Es ist nicht bekannt, wer das geändert hat.
changed_while = { $asker ->
    [worker] { $fonso ->
        [unnamed] Geändert, während ein Befehl von einem Hilfsagenten eines Fonsos lief.
       *[other] Geändert, während ein Befehl eines Hilfsagenten von { $fonso } lief.
    }
    [quick] Geändert, während ein Befehl eines Schnellchats lief.
   *[other] { $fonso ->
        [unnamed] Geändert, während ein Befehl eines Fonsos lief.
       *[other] Geändert, während ein Befehl von { $fonso } lief.
    }
}
changed_wrote = { $asker ->
    [worker] Der Hilfsagent hat geschrieben: „{ $text }“
    [quick] Im Schnellchat wurde geschrieben: „{ $text }“
   *[other] { $fonso ->
        [unnamed] Ein Fonso hat geschrieben: „{ $text }“
       *[other] { $fonso } hat geschrieben: „{ $text }“
    }
}
effect_core = { $home ->
    [unnamed] Startet CortexKit auf dem Computer neu
   *[other] Startet CortexKit auf { $home } neu
}
effect_goes_back = Die Einstellungen werden auf eine frühere Version zurückgesetzt.
effect_matches = Danach wendet der Computer die neuen Einstellungen an. Dabei können Teile von CortexKit starten, stoppen oder neu starten.
effect_reconnect = { $module ->
    [aft] Die offenen Verbindungen von „{ -agent-foundational-toolkit }“ werden getrennt und neu aufgebaut.
    [astrocyte] Die offenen Verbindungen von „{ -spending-tracker }“ werden getrennt und neu aufgebaut.
    [basal] Die offenen Verbindungen von „{ -automations }“ werden getrennt und neu aufgebaut.
    [broca] Die offenen Verbindungen von „{ -model-runner }“ werden getrennt und neu aufgebaut.
    [callosum] Die offenen Verbindungen von „{ -connected-devices }“ werden getrennt und neu aufgebaut.
    [cerebellum] Die offenen Verbindungen von „{ -browser-and-computer-use }“ werden getrennt und neu aufgebaut.
    [cingulate] Die offenen Verbindungen von „{ -approvals }“ werden getrennt und neu aufgebaut.
    [ckbus] Die offenen Verbindungen von „{ -message-bus }“ werden getrennt und neu aufgebaut.
    [claustrum] Die offenen Verbindungen vom „{ -credential-vault }“ werden getrennt und neu aufgebaut.
    [colliculus] Die offenen Verbindungen von „{ -voice-and-media }“ werden getrennt und neu aufgebaut.
    [core] Die offenen Verbindungen von { -cortexkit } werden getrennt und neu aufgebaut.
    [engram] Die offenen Verbindungen von „{ -backup-and-restore }“ werden getrennt und neu aufgebaut.
    [entorhinal] Die offenen Verbindungen von „{ -fonsos-and-projects }“ werden getrennt und neu aufgebaut.
    [fusiform] Die offenen Verbindungen von „{ -model-catalog }“ werden getrennt und neu aufgebaut.
    [inspect] Die offenen Verbindungen von „{ -process-inspector }“ werden getrennt und neu aufgebaut.
    [insula] Die offenen Verbindungen von „{ -usage-limits }“ werden getrennt und neu aufgebaut.
    [magic_context] Die offenen Verbindungen von „{ -context-and-memory-manager }“ werden getrennt und neu aufgebaut.
    [motor] Die offenen Verbindungen von „{ -remote-builds }“ werden getrennt und neu aufgebaut.
    [nats_hub] Die offenen Verbindungen von „{ -message-bus-hub }“ werden getrennt und neu aufgebaut.
    [nats_server] Die offenen Verbindungen von „{ -message-bus-server }“ werden getrennt und neu aufgebaut.
    [occipital] Die offenen Verbindungen von „{ -chat-views }“ werden getrennt und neu aufgebaut.
   *[other_service] { $service ->
            [unnamed] Die offenen Verbindungen { -unnamed-service(case: "genitive") } werden getrennt und neu aufgebaut.
           *[other] Die offenen Verbindungen von „{ $service }“ werden getrennt und neu aufgebaut.
        }
    [plexus] Die offenen Verbindungen von „{ -service-connections }“ werden getrennt und neu aufgebaut.
    [prefrontal] Die offenen Verbindungen von „{ -agent-coordination }“ werden getrennt und neu aufgebaut.
    [striatum] Die offenen Verbindungen von „{ -ai-model-routing }“ werden getrennt und neu aufgebaut.
    [mcp] Die offenen Verbindungen von „{ -mcp-gateway }“ werden getrennt und neu aufgebaut.
    [synapse] Die offenen Verbindungen von „{ -local-ai-engine }“ werden getrennt und neu aufgebaut.
    [thalamus] Die offenen Verbindungen von „{ -third-party-harnesses }“ werden getrennt und neu aufgebaut.
    [wernicke] Die offenen Verbindungen von „{ -chat-bots }“ werden getrennt und neu aufgebaut.
}
effect_restart = { $module ->
    [aft] Startet „{ -agent-foundational-toolkit }“ neu
    [astrocyte] Startet „{ -spending-tracker }“ neu
    [basal] Startet „{ -automations }“ neu
    [broca] Startet „{ -model-runner }“ neu
    [callosum] Startet „{ -connected-devices }“ neu
    [cerebellum] Startet „{ -browser-and-computer-use }“ neu
    [cingulate] Startet „{ -approvals }“ neu
    [ckbus] Startet „{ -message-bus }“ neu
    [claustrum] Startet den „{ -credential-vault }“ neu
    [colliculus] Startet „{ -voice-and-media }“ neu
    [core] Startet { -cortexkit } neu
    [engram] Startet „{ -backup-and-restore }“ neu
    [entorhinal] Startet „{ -fonsos-and-projects }“ neu
    [fusiform] Startet „{ -model-catalog }“ neu
    [inspect] Startet „{ -process-inspector }“ neu
    [insula] Startet „{ -usage-limits }“ neu
    [magic_context] Startet „{ -context-and-memory-manager }“ neu
    [motor] Startet „{ -remote-builds }“ neu
    [nats_hub] Startet „{ -message-bus-hub }“ neu
    [nats_server] Startet „{ -message-bus-server }“ neu
    [occipital] Startet „{ -chat-views }“ neu
   *[other_service] { $service ->
            [unnamed] Startet { -unnamed-service(case: "accusative") } neu
           *[other] Startet „{ $service }“ neu
        }
    [plexus] Startet „{ -service-connections }“ neu
    [prefrontal] Startet „{ -agent-coordination }“ neu
    [striatum] Startet „{ -ai-model-routing }“ neu
    [mcp] Startet „{ -mcp-gateway }“ neu
    [synapse] Startet „{ -local-ai-engine }“ neu
    [thalamus] Startet „{ -third-party-harnesses }“ neu
    [wernicke] Startet „{ -chat-bots }“ neu
}
effect_together = { $module ->
    [aft] Alle neuen Einstellungen von „{ -agent-foundational-toolkit }“ werden zusammen wirksam.
    [astrocyte] Alle neuen Einstellungen von „{ -spending-tracker }“ werden zusammen wirksam.
    [basal] Alle neuen Einstellungen von „{ -automations }“ werden zusammen wirksam.
    [broca] Alle neuen Einstellungen von „{ -model-runner }“ werden zusammen wirksam.
    [callosum] Alle neuen Einstellungen von „{ -connected-devices }“ werden zusammen wirksam.
    [cerebellum] Alle neuen Einstellungen von „{ -browser-and-computer-use }“ werden zusammen wirksam.
    [cingulate] Alle neuen Einstellungen von „{ -approvals }“ werden zusammen wirksam.
    [ckbus] Alle neuen Einstellungen von „{ -message-bus }“ werden zusammen wirksam.
    [claustrum] Alle neuen Einstellungen vom „{ -credential-vault }“ werden zusammen wirksam.
    [colliculus] Alle neuen Einstellungen von „{ -voice-and-media }“ werden zusammen wirksam.
    [core] Alle neuen Einstellungen von { -cortexkit } werden zusammen wirksam.
    [engram] Alle neuen Einstellungen von „{ -backup-and-restore }“ werden zusammen wirksam.
    [entorhinal] Alle neuen Einstellungen von „{ -fonsos-and-projects }“ werden zusammen wirksam.
    [fusiform] Alle neuen Einstellungen von „{ -model-catalog }“ werden zusammen wirksam.
    [inspect] Alle neuen Einstellungen von „{ -process-inspector }“ werden zusammen wirksam.
    [insula] Alle neuen Einstellungen von „{ -usage-limits }“ werden zusammen wirksam.
    [magic_context] Alle neuen Einstellungen von „{ -context-and-memory-manager }“ werden zusammen wirksam.
    [motor] Alle neuen Einstellungen von „{ -remote-builds }“ werden zusammen wirksam.
    [nats_hub] Alle neuen Einstellungen von „{ -message-bus-hub }“ werden zusammen wirksam.
    [nats_server] Alle neuen Einstellungen von „{ -message-bus-server }“ werden zusammen wirksam.
    [occipital] Alle neuen Einstellungen von „{ -chat-views }“ werden zusammen wirksam.
   *[other_service] { $service ->
            [unnamed] Alle neuen Einstellungen { -unnamed-service(case: "genitive") } werden zusammen wirksam.
           *[other] Alle neuen Einstellungen von „{ $service }“ werden zusammen wirksam.
        }
    [plexus] Alle neuen Einstellungen von „{ -service-connections }“ werden zusammen wirksam.
    [prefrontal] Alle neuen Einstellungen von „{ -agent-coordination }“ werden zusammen wirksam.
    [striatum] Alle neuen Einstellungen von „{ -ai-model-routing }“ werden zusammen wirksam.
    [mcp] Alle neuen Einstellungen von „{ -mcp-gateway }“ werden zusammen wirksam.
    [synapse] Alle neuen Einstellungen von „{ -local-ai-engine }“ werden zusammen wirksam.
    [thalamus] Alle neuen Einstellungen von „{ -third-party-harnesses }“ werden zusammen wirksam.
    [wernicke] Alle neuen Einstellungen von „{ -chat-bots }“ werden zusammen wirksam.
}
effect_waits_core = { $home ->
    [unnamed] Wartet, bis CortexKit auf dem Computer neu startet.
   *[other] Wartet, bis CortexKit auf { $home } neu startet.
}
effect_waits_start = { $module ->
    [aft] „{ -agent-foundational-toolkit }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [astrocyte] „{ -spending-tracker }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [basal] „{ -automations }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [broca] „{ -model-runner }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [callosum] „{ -connected-devices }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [cerebellum] „{ -browser-and-computer-use }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [cingulate] „{ -approvals }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [ckbus] „{ -message-bus }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [claustrum] Der „{ -credential-vault }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [colliculus] „{ -voice-and-media }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [core] { -cortexkit } läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [engram] „{ -backup-and-restore }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [entorhinal] „{ -fonsos-and-projects }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [fusiform] „{ -model-catalog }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [inspect] „{ -process-inspector }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [insula] „{ -usage-limits }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [magic_context] „{ -context-and-memory-manager }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [motor] „{ -remote-builds }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [nats_hub] „{ -message-bus-hub }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [nats_server] „{ -message-bus-server }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [occipital] „{ -chat-views }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "first") } läuft nicht, deshalb gilt das erst ab dem nächsten Start.
           *[other] „{ $service }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
        }
    [plexus] „{ -service-connections }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [prefrontal] „{ -agent-coordination }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [striatum] „{ -ai-model-routing }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [mcp] „{ -mcp-gateway }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [synapse] „{ -local-ai-engine }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [thalamus] „{ -third-party-harnesses }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
    [wernicke] „{ -chat-bots }“ läuft nicht, deshalb gilt das erst ab dem nächsten Start.
}
file_adopts = Übernimmt diese Datei so, wie sie jetzt ist
file_gone = Akzeptiert, dass es diese Datei nicht mehr gibt
file_writes = Ändert diese Datei
folders_projects = Projekte
policy_file = { $module ->
    [aft] Die Einstellungsdatei von „{ -agent-foundational-toolkit }“
    [astrocyte] Die Einstellungsdatei von „{ -spending-tracker }“
    [basal] Die Einstellungsdatei von „{ -automations }“
    [broca] Die Einstellungsdatei von „{ -model-runner }“
    [callosum] Die Einstellungsdatei von „{ -connected-devices }“
    [cerebellum] Die Einstellungsdatei von „{ -browser-and-computer-use }“
    [cingulate] Die Einstellungsdatei von „{ -approvals }“
    [ckbus] Die Einstellungsdatei von „{ -message-bus }“
    [claustrum] Die Einstellungsdatei vom „{ -credential-vault }“
    [colliculus] Die Einstellungsdatei von „{ -voice-and-media }“
    [core] Die Einstellungsdatei von { -cortexkit }
    [engram] Die Einstellungsdatei von „{ -backup-and-restore }“
    [entorhinal] Die Einstellungsdatei von „{ -fonsos-and-projects }“
    [fusiform] Die Einstellungsdatei von „{ -model-catalog }“
    [inspect] Die Einstellungsdatei von „{ -process-inspector }“
    [insula] Die Einstellungsdatei von „{ -usage-limits }“
    [magic_context] Die Einstellungsdatei von „{ -context-and-memory-manager }“
    [motor] Die Einstellungsdatei von „{ -remote-builds }“
    [nats_hub] Die Einstellungsdatei von „{ -message-bus-hub }“
    [nats_server] Die Einstellungsdatei von „{ -message-bus-server }“
    [occipital] Die Einstellungsdatei von „{ -chat-views }“
   *[other_service] { $service ->
            [unnamed] Die Einstellungsdatei { -unnamed-service(case: "genitive") }
           *[other] Die Einstellungsdatei von „{ $service }“
        }
    [plexus] Die Einstellungsdatei von „{ -service-connections }“
    [prefrontal] Die Einstellungsdatei von „{ -agent-coordination }“
    [striatum] Die Einstellungsdatei von „{ -ai-model-routing }“
    [mcp] Die Einstellungsdatei von „{ -mcp-gateway }“
    [synapse] Die Einstellungsdatei von „{ -local-ai-engine }“
    [thalamus] Die Einstellungsdatei von „{ -third-party-harnesses }“
    [wernicke] Die Einstellungsdatei von „{ -chat-bots }“
}
policy_hidden = Das ändert sich, aber der Inhalt ist verborgen und kann deshalb nicht angezeigt werden.
policy_own = Eigene Einstellungen von CortexKit
policy_permissions = { $module ->
    [aft] Was „{ -agent-foundational-toolkit }“ nach eigenen Angaben braucht
    [astrocyte] Was „{ -spending-tracker }“ nach eigenen Angaben braucht
    [basal] Was „{ -automations }“ nach eigenen Angaben braucht
    [broca] Was „{ -model-runner }“ nach eigenen Angaben braucht
    [callosum] Was „{ -connected-devices }“ nach eigenen Angaben braucht
    [cerebellum] Was „{ -browser-and-computer-use }“ nach eigenen Angaben braucht
    [cingulate] Was „{ -approvals }“ nach eigenen Angaben braucht
    [ckbus] Was „{ -message-bus }“ nach eigenen Angaben braucht
    [claustrum] Was der „{ -credential-vault }“ nach eigenen Angaben braucht
    [colliculus] Was „{ -voice-and-media }“ nach eigenen Angaben braucht
    [core] Was { -cortexkit } nach eigenen Angaben braucht
    [engram] Was „{ -backup-and-restore }“ nach eigenen Angaben braucht
    [entorhinal] Was „{ -fonsos-and-projects }“ nach eigenen Angaben braucht
    [fusiform] Was „{ -model-catalog }“ nach eigenen Angaben braucht
    [inspect] Was „{ -process-inspector }“ nach eigenen Angaben braucht
    [insula] Was „{ -usage-limits }“ nach eigenen Angaben braucht
    [magic_context] Was „{ -context-and-memory-manager }“ nach eigenen Angaben braucht
    [motor] Was „{ -remote-builds }“ nach eigenen Angaben braucht
    [nats_hub] Was „{ -message-bus-hub }“ nach eigenen Angaben braucht
    [nats_server] Was „{ -message-bus-server }“ nach eigenen Angaben braucht
    [occipital] Was „{ -chat-views }“ nach eigenen Angaben braucht
   *[other_service] { $service ->
            [unnamed] Was { -unnamed-service(case: "nominative") } nach eigenen Angaben braucht
           *[other] Was „{ $service }“ nach eigenen Angaben braucht
        }
    [plexus] Was „{ -service-connections }“ nach eigenen Angaben braucht
    [prefrontal] Was „{ -agent-coordination }“ nach eigenen Angaben braucht
    [striatum] Was „{ -ai-model-routing }“ nach eigenen Angaben braucht
    [mcp] Was „{ -mcp-gateway }“ nach eigenen Angaben braucht
    [synapse] Was „{ -local-ai-engine }“ nach eigenen Angaben braucht
    [thalamus] Was „{ -third-party-harnesses }“ nach eigenen Angaben braucht
    [wernicke] Was „{ -chat-bots }“ nach eigenen Angaben braucht
}
policy_program = { $module ->
    [aft] Das genehmigte Programm von „{ -agent-foundational-toolkit }“
    [astrocyte] Das genehmigte Programm von „{ -spending-tracker }“
    [basal] Das genehmigte Programm von „{ -automations }“
    [broca] Das genehmigte Programm von „{ -model-runner }“
    [callosum] Das genehmigte Programm von „{ -connected-devices }“
    [cerebellum] Das genehmigte Programm von „{ -browser-and-computer-use }“
    [cingulate] Das genehmigte Programm von „{ -approvals }“
    [ckbus] Das genehmigte Programm von „{ -message-bus }“
    [claustrum] Das genehmigte Programm vom „{ -credential-vault }“
    [colliculus] Das genehmigte Programm von „{ -voice-and-media }“
    [core] Das genehmigte Programm von { -cortexkit }
    [engram] Das genehmigte Programm von „{ -backup-and-restore }“
    [entorhinal] Das genehmigte Programm von „{ -fonsos-and-projects }“
    [fusiform] Das genehmigte Programm von „{ -model-catalog }“
    [inspect] Das genehmigte Programm von „{ -process-inspector }“
    [insula] Das genehmigte Programm von „{ -usage-limits }“
    [magic_context] Das genehmigte Programm von „{ -context-and-memory-manager }“
    [motor] Das genehmigte Programm von „{ -remote-builds }“
    [nats_hub] Das genehmigte Programm von „{ -message-bus-hub }“
    [nats_server] Das genehmigte Programm von „{ -message-bus-server }“
    [occipital] Das genehmigte Programm von „{ -chat-views }“
   *[other_service] { $service ->
            [unnamed] Das genehmigte Programm { -unnamed-service(case: "genitive") }
           *[other] Das genehmigte Programm von „{ $service }“
        }
    [plexus] Das genehmigte Programm von „{ -service-connections }“
    [prefrontal] Das genehmigte Programm von „{ -agent-coordination }“
    [striatum] Das genehmigte Programm von „{ -ai-model-routing }“
    [mcp] Das genehmigte Programm von „{ -mcp-gateway }“
    [synapse] Das genehmigte Programm von „{ -local-ai-engine }“
    [thalamus] Das genehmigte Programm von „{ -third-party-harnesses }“
    [wernicke] Das genehmigte Programm von „{ -chat-bots }“
}
policy_same = Keine Änderungen an den Einstellungen.
program_none = Kein Programm
program_unreadable = Etwas, das diese App nicht anzeigen kann
replaces_unreadable = { $module ->
    [aft] { $home ->
        [unnamed] Die Einstellungen von „{ -agent-foundational-toolkit }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -agent-foundational-toolkit }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [astrocyte] { $home ->
        [unnamed] Die Einstellungen von „{ -spending-tracker }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -spending-tracker }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [basal] { $home ->
        [unnamed] Die Einstellungen von „{ -automations }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -automations }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [broca] { $home ->
        [unnamed] Die Einstellungen von „{ -model-runner }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -model-runner }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [callosum] { $home ->
        [unnamed] Die Einstellungen von „{ -connected-devices }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -connected-devices }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [cerebellum] { $home ->
        [unnamed] Die Einstellungen von „{ -browser-and-computer-use }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -browser-and-computer-use }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [cingulate] { $home ->
        [unnamed] Die Einstellungen von „{ -approvals }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -approvals }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [ckbus] { $home ->
        [unnamed] Die Einstellungen von „{ -message-bus }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -message-bus }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [claustrum] { $home ->
        [unnamed] Die Einstellungen vom „{ -credential-vault }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen vom „{ -credential-vault }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [colliculus] { $home ->
        [unnamed] Die Einstellungen von „{ -voice-and-media }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -voice-and-media }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [core] { $home ->
        [unnamed] Die Einstellungen von { -cortexkit } auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von { -cortexkit } auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [engram] { $home ->
        [unnamed] Die Einstellungen von „{ -backup-and-restore }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -backup-and-restore }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [entorhinal] { $home ->
        [unnamed] Die Einstellungen von „{ -fonsos-and-projects }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -fonsos-and-projects }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [fusiform] { $home ->
        [unnamed] Die Einstellungen von „{ -model-catalog }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -model-catalog }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [inspect] { $home ->
        [unnamed] Die Einstellungen von „{ -process-inspector }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -process-inspector }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [insula] { $home ->
        [unnamed] Die Einstellungen von „{ -usage-limits }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -usage-limits }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [magic_context] { $home ->
        [unnamed] Die Einstellungen von „{ -context-and-memory-manager }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -context-and-memory-manager }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [motor] { $home ->
        [unnamed] Die Einstellungen von „{ -remote-builds }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -remote-builds }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [nats_hub] { $home ->
        [unnamed] Die Einstellungen von „{ -message-bus-hub }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -message-bus-hub }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [nats_server] { $home ->
        [unnamed] Die Einstellungen von „{ -message-bus-server }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -message-bus-server }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [occipital] { $home ->
        [unnamed] Die Einstellungen von „{ -chat-views }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -chat-views }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
   *[other_service] { $service ->
            [unnamed] { $home ->
                [unnamed] Die Einstellungen { -unnamed-service(case: "genitive") } auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
               *[other] Die Einstellungen { -unnamed-service(case: "genitive") } auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
            }
           *[other] { $home ->
                [unnamed] Die Einstellungen von „{ $service }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
               *[other] Die Einstellungen von „{ $service }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
            }
        }
    [plexus] { $home ->
        [unnamed] Die Einstellungen von „{ -service-connections }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -service-connections }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [prefrontal] { $home ->
        [unnamed] Die Einstellungen von „{ -agent-coordination }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -agent-coordination }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [striatum] { $home ->
        [unnamed] Die Einstellungen von „{ -ai-model-routing }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -ai-model-routing }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [mcp] { $home ->
        [unnamed] Die Einstellungen von „{ -mcp-gateway }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -mcp-gateway }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [synapse] { $home ->
        [unnamed] Die Einstellungen von „{ -local-ai-engine }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -local-ai-engine }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [thalamus] { $home ->
        [unnamed] Die Einstellungen von „{ -third-party-harnesses }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -third-party-harnesses }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
    [wernicke] { $home ->
        [unnamed] Die Einstellungen von „{ -chat-bots }“ auf dem Computer können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
       *[other] Die Einstellungen von „{ -chat-bots }“ auf { $home } können nicht gelesen werden. Wenn du genehmigst, werden sie vollständig ersetzt.
    }
}
safety_from_to = { WORDS($before, -safety-level) } → { WORDS($after, -safety-level) }
safety_value = { WORDS($after, -safety-level) }
scope_project = Projekt
scope_workspace = Arbeitsbereich
settings_empty = leer
settings_exact = Genaue Werte
settings_files = Einstellungsdateien
settings_hidden = ein verborgener Wert
settings_hidden_other = ein anderer verborgener Wert
settings_hidden_same = derselbe verborgene Wert
settings_hidden_unknown = verborgen, Änderung nicht feststellbar
settings_in_group = { $group }: { $setting }
settings_keep_note = Wenn du die bisher genehmigten Einstellungen behältst, bleibt die Datei, wie sie ist, aber ihre neuen Werte gelten nicht.
settings_loosens = Schwächt einen Schutz
settings_no = aus
settings_not_set = nicht festgelegt
settings_not_shown = Teile, die diese App nicht anzeigen kann
settings_programs = Programme, die dann laufen
settings_safety = Sicherheitsstufe

settings_value_after = Nachher

settings_value_before = Vorher

settings_value_no_entries = keine Einträge

settings_value_off = Aus

settings_value_on = An

settings_when = Ab wann es gilt
settings_yes = an
source = Quellcode
source_default = Standard
source_project = Aus dem Projekt
source_unknown = Festgelegt durch etwas, das diese App nicht kennt
source_workspace = Aus dem Arbeitsbereich
source_yours = Deine Einstellung
starts_changed_active = Läuft noch mit einem älteren Programm. Startet neu mit dem Programm, das hier vorgesehen ist.
starts_changed_target = Das Programm hat sich seit dieser Version geändert. Beim Neustart wird das Programm verwendet, das jetzt auf dem Computer liegt.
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
