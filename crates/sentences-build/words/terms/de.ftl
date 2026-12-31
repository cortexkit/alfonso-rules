# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = Agentenkoordination
-agent-foundational-toolkit = Grundwerkzeuge für Agenten
-ai-model-routing = KI-Modell-Routing
-approvals = Genehmigungen
-automations = Automatisierungen
-backup-and-restore = Sichern und Wiederherstellen
-browser-and-computer-use = Browser- und Computernutzung
-chat-bots = Chatbots
-chat-views = Chatansichten
-connected-devices = Verbundene Geräte
-context-and-memory-manager = Kontext- und Gedächtnisverwaltung
-cortexkit = CortexKit
-credential-vault = Zugangsdaten-Tresor
-fonsos-and-projects = Fonsos und Projekte
-local-ai-engine = Lokale KI-Engine
-mcp-gateway = MCP-Gateway
-message-bus = Nachrichtenbus
-message-bus-hub = Nachrichtenbus-Zentrale
-message-bus-server = Nachrichtenbus-Server
-model-catalog = Modellkatalog
-model-runner = Modellausführung
-process-inspector = Prozessinspektor
-remote-builds = Remote-Builds
-service-connections = Dienstverbindungen
-spending-tracker = Ausgabenübersicht
-third-party-harnesses = Agentenprogramme von Drittanbietern
-usage-limits = Nutzungslimits
-voice-and-media = Sprache und Medien

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] dieses Telefon
    [iphone] dieses iPhone
    [ipad] dieses iPad
   *[computer] dieser Computer
}

-check-method = { $word ->
    [icon] der Prüfung des Systems
    [fingerprint] deinem Fingerabdruck
    [face] deinem Gesicht
    [screen_lock] deiner Bildschirmsperre
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] deinem Passwort
   *[then_verify] der Prüfung des Systems
}

# The same device at the start of a sentence.
-this-device-first = { $word ->
    [android_phone] Dieses Telefon
    [iphone] Dieses iPhone
    [ipad] Dieses iPad
   *[computer] Dieser Computer
}
