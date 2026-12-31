access_add = Plugin „{ $name }“ hinzufügen?
access_asked_name = Es hat um den Namen „{ $name }“ gebeten.
access_can = Folgendes ist dann möglich:
access_give = Dem Plugin „{ $name }“ mehr Zugriff geben?
access_give_part = { $module ->
    [aft] „{ -agent-foundational-toolkit }“ mehr Zugriff geben?
    [astrocyte] „{ -spending-tracker }“ mehr Zugriff geben?
    [basal] „{ -automations }“ mehr Zugriff geben?
    [broca] „{ -model-runner }“ mehr Zugriff geben?
    [callosum] „{ -connected-devices }“ mehr Zugriff geben?
    [cerebellum] „{ -browser-and-computer-use }“ mehr Zugriff geben?
    [cingulate] „{ -approvals }“ mehr Zugriff geben?
    [ckbus] „{ -message-bus }“ mehr Zugriff geben?
    [claustrum] Dem „{ -credential-vault }“ mehr Zugriff geben?
    [colliculus] „{ -voice-and-media }“ mehr Zugriff geben?
    [core] { -cortexkit } mehr Zugriff geben?
    [engram] „{ -backup-and-restore }“ mehr Zugriff geben?
    [entorhinal] „{ -fonsos-and-projects }“ mehr Zugriff geben?
    [fusiform] „{ -model-catalog }“ mehr Zugriff geben?
    [inspect] „{ -process-inspector }“ mehr Zugriff geben?
    [insula] „{ -usage-limits }“ mehr Zugriff geben?
    [magic_context] „{ -context-and-memory-manager }“ mehr Zugriff geben?
    [motor] „{ -remote-builds }“ mehr Zugriff geben?
    [nats_hub] „{ -message-bus-hub }“ mehr Zugriff geben?
    [nats_server] „{ -message-bus-server }“ mehr Zugriff geben?
    [occipital] „{ -chat-views }“ mehr Zugriff geben?
   *[other_service] { -unnamed-service(case: "dative") } mehr Zugriff geben?
    [plexus] „{ -service-connections }“ mehr Zugriff geben?
    [prefrontal] „{ -agent-coordination }“ mehr Zugriff geben?
    [striatum] „{ -ai-model-routing }“ mehr Zugriff geben?
    [mcp] „{ -mcp-gateway }“ mehr Zugriff geben?
    [synapse] „{ -local-ai-engine }“ mehr Zugriff geben?
    [thalamus] „{ -third-party-harnesses }“ mehr Zugriff geben?
    [wernicke] „{ -chat-bots }“ mehr Zugriff geben?
}
access_give_unknown = „{ $name }“ mehr Zugriff geben?
access_list_all = Sehen, welche Geheimnisse in „{ $name }“ sind, ohne sie zu lesen
access_list_one = Sehen, dass es „{ $name }“ gibt, ohne es zu lesen
access_nothing = Es verlangt keinen Zugriff. Du kannst ihm später welchen geben.
access_read_all = Jedes Geheimnis in „{ $name }“ lesen
access_read_one = „{ $name }“ lesen
act_allow_revoked = Bis zum Widerruf erlauben
another_computer = einem anderen Computer
asked_from = { $home ->
    [unnamed] Angefragt von einem anderen Computer aus
   *[other] Angefragt von { $home } aus
}
asker_not_yours = Keiner deiner Fonsos.
check_everywhere = auf allen Computern
code_changed = Auf dem Computer hat sich etwas geändert, seit diese Karte erstellt wurde. Fang dort neu an, wo du begonnen hast.
code_decided = Diese Anfrage wurde schon beantwortet.
code_expired = Diese Anfrage ist abgelaufen. Der Fonso muss noch einmal fragen.
code_grant_conflict = Eine andere Berechtigung steht dieser im Weg. Sieh unter „Berechtigungen“ nach.
code_home_elsewhere = Die Geheimnisse werden auf einem anderen Computer aufbewahrt.
code_invalid = Der Computer hat die Genehmigung nicht angenommen. Vielleicht ist die Anfrage abgelaufen oder schon beantwortet.
code_key_unproven = Der Computer hat den Genehmigungsschlüssel { WORDS($device, -this-device-genitive) } noch nicht bestätigt. Versuch es gleich noch einmal.
code_name_used = Ein anderes Plugin hat diesen Namen schon. Fang mit einem anderen Namen neu an.
code_no_keys = Der Computer hat die Schlüssel { WORDS($device, -this-device-genitive) } noch nicht. Versuch es noch einmal.
code_no_pairing = Der Computer konnte die Kopplung { WORDS($device, -this-device-genitive) } gerade nicht prüfen. Versuch es noch einmal.
code_no_programs = { $home ->
    [unnamed] Der Computer nimmt noch keine sudo-Passwörter an.
   *[other] { $home } nimmt noch keine sudo-Passwörter an.
}
code_not_found = Auf dem Computer gibt es dieses Geheimnis nicht, oder { WORDS($device, -this-device) } darf dort keine Geheimnisse verwenden.
code_not_genuine = Nur eine veröffentlichte Version von Alfonso kann das genehmigen.
code_not_understood = Der Computer hat die Anfrage nicht angenommen. Vielleicht passt diese Version von Alfonso nicht zu der auf dem Computer.
code_other = Der Computer hat die Anfrage abgewiesen.
code_other_keys = Der Computer hat andere Schlüssel für { WORDS($device, -this-device-accusative) }. Erst nach einer neuen Kopplung kann { WORDS($device, -this-device) } wieder Geheimnisse speichern oder genehmigen.
code_remote_setup = Der Computer weiß nicht, welcher Computer die Geheimnisse aufbewahrt.
code_replaced = Der gespeicherte Schlüssel wurde geändert oder entfernt.
code_revoking = Der Computer widerruft noch andere Berechtigungen. Versuch es gleich noch einmal.
code_setup = Der Computer ist noch nicht dafür eingerichtet, Geheimnisse zu speichern.
code_store = Der Computer konnte das nicht speichern. Es wurde nichts geändert. Versuch es noch einmal.
code_sync_not_ready = { $home ->
    [unnamed] Der Computer teilt noch keine Schlüssel mit deinen anderen Computern.
   *[other] { $home } teilt noch keine Schlüssel mit deinen anderen Computern.
}
code_too_large = Das ist größer, als der Computer zulässt.
covers_fonso = Gilt nur für diesen Fonso, nicht für seine Hilfsagenten.
covers_what_asked = Gilt nur für den, der gefragt hat.
covers_worker = Gilt nur für diesen Hilfsagenten.
covers_workers = Gilt für den Fonso und alle seine Hilfsagenten.
effect_change = Ändern
effect_read = Lesen
effect_send = Senden
expects_in_words = { $fonso ->
    [unnamed] Was der Fonso erwartet
   *[other] Was { $fonso } erwartet
}
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] Damit kann ein Hilfsagent eines Fonsos „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann ein Hilfsagent von { $fonso } „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
   *[other] { $fonso ->
        [unnamed] Damit kann ein Fonso „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann { $fonso } „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
    [unknown_worker] Damit kann ein Hilfsagent „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    [unknown_fonso] Damit kann ein Fonso, den { WORDS($device, -this-device) } nicht kennt, „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    [program_on_home] { $home ->
        [unnamed] Damit kann ein Programm auf dem Computer „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann ein Programm auf { $home } „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
    [something_on_home] { $home ->
        [unnamed] Damit kann etwas auf dem Computer „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann etwas auf { $home } „{ $secret }“ verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
}
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] Damit kann ein Hilfsagent eines Fonsos diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann ein Hilfsagent von { $fonso } diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
   *[other] { $fonso ->
        [unnamed] Damit kann ein Fonso diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann { $fonso } diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
    [unknown_worker] Damit kann ein Hilfsagent diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    [unknown_fonso] Damit kann ein Fonso, den { WORDS($device, -this-device) } nicht kennt, diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    [program_on_home] { $home ->
        [unnamed] Damit kann ein Programm auf dem Computer diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann ein Programm auf { $home } diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
    [something_on_home] { $home ->
        [unnamed] Damit kann etwas auf dem Computer diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
       *[other] Damit kann etwas auf { $home } diese Geheimnisse verwenden, bis du die Berechtigung widerrufst. Das ist mehr, als diese Anfrage gerade braucht. Widerrufen kannst du sie unter „Berechtigungen“.
    }
}
far_title = Gilt, bis du die Berechtigung widerrufst
here_away = { $home ->
    [unnamed] Der Computer ist nicht erreichbar.
   *[other] { $home } ist nicht erreichbar.
}
here_confirm = { $home ->
    [unnamed] Bestätige { WORDS($device, -this-device-accusative) } zuerst auf dem Computer. Bis dahin können die Geheimnisse dort nicht von { WORDS($device, -this-device-dative) } aus verwendet werden. Öffne auf dem Computer die Seite „Computer“ und erlaube { WORDS($device, -this-device-dative) }, den Tresor zu verwenden, oder führe den Befehl unten aus.
   *[other] Bestätige { WORDS($device, -this-device-accusative) } zuerst auf { $home }. Bis dahin können die Geheimnisse dort nicht von { WORDS($device, -this-device-dative) } aus verwendet werden. Öffne auf { $home } die Seite „Computer“ und erlaube { WORDS($device, -this-device-dative) }, den Tresor zu verwenden, oder führe den Befehl unten aus.
}
here_elsewhere = Das liegt auf einem Computer, mit dem { WORDS($device, -this-device) } nicht gekoppelt ist. Antworte auf einem Computer.
here_no_finger = Um das zu genehmigen, richte in { WORDS($device, -device-settings) } deinen Fingerabdruck oder dein Gesicht ein. { WORDS($device, -screen-lock-first) } allein reicht auf { WORDS($device, -this-device-dative) } nicht.
here_no_lock = Um das zu genehmigen, richte auf { WORDS($device, -this-device-dative) } { WORDS($device, -screen-lock) } ein.
here_no_phones = { $home ->
    [unnamed] Auf dem Computer ist der Zugriff auf den Tresor vom Telefon aus ausgeschaltet.
   *[other] Auf { $home } ist der Zugriff auf den Tresor vom Telefon aus ausgeschaltet.
}
here_no_sensor = { WORDS($device, -this-device-first) } kann das nicht genehmigen. Zur Bestätigung, dass du es bist, ist dein Fingerabdruck oder dein Gesicht nötig, aber hier gibt es für beides keinen Sensor. Genehmige auf einem anderen Gerät.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } ist noch nicht für Genehmigungen auf dem Computer eingerichtet. Ablehnen kannst du trotzdem.
   *[other] { WORDS($device, -this-device-first) } ist noch nicht für Genehmigungen auf { $home } eingerichtet. Ablehnen kannst du trotzdem.
}
here_preparing = { $home ->
    [unnamed] Genehmigungen von { WORDS($device, -this-device-dative) } aus werden für den Computer eingerichtet…
   *[other] Genehmigungen von { WORDS($device, -this-device-dative) } aus werden für { $home } eingerichtet…
}
here_refused = { WORDS($device, -this-device-first) } kann für diesen Tresor nichts genehmigen. Verwende einen Computer.
holder_automation = Die Automatisierung „{ $flow }“, Version { $version }
holder_computer = Jeder Computer
holder_package = Das Paket „{ $package }“
holder_project = Alle im Projekt „{ $project }“
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, mit allen eigenen Hilfsagenten
       *[other] { $fonso } mit allen eigenen Hilfsagenten
    }
    [only] { $fonso ->
        [unnamed] Nur ein Fonso, den { WORDS($device, -this-device) } nicht kennt, ohne Hilfsagenten
       *[other] Nur { $fonso }, ohne Hilfsagenten
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt
       *[other] { $fonso }
    }
}
how_long = Wie lange
install_runs_elsewhere = Läuft auf einem anderen Computer
install_runs_on = { $home ->
    [unnamed] Läuft auf dem Computer
   *[other] Läuft auf { $home }
}
install_says_itself = Was die Automatisierung über sich sagt
install_text = Wenn du das erlaubst, wird diese Version der Automatisierung installiert und erhält den gesamten hier aufgeführten Zugriff. Der Zugriff endet, wenn die Automatisierung deinstalliert wird oder ihre Version wechselt.
install_title = Automatisierung „{ $flow }“ installieren?
install_version = Version { $version }
key_basic = Anmeldung als „{ $name }“ mit diesem Token
key_bearer = Der Schlüssel kommt in den Header „Authorization“, als Bearer-Token
key_header = Der Schlüssel kommt in den Header „{ $name }“
key_json = Der Schlüssel kommt in den JSON-Inhalt bei „{ $name }“
key_place_unknown = Der Schlüssel kommt an eine Stelle, die diese App nicht kennt.
key_query = Der Schlüssel kommt in den Abfrageparameter „{ $name }“
lasts_day = Für einen Tag
lasts_hour = Für eine Stunde
lasts_hour_from_now = Für eine Stunde, sobald du es erlaubst
lasts_installed = Solange diese Version installiert ist
lasts_once = Einmal
lasts_revoked = Bis du sie widerrufst
lasts_until = Bis { $time }
login_never_seen = Der Fonso sieht das Passwort nie. Der Computer gibt es in das Anmeldeformular ein.
login_pressed = Der Fonso sieht das Passwort nie. Der Computer gibt es in das Anmeldeformular ein und schickt das Formular ab.
login_presses = Der Computer schickt auch das Anmeldeformular ab
neither_never_seen = Der Fonso sieht diese Geheimnisse nie.
no_contradicts = Diese Anfrage widerspricht sich selbst, deshalb kannst du sie nicht erlauben. Lehne sie ab.
no_fonso = In dieser Anfrage steht nicht, welcher Fonso fragt. Deshalb kannst du sie nicht erlauben.
no_hidden_value = In dieser Anfrage ist ein Wert verborgen, und { WORDS($device, -this-device) } kann nicht erkennen, ob er sich ändert. Deshalb kannst du sie hier nicht erlauben.
no_more_than_shown = In dieser Anfrage steht mehr, als diese Version von Alfonso anzeigen kann. Deshalb kannst du sie hier nicht erlauben.
no_needs_more = Für diese Anfrage ist mehr nötig als deine Genehmigung, und diese Version von Alfonso kann das nicht abfragen.
no_newer = Für diese Anfrage ist eine neuere Version von Alfonso nötig. Aktualisiere die App oder antworte auf einem anderen Gerät.
no_other_computer = Diese Automatisierung ist für einen anderen Computer bestimmt. Deshalb kannst du sie hier nicht erlauben.
no_other_vault = Diese Anfrage bezieht sich auf den Tresor eines anderen Computers. Deshalb kannst du sie nur ablehnen.
no_request_over = Diese Anfrage ist abgelaufen. Der Fonso muss noch einmal fragen.
no_too_many = { $count ->
    [one] Dafür ist { $count } Signatur nötig. Antworte auf einem Computer.
   *[other] Dafür sind { $count } Signaturen nötig. Antworte auf einem Computer.
}
no_unreadable = Diese Anfrage kann hier nicht gelesen werden. Deshalb kannst du sie nicht erlauben.
no_words_unreadable = Was diese Automatisierung über sich sagt, kann nicht gelesen werden. Deshalb kannst du sie hier nicht erlauben.
nothing_allowed = Es wurde nichts erlaubt. { $reason }
on_no_length = Für die eingeschalteten Anfragen gibt es keine gemeinsame Dauer. Schalte eine aus, um die übrigen zu erlauben.
on_none = Schalte mindestens eine Anfrage ein, um sie zu erlauben.
on_not_usable = Diese Anfrage hat sich geändert. Öffne sie noch einmal.
only_methods = Nur Netzwerkanfragen mit { $methods }
open_settings = Einstellungen öffnen
perm_sheet_on = Auf { $computers }
permission_install = Diese Automatisierung installieren?
permission_install_use = Installieren und diesen Zugriff erlauben?
permission_keep = Diese Berechtigung behalten?
permission_many = { $count ->
    [1] Diese Berechtigung erlauben?
   *[other] Diese { $count } Berechtigungen erlauben?
}
permission_many_install = { $count ->
    [one] Automatisierung installieren und { $count } Berechtigung erlauben?
   *[other] Automatisierung installieren und { $count } Berechtigungen erlauben?
}
permission_many_keep = { $count ->
    [1] Diese Berechtigung behalten?
   *[other] Diese { $count } Berechtigungen behalten?
}
permission_replaces = { $count ->
    [one] Ersetzt eine frühere Berechtigung
   *[other] Ersetzt { $count } frühere Berechtigungen
}
permission_use = Diesen Zugriff erlauben?
reach_only = { $home ->
    [unnamed] Nur auf dem Computer
   *[other] Nur auf { $home }
}
resource_account = Konto
resource_email = E-Mail
resource_folder = Ordner
resource_host = Host
resource_mail_domain = E-Mail-Domain
resource_repository = Repository
resource_target = Ziel
resource_website = Website
secret_never_seen = Der Fonso sieht das Geheimnis nie. Der Computer fügt es in die Anfragen des Fonsos ein.
secret_sent_only = Geht nur an
secret_signs_in = Anmeldung bei
secret_sudo_on = { $home ->
    [unnamed] Wird von sudo auf dem Computer verwendet
   *[other] Wird von sudo auf { $home } verwendet
}
secrets_never_seen = Der Fonso sieht sie nie. Der Computer fügt sie in die Anfragen des Fonsos ein.
settings_change = { $count ->
    [one] Änderung an einer Einstellung von CortexKit
   *[other] Änderungen an { $count } Einstellungen von CortexKit
}

settings_changed_in_files = { $count ->
    [one] In den Dateien von CortexKit wurde eine Einstellung geändert
   *[other] In den Dateien von CortexKit wurden { $count } Einstellungen geändert
}
settings_not_yet = { $count ->
    [one] Die Änderung gilt erst, wenn du sie genehmigst.
   *[other] Die Änderungen gelten erst, wenn du sie genehmigst.
}
settings_on = { $home ->
    [unnamed] Einstellungen auf dem Computer
   *[other] Einstellungen auf { $home }
}
sign_settings_title = Änderung an den Einstellungen genehmigen?
signed_cannot = Das kann auf { WORDS($device, -this-device-dative) } nicht genehmigt werden.
signed_changed = Die Anfrage hat sich geändert. Es wurde nichts gesendet.
signed_check_clock = Prüfe Datum und Uhrzeit auf { WORDS($device, -this-device-dative) }.
signed_delivery_over = Die Zeit zum Senden der Genehmigung ist abgelaufen.
signed_not_verified = Die Genehmigung konnte nicht überprüft werden. Es wurde nichts geändert.
signed_permission_over = Diese Berechtigung ist abgelaufen.
signed_tap_not_set_up = { $home ->
    [unnamed] Das konnte auf dem Computer nicht eingerichtet werden. Versuch es noch einmal.
   *[other] Das konnte auf { $home } nicht eingerichtet werden. Versuch es noch einmal.
}
signed_vault_away = Der Tresor war nicht rechtzeitig erreichbar. Es wurde nichts erlaubt.
signed_vault_not_all = Der Tresor hat nicht alles erlaubt, was diese Automatisierung braucht. Deshalb wurde sie nicht installiert.
signed_vault_refused = Der Tresor hat das nicht erlaubt. Es wurde nichts geändert.
signed_wrong = Die Signatur hat nicht funktioniert. Es wurde nichts gesendet.
subject_ability = Fähigkeit
subject_bot = Bot
subject_connection = Verbindung
subject_credential = Gespeicherter Schlüssel
subject_package = Paket
subject_secret = Geheimnis
thing_left_out = Ausgelassen. Der Computer lässt diese Anfrage nicht zu.
thing_over = Die Zeit für diese Anfrage ist abgelaufen.
undo_no = { $fonso ->
    [unnamed] Laut dem Fonso kann es nicht rückgängig gemacht werden
   *[other] Laut { $fonso } kann es nicht rückgängig gemacht werden
}
undo_unknown = { $fonso ->
    [unnamed] Der Fonso weiß nicht, ob es rückgängig gemacht werden kann
   *[other] { $fonso } weiß nicht, ob es rückgängig gemacht werden kann
}
undo_yes = { $fonso ->
    [unnamed] Laut dem Fonso kann es rückgängig gemacht werden
   *[other] Laut { $fonso } kann es rückgängig gemacht werden
}
unnamed_thing = Hier fehlt ein Name, den { WORDS($device, -this-device) } prüfen kann.
wants_login = Bei { $site } mit dem gespeicherten Login „{ $login }“ anmelden?
wants_login_quoted_site = Bei „{ $site }“ mit dem gespeicherten Login „{ $login }“ anmelden?
wants_login_several = Mit dem gespeicherten Login „{ $login }“ anmelden?
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ein Hilfsagent eines Fonsos möchte ein Geheimnis verwenden
       *[other] Ein Hilfsagent von { $fonso } möchte ein Geheimnis verwenden
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso möchte ein Geheimnis verwenden
       *[other] { $fonso } möchte ein Geheimnis verwenden
    }
    [unknown_worker] Ein Hilfsagent möchte ein Geheimnis verwenden
    [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte ein Geheimnis verwenden
    [program_on_home] { $home ->
        [unnamed] Ein Programm auf dem Computer möchte ein Geheimnis verwenden
       *[other] Ein Programm auf { $home } möchte ein Geheimnis verwenden
    }
    [something_on_home] { $home ->
        [unnamed] Etwas auf dem Computer möchte ein Geheimnis verwenden
       *[other] Etwas auf { $home } möchte ein Geheimnis verwenden
    }
}
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] { $count ->
            [one] Ein Hilfsagent eines Fonsos möchte { $count } Geheimnis verwenden
           *[other] Ein Hilfsagent eines Fonsos möchte { $count } Geheimnisse verwenden
        }
       *[other] { $count ->
            [one] Ein Hilfsagent von { $fonso } möchte { $count } Geheimnis verwenden
           *[other] Ein Hilfsagent von { $fonso } möchte { $count } Geheimnisse verwenden
        }
    }
   *[other] { $fonso ->
        [unnamed] { $count ->
            [one] Ein Fonso möchte { $count } Geheimnis verwenden
           *[other] Ein Fonso möchte { $count } Geheimnisse verwenden
        }
       *[other] { $count ->
            [one] { $fonso } möchte { $count } Geheimnis verwenden
           *[other] { $fonso } möchte { $count } Geheimnisse verwenden
        }
    }
    [unknown_worker] { $count ->
        [one] Ein Hilfsagent möchte { $count } Geheimnis verwenden
       *[other] Ein Hilfsagent möchte { $count } Geheimnisse verwenden
    }
    [unknown_fonso] { $count ->
        [one] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte { $count } Geheimnis verwenden
       *[other] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte { $count } Geheimnisse verwenden
    }
    [program_on_home] { $home ->
        [unnamed] { $count ->
            [one] Ein Programm auf dem Computer möchte { $count } Geheimnis verwenden
           *[other] Ein Programm auf dem Computer möchte { $count } Geheimnisse verwenden
        }
       *[other] { $count ->
            [one] Ein Programm auf { $home } möchte { $count } Geheimnis verwenden
           *[other] Ein Programm auf { $home } möchte { $count } Geheimnisse verwenden
        }
    }
    [something_on_home] { $home ->
        [unnamed] { $count ->
            [one] Etwas auf dem Computer möchte { $count } Geheimnis verwenden
           *[other] Etwas auf dem Computer möchte { $count } Geheimnisse verwenden
        }
       *[other] { $count ->
            [one] Etwas auf { $home } möchte { $count } Geheimnis verwenden
           *[other] Etwas auf { $home } möchte { $count } Geheimnisse verwenden
        }
    }
}
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ein Hilfsagent eines Fonsos möchte sich bei „{ $host }“ anmelden
       *[other] Ein Hilfsagent von { $fonso } möchte sich bei „{ $host }“ anmelden
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso möchte sich bei „{ $host }“ anmelden
       *[other] { $fonso } möchte sich bei „{ $host }“ anmelden
    }
    [unknown_worker] Ein Hilfsagent möchte sich bei „{ $host }“ anmelden
    [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte sich bei „{ $host }“ anmelden
    [program_on_home] { $home ->
        [unnamed] Ein Programm auf dem Computer möchte sich bei „{ $host }“ anmelden
       *[other] Ein Programm auf { $home } möchte sich bei „{ $host }“ anmelden
    }
    [something_on_home] { $home ->
        [unnamed] Etwas auf dem Computer möchte sich bei „{ $host }“ anmelden
       *[other] Etwas auf { $home } möchte sich bei „{ $host }“ anmelden
    }
}
wants_program = { $home ->
    [unnamed] Der Computer für diese Anfrage ist hier nicht bekannt
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] Ein Hilfsagent eines Fonsos möchte { $program } auf { $home } ausführen
           *[other] Ein Hilfsagent von { $fonso } möchte { $program } auf { $home } ausführen
        }
        [unknown_worker] Ein Hilfsagent möchte { $program } auf { $home } ausführen
        [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte { $program } auf { $home } ausführen
        [program_on_home] Ein Programm auf { $home } möchte { $program } ausführen
       *[other] { $fonso ->
            [unnamed] Ein Fonso möchte { $program } auf { $home } ausführen
           *[other] { $fonso } möchte { $program } auf { $home } ausführen
        }
    }
}
program_gets_password = { $program } erhält das Passwort mit dem Namen „{ $password }“. CortexKit kann nicht prüfen, was { $program } damit macht.
program_path = Programm
program_file = Tatsächliche Programmdatei
program_arguments = Argumente
program_no_arguments = Argumente: keine
program_computer = Computer
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ein Hilfsagent eines Fonsos möchte einen Befehl als Administrator ausführen
       *[other] Ein Hilfsagent von { $fonso } möchte einen Befehl als Administrator ausführen
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso möchte einen Befehl als Administrator ausführen
       *[other] { $fonso } möchte einen Befehl als Administrator ausführen
    }
    [unknown_worker] Ein Hilfsagent möchte einen Befehl als Administrator ausführen
    [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte einen Befehl als Administrator ausführen
    [program_on_home] { $home ->
        [unnamed] Ein Programm auf dem Computer möchte einen Befehl als Administrator ausführen
       *[other] Ein Programm auf { $home } möchte einen Befehl als Administrator ausführen
    }
    [something_on_home] { $home ->
        [unnamed] Etwas auf dem Computer möchte einen Befehl als Administrator ausführen
       *[other] Etwas auf { $home } möchte einen Befehl als Administrator ausführen
    }
}
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ein Hilfsagent eines Fonsos möchte einen Befehl als „{ $user }“ ausführen
       *[other] Ein Hilfsagent von { $fonso } möchte einen Befehl als „{ $user }“ ausführen
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso möchte einen Befehl als „{ $user }“ ausführen
       *[other] { $fonso } möchte einen Befehl als „{ $user }“ ausführen
    }
    [unknown_worker] Ein Hilfsagent möchte einen Befehl als „{ $user }“ ausführen
    [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt, möchte einen Befehl als „{ $user }“ ausführen
    [program_on_home] { $home ->
        [unnamed] Ein Programm auf dem Computer möchte einen Befehl als „{ $user }“ ausführen
       *[other] Ein Programm auf { $home } möchte einen Befehl als „{ $user }“ ausführen
    }
    [something_on_home] { $home ->
        [unnamed] Etwas auf dem Computer möchte einen Befehl als „{ $user }“ ausführen
       *[other] Etwas auf { $home } möchte einen Befehl als „{ $user }“ ausführen
    }
}
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] Neue Einstellungen übernehmen
        [then_verify] Neue Einstellungen übernehmen, dann bestätigen, dass du es bist
       *[other] Neue Einstellungen mit { WORDS($check_by, -check-method) } übernehmen
    }
    [approve] { $check_by ->
        [icon] Genehmigen
        [then_verify] Genehmigen, dann bestätigen, dass du es bist
       *[other] Mit { WORDS($check_by, -check-method) } genehmigen
    }
    [allow_some] { $check_by ->
        [icon] { NUMBER($selected) } von { NUMBER($total) } erlauben
        [then_verify] { NUMBER($selected) } von { NUMBER($total) } erlauben, dann bestätigen, dass du es bist
       *[other] { $selected } von { $total } mit { WORDS($check_by, -check-method) } erlauben
    }
    [allow_both] { $check_by ->
        [icon] Beide erlauben
        [then_verify] Beide erlauben, dann bestätigen, dass du es bist
       *[other] Beide mit { WORDS($check_by, -check-method) } erlauben
    }
    [allow_all] { $check_by ->
        [icon] { $total ->
            [1] Erlauben
           *[other] Alle { $total } erlauben
        }
        [then_verify] { $total ->
            [1] Erlauben, dann bestätigen, dass du es bist
           *[other] Alle { $total } erlauben, dann bestätigen, dass du es bist
        }
       *[other] { $total ->
            [1] Mit { WORDS($check_by, -check-method) } erlauben
           *[other] Alle { $total } mit { WORDS($check_by, -check-method) } erlauben
        }
    }
    [allow_once] { $check_by ->
        [icon] Einmal erlauben
        [then_verify] Einmal erlauben, dann bestätigen, dass du es bist
       *[other] Einmal erlauben mit { WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [icon] Erlauben
        [then_verify] Erlauben, dann bestätigen, dass du es bist
       *[other] Mit { WORDS($check_by, -check-method) } erlauben
    }
}
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ein Hilfsagent eines Fonsos
       *[other] Ein Hilfsagent von { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Ein Fonso
       *[other] { $fonso }
    }
    [unknown_worker] Ein Hilfsagent
    [unknown_fonso] Ein Fonso, den { WORDS($device, -this-device) } nicht kennt
    [program_on_home] { $home ->
        [unnamed] Ein Programm auf dem Computer
       *[other] Ein Programm auf { $home }
    }
    [something_on_home] { $home ->
        [unnamed] Etwas auf dem Computer
       *[other] Etwas auf { $home }
    }
}
