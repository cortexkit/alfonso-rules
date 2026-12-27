account_not_enabled = „{ -remote-builds }“ ist für dieses Konto nicht verfügbar.
    .help = Melde dich mit einem Konto an, das Zugriff hat.
account_unavailable = Der Kontodienst konnte deine Anmeldung für „{ -remote-builds }“ nicht bestätigen.
    .help = Prüfe die Netzwerkverbindung. „{ -remote-builds }“ versucht es weiter.
build_service_unavailable = Der Build-Dienst ist nicht verfügbar. Neue Builds können nicht starten.
    .help = Prüfe die Netzwerkverbindung. „{ -remote-builds }“ versucht weiter, dein Konto zu prüfen. Diese Prüfung stoppt keine Builds, die schon laufen.
checking_sign_in = „{ -remote-builds }“ prüft gerade deine Anmeldung.
    .help = Diese Prüfung stoppt keine Builds, die schon laufen.
clock_behind = { $computer ->
        [here] Neue Builds können nicht starten, weil die Uhr dieses Computers nachgeht.
        [unnamed] Neue Builds können nicht starten, weil die Uhr eines Computers nachgeht.
       *[other] Neue Builds können nicht starten, weil die Uhr von { $computer } nachgeht.
    }
    .help = Stell Datum und Uhrzeit richtig ein.
job_records_kept = „{ -remote-builds }“ hat einen neuen Build-Verlauf begonnen, weil die Hauptdatei fehlte.
    .help = Die übrigen Dateien liegen in dem Ordner, der im Bericht steht. Behalte sie, wenn du die früheren Einträge brauchst.
job_store_missing = Die Hauptdatei des Build-Verlaufs fehlt.
    .help = Beim nächsten Start legt „{ -remote-builds }“ die übrigen Dateien in einen eigenen Ordner und beginnt einen neuen Verlauf. Die früheren Builds stehen dann nicht im neuen Verlauf.
job_store_newer = Eine neuere Version von „{ -remote-builds }“ hat den Build-Verlauf geschrieben. Diese Version kann ihn nicht öffnen.
    .help = Aktualisiere „{ -remote-builds }“.
job_store_not_created = { $computer ->
        [here] Auf diesem Computer gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
        [unnamed] Auf dem Computer gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
       *[other] Auf { $computer } gibt es noch keinen Build-Verlauf, der sich prüfen lässt.
    }
job_store_unreadable = „{ -remote-builds }“ kann nicht starten, weil sich der Build-Verlauf nicht lesen lässt.
    .help = Behalte die Dateien und schick dem Support einen Diagnosebericht.
low_disk_space = { $computer ->
        [here] Auf diesem Computer sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
        [unnamed] Auf einem Computer sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
       *[other] Auf { $computer } sind für Build-Dateien nur noch { $free } frei. Große Uploads schlagen vielleicht fehl.
    }
    .help = Schaff Platz, bis mindestens { $minimum } frei sind.
module_not_ready = „{ -remote-builds }“ ist noch nicht bereit, Builds zu starten.
    .help = Warte kurz. Falls das so bleibt, starte „{ -remote-builds }“ neu.
sign_in_required = Um Builds zu starten, musst du bei { -cortexkit } angemeldet sein.
    .help = Melde dich an, um neue Builds zu starten.
sign_in_unconfirmed = „{ -remote-builds }“ konnte deine Anmeldung nicht bestätigen.
    .help = Prüfe die Netzwerkverbindung und ob du bei { -cortexkit } angemeldet bist.
update_required = Die Build-Server akzeptieren diese Version von „{ -remote-builds }“ nicht mehr.
    .help = Aktualisiere „{ -remote-builds }“.
vault_locked = Solange der Tresor gesperrt ist, können keine neuen Builds starten.
    .help = Entsperre den Tresor.
