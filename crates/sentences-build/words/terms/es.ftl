# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = Coordinación de agentes
-agent-foundational-toolkit = Herramientas básicas de agentes
-ai-model-routing = Enrutamiento de modelos de IA
-approvals = Aprobaciones
-automations = Automatizaciones
-backup-and-restore = Copia de seguridad y restauración
-browser-and-computer-use = Uso del navegador y del equipo
-chat-bots = Bots de chat
-chat-views = Vistas de chats
-connected-devices = Dispositivos conectados
-context-and-memory-manager = Gestor de contexto y memoria
-cortexkit = CortexKit
-credential-vault = Bóveda de credenciales
-fonsos-and-projects = Fonsos y proyectos
-local-ai-engine = Motor de IA local
-mcp-gateway = Puerta de enlace MCP
-message-bus = Bus de mensajes
-message-bus-hub = Centro del bus de mensajes
-message-bus-server = Servidor del bus de mensajes
-model-catalog = Catálogo de modelos
-model-runner = Ejecutor de modelos
-process-inspector = Inspector de procesos
-remote-builds = Compilaciones remotas
-service-connections = Conexiones con servicios
-spending-tracker = Control de gastos
-third-party-harnesses = Programas de agentes de terceros
-usage-limits = Límites de uso
-voice-and-media = Voz y multimedia

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] este teléfono
    [iphone] este iPhone
    [ipad] este iPad
   *[computer] este equipo
}

-check-method = { $word ->
    [icon] la verificación del sistema
    [fingerprint] tu huella
    [face] tu rostro
    [screen_lock] tu bloqueo de pantalla
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] tu contraseña
   *[then_verify] la verificación del sistema
}

# The same device at the start of a sentence.
-this-device-first = { $word ->
    [android_phone] Este teléfono
    [iphone] Este iPhone
    [ipad] Este iPad
   *[computer] Este equipo
}
