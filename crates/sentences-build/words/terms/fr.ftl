# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = Coordination des agents
-agent-foundational-toolkit = Outils de base des agents
-ai-model-routing = Routage des modèles d’IA
-approvals = Approbations
-automations = Automatisations
-backup-and-restore = Sauvegarde et restauration
-browser-and-computer-use = Utilisation du navigateur et de l’ordinateur
-chat-bots = Robots de discussion
-chat-views = Affichage des discussions
-connected-devices = Appareils connectés
-context-and-memory-manager = Gestionnaire de contexte et de mémoire
-cortexkit = CortexKit
-credential-vault = Coffre d’identifiants
-fonsos-and-projects = Fonsos et projets
-local-ai-engine = Moteur d’IA local
-mcp-gateway = Passerelle MCP
-message-bus = Bus de messages
-message-bus-hub = Centre du bus de messages
-message-bus-server = Serveur du bus de messages
-model-catalog = Catalogue de modèles
-model-runner = Exécution des modèles
-process-inspector = Inspecteur de processus
-remote-builds = Compilations à distance
-service-connections = Connexions aux services
-spending-tracker = Suivi des dépenses
-third-party-harnesses = Programmes d’agents tiers
-usage-limits = Limites d’utilisation
-voice-and-media = Voix et médias

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] ce téléphone
    [iphone] cet iPhone
    [ipad] cet iPad
   *[computer] cet ordinateur
}

-check-method = { $word ->
    [icon] la vérification du système
    [fingerprint] votre empreinte
    [face] votre visage
    [screen_lock] le verrouillage de l’écran
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] votre mot de passe
   *[then_verify] la vérification du système
}

# The same device at the start of a sentence.
-this-device-first = { $word ->
    [android_phone] Ce téléphone
    [iphone] Cet iPhone
    [ipad] Cet iPad
   *[computer] Cet ordinateur
}
