account_not_enabled = „{ -remote-builds }“ ist für dieses Konto nicht verfügbar.
    .help = Melde dich mit einem Konto an, das Zugriff hat.
account_permission_missing = „{ -remote-builds }“ hat keine Berechtigung, dein { -cortexkit }-Konto zu verwenden.
    .help = Prüfe die Installation von „{ -remote-builds }“.
account_unavailable = Der Kontodienst konnte deine Anmeldung für „{ -remote-builds }“ nicht bestätigen.
    .help = Prüfe die Netzwerkverbindung. „{ -remote-builds }“ versucht es weiter.
build_service_unavailable = Der Build-Dienst ist nicht verfügbar, deshalb konnte dein Konto nicht geprüft werden. Die fehlgeschlagene Prüfung stoppt keine Builds, die schon laufen.
    .help = Prüfe die Netzwerkverbindung. „{ -remote-builds }“ versucht es weiter.
checking_sign_in = „{ -remote-builds }“ prüft gerade deine Anmeldung. Diese Prüfung stoppt keine Builds, die schon laufen.
clock_behind = { $computer ->
        [here] Neue Builds können nicht starten, weil die Uhr dieses Computers nachgeht.
        [unnamed] Neue Builds können nicht starten, weil die Uhr auf dem betroffenen Computer nachgeht.
       *[other] Neue Builds können nicht starten, weil die Uhr von { $computer } nachgeht.
    }
    .help = Stell Datum und Uhrzeit richtig ein.
job_records_kept = „{ -remote-builds }“ hat einen neuen Build-Verlauf begonnen, weil die Hauptdatei fehlte.
    .help = { $folder ->
        [missing] Die übrigen Dateien liegen in einem eigenen Ordner im Datenordner von „{ -remote-builds }“. Behalte sie, wenn du die früheren Einträge brauchst.
       *[other] Die übrigen Dateien liegen im Ordner { $folder } im Datenordner von „{ -remote-builds }“. Behalte sie, wenn du die früheren Einträge brauchst.
    }
job_store_missing = Die Hauptdatei des Build-Verlaufs fehlt.
    .help = Beim nächsten Start legt „{ -remote-builds }“ die übrigen Dateien in einen eigenen Ordner und beginnt einen neuen Verlauf. Die früheren Builds stehen dann nicht im neuen Verlauf.
job_store_newer = Eine neuere Version von „{ -remote-builds }“ hat den Build-Verlauf geschrieben. Die laufende Version kann ihn nicht öffnen.
    .help = Aktualisiere „{ -remote-builds }“.
job_store_not_created = { $computer ->
        [here] Auf diesem Computer gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
        [unnamed] Auf dem Computer gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
       *[other] Auf { $computer } gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
    }
job_store_unreadable = „{ -remote-builds }“ kann nicht starten, weil sich der Build-Verlauf nicht lesen lässt.
    .help = Behalte die Dateien. Erstell einen Diagnosebericht und sieh ihn durch, bevor du ihn weitergibst.
low_disk_space = { $computer ->
        [here] Auf diesem Computer sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
        [unnamed] Auf dem betroffenen Computer sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
       *[other] Auf { $computer } sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
    }
    .help = Schaff Platz, bis mindestens { $minimum } frei sind.
module_not_ready = „{ -remote-builds }“ ist noch nicht bereit, Builds zu starten.
    .help = Warte kurz. Falls das so bleibt, starte „{ -remote-builds }“ neu.
sign_in_required = Um Builds zu starten, musst du bei { -cortexkit } angemeldet sein.
    .help = Melde dich an, um neue Builds zu starten.
sign_in_unconfirmed = „{ -remote-builds }“ konnte deine Anmeldung nicht bestätigen.
    .help = Prüfe die Netzwerkverbindung und stell sicher, dass du bei { -cortexkit } angemeldet bist.
update_required = Die Build-Server akzeptieren die laufende Version von „{ -remote-builds }“ nicht mehr.
    .help = Aktualisiere „{ -remote-builds }“.
vault_locked = Neue Builds können nicht starten, weil der Tresor den Kontoschlüssel nicht öffnen kann.
    .help = { $computer ->
        [here] Sieh dir auf diesem Computer den Zustand des Tresors an.
        [unnamed] Sieh dir auf dem Computer den Zustand des Tresors an.
       *[other] Sieh dir auf { $computer } den Zustand des Tresors an.
    }
