certificate_expired = { $host ->
        [missing] Das Zertifikat eines Servers ist abgelaufen oder noch nicht gültig.
       *[other] Das Zertifikat von { $host } ist abgelaufen oder noch nicht gültig.
    }
    .help = { $computer ->
        [here] Prüfe, ob Datum und Uhrzeit dieses Computers stimmen. Wenn ja, muss die Person, die den Server betreibt, das Zertifikat erneuern.
        [unnamed] Prüfe, ob Datum und Uhrzeit des Computers stimmen. Wenn ja, muss die Person, die den Server betreibt, das Zertifikat erneuern.
       *[other] Prüfe, ob Datum und Uhrzeit von { $computer } stimmen. Wenn ja, muss die Person, die den Server betreibt, das Zertifikat erneuern.
    }
certificate_not_trusted = { $host ->
        [missing] Es gibt keine Verbindung, weil das Zertifikat eines Servers nicht als vertrauenswürdig erkannt wird.
       *[other] Zu { $host } gibt es keine Verbindung, weil das Zertifikat nicht als vertrauenswürdig erkannt wird.
    }
    .help = { $computer ->
        [here] Falls dein Netzwerk oder ein Virenschutzprogramm den Inhalt von Verbindungen prüft, muss dieser Computer auch dessen Zertifikat vertrauen. Das kann die Person einrichten, die dein Netzwerk verwaltet.
        [unnamed] Falls dein Netzwerk oder ein Virenschutzprogramm den Inhalt von Verbindungen prüft, muss der Computer auch dessen Zertifikat vertrauen. Das kann die Person einrichten, die dein Netzwerk verwaltet.
       *[other] Falls dein Netzwerk oder ein Virenschutzprogramm den Inhalt von Verbindungen prüft, muss { $computer } auch dessen Zertifikat vertrauen. Das kann die Person einrichten, die dein Netzwerk verwaltet.
    }
certificate_wrong_address = { $host ->
        [missing] Das Zertifikat eines Servers gilt für eine andere Adresse.
       *[other] Das Zertifikat von { $host } gilt für eine andere Adresse.
    }
    .help = Prüfe die Adresse. Wenn sie stimmt, muss die Person, die den Server betreibt, das Zertifikat korrigieren.
no_secure_connection = { $host ->
        [missing] Es kam keine sichere Verbindung zustande.
       *[other] Zu { $host } kam keine sichere Verbindung zustande.
    }
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
proxy_needs_sign_in = { $host ->
        [missing] Der Proxy deines Netzwerks verlangt eine Anmeldung, deshalb gibt es keine Verbindung.
       *[other] Der Proxy { $host } verlangt eine Anmeldung, deshalb gibt es keine Verbindung.
    }
    .help = Prüfe den Benutzernamen und das Passwort in den Proxy-Einstellungen oder frag die Person, die dein Netzwerk verwaltet.
proxy_not_usable = { $host ->
        [missing] { -cortexkit } kann die gespeicherte Proxy-Einstellung nicht verwenden.
       *[other] { -cortexkit } kann die gespeicherte Einstellung für den Proxy { $host } nicht verwenden.
    }
    .help = Prüfe die Proxy-Einstellungen oder frag die Person, die dein Netzwerk verwaltet.
proxy_refused = { $host ->
        [missing] Der Proxy deines Netzwerks lässt diese Verbindung nicht durch.
       *[other] Der Proxy { $host } lässt diese Verbindung nicht durch.
    }
    .help = Bitte die Person, die dein Netzwerk verwaltet, das zu erlauben.
proxy_unreachable = { $host ->
        [missing] Der Proxy deines Netzwerks antwortet nicht, deshalb gibt es keine Verbindung.
       *[other] Der Proxy { $host } antwortet nicht, deshalb gibt es keine Verbindung.
    }
    .help = Prüfe seine Adresse in den Proxy-Einstellungen oder frag die Person, die dein Netzwerk verwaltet.
