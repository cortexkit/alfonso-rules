cannot_read_data = „{ -model-catalog }“ darf die eigenen Daten nicht öffnen und bietet deshalb keine Modelle an.
    .help = Prüfe, ob dein Benutzerkonto diese Dateien öffnen und ändern darf. Starte dann „{ -model-catalog }“ neu.
catalog_installing = „{ -model-catalog }“ prüft und lädt gerade den Katalog. So lange gibt es keine Modelle.
    .help = Dauert das länger als 15 Minuten, starte „{ -model-catalog }“ neu.
catalog_problem = „{ -model-catalog }“ hat ein Problem mit dem Katalog gefunden und prüft ihn automatisch weiter.
    .help = Falls das so bleibt, starte „{ -model-catalog }“ neu.
catalog_rechecking = „{ -model-catalog }“ prüft den Katalog noch einmal. Deine Modelle bleiben verfügbar.
    .help = Dauert das länger als 15 Minuten, starte „{ -model-catalog }“ neu.
catalog_reloaded = „{ -model-catalog }“ hat einen Fehler in den eigenen Daten gefunden und den Katalog neu geladen.
    .help = Prüfe, ob deine eigenen Bewertungen vollständig sind.
catalog_trust_problem = „{ -model-catalog }“ konnte nicht prüfen, ob der Katalog noch vertrauenswürdig ist, und versucht es automatisch weiter.
    .help = Falls das so bleibt, starte „{ -model-catalog }“ neu.
catalog_update_slow = Ein Update des Katalogs dauert länger als sonst. Deine Modelle bleiben verfügbar.
    .help = Dauert das länger als 15 Minuten, starte „{ -model-catalog }“ neu.
catalog_update_unusable = „{ -model-catalog }“ konnte das neueste Update des Katalogs nicht verwenden und versucht es automatisch weiter.
    .help = Dauert das länger als einen Tag, sieh nach, ob es eine neuere Version gibt.
catalog_withdrawn = Dieser Katalog wurde aus Sicherheitsgründen zurückgezogen, deshalb gibt es keine Modelle. Sobald ein korrigierter da ist, wird er automatisch geladen.
checking = „{ -model-catalog }“ sucht nach neuen Modellen und Preisen. Was du schon hast, bleibt verfügbar.
checks_stopped = „{ -model-catalog }“ sucht nicht mehr nach neuen Modellen und Preisen. Was du schon hast, bleibt verfügbar.
    .help = Starte „{ -model-catalog }“ neu.
clock_behind = { $computer ->
        [here] Die Uhr dieses Computers geht { $behind } nach, deshalb gelten neue Preise hier vielleicht zu spät.
        [unnamed] Die Uhr auf dem betroffenen Computer geht { $behind } nach, deshalb gelten neue Preise dort vielleicht zu spät.
       *[other] Die Uhr von { $computer } geht { $behind } nach, deshalb gelten neue Preise dort vielleicht zu spät.
    }
    .help = Stell die Uhr richtig.
clock_or_certificate_date = { $computer ->
        [here] „{ -model-catalog }“ kann keine Verbindung herstellen. Vielleicht stimmt auf diesem Computer das Datum oder die Uhrzeit nicht.
        [unnamed] „{ -model-catalog }“ kann keine Verbindung herstellen. Vielleicht stimmt auf dem Computer das Datum oder die Uhrzeit nicht.
       *[other] „{ -model-catalog }“ kann keine Verbindung herstellen. Vielleicht stimmt auf { $computer } das Datum oder die Uhrzeit nicht.
    }
    .help = Stell die Uhr richtig. Die Verbindung kommt dann automatisch zustande.
connection_not_secure = „{ -model-catalog }“ kann keine sichere Verbindung herstellen.
    .help = Falls dieses Netzwerk eine Anmeldeseite hat, öffne sie im Browser. In einem Firmennetzwerk kann dir die IT-Abteilung helfen.
could_not_start = „{ -model-catalog }“ konnte nicht starten, deshalb gibt es keine Modelle.
    .help = Starte „{ -model-catalog }“ neu.
data_damaged = Die Daten von „{ -model-catalog }“ sind vielleicht beschädigt.
    .help = Spiel eine Sicherung ein oder beginne mit leeren Daten. Der Katalog wird dann automatisch neu geladen. Aus der Sicherung kommen nur deine eigenen Bewertungen, Markierungen und Korrekturen.
data_damaged_closed = Die Daten von „{ -model-catalog }“ sind beschädigt, deshalb gibt es keine Modelle.
    .help = Spiel eine Sicherung ein oder beginne mit leeren Daten. Der Katalog wird dann automatisch neu geladen. Aus der Sicherung kommen nur deine eigenen Bewertungen, Markierungen und Korrekturen.
data_from_newer_version = „{ -model-catalog }“ ist älter als die eigenen Daten, deshalb gibt es keine Modelle.
    .help = Installiere die neueste Version.
data_wont_open = „{ -model-catalog }“ kann die eigenen Daten gerade nicht öffnen, deshalb gibt es keine Modelle. Es wird automatisch weiter versucht.
    .help = Falls das so bleibt, prüfe, ob noch Speicherplatz frei ist, oder starte den Computer neu.
disk_full = Für neue Modelle und Preise ist zu wenig Speicherplatz frei.
    .help = Schaff etwas Platz. Dann wird es automatisch noch einmal versucht.
disk_full_closed = Der Speicher ist voll. Deshalb kann „{ -model-catalog }“ nicht starten, und es gibt keine Modelle.
    .help = Schaff etwas Platz. „{ -model-catalog }“ startet dann innerhalb einer Minute automatisch.
file_not_saved = „{ -model-catalog }“ kann eine Datei nicht speichern und versucht es automatisch weiter.
    .help = Prüfe, ob dein Benutzerkonto die Dateien im Datenordner von „{ -model-catalog }“ ändern darf.
first_catalog_loading = „{ -model-catalog }“ lädt zum ersten Mal den Katalog. Die Modelle sind meist innerhalb einer Minute da.
news_delayed = Neuigkeiten zu Modellen und Preisen kommen in anderen Teilen von CortexKit im Moment vielleicht etwas später an.
own_entries_not_backed_up = Deine eigenen Bewertungen, Markierungen und Korrekturen werden im Moment vielleicht nicht gesichert.
    .help = Prüfe, ob noch Speicherplatz frei ist und ob dein Benutzerkonto die Dateien von „{ -model-catalog }“ ändern darf. Starte dann „{ -model-catalog }“ neu.
price_history_delayed = Die aktuellen Modelle und Preise sind da, der Preisverlauf fehlt aber noch. „{ -model-catalog }“ versucht es automatisch weiter.
proxy_unreachable = „{ -model-catalog }“ kommt nicht durch den Proxy dieses Netzwerks.
    .help = Prüfe die Proxy-Adresse in den Einstellungen. In einem Firmennetzwerk kann dir die IT-Abteilung helfen.
restore_needs_update = Die Daten aus der Sicherung stammen von einer neueren Version von „{ -model-catalog }“. Die laufende Version kann sie nicht verwenden. { -cortexkit } holt gerade deine bisherigen Daten zurück.
    .help = Installiere die neueste Version und starte die Wiederherstellung dann noch einmal.
restore_not_confirmed = „{ -model-catalog }“ hat die Daten aus der Sicherung übernommen, kann die Wiederherstellung aber nicht abschließen. Es wird automatisch weiter versucht.
    .help = Prüfe, ob dein Benutzerkonto die Dateien von „{ -model-catalog }“ ändern darf.
restore_unreadable = „{ -model-catalog }“ kann die Daten aus der Sicherung nicht verwenden. { -cortexkit } holt gerade deine bisherigen Daten zurück.
server_answer_unusable = „{ -model-catalog }“ bekommt vom Server keine brauchbare Antwort und versucht es automatisch weiter.
    .help = Falls dieses Netzwerk eine Anmeldeseite hat, öffne sie im Browser. Ansonsten warte einfach ab.
server_unreachable = „{ -model-catalog }“ erreicht den Server nicht und versucht es automatisch weiter.
    .help = Prüfe deine Internetverbindung. Wenn andere Websites funktionieren, warte einfach ab.
starting = „{ -model-catalog }“ startet gerade. Die Modelle sind gleich da.
vault_locked = „{ -credential-vault }“ ist gesperrt, deshalb kann „{ -model-catalog }“ seinen Katalog nicht prüfen und bietet keine Modelle an.
    .help = { $computer ->
        [here] Melde dich an diesem Computer an oder entsperre den Tresor. Die Modelle kommen dann von selbst zurück.
        [unnamed] Melde dich an dem anderen Computer an oder entsperre den Tresor. Die Modelle kommen dann von selbst zurück.
       *[other] Melde dich an { $computer } an oder entsperre den Tresor. Die Modelle kommen dann von selbst zurück.
    }
vault_not_answering = „{ -model-catalog }“ wartet auf „{ -credential-vault }“. Bis der Tresor antwortet, bietet der Katalog keine Modelle an.
    .help = Falls das so bleibt, starte den „{ -credential-vault }“ oder den Computer neu.
