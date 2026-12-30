account_deleted = Dieses CortexKit-Konto gibt es nicht mehr.
account_deletion_pending = Dieses Konto ist zum Löschen vorgemerkt.
    .help = Sieh dir die Löschanfrage an, bevor du weitermachst.
account_key_mismatch = { $computer ->
        [here] Dieser Computer kennt den Signaturschlüssel des Kontos nicht.
        [unnamed] Ein Computer kennt den Signaturschlüssel des Kontos nicht.
       *[other] { $computer } kennt den Signaturschlüssel des Kontos nicht.
    }
    .help = { $computer ->
        [here] Das passiert nie von allein. Melde dich auf diesem Computer nicht an und hol dir Hilfe auf cortexkit.io/support.
        [unnamed] Das passiert nie von allein. Melde dich auf dem Computer nicht an und hol dir Hilfe auf cortexkit.io/support.
       *[other] Das passiert nie von allein. Melde dich auf { $computer } nicht an und hol dir Hilfe auf cortexkit.io/support.
    }
account_key_unproven = { $computer ->
        [here] Dieser Computer konnte nicht prüfen, ob eine Antwort wirklich von CortexKit kam.
        [unnamed] Der Computer konnte nicht prüfen, ob eine Antwort wirklich von CortexKit kam.
       *[other] { $computer } konnte nicht prüfen, ob eine Antwort wirklich von CortexKit kam.
    }
    .help = Versuch es noch einmal. In Firmennetzwerken kommt das vor. Falls es wieder passiert, verwende ein anderes Netzwerk.
account_mismatch = Die Anmeldung passt nicht zum erwarteten Konto.
    .help = Prüfe das Konto und melde dich neu an.
address_has_account = Zu dieser E-Mail-Adresse gibt es schon ein CortexKit-Konto.
    .help = Melde dich so an, wie du es bisher getan hast.
already_waiting = { $computer ->
        [here] Eine andere Anfrage von diesem Computer ist noch offen.
        [unnamed] Eine andere Anfrage des Computers ist noch offen.
       *[other] Eine andere Anfrage von { $computer } ist noch offen.
    }
    .help = Sieh sie dir an, bevor du eine neue stellst.
binding_pending = Die Verbindung mit GitHub wird noch bestätigt.
    .help = Sieh in einer Minute noch einmal nach.
connected_devices_refused = { $computer ->
        [here] „{ -connected-devices }“ hat es abgelehnt, diesen Computer hinzuzufügen.
        [unnamed] „{ -connected-devices }“ hat es abgelehnt, den Computer hinzuzufügen.
       *[other] „{ -connected-devices }“ hat es abgelehnt, { $computer } hinzuzufügen.
    }
    .help = { $computer ->
        [here] Melde dich in einem Terminal neu an, um den Grund zu sehen.
        [unnamed] Melde dich auf dem Computer in einem Terminal neu an, um den Grund zu sehen.
       *[other] Melde dich auf { $computer } in einem Terminal neu an, um den Grund zu sehen.
    }
connected_devices_unavailable = „{ -connected-devices }“ ist nicht bereit oder hat nicht geantwortet.
    .help = Warte kurz und prüfe die Verbindung noch einmal. Falls das so bleibt, lass CortexKit sich selbst prüfen.
credential_limit = Dieses Konto hat das Limit für GitHub-Verbindungen erreicht.
    .help = Sieh nach, welche Verbindungen du noch verwendest.
enroll_limit = Für einen weiteren verbundenen Computer oder ein weiteres Telefon ist kein Platz mehr.
    .help = Entferne ein Gerät, das du nicht mehr verwendest: einen Computer oder ein Telefon. Melde dich dann neu an.
enrollment_cancelled = { $computer ->
        [here] Die Anfrage, diesen Computer hinzuzufügen, wurde abgebrochen.
        [unnamed] Die Anfrage, einen Computer hinzuzufügen, wurde abgebrochen.
       *[other] Die Anfrage, { $computer } hinzuzufügen, wurde abgebrochen.
    }
    .help = Melde dich neu an, um eine neue Anfrage zu stellen.
enrollment_cancelled_wait = { $computer ->
        [here] Die Anfrage, diesen Computer hinzuzufügen, wurde abgebrochen.
        [unnamed] Die Anfrage, einen Computer hinzuzufügen, wurde abgebrochen.
       *[other] Die Anfrage, { $computer } hinzuzufügen, wurde abgebrochen.
    }
    .help = Melde dich neu an, wenn seit dem Abbruch 24 Stunden vergangen sind.
enrollment_cooldown = Eine frühere Anfrage wurde abgebrochen oder abgelehnt.
    .help = Warte etwas, bevor du noch einmal darum bittest, dem Konto beizutreten.
enrollment_missing = { $computer ->
        [here] Die Anfrage dieses Computers liegt beim Konto nicht mehr vor.
        [unnamed] Die Anfrage des Computers liegt beim Konto nicht mehr vor.
       *[other] Die Anfrage von { $computer } liegt beim Konto nicht mehr vor.
    }
    .help = Melde dich neu an, um eine neue Anfrage zu stellen.
github_not_linked = Dein CortexKit-Konto ist nicht mit GitHub verknüpft.
    .help = Verknüpfe es zuerst mit GitHub.
github_unavailable = GitHub ist im Moment nicht verfügbar.
    .help = Sieh in einer Minute noch einmal nach.
installation_not_authorized = Dein GitHub-Konto darf diese Organisation nicht verwalten.
    .help = Bitte die Inhaber der Organisation, sie zu verbinden.
invalid_machine_name = { $computer ->
        [here] Der Name dieses Computers kann für dein Konto nicht verwendet werden.
        [unnamed] Der Name des Computers kann für dein Konto nicht verwendet werden.
       *[other] Der Name von { $computer } kann für dein Konto nicht verwendet werden.
    }
    .help = Gib dem Computer in den Systemeinstellungen einen anderen Namen und melde dich dann neu an.
key_limit = In deinem CortexKit-Konto ist kein Platz für einen weiteren Computer.
    .help = Entferne einen Computer, den du nicht mehr verwendest, aus deinem Konto und melde dich dann neu an.
key_retired = { $computer ->
        [here] Das Konto akzeptiert den alten Schlüssel dieses Computers nicht mehr.
        [unnamed] Das Konto akzeptiert den alten Schlüssel des Computers nicht mehr.
       *[other] Das Konto akzeptiert den alten Schlüssel von { $computer } nicht mehr.
    }
    .help = Vielleicht wurde der Computer aus dem Konto entfernt oder das Konto zurückgesetzt. Melde dich neu an, um einen neuen Schlüssel zu bekommen.
missing_machine_name = { $computer ->
        [here] Dieser Computer hat keinen Namen.
        [unnamed] Ein Computer hat keinen Namen.
       *[other] In den Systemeinstellungen von { $computer } fehlt der Name des Computers.
    }
    .help = Gib dem Computer in den Systemeinstellungen einen Namen und melde dich dann neu an.
nothing_to_resume = Es gibt keine gespeicherte Anfrage, mit der du weitermachen kannst.
    .help = Fang mit dem Anmelden neu an.
pair_reply_unconfirmed = { $computer ->
        [here] Die Anfrage, diesen Computer hinzuzufügen, wurde vielleicht schon bearbeitet.
        [unnamed] Die Anfrage, einen Computer hinzuzufügen, wurde vielleicht schon bearbeitet.
       *[other] Die Anfrage, { $computer } hinzuzufügen, wurde vielleicht schon bearbeitet.
    }
    .help = Mach mit der gespeicherten Anfrage weiter, um zu sehen, was passiert ist.
pair_request_held = { $computer ->
        [here] Deine Anfrage, diesen Computer hinzuzufügen, ist gespeichert, kann aber noch nicht abgeschlossen werden.
        [unnamed] Deine Anfrage, einen Computer hinzuzufügen, ist gespeichert, kann aber noch nicht abgeschlossen werden.
       *[other] Deine Anfrage, { $computer } hinzuzufügen, ist gespeichert, kann aber noch nicht abgeschlossen werden.
    }
    .help = Sieh dir die Anfrage an, bevor du damit weitermachst. Vielleicht wurde sie trotzdem schon bearbeitet.
rate_limited = Der Kontodienst bekommt gerade zu viele Anfragen.
    .help = Warte etwas, bevor du weitermachst.
shared_permissions_declined = { $computer ->
        [here] Dieser Computer wurde nicht mit deinem Konto verbunden, weil niemand bestätigt hat, dass die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer bleiben sollen.
        [unnamed] Der Computer wurde nicht mit deinem Konto verbunden, weil niemand bestätigt hat, dass die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer bleiben sollen.
       *[other] { $computer } wurde nicht mit deinem Konto verbunden, weil niemand bestätigt hat, dass die Chats, Projekte, gespeicherten Schlüssel und Berechtigungen auf dem Computer bleiben sollen.
    }
    .help = Es wurde nichts gelöscht. Um den Computer zu verbinden, melde dich neu an.
signin_context_required = Diese Anmeldung ist zu alt oder reicht nicht, um einen Computer hinzuzufügen.
    .help = Melde dich neu an.
too_many_waiting = Zu viele Geräte warten darauf, deinem Konto beizutreten.
    .help = Genehmige auf einem deiner anderen Computer eine wartende Anfrage oder brich eine ab.
unsupported_method = { $computer ->
        [here] Ein Anmeldecode per E-Mail allein reicht nicht, um diesen Computer hinzuzufügen.
        [unnamed] Ein Anmeldecode per E-Mail allein reicht nicht, um einen Computer hinzuzufügen.
       *[other] Ein Anmeldecode per E-Mail allein reicht nicht, um { $computer } hinzuzufügen.
    }
    .help = Verwende GitHub, Google, Apple oder einen Passkey, der mit deinem Konto verknüpft ist.
vault_key_gone = { $computer ->
        [here] Der Kontoschlüssel dieses Computers liegt nicht mehr im Tresor.
        [unnamed] Der Kontoschlüssel des Computers liegt nicht mehr im Tresor.
       *[other] Der Kontoschlüssel von { $computer } liegt nicht mehr im Tresor.
    }
    .help = Melde dich neu an.
